use sha2::{Digest, Sha256};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, String>;
const LIMIT: usize = 32 * 1024 * 1024;
struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.i.checked_add(n).ok_or("Size overflow")?;
        let v = self
            .b
            .get(self.i..end)
            .ok_or_else(|| format!("Truncated at offset {}", self.i))?;
        self.i = end;
        Ok(v)
    }
    fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn num(&mut self) -> Result<usize> {
        let mut v = 0;
        for shift in (0..64).step_by(7) {
            let c = self.byte()?;
            if shift == 63 && c > 1 {
                return Err("Number overflow".into());
            }
            v |= ((c & 127) as u64) << shift;
            if c < 128 {
                return usize::try_from(v).map_err(|_| "Value too large".into());
            }
        }
        Err("Bad number".into())
    }
    fn words(&mut self, n: usize) -> Result<Vec<u16>> {
        if n > LIMIT / 2 {
            return Err("Text exceeds limit".into());
        }
        Ok(self
            .take(2 * n)?
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect())
    }
    fn check(&mut self, start: usize) -> Result<()> {
        let expected = crc32fast::hash(&self.b[start..self.i]).to_be_bytes();
        if self.take(4)? != expected {
            return Err(format!("Checksum mismatch at offset {start}"));
        }
        Ok(())
    }
}
pub struct Note {
    pub text: String,
    pub original: String,
    pub edits: usize,
    pub warning: Option<String>,
}
pub fn parse(b: &[u8]) -> Result<Note> {
    if b.len() > LIMIT {
        return Err("Over 32 MiB".into());
    }
    let mut r = Reader { b, i: 0 };
    if r.take(2)? != b"NP" {
        return Err("Not a supported NP buffer".into());
    }
    r.num()?;
    let base = r.i;
    let saved = r.byte()?;
    let n = r.num()?;
    let original = match saved {
        0 => String::from("Untitled"),
        1 if n <= 32768 => {
            let name = String::from_utf16_lossy(&r.words(n)?);
            r.num()?;
            r.take(2)?;
            r.num()?;
            r.take(34)?;
            name
        }
        _ => return Err("Unsupported file header".into()),
    };
    r.num()?;
    r.num()?;
    r.take(3)?;
    let version = r.num()?;
    match version {
        0..=2 => r.take(2)?,
        3 => r.take(3)?,
        _ => return Err(format!("Unsupported config {version}")),
    };
    let len = r.num()?;
    let mut words = r.words(len)?;
    r.byte()?;
    r.check(base)?;
    let mut edits = 0;
    let mut budget = 128 * 1024 * 1024usize;
    let status: Result<()> = (|| {
        while r.i < b.len() {
            let start = r.i;
            let pos = r.num()?;
            let del = r.num()?;
            let add = r.num()?;
            if pos > words.len()
                || del > words.len() - pos
                || add > LIMIT / 2
                || words.len() - del + add > LIMIT / 2
            {
                return Err(format!("Invalid edit at {start}"));
            }
            budget = budget
                .checked_sub(words.len() - pos + add + 128)
                .ok_or("Replay limit reached")?;
            let insert = r.words(add)?;
            r.check(start)?;
            words.splice(pos..pos + del, insert);
            edits += 1;
        }
        Ok(())
    })();
    let mut warning = status.err();
    let text = String::from_utf16(&words).unwrap_or_else(|_| {
        warning = Some(format!(
            "{} Invalid Unicode replaced",
            warning.take().unwrap_or_default()
        ));
        String::from_utf16_lossy(&words)
    });
    Ok(Note {
        text,
        original,
        edits,
        warning,
    })
}
pub struct Evidence {
    pub path: PathBuf,
    pub raw: Vec<u8>,
    pub hash: String,
    pub note: Result<Note>,
}
pub fn load(path: &Path) -> Result<Evidence> {
    let mut raw = Vec::new();
    File::open(path)
        .and_then(|f| f.take(LIMIT as u64 + 1).read_to_end(&mut raw))
        .map_err(|e| e.to_string())?;
    if raw.len() > LIMIT {
        return Err("Over 32 MiB".into());
    }
    Ok(Evidence {
        path: path.into(),
        hash: format!("{:x}", Sha256::digest(&raw)),
        note: parse(&raw),
        raw,
    })
}
pub fn export(p: &Path, n: &Note) -> Result<()> {
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(p)
        .map_err(|e| e.to_string())?;
    f.write_all(n.text.as_bytes())
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("Incomplete export: {e}"))
}
pub fn folder() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("Select a folder manually")?)
            .join("Packages/Microsoft.WindowsNotepad_8wekyb3d8bbwe/LocalState/TabState"),
    )
}
pub fn list(p: &Path) -> Result<Vec<PathBuf>> {
    if p.is_file() {
        return Ok(vec![p.to_owned()]);
    }
    let mut paths = vec![];
    for item in p.read_dir().map_err(|e| e.to_string())? {
        let e = item.map_err(|e| e.to_string())?;
        if e.file_type().map_err(|e| e.to_string())?.is_file()
            && e.path()
                .extension()
                .is_some_and(|s| s.eq_ignore_ascii_case("bin"))
        {
            paths.push(e.path())
        }
    }
    paths.sort();
    if paths.is_empty() {
        Err("No .bin files in this folder".into())
    } else {
        Ok(paths)
    }
}
