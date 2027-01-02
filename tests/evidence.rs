use noteghost::evidence;
use std::{fs, path::PathBuf};
struct Temp(PathBuf);
impl Temp {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!(
            "noteghost-evidence-{}-{tag}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn intact_tab_bundle_and_tamper_detection() {
    let t = Temp::new("tab");
    let input = t.0.join("demo.bin");
    let out = t.0.join("report");
    fs::write(&input, include_bytes!("../examples/demo.bin")).unwrap();
    let hash = evidence::hash(&input).unwrap();
    evidence::inspect_tab(&input, &out).unwrap();
    assert_eq!(evidence::hash(&input).unwrap(), hash);
    assert_eq!(evidence::verify(&out).unwrap(), 3);
    assert_eq!(
        fs::read_to_string(out.join("result-000001.txt")).unwrap(),
        "NoteGhost • Demo 😀!"
    );
    assert!(evidence::inspect_tab(&input, &out).is_err());
    assert!(fs::read_to_string(out.join("run.tsv"))
        .unwrap()
        .contains(&hash));
    fs::write(out.join("result-000001.txt"), "tampered").unwrap();
    assert!(evidence::verify(&out)
        .unwrap_err()
        .contains("Hash mismatch"));
}
#[test]
fn partial_tab_is_explicit() {
    let t = Temp::new("partial");
    let i = t.0.join("partial.bin");
    let o = t.0.join("report");
    fs::write(&i, include_bytes!("../examples/partial.bin")).unwrap();
    evidence::inspect_tab(&i, &o).unwrap();
    assert!(fs::read_to_string(o.join("findings.tsv"))
        .unwrap()
        .contains("Partial tab"));
    assert!(fs::read_to_string(o.join("run.tsv"))
        .unwrap()
        .contains("Partial"));
    evidence::verify(&o).unwrap();
}
#[test]
fn invalid_input_no_report() {
    let t = Temp::new("bad");
    let i = t.0.join("bad.bin");
    let o = t.0.join("report");
    fs::write(&i, b"bad").unwrap();
    assert!(evidence::inspect_tab(&i, &o).is_err());
    assert!(!o.exists());
    assert!(evidence::hash(&t.0).is_err());
}
#[test]
fn rejects_path_traversal_and_extra_file() {
    let t = Temp::new("extra");
    let i = t.0.join("demo.bin");
    let o = t.0.join("report");
    fs::write(&i, include_bytes!("../examples/demo.bin")).unwrap();
    evidence::inspect_tab(&i, &o).unwrap();
    fs::write(o.join("extra.txt"), b"unexpected").unwrap();
    assert!(evidence::verify(&o)
        .unwrap_err()
        .contains("Unexpected file"));
    fs::remove_file(o.join("extra.txt")).unwrap();
    fs::write(
        o.join("SHA256SUMS.txt"),
        format!("{}  ../demo.bin\n", evidence::hash(&i).unwrap()),
    )
    .unwrap();
    assert!(evidence::verify(&o).unwrap_err().contains("Unsafe"));
}
#[test]
fn ntfs_image_bundle() {
    let Ok(input) = std::env::var("NG_STAGED_NTFS") else {
        return;
    };
    let t = Temp::new("image");
    let o = t.0.join("report");
    let i = std::path::Path::new(&input);
    let before = evidence::hash(i).unwrap();
    evidence::inspect_image(i, &o, "Marker-987").unwrap();
    assert_eq!(before, evidence::hash(i).unwrap());
    let f = fs::read_to_string(o.join("findings.tsv")).unwrap();
    assert!(f.contains("tiny.txt") && f.contains("big.txt") && f.contains("lost.txt"));
    assert!(f.contains("metadata_only") && f.contains("reconstructed_fragment_utf8"));
    assert_eq!(evidence::verify(&o).unwrap(), 6);
}

#[test]
fn cli_end_to_end() {
    use std::process::Command;
    let t = Temp::new("cli");
    let i = t.0.join("demo.bin");
    let o = t.0.join("report");
    fs::write(&i, include_bytes!("../examples/demo.bin")).unwrap();
    let before = evidence::hash(&i).unwrap();
    let binary = env!("CARGO_BIN_EXE_noteghost-cli");
    assert!(Command::new(binary)
        .arg("tab")
        .arg(&i)
        .arg(&o)
        .status()
        .unwrap()
        .success());
    assert!(Command::new(binary)
        .arg("verify")
        .arg(&o)
        .status()
        .unwrap()
        .success());
    assert_eq!(evidence::hash(&i).unwrap(), before);
    assert!(!Command::new(binary)
        .arg("tab")
        .arg(&i)
        .arg(&o)
        .status()
        .unwrap()
        .success());
    fs::write(o.join("run.tsv"), b"changed").unwrap();
    assert!(!Command::new(binary)
        .arg("verify")
        .arg(&o)
        .status()
        .unwrap()
        .success());
}

#[test]
fn batch_preserves_good_results_and_reports_failures() {
    let t = Temp::new("batch");
    let out = t.0.join("batch");
    fs::write(t.0.join("a.bin"), include_bytes!("../examples/demo.bin")).unwrap();
    fs::write(t.0.join("b.BIN"), b"invalid").unwrap();
    assert!(evidence::batch(&t.0, &out).is_err());
    assert_eq!(evidence::verify(&out.join("tab-000001")).unwrap(), 3);
    let index = fs::read_to_string(out.join("index.tsv")).unwrap();
    assert!(index.contains("failed:"));
    assert!(index.contains("verified"));
    assert!(evidence::batch(&t.0, &out).is_err());
}

#[test]
fn changed_file_cannot_be_exported_as_scanned() {
    use noteghost::scan::{Event, Scan};
    let t = Temp::new("changed");
    let path = t.0.join("note.txt");
    fs::write(&path, "first").unwrap();
    let mut rows = Vec::new();
    Scan::new(|event| {
        if let Event::Found(row) = event {
            rows.push(row);
        }
    })
    .walk(&t.0, &t.0, "Current", false);
    assert_eq!(rows[0].read().unwrap(), "first");
    fs::write(path, "other").unwrap();
    assert!(rows[0].read().is_err());
    assert!(rows[0].bytes().is_err());
}

#[test]
fn report_only_verifies_without_writing_text() {
    use noteghost::case;
    use noteghost::scan::{Content, Row};
    let t = Temp::new("report");
    let row = Row {
        label: "Saved",
        path: "memo.txt".into(),
        source: "Synthetic".into(),
        time: None,
        size: Some(6),
        data: Content::Recovered(std::sync::Arc::new(b"sample".to_vec())),
    };
    let result = case::export_with_status(&t.0, vec![(3, row)], false, "Cancelled");
    assert!(result.contains("0 copies"));
    let dir = fs::read_dir(&t.0).unwrap().next().unwrap().unwrap().path();
    assert_eq!(evidence::verify(&dir).unwrap(), 2);
    let report = fs::read_to_string(dir.join("run.tsv")).unwrap();
    assert!(report.contains("source_integrity\tnot_checked"));
    assert!(report.contains("status\tCancelled"));
    assert!(!dir.join("result-000001.txt").exists());
}

#[test]
fn copied_tabs_match_known_utf8_bytes_and_quality() {
    let t = Temp::new("known");
    for (name, expected, partial) in [
        ("demo", "NoteGhost • Demo 😀!", false),
        ("partial", "NoteGhost • Demo 😀", true),
    ] {
        let input = PathBuf::from(format!("examples/{name}.bin"));
        let dest = t.0.join(name);
        evidence::inspect_tab(&input, &dest).unwrap();
        assert_eq!(evidence::verify(&dest).unwrap(), 3);
        let data = fs::read(dest.join("result-000001.txt")).unwrap();
        assert_eq!(data, expected.as_bytes());
        let report = fs::read_to_string(dest.join("findings.tsv")).unwrap();
        assert_eq!(report.contains("Partial tab"), partial);
        assert!(report.contains(&evidence::hash(&input).unwrap()));
    }
}
