use crate::evidence;
use crate::scan::{self, Content, Row};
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
                Content::File(..) | Content::CheckedFile(..) => "File copy",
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
            Content::CheckedFile(p, expected) => {
                use sha2::{Digest, Sha256};
                let bytes = scan::read(p)?;
                let digest: [u8; 32] = Sha256::digest(&bytes).into();
                if &digest != expected {
                    return Err("File changed since scan. Rescan before export.".into());
                }
                Ok(bytes)
            }
            _ => self.read().map(String::into_bytes),
        }
    }
}
pub fn export(folder: &Path, items: Vec<(usize, Row)>, copies: bool) -> String {
    export_with_status(folder, items, copies, "Scan status unavailable")
}

pub fn export_with_status(
    folder: &Path,
    items: Vec<(usize, Row)>,
    copies: bool,
    status: &str,
) -> String {
    let dir = folder.join(format!(
        "NoteGhost-{}",
        chrono::Utc::now().format("%Y%m%d-%H%M%S-%f")
    ));
    let rows: Vec<_> = items.into_iter().map(|(_, row)| row).collect();
    let saved = if copies {
        rows.iter().filter(|r| r.available()).count()
    } else {
        0
    };
    match evidence::export_rows(&dir, None, "gui_selection", status, &rows, copies) {
        Ok(()) => format!("Bundle saved · {saved} copies · {}", dir.display()),
        Err(e) => format!(
            "Export failed · {e} · check for incomplete output at {}",
            dir.display()
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn report_safety() {
        assert_eq!(evidence::cell("=1+2\tmore\n"), "'=1+2 more ");
        assert_eq!(evidence::cell("note"), "note");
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
        assert_eq!(evidence::verify(&out).unwrap(), 2);
        assert!(std::fs::read_to_string(out.join("findings.tsv"))
            .unwrap()
            .contains("Metadata only"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
