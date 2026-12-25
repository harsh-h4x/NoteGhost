use crate::scan::{Content, Row};
use sha2::{Digest, Sha256};
use similar::{ChangeTag, TextDiff};
use std::collections::HashMap;
pub fn hidden(c: char) -> bool {
    matches!(c as u32,0..=8|11..=12|14..=31|127..=159|0xad|0x34f|0x61c|0x180e|0x200b..=0x200f|0x202a..=0x202e|0x2060..=0x206f|0xfeff|0xe0000..=0xe007f)
}
pub fn reveal(s: &str) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for c in s.chars() {
        if hidden(c) {
            let _ = write!(out, "[U+{:04X}]", c as u32);
        } else {
            out.push(c)
        }
        if out.len() > crate::LIMIT * 2 {
            out.push_str("\n[Display limit reached]");
            break;
        }
    }
    out
}
pub fn removed(b: &[u8]) -> String {
    let mut out = String::new();
    let mut limited = false;
    let result = crate::replay(b, usize::MAX, |i, w, p, d, _| {
        if d == 0 {
            return;
        }
        if out.len() > 4 * 1024 * 1024 {
            limited = true;
            return;
        }
        let text = String::from_utf16_lossy(&w[p..p + d]);
        out.push_str(&format!(
            "Step {}  ·  position {}  ·  {} UTF-16 units\n{}\n\n",
            i + 1,
            p,
            d,
            reveal(&text).replace('\r', "[CR]").replace('\n', "[LF]\n")
        ));
    });
    if result.map_or(true, |n| n.warning.is_some()) {
        out.push_str("[Incomplete history]\n")
    }
    if limited {
        out.push_str("[Display limit reached]")
    }
    if out.is_empty() {
        "No removals retained in this tab.".into()
    } else {
        out
    }
}
pub fn diff(a: &str, b: &str) -> String {
    if a == b {
        return "Identical text".into();
    }
    if a.len() + b.len() > 4 * 1024 * 1024
        || a.lines().chain(b.lines()).take(100001).count() > 100000
    {
        return "Comparison limit is 4 MiB and 100,000 lines combined.".into();
    }
    let mut s = String::new();
    let changes = TextDiff::configure()
        .timeout(std::time::Duration::from_millis(350))
        .diff_lines(a, b);
    for c in changes.iter_all_changes() {
        s.push_str(match c.tag() {
            ChangeTag::Delete => "- ",
            ChangeTag::Insert => "+ ",
            _ => "  ",
        });
        s.push_str(&reveal(c.value().trim_end_matches('\n')).replace('\r', "[CR]"));
        if !c.value().ends_with('\n') {
            s.push_str(" [no LF]")
        }
        s.push('\n')
    }
    s
}
#[derive(Default)]
pub struct Index {
    pub hashes: HashMap<usize, [u8; 32]>,
    pub skipped: usize,
    pub query: String,
}
impl Index {
    pub fn add(&mut self, i: usize, r: &Row) {
        match r.read() {
            Ok(s) => {
                if self.query.is_empty() || s.to_lowercase().contains(&self.query) {
                    self.hashes.insert(i, Sha256::digest(s.as_bytes()).into());
                }
            }
            Err(_) => self.skipped += 1,
        }
    }
    pub fn group(&self, ids: &mut Vec<usize>) -> HashMap<usize, usize> {
        let mut first = HashMap::new();
        let mut counts = HashMap::new();
        ids.retain(|&i| {
            let Some(h) = self.hashes.get(&i) else {
                return true;
            };
            let id = *first.entry(h).or_insert(i);
            *counts.entry(id).or_insert(0) += 1;
            id == i
        });
        counts
    }
}
pub fn history(r: &Row) -> Option<String> {
    if let Content::Tab(b, _) = &r.data {
        Some(removed(b))
    } else {
        None
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls() {
        assert_eq!(reveal("a\u{200b}b\u{202e}\n"), "a[U+200B]b[U+202E]\n")
    }
    #[test]
    fn comparison() {
        assert_eq!(diff("a\nb\n", "a\nc\n"), "  a\n- b\n+ c\n")
    }
    #[test]
    fn edits() {
        assert!(removed(include_bytes!("../examples/history.bin")).contains("hello"))
    }
    #[test]
    fn lookup() {
        let mut index = Index {
            query: "hello".into(),
            ..Default::default()
        };
        let mut rows = vec![];
        crate::scan::Scan::new(|e| {
            if let crate::scan::Event::Found(r) = e {
                rows.push(r)
            }
        })
        .tabs(std::path::Path::new("examples"), "Current");
        let r = rows
            .iter()
            .find(|r| r.read().unwrap().ends_with("hello"))
            .unwrap();
        index.add(0, r);
        index.add(1, r);
        let mut ids = vec![1, 0];
        assert_eq!(index.group(&mut ids)[&1], 2);
        assert_eq!(ids, vec![1]);
        index.query = "absentphrase999".into();
        index.add(2, r);
        assert!(!index.hashes.contains_key(&2))
    }
}
