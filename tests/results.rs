use noteghost::scan::*;
use std::{fs, path::PathBuf};
struct Temp(PathBuf);
impl Temp {
    fn new(key: &str) -> Self {
        let p = std::env::temp_dir().join(format!("NG-{}-{key}", std::process::id()));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn record(path: &str) -> Vec<u8> {
    let mut b = vec![];
    b.extend(2u64.to_le_bytes());
    b.extend(7u64.to_le_bytes());
    b.extend(133000000000000000u64.to_le_bytes());
    let w = path.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
    b.extend((w.len() as u32).to_le_bytes());
    for c in w {
        b.extend(c.to_le_bytes())
    }
    b
}
#[test]
fn deleted_note() {
    let tmp = Temp::new("deleted");
    let root = &tmp.0;
    fs::write(root.join("$I123.txt"), record(r"C:\notes\idea.txt")).unwrap();
    fs::write(root.join("$R123.txt"), "recover me").unwrap();
    fs::write(root.join("$IABC.txt"), record(r"C:\notes\missing.txt")).unwrap();
    let mut v = vec![];
    Scan::new(|e| {
        if let Event::Found(r) = e {
            v.push(r)
        }
    })
    .bin(root, "Current");
    assert_eq!(v.len(), 2);
    assert_eq!(
        v.iter()
            .find(|r| r.label == "Deleted")
            .unwrap()
            .read()
            .unwrap(),
        "recover me"
    );
    assert!(v
        .iter()
        .find(|r| r.label == "Record only")
        .unwrap()
        .read()
        .is_err())
}
#[test]
fn deleted_folder() {
    let tmp = Temp::new("folder");
    let root = &tmp.0;
    fs::write(root.join("$I456"), record(r"C:\notes")).unwrap();
    fs::create_dir(root.join("$R456")).unwrap();
    fs::write(root.join("$R456").join("memo.txt"), "inside").unwrap();
    let mut v = vec![];
    Scan::new(|e| {
        if let Event::Found(r) = e {
            v.push(r)
        }
    })
    .bin(root, "Current");
    assert_eq!(v[0].read().unwrap(), "inside")
}
#[test]
fn snapshot() {
    let tmp = Temp::new("old");
    let current = tmp.0.join("live");
    let old = tmp.0.join("shadow");
    for p in [&current, &old] {
        fs::create_dir(p).unwrap();
        fs::write(p.join("same.txt"), "xyz").unwrap()
    }
    fs::write(current.join("a.txt"), "new").unwrap();
    fs::write(old.join("a.txt"), "old").unwrap();
    fs::write(old.join("b.txt"), "missing").unwrap();
    let mut v = vec![];
    let mut s = Scan::new(|e| {
        if let Event::Found(r) = e {
            v.push(r)
        }
    });
    s.walk(&current, &current, "Current", false);
    s.walk(&old, &current, "Yesterday", false);
    assert_eq!(v.len(), 4);
    assert_eq!(
        v.iter()
            .find(|r| r.label == "Modified")
            .unwrap()
            .read()
            .unwrap(),
        "old"
    );
    assert_eq!(
        v.iter()
            .find(|r| r.label == "Missing now")
            .unwrap()
            .read()
            .unwrap(),
        "missing"
    )
}
#[test]
fn tab_history() {
    let tmp = Temp::new("tab");
    let p = tmp.0.join("tab.bin");
    fs::write(&p, include_bytes!("../examples/history.bin")).unwrap();
    let mut v = vec![];
    Scan::new(|e| {
        if let Event::Found(r) = e {
            v.push(r)
        }
    })
    .tabs(&tmp.0, "Current");
    fs::remove_file(p).unwrap();
    assert!(v
        .iter()
        .any(|r| r.label == "Before edit" && r.read().unwrap().ends_with("hello")));
    assert!(v
        .iter()
        .any(|r| r.label == "Unsaved" && r.read().unwrap().ends_with("hii")))
}
#[test]
fn bad_record() {
    for n in 0..27 {
        assert!(original(&vec![0; n]).is_none())
    }
}
#[test]
fn unicode() {
    assert_eq!(decode(&[255, 254, 65, 0]).unwrap(), "A");
    assert!(decode(&[0, 1, 2]).is_err())
}
#[test]
fn external_tabs() {
    let Ok(paths) = std::env::var("NOTEGHOST_FIXTURES") else {
        return;
    };
    let temp = Temp::new("public");
    let mut count = 0;
    for (i, path) in paths.lines().enumerate() {
        fs::copy(path, temp.0.join(format!("{i}.bin"))).unwrap();
        count += 1
    }
    let mut rows = vec![];
    Scan::new(|e| {
        if let Event::Found(r) = e {
            rows.push(r)
        }
    })
    .tabs(&temp.0, "Current");
    assert!(rows.len() >= count);
    for r in rows {
        assert!(!r.read().unwrap().is_empty())
    }
}

#[test]
fn grouping_preserves_original_encodings_and_filters() {
    use noteghost::review::Index;
    let tmp = Temp::new("grouping");
    let utf8 = tmp.0.join("first.txt");
    let utf16 = tmp.0.join("second.txt");
    let text = "Cloud Notes 📝";
    let words: Vec<u8> = std::iter::once(0xfeffu16)
        .chain(text.encode_utf16())
        .flat_map(u16::to_le_bytes)
        .collect();
    fs::write(&utf8, text).unwrap();
    fs::write(&utf16, &words).unwrap();
    let mut rows = vec![];
    Scan::new(|e| {
        if let Event::Found(r) = e {
            rows.push(r)
        }
    })
    .walk(&tmp.0, &tmp.0, "Current", false);
    let mut idx = Index {
        query: "cloud notes".into(),
        ..Default::default()
    };
    for (i, r) in rows.iter().enumerate() {
        idx.add(i, r)
    }
    assert_eq!(idx.hashes.len(), 2);
    let mut visible = vec![0, 1];
    assert_eq!(idx.group(&mut visible)[&0], 2);
    assert_eq!(visible, vec![0]);
    assert_eq!(fs::read(utf8).unwrap(), text.as_bytes());
    assert_eq!(fs::read(utf16).unwrap(), words);
}

#[test]
fn cancelled_scan_does_not_emit_rows() {
    use std::sync::{atomic::AtomicBool, Arc};
    let tmp = Temp::new("cancelled");
    fs::write(tmp.0.join("note.txt"), "never read").unwrap();
    let mut count = 0;
    let stop = Arc::new(AtomicBool::new(true));
    Scan::new(|e| {
        if let Event::Found(_) = e {
            count += 1
        }
    })
    .with_cancel(stop)
    .walk(&tmp.0, &tmp.0, "Current", false);
    assert_eq!(count, 0);
}

#[test]
fn bomless_preview_is_conservative() {
    use noteghost::scan::decode;
    assert_eq!(decode(b"T\0e\0s\0t\0").unwrap(), "Test");
    assert_eq!(decode(b"\0T\0e\0s\0t").unwrap(), "Test");
    assert!(decode(&[0; 16]).is_err());
    assert!(decode(b"A\0B").is_err());
}
