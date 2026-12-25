use crate::scan::{self, Content, Row};
use sha2::{Digest, Sha256};
use std::path::Path;
impl Row {
    pub fn personal(&self) -> bool {
        if self.source.starts_with("Notepad") {
            return true;
        }
        let p = self.path.to_lowercase().replace('/', "\\");
        let parts = p.split('\\').collect::<Vec<_>>();
        let name = parts.last().unwrap();
        !parts.iter().any(|s| {
            matches!(
                *s,
                "appdata"
                    | "program files"
                    | "windows"
                    | "program files (x86)"
                    | "programdata"
                    | "node_modules"
                    | "temp"
                    | ".git"
                    | "vendor"
                    | "licenses"
                    | "site-packages"
            )
        }) && ![
            "license",
            "licence",
            "thirdparty",
            "notice",
            "readme",
            "credits",
            "changelog",
            "releasenotes",
            "revision.",
            "copyright",
            "sha256sums",
            "settingsconversions",
            "appsconversions",
        ]
        .iter()
        .any(|s| name.starts_with(s))
    }
    pub fn available(&self) -> bool {
        !matches!(self.data, Content::Missing)
            && !self.size.is_some_and(|n| n > crate::LIMIT as u64)
    }
    pub fn condition(&self) -> &'static str {
        match self.label {
            "Deleted · inline" => "Resident bytes",
            "Deleted · candidate" => "Unverified clusters",
            "Record only" => "Metadata only",
            "Fragment" => "Partial · unknown origin",
            "Partial" => "Partial tab",
            _ => match self.data {
                Content::Tab(..) => "Reconstructed tab",
                Content::File(..) => "File copy",
                _ => "Unverified",
            },
        }
    }
    pub fn size_label(&self) -> String {
        self.size
            .map(|n| {
                format!(
                    "{n} bytes{}",
                    if matches!(self.data, Content::Tab(..)) {
                        " (tab buffer)"
                    } else {
                        ""
                    }
                )
            })
            .unwrap_or_else(|| "Size unknown".into())
    }
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        match &self.data {
            Content::Recovered(b) => Ok(b.as_ref().clone()),
            Content::File(p) => scan::read(p),
            _ => self.read().map(String::into_bytes),
        }
    }
}
fn field(s: &str) -> String {
    let mut v = crate::review::reveal(s).replace(['\t', '\r', '\n'], " ");
    if v.trim_start().starts_with(['+', '-', '=', '@']) {
        v.insert(0, '\'')
    }
    v
}
pub fn export(folder: &Path, items: Vec<(usize, Row)>, copies: bool) -> String {
    let mut saved = 0;
    let mut failures = 0;
    let mut report="ID\tPath\tStatus\tCondition\tLocal reference time\tSize\tSource and evidence\tSHA256 of available bytes\tOutput\tReport UTC\n".to_owned();
    let now = chrono::Utc::now().to_rfc3339();
    let dir = folder.join(format!(
        "NoteGhost-{}",
        chrono::Utc::now().format("%Y%m%d-%H%M%S-%f")
    ));
    if let Err(e) = std::fs::create_dir(&dir) {
        return format!("Cannot create export folder · {e}");
    }
    for (i, r) in items {
        let mut hash = String::new();
        let mut status = String::from("Metadata only");
        if r.available() {
            match r.bytes() {
                Err(e) => {
                    failures += 1;
                    status = e
                }
                Ok(b) => {
                    hash = format!("{:x}", Sha256::digest(&b));
                    status = "Report only".into();
                    if copies {
                        let base = r
                            .path
                            .rsplit(['/', '\\'])
                            .next()
                            .unwrap_or("note")
                            .trim_end_matches(".txt")
                            .chars()
                            .filter(|c| c.is_alphanumeric() || " .-_".contains(*c))
                            .take(60)
                            .collect::<String>();
                        let name = format!("{i:06}-{base}.txt");
                        match scan::save_new(&dir.join(&name), &b) {
                            Ok(()) => {
                                saved += 1;
                                status = name
                            }
                            Err(e) => {
                                failures += 1;
                                status = e
                            }
                        }
                    }
                }
            }
        }
        report.push_str(&format!(
            "{i}\t{}\t{}\t{}\t{}\t{}\t{}\t{hash}\t{}\t{now}\n",
            field(&r.path),
            r.label,
            r.condition(),
            r.time.map(|t| t.to_string()).unwrap_or_default(),
            r.size_label(),
            field(&r.source),
            field(&status)
        ));
    }
    match scan::save_new(&dir.join("Report.tsv"), report.as_bytes()) {
        Ok(()) => format!(
            "Report saved · {saved} copies · {failures} errors · {}",
            dir.display()
        ),
        Err(e) => format!("Report failed · {e} · {saved} copies in {}", dir.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_safety() {
        assert_eq!(field("=1+2\tmore\n"), "'=1+2 more ");
        assert_eq!(field("note"), "note");
    }
    #[test]
    fn metadata_only() {
        let dir = std::env::temp_dir().join(format!(
            "ng-record-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        std::fs::create_dir(&dir).unwrap();
        let r = Row {
            label: "Record only",
            time: None,
            path: "test.txt".into(),
            source: "Example".into(),
            size: Some(123),
            data: Content::Missing,
        };
        assert!(!r.available());
        assert!(export(&dir, vec![(1, r)], true).contains("0 copies"));
        let out = std::fs::read_dir(&dir)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(std::fs::read_dir(&out).unwrap().count(), 1);
        assert!(std::fs::read_to_string(out.join("Report.tsv"))
            .unwrap()
            .contains("Metadata only"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
