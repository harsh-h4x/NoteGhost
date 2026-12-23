use noteghost::*;
const DEMO: &[u8] = include_bytes!("../examples/demo.bin");
#[test]
fn unicode() {
    let n = parse(DEMO).unwrap();
    assert_eq!(n.text, "NoteGhost • Demo 😀!");
    assert_eq!(n.edits, 1);
    assert!(n.warning.is_none())
}
#[test]
fn incomplete() {
    let n = parse(include_bytes!("../examples/partial.bin")).unwrap();
    assert_eq!(n.text, "NoteGhost • Demo 😀");
    assert!(n.warning.is_some())
}
#[test]
fn bad_base() {
    let mut b = DEMO.to_vec();
    b[18] ^= 1;
    assert!(parse(&b).is_err())
}
#[test]
fn bad_chunk() {
    let mut b = DEMO.to_vec();
    *b.last_mut().unwrap() ^= 1;
    assert!(parse(&b).unwrap().warning.is_some())
}
#[test]
fn all_truncations() {
    for i in 0..DEMO.len() {
        if let Ok(n) = parse(&DEMO[..i]) {
            assert_eq!(n.edits, 0);
            assert_eq!(n.warning.is_none(), i == DEMO.len() - 9)
        }
    }
}
#[test]
fn invalid() {
    for b in [
        b"random".as_slice(),
        b"",
        b"NP\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff",
    ] {
        assert!(parse(b).is_err())
    }
}
#[test]
fn oversized() {
    assert!(parse(&vec![0; 33554433]).is_err())
}
fn append(b: &mut Vec<u8>, data: &[u8]) {
    b.extend(data);
    b.extend(crc32fast::hash(data).to_be_bytes())
}
#[test]
fn replace_surrogate_pair() {
    let mut b = DEMO.to_vec();
    append(&mut b, &[17, 2, 1, 65, 0]);
    assert_eq!(parse(&b).unwrap().text, "NoteGhost • Demo A!")
}
#[test]
fn invalid_offset() {
    let mut b = DEMO.to_vec();
    append(&mut b, &[99, 1, 0]);
    assert!(parse(&b).unwrap().warning.is_some())
}
#[test]
fn never_overwrite() {
    let p = std::env::temp_dir().join(format!("noteghost-test-{}", std::process::id()));
    let n = parse(DEMO).unwrap();
    export(&p, &n).unwrap();
    assert!(export(&p, &n).is_err());
    assert_eq!(std::fs::read_to_string(&p).unwrap(), n.text);
    std::fs::remove_file(p).unwrap()
}
