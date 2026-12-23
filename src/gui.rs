use eframe::egui::{self, Color32, RichText, ScrollArea};
use noteghost::*;
use rfd::FileDialog;
use std::path::PathBuf;
const MINT: Color32 = Color32::from_rgb(87, 223, 190);
const PAGE: usize = 8192;
#[derive(Default)]
struct Viewer {
    files: Vec<PathBuf>,
    item: Option<Evidence>,
    status: String,
    hex: bool,
    query: String,
    offset: usize,
    hit: Option<usize>,
}
impl Viewer {
    fn open(&mut self, p: PathBuf) {
        self.offset = 0;
        self.hit = None;
        self.query.clear();
        self.status.clear();
        self.hex = false;
        self.item = match load(&p) {
            Ok(e) => {
                self.hex = e.note.is_err();
                Some(e)
            }
            Err(e) => {
                self.status = e;
                None
            }
        };
    }
    fn add(&mut self, paths: Vec<PathBuf>) {
        let mut files = vec![];
        let mut errors = vec![];
        for p in paths {
            match list(&p) {
                Ok(v) => files.extend(v),
                Err(e) => errors.push(e),
            }
        }
        files.sort();
        files.dedup();
        if let Some(first) = files.first() {
            self.open(first.clone());
            self.files = files
        }
        if !errors.is_empty() {
            self.status = errors.join(" / ")
        }
    }
}
impl eframe::App for Viewer {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let drops = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|d| d.path.clone())
                .collect::<Vec<_>>()
        });
        if !drops.is_empty() {
            self.add(drops)
        }
        egui::TopBottomPanel::top("actions").show(ctx, |ui| {
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui| {
                ui.heading(RichText::new("NoteGhost").color(MINT));
                ui.add_space(22.);
                if ui.button("Scan my tabs").clicked() {
                    match folder() {
                        Ok(p) => self.add(vec![p]),
                        Err(e) => self.status = e,
                    }
                }
                if ui.button("Open files").clicked() {
                    if let Some(v) = FileDialog::new()
                        .add_filter("TabState", &["bin"])
                        .pick_files()
                    {
                        self.add(v)
                    }
                }
                if ui.button("Open folder").clicked() {
                    if let Some(p) = FileDialog::new().pick_folder() {
                        self.add(vec![p])
                    }
                }
            });
            ui.add_space(8.);
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(MINT, "OFFLINE   /   READ ONLY");
                ui.label(&self.status);
            });
        });
        egui::SidePanel::left("files")
            .default_width(245.)
            .show(ctx, |ui| {
                ui.add_space(10.);
                ui.strong(format!("BUFFERS    {}", self.files.len()));
                ui.separator();
                let mut chosen = None;
                ScrollArea::vertical().show(ui, |ui| {
                    for p in &self.files {
                        let selected = self.item.as_ref().is_some_and(|e| e.path == *p);
                        if ui
                            .add(egui::SelectableLabel::new(
                                selected,
                                p.file_name().unwrap_or_default().to_string_lossy(),
                            ))
                            .on_hover_text(p.display().to_string())
                            .clicked()
                        {
                            chosen = Some(p.clone())
                        }
                    }
                });
                if let Some(p) = chosen {
                    self.open(p)
                }
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(14.);
            let Some(e) = &self.item else {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.);
                    ui.heading("Recover a Notepad tab");
                    ui.add_space(14.);
                    ui.label("Drop TabState .bin files or a folder here.");
                    ui.label("Use Scan my tabs to inspect this Windows profile.");
                    ui.add_space(20.);
                    ui.weak("Select a buffer to check its edits, inspect bytes and export text.");
                });
                return;
            };
            ui.label(e.path.display().to_string());
            ui.horizontal_wrapped(|ui| {
                ui.small(format!("{} bytes   /   SHA-256", e.raw.len()));
                if ui.small_button("Copy hash").clicked() {
                    ctx.copy_text(e.hash.clone())
                }
            });
            ui.monospace(&e.hash);
            ui.separator();
            if let Ok(n) = &e.note {
                ui.label(n.original.chars().take(200).collect::<String>());
                if let Some(w) = &n.warning {
                    ui.colored_label(Color32::YELLOW, format!("PARTIAL   {w}"));
                } else {
                    ui.colored_label(
                        MINT,
                        format!(
                            "Checksums passed   /   {} edits   /   {} UTF-8 bytes",
                            n.edits,
                            n.text.len()
                        ),
                    );
                }
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.hex, false, "Text");
                    ui.selectable_value(&mut self.hex, true, "Hex");
                    if ui.button("Export UTF-8").clicked() {
                        let suffix = if n.warning.is_some() {
                            "partial.txt"
                        } else {
                            "txt"
                        };
                        if let Some(p) = FileDialog::new()
                            .set_file_name(format!("note-{}.{suffix}", &e.hash[..10]))
                            .save_file()
                        {
                            self.status = match export(&p, n) {
                                Ok(()) => format!("Saved {}", p.display()),
                                Err(err) => format!("Export failed: {err}"),
                            };
                        }
                    }
                    if ui.button("Copy text").clicked() {
                        ctx.copy_text(n.text.clone());
                        self.status = "Copied to system clipboard".into()
                    }
                });
            } else if let Err(err) = &e.note {
                ui.colored_label(Color32::YELLOW, format!("{err}   /   Raw bytes only"));
            }
            ui.separator();
            if self.hex {
                ScrollArea::both().id_salt("hex").show_rows(
                    ui,
                    18.,
                    e.raw.len().div_ceil(16),
                    |ui, rows| {
                        for i in rows {
                            let off = i * 16;
                            let b = &e.raw[off..e.raw.len().min(off + 16)];
                            let h = b.iter().map(|x| format!("{x:02X} ")).collect::<String>();
                            let ascii = b
                                .iter()
                                .map(|v| {
                                    if v.is_ascii_graphic() {
                                        *v as char
                                    } else {
                                        '.'
                                    }
                                })
                                .collect::<String>();
                            ui.monospace(format!("{off:08X}   {h:48}  {ascii}"));
                        }
                    },
                );
            } else if let Ok(n) = &e.note {
                let text = &n.text;
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut self.query)
                                .hint_text("Find exact text"),
                        )
                        .changed()
                    {
                        self.hit = None
                    }
                    if ui.button("Find next").clicked() && !self.query.is_empty() {
                        let start = self.hit.map_or(0, |i| i + self.query.len());
                        self.hit = text[start..]
                            .find(&self.query)
                            .map(|i| start + i)
                            .or_else(|| text.find(&self.query));
                        if let Some(i) = self.hit {
                            self.offset = i;
                            self.status = format!("Match at UTF-8 byte {i}")
                        } else {
                            self.status = "No match".into()
                        }
                    }
                    if ui.button("Previous").clicked() {
                        self.offset = self.offset.saturating_sub(PAGE);
                        self.hit = None
                    }
                    if ui.button("Next").clicked() && self.offset + PAGE < text.len() {
                        self.offset += PAGE;
                        self.hit = None
                    }
                });
                while !text.is_char_boundary(self.offset) {
                    self.offset -= 1
                }
                let mut end = (self.offset + PAGE).min(text.len());
                while !text.is_char_boundary(end) {
                    end -= 1
                }
                ui.small(format!(
                    "UTF-8 bytes {} to {} of {}",
                    self.offset,
                    end,
                    text.len()
                ));
                ScrollArea::vertical()
                    .id_salt((&e.hash, self.offset))
                    .show(ui, |ui| {
                        let mut job = egui::text::LayoutJob::default();
                        let split = if self.hit == Some(self.offset) {
                            (self.offset + self.query.len()).min(end)
                        } else {
                            self.offset
                        };
                        for (segment, bg) in [
                            (&text[self.offset..split], Color32::from_rgb(12, 96, 85)),
                            (&text[split..end], Color32::TRANSPARENT),
                        ] {
                            job.append(
                                segment,
                                0.,
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(17.),
                                    color: Color32::WHITE,
                                    background: bg,
                                    ..Default::default()
                                },
                            );
                        }
                        ui.add(egui::Label::new(job).wrap().selectable(true));
                    });
            }
        });
    }
}
pub fn run() -> Result<(), String> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1050., 700.])
            .with_min_inner_size([750., 520.]),
        ..Default::default()
    };
    eframe::run_native(
        "NoteGhost | Notepad recovery",
        opts,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            let mut fonts = egui::FontDefinitions::default();
            if let Some(root) = std::env::var_os("WINDIR") {
                for name in ["segoeui.ttf", "Nirmala.ttf", "seguisym.ttf"] {
                    if let Ok(data) = std::fs::read(PathBuf::from(&root).join("Fonts").join(name)) {
                        fonts
                            .font_data
                            .insert(name.into(), egui::FontData::from_owned(data).into());
                        fonts
                            .families
                            .entry(egui::FontFamily::Proportional)
                            .or_default()
                            .push(name.into());
                    }
                }
            }
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(Viewer::default()))
        }),
    )
    .map_err(|e| e.to_string())
}
