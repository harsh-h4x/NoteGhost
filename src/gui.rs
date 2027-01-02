use eframe::egui::{self, Color32, RichText, ScrollArea};
use noteghost::review::{self, Index};
use noteghost::scan::{self, Event, Row};
use std::path::PathBuf;
use std::{
    sync::mpsc::{channel, Receiver},
    time::Duration,
};
const GREEN: Color32 = Color32::from_rgb(100, 224, 188);
const DIM: Color32 = Color32::from_rgb(166, 180, 200);
#[derive(Default)]
struct Viewer {
    personal: bool,
    full_scope: bool,
    readable: bool,
    sort: usize,
    marked: std::collections::HashSet<usize>,
    writing: Option<Receiver<String>>,
    notice: String,
    deep_open: bool,
    drive: String,
    image: Option<PathBuf>,
    phrase: String,
    stop: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    source_drive: Option<char>,
    rows: Vec<Row>,
    term: String,
    index: Option<Index>,
    worker: Option<Receiver<(usize, Option<Index>)>>,
    progress: usize,
    group: bool,
    counts: std::collections::HashMap<usize, usize>,
    pin: Option<(String, String)>,
    mode: u8,
    invis: usize,
    order: Vec<usize>,
    rx: Option<Receiver<Event>>,
    status: String,
    selected: Option<usize>,
    pending: Option<Receiver<Result<(Vec<u8>, String), String>>>,
    text: String,
    starts: Vec<usize>,
    width: usize,
    from: String,
    to: String,
    query: String,
    visible: Vec<usize>,
    refresh: bool,
    raw: Option<Vec<u8>>,
    decoded: String,
    msg: String,
}
fn wrap(text: &str, width: usize) -> Vec<usize> {
    let mut starts = vec![0];
    let mut col = 0;
    for (i, c) in text.char_indices() {
        if c == '\n' {
            starts.push(i + 1);
            col = 0;
            continue;
        }
        if col >= width {
            starts.push(i);
            col = 0
        }
        col += if c == '\t' {
            4
        } else if c as u32 > 0x2ff {
            2
        } else {
            1
        };
    }
    starts
}
fn stamp(r: &Row) -> String {
    r.time
        .map(|t| t.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| "Time unknown".into())
}
impl Viewer {
    fn start(&mut self) {
        let full_scope = self.full_scope;
        *self = Self::default();
        self.full_scope = full_scope;
        let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        self.stop = Some(stop.clone());
        let (tx, rx) = channel();
        self.rx = Some(rx);
        self.status = "Checking Notepad sessions…".into();
        std::thread::spawn(move || {
            scan::run(full_scope, stop.clone(), |event| {
                if tx.send(event).is_err() {
                    stop.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            })
        });
    }
    fn choose(&mut self, i: usize) {
        let (tx, rx) = channel();
        self.pending = Some(rx);
        self.raw = None;
        self.decoded.clear();
        self.msg.clear();
        self.selected = Some(i);
        self.mode = 0;
        self.invis = 0;
        self.width = 0;
        self.text = "Reading…".into();
        let row = self.rows[i].clone();
        std::thread::spawn(move || {
            let _ = tx.send(match &row.data {
                scan::Content::Recovered(b) => scan::decode(b).map(|s| (b.as_ref().clone(), s)),
                scan::Content::File(_) | scan::Content::CheckedFile(..) => {
                    row.bytes().and_then(|b| scan::decode(&b).map(|s| (b, s)))
                }
                _ => row.read().map(|s| (s.as_bytes().to_vec(), s)),
            });
        });
    }
    fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.worker {
            ctx.request_repaint_after(Duration::from_millis(80));
            loop {
                match rx.try_recv() {
                    Ok((n, None)) => self.progress = n,
                    Ok((_, Some(idx))) => {
                        self.index = Some(idx);
                        self.worker = None;
                        self.refresh = true;
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(_) => {
                        self.worker = None;
                        self.msg = "Search interrupted".into();
                        break;
                    }
                }
            }
        }
        let mut changed = false;
        if let Some(rx) = &self.rx {
            ctx.request_repaint_after(Duration::from_millis(125));
            for _ in 0..2000 {
                match rx.try_recv() {
                    Ok(Event::Found(row)) => {
                        self.order.push(self.rows.len());
                        self.rows.push(row);
                        changed = true
                    }
                    Ok(Event::Status(s)) => self.status = s,
                    Ok(Event::Done(s)) => {
                        self.status = s;
                        self.rx = None;
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(_) => {
                        self.status = "Scan interrupted. Results are incomplete.".into();
                        self.rx = None;
                        break;
                    }
                }
            }
        }
        if changed {
            self.refresh = true;
            self.order.sort_by_key(|&i| {
                (
                    self.rows[i].priority(),
                    std::cmp::Reverse(self.rows[i].time),
                )
            });
        }
        if let Some(rx) = &self.pending {
            ctx.request_repaint_after(Duration::from_millis(65));
            match rx.try_recv() {
                Ok(v) => {
                    self.text = match v {
                        Ok((b, s)) => {
                            self.raw = Some(b);
                            self.invis = s.chars().filter(|&c| review::hidden(c)).count();
                            self.decoded = s;
                            if self.decoded.is_empty() {
                                "This copy is empty.".into()
                            } else {
                                self.decoded.replace("\r\n", "\n").replace('\r', "\n")
                            }
                        }
                        Err(e) => format!("Preview unavailable • {e}"),
                    };
                    self.pending = None;
                    self.width = 0
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.text = "Preview unavailable".into();
                    self.width = 0
                }
                _ => {}
            }
        }
    }
}
impl eframe::App for Viewer {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        if let Some(rx) = &self.writing {
            ctx.request_repaint_after(Duration::from_millis(100));
            match rx.try_recv() {
                Ok(m) => {
                    self.notice = m;
                    self.writing = None
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.notice = "Export interrupted".into();
                    self.writing = None
                }
                _ => {}
            }
        }
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(17, 26, 39))
                    .inner_margin(17),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("NoteGhost 1.0 RC").strong().size(23.).color(GREEN));
                    ui.add_space(14.);
                    if ui
                        .add_enabled(
                            self.rx.is_none()&&self.writing.is_none(),
                            egui::Button::new(
                                RichText::new(if self.rx.is_some() {
                                    "Scanning…"
                                } else {
                                    "Start Scan"
                                })
                                .color(Color32::from_rgb(10, 35, 34))
                                .strong(),
                            )
                            .fill(GREEN)
                            .min_size(egui::vec2(130., 36.)),
                        )
                        .clicked()
                    {
                        self.start()
                    }
                    if self.rx.is_none() {
                        if ui.add_enabled(self.writing.is_none(),egui::Button::new("Deep Scan")).clicked() {
                            self.deep_open = true;
                            if self.drive.is_empty() {
                                self.drive = "C".into()
                            }
                        }
                    } else if let Some(stop) = &self.stop {
                        if ui.button("Cancel").clicked() {
                            stop.store(true, std::sync::atomic::Ordering::Relaxed)
                        }
                    }
                    if self.rx.is_some() {
                        ui.spinner();
                    }
                    ui.add_space(10.);
                    ui.colored_label(
                        DIM,
                        if self.status.is_empty() {
                            "Notepad recovery   /   Local files"
                        } else {
                            &self.status
                        },
                    );
                });
                ui.horizontal(|ui| {
                    ui.colored_label(GREEN, "Read-only recovery");
                    ui.add_enabled(self.rx.is_none() && self.writing.is_none(), egui::Checkbox::new(&mut self.full_scope, "Scan all fixed drives")).on_hover_text("By default scan Notepad, your profile, Recycle Bin and corresponding shadow copies. Wider search must be selected explicitly.");
                });
if !self.order.is_empty(){
 ui.horizontal_wrapped(|ui|{
 self.refresh|=ui.checkbox(&mut self.personal,"Personal notes").on_hover_text("Estimate based on names and directories. Keeps Notepad sessions.").changed();
 self.refresh|=ui.checkbox(&mut self.readable,"Recoverable only").on_hover_text("Hide metadata-only records and oversized files. File access may change.").changed();
 let sorts=["Priority","Newest","Oldest","Largest","Smallest"];
 egui::ComboBox::from_id_salt("sort").selected_text(sorts[self.sort]).show_ui(ui,|ui|{for (i,t) in sorts.iter().enumerate(){self.refresh|=ui.selectable_value(&mut self.sort,i,*t).changed()}});
 if ui.button("Select visible").clicked(){self.marked=self.visible.iter().copied().collect()}
 if ui.button("Unselect").clicked(){self.marked.clear()}
 let n=self.visible.iter().filter(|i|self.marked.contains(*i)).count();
 for copies in [true,false]{
 let label=if copies{format!("Recover selected ({n})")}else{"Export report".into()};
 if ui.add_enabled(self.writing.is_none()&&self.rx.is_none()&&!self.visible.is_empty()&&(!copies||n>0),egui::Button::new(label)).on_hover_text(if copies{"Save checked visible copies and a report"}else{"Report all visible rows, including metadata-only records"}).clicked(){
 if let Some(folder)=rfd::FileDialog::new().pick_folder(){
 if self.source_drive.is_some_and(|c|folder.to_string_lossy().to_ascii_uppercase().starts_with(c)){self.notice="Choose another drive to protect the source.".into()}
 else{
 let items=self.visible.iter().filter(|i|!copies||self.marked.contains(*i)).map(|&i|(i+1,self.rows[i].clone())).collect();
 let (tx,rx)=channel();self.writing=Some(rx);self.notice="Writing export…".into();
 let status=self.status.clone();
 std::thread::spawn(move||{let _=tx.send(noteghost::case::export_with_status(&folder,items,copies,&status));});
 }
 }
 }
 }
 });
 if !self.notice.is_empty(){ui.colored_label(DIM,&self.notice);}
 }
            });

        if self.deep_open && self.rx.is_none() {
            egui::Window::new("Deep Scan · NTFS").collapsible(false).resizable(false).show(ctx,|ui|{
 ui.set_max_width(430.);
 ui.label("Read deleted .txt records from a drive or raw NTFS partition image.");
 ui.small("Live volumes usually require administrator access. Recover to a separate disk.");
 ui.horizontal(|ui|{
 ui.label("Drive");if ui.add(egui::TextEdit::singleline(&mut self.drive).desired_width(30.).char_limit(1)).changed(){self.image=None}
 if ui.button("Choose image…").clicked(){if let Some(p)=rfd::FileDialog::new().pick_file(){self.image=Some(p)}}
 if self.image.is_some()&&ui.button("Use drive").clicked(){self.image=None}
 });
 if let Some(p)=&self.image{ui.label(p.display().to_string());}
 ui.add(egui::TextEdit::singleline(&mut self.phrase).hint_text("Optional exact phrase · 4–128 characters").desired_width(400.));
 ui.small("A phrase also scans unallocated space for matching fragments. This may take hours. Fragments can come from any application.");
 ui.small("Starting replaces the current result list.");
 let letter=self.drive.chars().next().filter(|v|v.is_ascii_alphabetic()).map(|c|c.to_ascii_uppercase());
 ui.horizontal(|ui|{
 if ui.add_enabled((letter.is_some()||self.image.is_some())&&(self.phrase.is_empty()||(4..=128).contains(&self.phrase.chars().count())),egui::Button::new("Start deep scan")).clicked(){
 let source=self.image.clone().unwrap_or_else(||PathBuf::from(format!(r"\\.\{}:",letter.unwrap())));
 let drive=if self.image.is_some(){source.to_str().and_then(|p|p.chars().next()).map(|c|c.to_ascii_uppercase())}else{letter};
 let key=self.phrase.clone();
 *self=Self::default();self.source_drive=drive;
 let stop=std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));self.stop=Some(stop.clone());
 let (tx,rx)=channel();self.rx=Some(rx);self.status="Reading NTFS metadata…".into();
 std::thread::spawn(move||{
 let result=noteghost::deep::run(&source,&key,&stop,|e|{if tx.send(e).is_err(){stop.store(true,std::sync::atomic::Ordering::Relaxed)}});
 let _=tx.send(Event::Done(result.unwrap_or_else(|e|format!("Stopped · {e}"))));
 });
 }
 if ui.button("Close").clicked(){self.deep_open=false}
 });
 });
        }
        egui::SidePanel::left("results")
            .resizable(false)
            .exact_width(315.)
            .show(ctx, |ui| {
                ui.add_space(12.);
                ui.strong(format!(
                    "Results    {}",
                    format!("{} / {}", self.visible.len(), self.order.len())
                ));
                self.refresh |= ui
                    .add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("Find a filename or path")
                            .desired_width(f32::INFINITY),
                    )
                    .changed();
                let ready = self.rx.is_none() && self.worker.is_none() && !self.order.is_empty();
                let find = ui
                    .horizontal(|ui| {
                        let field = ui.add(
                            egui::TextEdit::singleline(&mut self.term)
                                .hint_text("Search inside all notes")
                                .desired_width(185.),
                        );
                        let enter =
                            field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        ui.add_enabled(ready, egui::Button::new("Find")).clicked()
                            || (ready && enter)
                    })
                    .inner;
                let group_now = self.index.is_none()
                    && self.worker.is_none()
                    && ui
                        .add_enabled(ready, egui::Button::new("Group identical notes"))
                        .clicked();
                if group_now {
                    self.group = true;
                    self.term.clear();
                }
                if find || group_now {
                    let (tx, rx) = channel();
                    self.worker = Some(rx);
                    self.progress = 0;
                    let rows = self.rows.clone();
                    let ids = self.order.clone();
                    let query = self.term.trim().to_lowercase();
                    self.index = None;
                    self.refresh = true;
                    std::thread::spawn(move || {
                        let mut idx = Index {
                            query,
                            ..Default::default()
                        };
                        for (n, i) in ids.into_iter().enumerate() {
                            if n % 32 == 0 && tx.send((n, None)).is_err() {
                                return;
                            }
                            idx.add(i, &rows[i]);
                        }
                        let _ = tx.send((0, Some(idx)));
                    });
                }
                if self.worker.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("Reading {} / {}", self.progress, self.order.len()));
                        if ui.small_button("Stop").clicked() {
                            self.worker = None;
                        }
                    });
                } else if let Some(idx) = &self.index {
                    ui.small(format!(
                        "Text match  ·  {}  ·  {} unreadable",
                        if idx.query.is_empty() {
                            "All"
                        } else {
                            &idx.query
                        },
                        idx.skipped
                    ));
                    self.refresh |= ui
                        .checkbox(&mut self.group, "Group identical text")
                        .changed();
                }
                ui.horizontal(|ui| {
                    ui.colored_label(DIM, "Local time");
                    if ui.small_button("Today").clicked() {
                        self.from = chrono::Local::now().format("%Y-%m-%d").to_string();
                        self.to = self.from.clone();
                        self.refresh = true
                    }
                    if ui.small_button("Reset").clicked() {
                        self.from.clear();
                        self.to.clear();
                        self.query.clear();
                        self.personal = false;
                        self.readable = false;
                        self.sort = 0;
                        self.index = None;
                        self.worker = None;
                        self.term.clear();
                        self.group = false;
                        self.refresh = true
                    }
                });
                for (label, value) in [("From", &mut self.from), ("Until", &mut self.to)] {
                    ui.horizontal(|ui| {
                        ui.add_sized([40., 20.], egui::Label::new(label));
                        self.refresh |= ui
                            .add(
                                egui::TextEdit::singleline(value)
                                    .hint_text("YYYY-MM-DD HH:MM")
                                    .desired_width(f32::INFINITY),
                            )
                            .changed()
                    });
                }
                let bounds = scan::bound(&self.from, false)
                    .and_then(|a| scan::bound(&self.to, true).map(|b| (a, b)))
                    .and_then(|(a, b)| {
                        if b.is_some() && a > b {
                            Err("From must be before Until".into())
                        } else {
                            Ok((a, b))
                        }
                    });
                if let Err(e) = &bounds {
                    ui.colored_label(Color32::LIGHT_RED, e);
                } else {
                    ui.small("Year, date or date and time · inclusive");
                }
                if self.refresh {
                    let q = self.query.trim().to_lowercase();
                    self.visible =
                        self.order
                            .iter()
                            .copied()
                            .filter(|&i| {
                                if self.index.as_ref().is_some_and(|x| {
                                    !x.query.is_empty() && !x.hashes.contains_key(&i)
                                }) {
                                    return false;
                                }
                                let r = &self.rows[i];
                                if (self.personal && !r.personal())
                                    || (self.readable && !r.available())
                                {
                                    return false;
                                }
                                let Ok((a, b)) = bounds else { return false };
                                (q.is_empty() || r.path.to_lowercase().contains(&q))
                                    && a.is_none_or(|v| r.time.is_some_and(|t| t >= v))
                                    && b.is_none_or(|v| r.time.is_some_and(|t| t <= v))
                            })
                            .collect();
                    match self.sort {
                        1 => self
                            .visible
                            .sort_by_key(|&i| std::cmp::Reverse(self.rows[i].time)),
                        2 => self
                            .visible
                            .sort_by_key(|&i| (self.rows[i].time.is_none(), self.rows[i].time)),
                        3 => self
                            .visible
                            .sort_by_key(|&i| std::cmp::Reverse(self.rows[i].size)),
                        4 => self
                            .visible
                            .sort_by_key(|&i| self.rows[i].size.unwrap_or(u64::MAX)),
                        _ => {}
                    }
                    self.counts.clear();
                    if self.group {
                        if let Some(idx) = &self.index {
                            self.counts = idx.group(&mut self.visible)
                        }
                    }
                    if self.selected.is_some_and(|i| !self.visible.contains(&i)) {
                        self.selected = None;
                        self.pending = None;
                        self.raw = None;
                        self.msg.clear()
                    }
                    self.refresh = false;
                    ctx.request_repaint();
                }
                ui.separator();
                let mut pick = None;
                ScrollArea::vertical().show_rows(ui, 54., self.visible.len(), |ui, range| {
                    for j in range {
                        let i = self.visible[j];
                        let r = &self.rows[i];
                        let name = r.path.rsplit(['/', '\\']).next().unwrap_or(&r.path);
                        let title = if name.chars().count() > 33 {
                            format!("{}…", name.chars().take(32).collect::<String>())
                        } else {
                            name.to_owned()
                        };
                        let title = match self.counts.get(&i) {
                            Some(n) if *n > 1 => format!("×{n}   {title}"),
                            _ => title,
                        };
                        let (mut rect, resp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 54.),
                            egui::Sense::hover(),
                        );
                        let mut checked = self.marked.contains(&i);
                        let box_rect = egui::Rect::from_min_size(
                            rect.min + egui::vec2(0., 14.),
                            egui::vec2(22., 24.),
                        );
                        ui.push_id(("mark", i), |ui| {
                            if ui
                                .put(box_rect, egui::Checkbox::without_text(&mut checked))
                                .changed()
                            {
                                if checked {
                                    self.marked.insert(i);
                                } else {
                                    self.marked.remove(&i);
                                }
                            }
                        });
                        rect.min.x += 26.;
                        let resp = ui.interact(rect, resp.id.with(i), egui::Sense::click());
                        let pen = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                        pen.rect_filled(
                            rect,
                            5.,
                            if self.selected == Some(i) {
                                Color32::from_rgb(17, 86, 104)
                            } else if resp.hovered() {
                                Color32::from_rgb(44, 60, 78)
                            } else {
                                Color32::from_rgb(26, 36, 49)
                            },
                        );
                        for (y, t, c, size) in [
                            (7., title, Color32::WHITE, 15.),
                            (29., format!("{}   ·   {}", r.label, stamp(r)), DIM, 13.),
                        ] {
                            pen.text(
                                rect.min + egui::vec2(10., y),
                                egui::Align2::LEFT_TOP,
                                t,
                                egui::FontId::proportional(size),
                                c,
                            );
                        }
                        if resp.on_hover_text(&r.path).clicked() {
                            pick = Some(i)
                        }
                    }
                });
                if let Some(i) = pick {
                    self.choose(i)
                }
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(Color32::from_rgb(14,20,30)).inner_margin(22)).show(ctx,|ui|{
 if let Some(i)=self.selected{
 let row=&self.rows[i];
 ui.label(RichText::new(row.label).color(GREEN).size(19.).strong());ui.label(&row.path);ui.colored_label(GREEN,format!("{}   ·   {}",row.condition(),row.size_label()));ui.colored_label(DIM,&row.source);
 let basis=if row.source.starts_with("Recycle"){ "Deleted" }else if row.source.contains("Snapshot"){"Snapshot"}else if row.source.starts_with("Notepad"){"Session updated"}else{"Modified"};
 if row.time.is_some(){ui.colored_label(DIM,format!("{basis}   {}   local",stamp(row)));}
 if self.raw.is_some(){
 let old=self.mode;
 ui.horizontal_wrapped(|ui|{
 ui.selectable_value(&mut self.mode,0,"Preview");
 if matches!(row.data,scan::Content::Tab(..)){ui.selectable_value(&mut self.mode,1,"Deleted words");}
 ui.selectable_value(&mut self.mode,2,format!("Hidden ({})",self.invis));
 if self.pin.is_some(){
 ui.selectable_value(&mut self.mode,3,"Compare");
 if ui.button("Unpin").clicked(){self.pin=None;self.mode=0;}
 }else if ui.button("Pin for comparison").clicked(){self.pin=Some((format!("{} · {}",row.path,row.source),self.decoded.clone()));}
 });
 if let Some((name,_))=&self.pin{ui.colored_label(DIM,format!("Pinned   {name}"));}
 if old!=self.mode{
 self.width=0;
 self.text=match self.mode{
 1=>review::history(row).unwrap_or_default(),
 2=>review::reveal(&self.decoded),
 3=>review::diff(&self.pin.as_ref().unwrap().1,&self.decoded),
 _=>self.decoded.clone()
 }.replace("\r\n","\n").replace('\r',"\n");
 if self.text.is_empty(){self.text="This copy is empty.".into()}
 }
 match self.mode{
 1=>{ui.small("All retained removals in this tab, across steps.");},
 2=>{ui.small("Hidden characters are marked by Unicode code point.");},
 3=>{ui.small("− Pinned text     + Selected text     ·     Line comparison");},_=>{}
 }
 }
 let mut clear=false;
 if self.mode==0{
 ui.horizontal_wrapped(|ui|{
 for (button,export) in [("Recover as…",false),("Export UTF-8…",true)]{
 if ui.add_enabled(self.raw.is_some(),egui::Button::new(button)).clicked(){
 let base=row.path.rsplit(['/', '\\']).next().unwrap_or("note").trim_end_matches(".txt").chars().filter(|c|c.is_alphanumeric()||" -_.".contains(*c)).take(80).collect::<String>();
 let name=format!("{}-{base}.txt",if export{"Export"}else{"Recovered"});
 if let Some(p)=rfd::FileDialog::new().set_file_name(name).save_file(){
 let data=if export{self.decoded.as_bytes()}else{self.raw.as_deref().unwrap()};
 self.msg=if self.source_drive.is_some_and(|c|p.to_string_lossy().to_ascii_uppercase().starts_with(c)){"Choose another drive to protect the source.".into()}else{scan::save_new(&p,data).map(|_|format!("Saved {}",p.display())).unwrap_or_else(|e|e)};
 }}}
 if ui.button("Clear result").on_hover_text("Hide until the next scan. File stays on disk.").clicked(){clear=true;}
 });
 } if clear{self.order.retain(|&j|j!=i);self.refresh=true;self.selected=None;self.raw=None;self.pending=None;self.text.clear();self.decoded.clear();self.msg="Result cleared. File unchanged.".into();ctx.request_repaint();return}
 if !self.msg.is_empty(){ui.colored_label(GREEN,&self.msg);}
 ui.add_space(10.);ui.separator();ui.add_space(10.);
 let width=((ui.available_width()-24.)/10.).max(16.) as usize;
 if self.width!=width{self.starts=wrap(&self.text,width);self.width=width}
 ScrollArea::both().id_salt(("body",i,self.mode)).show_rows(ui,22.,self.starts.len(),|ui,range|{
 for j in range{let line=&self.text[self.starts[j]..self.starts.get(j+1).copied().unwrap_or(self.text.len())];ui.add(egui::Label::new(RichText::new(line.trim_end_matches('\n')).monospace().size(16.).color(if self.mode==0 && self.index.as_ref().is_some_and(|idx|!idx.query.is_empty()&&line.to_lowercase().contains(&idx.query)){Color32::from_rgb(255,213,127)}else if self.mode==3&&line.starts_with("- "){Color32::LIGHT_RED}else if self.mode==3&&line.starts_with("+ "){GREEN}else{Color32::WHITE})).extend().selectable(true));}
 });
 }else{
 ui.colored_label(GREEN,&self.msg);ui.add_space(ui.available_height()*0.26);ui.vertical_centered(|ui|{
 ui.heading(if self.visible.is_empty(){if self.rx.is_some(){"Looking for notes…"}else if self.status.is_empty(){"Find earlier versions of your notes"}else{"No matching notes found"}}else{"Select a result to preview it"});
 ui.add_space(14.);ui.colored_label(DIM,"Notepad sessions, Recycle Bin, profile .txt files and existing shadow copies.");
 ui.colored_label(DIM,"Text files may have been created in other editors.");
 });
 }
 });
    }
}
fn icon() -> egui::IconData {
    let mut rgba = Vec::new();
    for y in 0i32..64 {
        for x in 0i32..64 {
            let ink = (x - 32).pow(2) + (y - 27).pow(2) < 21 * 21
                || (x >= 12 && x <= 52 && y >= 26 && y < 50 + ((x / 7) % 2) * 5);
            let eye =
                (x - 24).pow(2) + (y - 28).pow(2) < 12 || (x - 40).pow(2) + (y - 28).pow(2) < 12;
            rgba.extend_from_slice(if ink && !eye {
                &[75, 221, 186, 255]
            } else {
                &[16, 30, 45, 255]
            });
        }
    }
    egui::IconData {
        rgba,
        width: 64,
        height: 64,
    }
}
pub fn run() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(icon())
            .with_inner_size([1100., 720.])
            .with_min_inner_size([880., 650.]),
        ..Default::default()
    };
    eframe::run_native(
        "NoteGhost | Notepad recovery",
        opts,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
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
}
