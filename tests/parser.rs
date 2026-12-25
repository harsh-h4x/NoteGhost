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
fn history_steps() {
    let b = include_bytes!("../examples/history.bin");
    assert_eq!(at_step(b, 0).unwrap().text, "NoteGhost • Demo 😀");
    assert_eq!(at_step(b, 1).unwrap().text, "NoteGhost • Demo 😀!");
    assert!(at_step(b, 2).unwrap().text.ends_with("\rhello"));
    let last = parse(b).unwrap();
    assert!(last.text.ends_with("\rhii"));
    let c = last.change.unwrap();
    assert_eq!(c.removed, "hello");
    assert_eq!(c.inserted, "hii");
    assert!(at_step(b, 4).is_err());
    assert!(at_step(&b[..b.len() - 1], 3).is_err());
}

#[test]
fn every_single_byte_corruption_is_bounded() {
    for i in 0..DEMO.len() {
        for mask in [1u8, 0x80, 0xff] {
            let mut input = DEMO.to_vec();
            input[i] ^= mask;
            let _ = parse(&input);
        }
    }
}
