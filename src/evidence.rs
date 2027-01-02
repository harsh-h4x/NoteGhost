//! Export a reproducible, local evidence bundle from a regular offline input.
//! Never accepts a live volume or writes to a source artifact.
use crate::{
    deep,
    scan::{self, Content, Event, Row},
    Result,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufReader, Read},
    path::Path,
    sync::atomic::AtomicBool,
};

fn hex(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}

/// Hash only ordinary files, rejecting symlinks and Windows reparse/offline files.
pub fn hash(path: &Path) -> Result<String> {
    // The offline entry point intentionally rejects Windows volume/device and UNC names.
    #[cfg(windows)]
    if path
        .to_string_lossy()
        .replace('/', "\\")
        .starts_with("\\\\")
    {
        return Err("Use a local regular file, not a device or network path".into());
    }
    let meta = path.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_file() || !crate::scan::safe(&meta) {
        return Err("Input must be a regular local, non-linked file".into());
    }
    let mut file = BufReader::new(fs::File::open(path).map_err(|e| e.to_string())?);
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}
pub(crate) fn cell(s: &str) -> String {
    let mut v = crate::review::reveal(s).replace(['\t', '\n', '\r'], " ");
    if v.trim_start().starts_with(['=', '+', '-', '@']) {
        v.insert(0, '\'');
    }
    v
}
fn write(dir: &Path, name: &str, data: &[u8], manifest: &mut String) -> Result<()> {
    scan::save_new(&dir.join(name), data)?;
    manifest.push_str(&format!("{}  {name}\n", hex(data)));
    Ok(())
}
fn bundle(
    input: &Path,
    dest: &Path,
    before: &str,
    after: &str,
    kind: &str,
    scan_status: &str,
    rows: Vec<Row>,
) -> Result<()> {
    if before != after {
        return Err("Source hash changed during analysis; no evidence bundle created".into());
    }
    export_rows(
        dest,
        Some((input, before, after)),
        kind,
        scan_status,
        &rows,
        true,
    )
}

pub(crate) fn export_rows(
    dest: &Path,
    source: Option<(&Path, &str, &str)>,
    kind: &str,
    scan_status: &str,
    rows: &[Row],
    copies: bool,
) -> Result<()> {
    let (input, before, after, integrity) = match source {
        Some((path, a, b)) => (cell(&path.to_string_lossy()), a, b, "unchanged"),
        None => (String::new(), "", "", "not_checked"),
    };
    fs::create_dir(dest).map_err(|e| format!("Choose a new output directory: {e}"))?;
    let mut manifest = String::new();
    let mut findings = "id\tclassification\tcondition\tpath\tsource\tlocal_reference_time\tsize_bytes\tcontent_type\tsha256\texport\ttab_buffer_sha256\tedit_step\texport_size_bytes\n".to_owned();
    for (i, row) in rows.iter().enumerate() {
        let mut digest = String::new();
        let mut filename = String::new();
        let mut bytes_type = "metadata_only";
        let mut size = String::new();
        let (buffer, step) = match &row.data {
            Content::Tab(b, i) => (hex(b), i.to_string()),
            _ => (String::new(), String::new()),
        };
        if row.available() {
            let bytes = row.bytes()?;
            size = bytes.len().to_string();
            digest = hex(&bytes);
            bytes_type = match row.data {
                Content::Recovered(_) if row.label == "Fragment" => "reconstructed_fragment_utf8",
                Content::Recovered(_) => "available_candidate_bytes",
                Content::Tab(..) => "reconstructed_tab_utf8",
                Content::File(_) | Content::CheckedFile(..) => "file_bytes",
                Content::Missing => "metadata_only",
            };
            if copies {
                filename = format!("result-{:06}.txt", i + 1);
                write(dest, &filename, &bytes, &mut manifest)?;
            }
        }
        findings.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{buffer}\t{step}\t{size}\n",
            i + 1,
            cell(row.label),
            cell(row.condition()),
            cell(&row.path),
            cell(&row.source),
            row.time.map(|t| t.to_string()).unwrap_or_default(),
            row.size.map(|n| n.to_string()).unwrap_or_default(),
            bytes_type,
            digest,
            filename
        ));
    }
    write(dest, "findings.tsv", findings.as_bytes(), &mut manifest)?;
    let run = format!("field\tvalue\nversion\t{}\nmode\t{}\ninput\t{}\nstarted_input_sha256\t{}\nfinished_input_sha256\t{}\nsource_integrity\t{integrity}\ncopies_requested\t{copies}\nreport_utc\t{}\nresult_count\t{}\nstatus\t{}\nlimitation\tAvailable bytes do not prove original filename, completeness or ownership. Manifest is unsigned.\n", env!("CARGO_PKG_VERSION"), cell(kind), input, before, after, chrono::Utc::now().to_rfc3339(), rows.len(), cell(scan_status));
    write(dest, "run.tsv", run.as_bytes(), &mut manifest)?;
    // Last file is the completion marker; no manifest means an interrupted bundle.
    scan::save_new(&dest.join("SHA256SUMS.txt"), manifest.as_bytes())
}

/// Recover text from a copied Notepad TabState record without opening Notepad.
pub fn inspect_tab(input: &Path, dest: &Path) -> Result<()> {
    let before = hash(input)?;
    let bytes = scan::read(input)?;
    if hex(&bytes) != before {
        return Err("Input changed before parsing".into());
    }
    let note = crate::parse(&bytes)?;
    let warning = note.warning.clone();
    let status = warning
        .as_ref()
        .map(|w| format!("Partial · {w}"))
        .unwrap_or_else(|| "Parsed retained tab".into());
    let row = Row {
        size: Some(bytes.len() as u64),
        label: if warning.is_some() {
            "Partial"
        } else {
            "Retained tab"
        },
        path: note.original,
        source: format!("Notepad artifact · {status}"),
        data: Content::Tab(std::sync::Arc::new(bytes), note.edits),
        time: None,
    };
    let after = hash(input)?;
    bundle(input, dest, &before, &after, "tab", &status, vec![row])
}

/// Analyze a raw NTFS partition image. Live volumes are intentionally rejected by the CLI.
pub fn inspect_image(input: &Path, dest: &Path, phrase: &str) -> Result<()> {
    let before = hash(input)?;
    let mut rows = Vec::new();
    let status = deep::run(input, phrase, &AtomicBool::new(false), |e| {
        if let Event::Found(r) = e {
            rows.push(r)
        }
    })?;
    let after = hash(input)?;
    bundle(
        input,
        dest,
        &before,
        &after,
        "ntfs_partition_image",
        &status,
        rows,
    )
}

/// Verify the complete manifest and disallow unexpected files in the export directory.
pub fn verify(dir: &Path) -> Result<usize> {
    let manifest_path = dir.join("SHA256SUMS.txt");
    let m = manifest_path
        .symlink_metadata()
        .map_err(|_| "No complete manifest".to_string())?;
    if !m.is_file() || !crate::scan::safe(&m) || m.len() > 2 * 1024 * 1024 {
        return Err("Invalid manifest".into());
    }
    let manifest = fs::read_to_string(manifest_path).map_err(|e| e.to_string())?;
    let mut seen = std::collections::BTreeSet::new();
    for line in manifest.lines() {
        let (digest, name) = line.split_once("  ").ok_or("Malformed manifest")?;
        let valid_name = matches!(name, "findings.tsv" | "run.tsv")
            || name
                .strip_prefix("result-")
                .and_then(|v| v.strip_suffix(".txt"))
                .is_some_and(|v| v.len() == 6 && v.bytes().all(|b| b.is_ascii_digit()));
        if !valid_name
            || digest.len() != 64
            || !digest.bytes().all(|b| b.is_ascii_hexdigit())
            || !seen.insert(name.to_string())
        {
            return Err("Unsafe or duplicate manifest entry".into());
        }
        if hash(&dir.join(name))? != digest {
            return Err(format!("Hash mismatch: {name}"));
        }
    }
    if !seen.contains("findings.tsv") || !seen.contains("run.tsv") {
        return Err("Manifest missing required report files".into());
    }
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if name != "SHA256SUMS.txt" && !seen.contains(&name) {
            return Err(format!("Unexpected file: {name}"));
        }
    }
    Ok(seen.len())
}

/// Each copied tab gets an independently verifiable bundle. Never recurse.
pub fn batch(input: &Path, dest: &Path) -> Result<()> {
    let meta = input.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_dir() || !scan::safe(&meta) {
        return Err("Choose a non-linked directory of copied tabs".into());
    }
    let mut paths = Vec::new();
    for entry in fs::read_dir(input).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("bin"))
        {
            paths.push(path);
        }
    }
    if paths.is_empty() {
        return Err("No .bin files in this folder".into());
    }
    paths.sort();
    fs::create_dir(dest).map_err(|e| format!("Choose a new output directory: {e}"))?;
    let mut index = String::from("input\tbundle\tstatus\n");
    let mut failed = 0;
    for (i, path) in paths.iter().enumerate() {
        let name = format!("tab-{:06}", i + 1);
        let out = dest.join(&name);
        let status = match inspect_tab(path, &out).and_then(|_| verify(&out)) {
            Ok(_) => "verified".to_owned(),
            Err(e) => {
                failed += 1;
                format!("failed: {e}")
            }
        };
        let source = cell(&path.to_string_lossy());
        index.push_str(&format!("{source}\t{name}\t{}\n", cell(&status)));
    }
    scan::save_new(&dest.join("index.tsv"), index.as_bytes())?;
    println!("{} inputs, {failed} failed. See index.tsv.", paths.len());
    if failed > 0 {
        return Err("Batch incomplete. Check individual results.".into());
    }
    Ok(())
}
