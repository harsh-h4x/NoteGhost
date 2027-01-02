use crate::{Note, Result, LIMIT};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};
pub fn decode(b: &[u8]) -> Result<String> {
    if b.starts_with(&[255, 254]) || b.starts_with(&[254, 255]) {
        if b.len() % 2 != 0 {
            return Err("Truncated UTF-16".into());
        }
        let units = b[2..]
            .chunks_exact(2)
            .map(|a| {
                if b[0] == 255 {
                    u16::from_le_bytes([a[0], a[1]])
                } else {
                    u16::from_be_bytes([a[0], a[1]])
                }
            })
            .collect::<Vec<_>>();
        return String::from_utf16(&units).map_err(|_| "Invalid UTF-16".into());
    }
    // Conservative BOM-less UTF-16 preview for ASCII-heavy text.
    if b.len() >= 8 && b.len() % 2 == 0 && b.contains(&0) {
        for lane in [0, 1] {
            let zeros = b.chunks_exact(2).filter(|p| p[lane] == 0).count();
            if zeros * 4 < b.len() || b.chunks_exact(2).any(|p| p[1 - lane] == 0) {
                continue;
            }
            let words: Vec<_> = b
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[1 - lane], p[lane]]))
                .collect();
            if let Ok(s) = String::from_utf16(&words) {
                if s.chars().all(|c| !c.is_control() || c.is_whitespace()) {
                    return Ok(s);
                }
            }
        }
    }
    if b.contains(&0) {
        return Err("Binary data or unsupported encoding".into());
    }
    let data = b.strip_prefix(&[239, 187, 191]).unwrap_or(b);
    if let Ok(s) = std::str::from_utf8(data) {
        return Ok(s.to_owned());
    }
    let (s, _, _) = encoding_rs::WINDOWS_1252.decode(data);
    Ok(s.into_owned())
}
pub(crate) fn safe(m: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x1400 != 0 {
            return false;
        }
    }
    !m.file_type().is_symlink()
}
#[derive(Clone)]
pub enum Content {
    Recovered(Arc<Vec<u8>>),
    File(PathBuf),
    CheckedFile(PathBuf, [u8; 32]),
    Tab(Arc<Vec<u8>>, usize),
    Missing,
}
#[derive(Clone)]
pub struct Row {
    pub size: Option<u64>,
    pub label: &'static str,
    pub path: String,
    pub source: String,
    pub data: Content,
    pub time: Option<chrono::NaiveDateTime>,
}
impl Row {
    pub fn read(&self) -> Result<String> {
        match &self.data {
            Content::Recovered(b) => decode(b),
            Content::File(_) | Content::CheckedFile(..) => decode(&self.bytes()?),
            Content::Tab(b, i) => Ok(crate::at_step(b, *i)?.text),
            Content::Missing => {
                Err("Only a file record is available. No reliable text could be recovered.".into())
            }
        }
    }
    pub fn priority(&self) -> usize {
        match self.label {
            "Saved" => 4,
            "Unsaved" => 2,
            "Record only" => 3,
            _ => 1,
        }
    }
}
pub fn read(p: &Path) -> Result<Vec<u8>> {
    let meta = p.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || !safe(&meta) || meta.len() > LIMIT as u64 {
        return Err("Offline, linked or larger than 32 MiB".into());
    }
    let mut bytes = Vec::new();
    fs::File::open(p)
        .and_then(|f| f.take(LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() > LIMIT {
        return Err("File grew during read".into());
    }
    Ok(bytes)
}
fn txt(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt"))
}
pub fn original(b: &[u8]) -> Option<(String, String)> {
    let number = |i: usize| Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?));
    let date = number(16)?
        .checked_div(10000000)?
        .checked_sub(11644473600)?;
    let dt = chrono::DateTime::from_timestamp(date.try_into().ok()?, 0)?;
    let raw = match number(0)? {
        1 => b.get(24..)?,
        2 => {
            let n = u32::from_le_bytes(b.get(24..28)?.try_into().ok()?) as usize;
            if n > 32768 {
                return None;
            }
            b.get(28..28 + n * 2)?
        }
        _ => return None,
    };
    let name = String::from_utf16(
        &raw.chunks_exact(2)
            .map(|a| u16::from_le_bytes([a[0], a[1]]))
            .take_while(|x| *x != 0)
            .collect::<Vec<_>>(),
    )
    .ok()?;
    if name.is_empty() {
        return None;
    }
    Some((name, dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()))
}
pub enum Event {
    Found(Row),
    Status(String),
    Done(String),
}
pub struct Scan<F: FnMut(Event)> {
    emit: F,
    seen: HashMap<String, [u8; 32]>,
    cached: usize,
    pub skipped: usize,
    visited: usize,
    tab_rows: usize,
    tab_time: Option<chrono::NaiveDateTime>,
    rows: usize,
    cancel: Option<Arc<std::sync::atomic::AtomicBool>>,
}
impl<F: FnMut(Event)> Scan<F> {
    pub fn new(emit: F) -> Self {
        Self {
            emit,
            seen: HashMap::new(),
            cached: 0,
            skipped: 0,
            visited: 0,
            tab_rows: 0,
            tab_time: None,
            rows: 0,
            cancel: None,
        }
    }
    pub fn with_cancel(mut self, cancel: Arc<std::sync::atomic::AtomicBool>) -> Self {
        self.cancel = Some(cancel);
        self
    }
    pub fn stopped(&self) -> bool {
        self.rows >= 30_000
            || self.visited >= 2_000_000
            || self
                .cancel
                .as_ref()
                .is_some_and(|c| c.load(std::sync::atomic::Ordering::Relaxed))
    }
    fn row(&mut self, label: &'static str, path: String, source: String, data: Content) {
        if self.stopped() {
            return;
        }
        self.rows += 1;
        (self.emit)(Event::Found(Row {
            size: match &data {
                Content::File(p) | Content::CheckedFile(p, _) => p.metadata().ok().map(|m| m.len()),
                Content::Tab(b, _) => Some(b.len() as u64),
                _ => None,
            },
            time: source
                .split(" • ")
                .find_map(|piece| {
                    chrono::NaiveDateTime::parse_from_str(piece, "%Y-%m-%d %H:%M:%S UTC").ok()
                })
                .map(|t| t.and_utc().with_timezone(&chrono::Local).naive_local())
                .or_else(|| match &data {
                    Content::File(p) | Content::CheckedFile(p, _) => modified(p),
                    Content::Tab(..) => self.tab_time,
                    _ => None,
                }),
            label,
            path,
            source,
            data,
        }))
    }
    pub fn tabs(&mut self, root: &Path, origin: &str) {
        let Ok(entries) = root.read_dir() else {
            self.skipped += 1;
            return;
        };
        for entry in entries.flatten() {
            if self.stopped() {
                break;
            }
            let p = entry.path();
            if !p.extension().is_some_and(|s| s.eq_ignore_ascii_case("bin"))
                || p.file_stem().is_some_and(|s| {
                    s.to_string_lossy().ends_with(".0") || s.to_string_lossy().ends_with(".1")
                })
            {
                continue;
            }
            let Ok(b) = read(&p) else {
                self.skipped += 1;
                continue;
            };
            if b.len() + self.cached > 128 * 1024 * 1024 || self.tab_rows >= 30000 {
                self.skipped += 1;
                continue;
            }
            let mut versions = vec![];
            let Ok(Note {
                original,
                text,
                edits,
                warning,
                ..
            }) = crate::replay(&b, usize::MAX, |i, w, _, del, _| {
                if del > 0 && !w.is_empty() && versions.len() < 1024 {
                    versions.push(i)
                }
            })
            else {
                self.skipped += 1;
                continue;
            };
            if versions.len() == 1024 {
                self.skipped += 1
            }
            self.cached += b.len();
            let data = Arc::new(b);
            let name = if original == "Untitled" {
                format!(
                    "Untitled • {}",
                    p.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .chars()
                        .take(8)
                        .collect::<String>()
                )
            } else {
                original.clone()
            };
            self.tab_time = modified(&p);
            let source = format!("Notepad • {origin}");
            if !text.is_empty() {
                let label = if warning.is_some() {
                    "Partial"
                } else if origin != "Current" {
                    "Earlier tab"
                } else if original == "Untitled" {
                    "Unsaved"
                } else if edits > 0 {
                    "Edited tab"
                } else {
                    "Saved tab"
                };
                self.row(
                    label,
                    name.clone(),
                    format!("{source} • step {edits}"),
                    Content::Tab(data.clone(), edits),
                );
                self.tab_rows += 1;
            }
            for i in versions.into_iter().rev() {
                self.row(
                    "Before edit",
                    name.clone(),
                    format!("{source} • before removal or replacement at step {}", i + 1),
                    Content::Tab(data.clone(), i),
                );
                self.tab_rows += 1
            }
        }
    }
    pub fn bin(&mut self, dir: &Path, origin: &str) {
        let Ok(entries) = dir.read_dir() else {
            if dir.exists() {
                self.skipped += 1
            }
            return;
        };
        for e in entries.flatten() {
            if self.stopped() {
                break;
            }
            let file = e.file_name().to_string_lossy().to_string();
            let Some(id) = file.strip_prefix("$I") else {
                continue;
            };
            let p = e.path();
            if p.symlink_metadata().map_or(true, |m| m.len() > 70000) {
                continue;
            }
            let Some((path, when)) = read(&p).ok().and_then(|b| original(&b)) else {
                continue;
            };
            let content = dir.join(format!("$R{id}"));
            let source = format!("Recycle Bin • {when} • {origin}");
            if let Ok(m) = content.symlink_metadata() {
                if !safe(&m) {
                    self.skipped += 1;
                    continue;
                }
                if m.is_dir() {
                    self.walk(&content, &PathBuf::from(path), &source, true);
                    continue;
                }
                if txt(Path::new(&path)) {
                    self.row("Deleted", path, source, Content::File(content))
                }
            } else if txt(Path::new(&path)) {
                self.row("Record only", path, source, Content::Missing)
            }
        }
    }
    pub fn walk(&mut self, root: &Path, original: &Path, origin: &str, deleted: bool) {
        let mut dirs = vec![root.to_path_buf()];
        while let Some(dir) = dirs.pop() {
            if self.stopped() {
                break;
            }
            let Ok(entries) = dir.read_dir() else {
                self.skipped += 1;
                continue;
            };
            for item in entries {
                if self.stopped() {
                    break;
                }
                let Ok(e) = item else {
                    self.skipped += 1;
                    continue;
                };
                self.visited += 1;
                if self.visited % 8192 == 0 {
                    (self.emit)(Event::Status(format!(
                        "{origin} • {} entries checked",
                        self.visited
                    )))
                }
                let p = e.path();
                let Ok(kind) = e.file_type() else { continue };
                if kind.is_symlink() {
                    continue;
                }
                if kind.is_dir() {
                    let name = e.file_name().to_string_lossy().to_ascii_lowercase();
                    if !deleted
                        && dir == root
                        && matches!(
                            name.as_str(),
                            "$recycle.bin"
                                | "system volume information"
                                | "appdata"
                                | "windows"
                                | "program files"
                                | "program files (x86)"
                                | "programdata"
                        )
                    {
                        continue;
                    }
                    if e.metadata().is_ok_and(|m| safe(&m)) {
                        dirs.push(p)
                    }
                    continue;
                }
                if !kind.is_file() || !txt(&p) {
                    continue;
                }
                let Ok(m) = e.metadata() else {
                    self.skipped += 1;
                    continue;
                };
                if !safe(&m) || m.len() > LIMIT as u64 {
                    self.skipped += 1;
                    continue;
                }
                let normal = original.join(p.strip_prefix(root).unwrap());
                let path = normal.display().to_string();
                if deleted {
                    self.row("Deleted", path, origin.to_owned(), Content::File(p));
                    continue;
                }
                let key = path.to_lowercase();
                let Ok(bytes) = read(&p) else {
                    self.skipped += 1;
                    continue;
                };
                let hash: [u8; 32] = Sha256::digest(&bytes).into();
                if origin == "Current" {
                    self.seen.insert(key, hash);
                    self.row(
                        "Saved",
                        path,
                        "Current .txt • editor unknown".into(),
                        Content::CheckedFile(p, hash),
                    )
                } else {
                    let label = match self.seen.get(&key) {
                        Some(h) if *h == hash => continue,
                        Some(_) => "Modified",
                        None => match normal.try_exists() {
                            Ok(false) => "Missing now",
                            _ => "Earlier copy",
                        },
                    };
                    self.row(label, path, origin.into(), Content::CheckedFile(p, hash))
                }
            }
        }
    }
}
#[cfg(windows)]
pub fn run(full_scope: bool, cancel: Arc<std::sync::atomic::AtomicBool>, emit: impl FnMut(Event)) {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
    let system =
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into()))
            .join("System32");
    let mut scan = Scan::new(emit).with_cancel(cancel);
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let tabs = std::env::var_os("LOCALAPPDATA").map(|s| {
        PathBuf::from(s)
            .join(r"Packages\Microsoft.WindowsNotepad_8wekyb3d8bbwe\LocalState\TabState")
    });
    if let Some(p) = &tabs {
        scan.tabs(p, "Current")
    }
    if scan.stopped() {
        (scan.emit)(Event::Done("Stopped · partial results".into()));
        return;
    }
    (scan.emit)(Event::Status("Checking the Recycle Bin…".into()));
    let sid = std::process::Command::new(system.join("whoami.exe"))
        .args(["/user", "/fo", "csv", "/nh"])
        .creation_flags(0x08000000)
        .output()
        .ok()
        .and_then(|o| {
            let s = String::from_utf8_lossy(&o.stdout);
            let id = s.trim().rsplit(',').next()?.trim_matches('"');
            (id.starts_with("S-1-") && id[2..].bytes().all(|c| c.is_ascii_digit() || c == b'-'))
                .then(|| id.to_string())
        });
    let mask = unsafe { GetLogicalDrives() };
    let mut drives = vec![];
    for i in 0..26 {
        if scan.stopped() {
            break;
        }
        if mask & (1 << i) == 0 {
            continue;
        }
        let letter = (65 + i) as u8 as char;
        let root = format!("{letter}:\\");
        let wide = root.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
        if unsafe { GetDriveTypeW(wide.as_ptr()) } != 3 {
            continue;
        }
        let p = PathBuf::from(root);
        if let Some(id) = &sid {
            scan.bin(&p.join("$Recycle.Bin").join(id), "Current")
        }
        drives.push((letter, p));
    }
    // Scope is explicit: current user's profile by default; fixed volumes only if chosen.
    let roots: Vec<PathBuf> = if full_scope {
        drives.iter().map(|(_, p)| p.clone()).collect()
    } else {
        home.into_iter()
            .filter(|p| p.is_absolute() && p.is_dir())
            .collect()
    };
    for root in &roots {
        if scan.stopped() {
            break;
        }
        (scan.emit)(Event::Status(format!(
            "Checking {} for text files…",
            root.display()
        )));
        scan.walk(root, root, "Current", false)
    }
    if scan.stopped() {
        (scan.emit)(Event::Done(
            "Stopped · partial results or scan limit".into(),
        ));
        return;
    }
    (scan.emit)(Event::Status(
        "Checking existing Windows shadow copies…".into(),
    ));
    let query = r#"$ErrorActionPreference='Stop';$m=@{};Get-CimInstance Win32_Volume -OperationTimeoutSec 15|ForEach-Object {if($_.DriveLetter){$m[$_.DeviceID]=$_.DriveLetter}};Get-CimInstance Win32_ShadowCopy -OperationTimeoutSec 15|Sort-Object InstallDate -Descending|ForEach-Object {if($m[$_.VolumeName]){Write-Output ($m[$_.VolumeName]+'|'+$_.DeviceObject+'|'+$_.InstallDate.ToUniversalTime().ToString('yyyy-MM-dd HH:mm:ss'))}}"#;
    let ps = std::process::Command::new(system.join(r"WindowsPowerShell\v1.0\powershell.exe"))
        .args(["-NoProfile", "-NonInteractive", "-Command", query])
        .creation_flags(0x08000000)
        .output();
    let mut report = "Shadow copies unavailable".to_string();
    let mut count = 0;
    if let Ok(o) = ps {
        if o.status.success() {
            for line in String::from_utf8_lossy(&o.stdout).lines() {
                if scan.stopped() {
                    break;
                }
                let f = line.split('|').collect::<Vec<_>>();
                if f.len() != 3
                    || !f[1]
                        .strip_prefix(r"\\?\GLOBALROOT\Device\HarddiskVolumeShadowCopy")
                        .is_some_and(|v| !v.is_empty() && v.bytes().all(|c| c.is_ascii_digit()))
                {
                    continue;
                }
                let Some((_, root)) = drives.iter().find(|(l, _)| f[0] == format!("{l}:")) else {
                    continue;
                };
                let base = PathBuf::from(format!("{}\\", f[1]));
                let label = format!("Snapshot • {} UTC", f[2]);
                (scan.emit)(Event::Status(label.clone()));
                if let Some(rel) = tabs.as_ref().and_then(|p| p.strip_prefix(root).ok()) {
                    scan.tabs(&base.join(rel), &label)
                }
                if let Some(id) = &sid {
                    scan.bin(&base.join("$Recycle.Bin").join(id), &label)
                }
                for scoped in &roots {
                    if scan.stopped() {
                        break;
                    }
                    if let Ok(relative) = scoped.strip_prefix(root) {
                        scan.walk(&base.join(relative), scoped, &label, false);
                    }
                }
                count += 1;
            }
            report = format!("{count} shadow copies checked");
        }
    }
    if sid.is_none() {
        report.push_str(" • Recycle Bin unavailable")
    }
    let status = if scan.stopped() {
        "Stopped · partial results or scan limit"
    } else {
        "Finished"
    };
    (scan.emit)(Event::Done(format!(
        "{status} • {} scope roots • {report} • {} skipped",
        roots.len(),
        scan.skipped
    )));
}
fn modified(p: &Path) -> Option<chrono::NaiveDateTime> {
    Some(chrono::DateTime::<chrono::Local>::from(p.metadata().ok()?.modified().ok()?).naive_local())
}
pub fn bound(input: &str, end: bool) -> Result<Option<chrono::NaiveDateTime>> {
    let s = input.trim();
    if s.is_empty() {
        return Ok(None);
    }
    let (day, time) = s
        .split_once(' ')
        .unwrap_or((s, if end { "23:59:59" } else { "00:00:00" }));
    let d = if day.len() == 4 {
        format!("{day}-{}", if end { "12-31" } else { "01-01" })
    } else {
        day.into()
    };
    let t = if time.len() == 5 {
        format!("{time}:{}", if end { "59" } else { "00" })
    } else {
        time.into()
    };
    chrono::NaiveDateTime::parse_from_str(&format!("{d} {t}"), "%Y-%m-%d %H:%M:%S")
        .map(Some)
        .map_err(|_| "Enter a year or YYYY-MM-DD HH:MM".into())
}
pub fn save_new(p: &Path, b: &[u8]) -> Result<()> {
    use std::io::Write;
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .map_err(|e| format!("Choose a new filename. {e}"))?;
    f.write_all(b)
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("Copy incomplete. {e}"))
}
#[test]
fn dates() {
    assert!(bound("2025-02-29", false).is_err());
    assert_eq!(
        bound("2024-02-29 17:42", true)
            .unwrap()
            .unwrap()
            .to_string(),
        "2024-02-29 17:42:59"
    );
    assert_eq!(
        bound("2026", true).unwrap().unwrap().to_string(),
        "2026-12-31 23:59:59"
    );
}
#[test]
fn protect() {
    let p = std::env::temp_dir().join(format!("ng-test-{}.txt", std::process::id()));
    save_new(&p, b"one").unwrap();
    assert!(save_new(&p, b"two").is_err());
    assert_eq!(read(&p).unwrap(), b"one");
    fs::remove_file(p).unwrap();
}
#[test]
fn timestamp_sources() {
    let mut out = Vec::new();
    let mut s = Scan::new(|event| {
        if let Event::Found(r) = event {
            out.push(r)
        }
    });
    s.row(
        "Deleted",
        "example.txt".into(),
        "Recycle Bin • 2024-01-01 02:03:04 UTC • Snapshot • 2025-01-01 02:03:04 UTC".into(),
        Content::Missing,
    );
    s.row(
        "Modified",
        "example.txt".into(),
        "Snapshot • 2025-01-01 02:03:04 UTC".into(),
        Content::Missing,
    );
    for (i, r) in out.iter().enumerate() {
        let utc = chrono::NaiveDate::from_ymd_opt(2024 + i as i32, 1, 1)
            .unwrap()
            .and_hms_opt(2, 3, 4)
            .unwrap()
            .and_utc();
        assert_eq!(
            r.time,
            Some(utc.with_timezone(&chrono::Local).naive_local())
        );
    }
}
