use noteghost::{deep, scan::Event};
use std::sync::atomic::AtomicBool;
#[test]
fn staged_ntfs() {
    let Ok(path) = std::env::var("NG_STAGED_NTFS") else {
        return;
    };
    let mut rows = vec![];
    let result = deep::run(path.as_ref(), "Marker-987", &AtomicBool::new(false), |e| {
        if let Event::Found(r) = e {
            rows.push(r)
        }
    })
    .unwrap();
    println!("{result}");
    let find = |name: &str| rows.iter().find(|r| r.path.ends_with(name)).unwrap().read();
    assert_eq!(find("tiny.txt").unwrap(), "inline note\n");
    assert_eq!(find("big.txt").unwrap(), "NTFS large file\n".repeat(400));
    assert!(find("lost.txt").is_err());
    assert!(!rows.iter().any(|r| r.path.ends_with("active.txt")));
    assert_eq!(
        rows.iter()
            .filter(|r| r.label == "Fragment" && r.read().unwrap().contains("Marker-987"))
            .count(),
        2
    );
    assert!(deep::run(path.as_ref(), "", &AtomicBool::new(true), |_| {})
        .unwrap()
        .contains("Cancelled"));
}
#[test]
fn reject_invalid_image() {
    assert!(deep::run(
        "examples/demo.bin".as_ref(),
        "",
        &AtomicBool::new(false),
        |_| {}
    )
    .is_err());
}

#[test]
fn recycle_and_report() {
    let Ok(path) = std::env::var("NG_STAGED_NTFS") else {
        return;
    };
    use std::fs;
    let tmp = std::env::temp_dir().join(format!(
        "NG-pair-{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    fs::create_dir(&tmp).unwrap();
    let img = tmp.join("test.img");
    let mut b = fs::read(path).unwrap();
    let wide = |s: &str| {
        s.encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<u8>>()
    };
    for (n, name) in [(64, "$R01.txt"), (67, "$I01.txt")] {
        let p = 16384 + n * 1024;
        b[p + 22] = 0;
        b[p + 216] = 8;
        b[p + 218..p + 234].copy_from_slice(&wide(name));
    }
    let original = r"C:\Users\Test\Desktop\memo.txt";
    let raw = wide(original);
    let p = 16384 + 67 * 1024 + 344;
    let len = 28 + raw.len();
    let n = (24 + len).next_multiple_of(8);
    b[p + 4..p + 8].copy_from_slice(&(n as u32).to_le_bytes());
    b[p + 16..p + 20].copy_from_slice(&(len as u32).to_le_bytes());
    b[p + n..p + n + 4].fill(255);
    let q = p + 24;
    b[q..q + 8].copy_from_slice(&2u64.to_le_bytes());
    b[q + 16..q + 24].copy_from_slice(&133500000000000000u64.to_le_bytes());
    b[q + 24..q + 28].copy_from_slice(&((raw.len() / 2) as u32).to_le_bytes());
    b[q + 28..q + 28 + raw.len()].copy_from_slice(&raw);
    for size in [12u64, 999] {
        b[q + 8..q + 16].copy_from_slice(&size.to_le_bytes());
        fs::write(&img, &b).unwrap();
        let mut rows = vec![];
        deep::run(&img, "", &AtomicBool::new(false), |e| {
            if let Event::Found(r) = e {
                rows.push(r)
            }
        })
        .unwrap();
        assert!(rows
            .iter()
            .any(|r| r.source.contains("reallocated") && !r.available()));
        let row = rows.iter().find(|r| r.source.contains("MFT 64 ")).unwrap();
        assert_eq!(row.size, Some(12));
        assert!(row.time.is_some());
        assert!(row.personal());
        if size == 12 {
            assert_eq!(row.path, original);
            let mut second = row.clone();
            second.path = "NOTICE.txt".into();
            assert!(!second.personal());
            let msg = noteghost::case::export(&tmp, vec![(1, row.clone()), (2, row.clone())], true);
            assert!(msg.contains("2 copies"), "{msg}");
            let dir = fs::read_dir(&tmp)
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .find(|p| p.is_dir())
                .unwrap();
            assert_eq!(
                fs::read(dir.join("result-000001.txt")).unwrap(),
                b"inline note\n"
            );
            assert_eq!(noteghost::evidence::verify(&dir).unwrap(), 4);
            let report = fs::read_to_string(dir.join("findings.tsv")).unwrap();
            assert_eq!(report.lines().count(), 3);
            assert!(report.contains(original));
        } else {
            assert!(row.path.ends_with("$R01.txt"));
            assert!(!row.path.contains("memo"));
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}
