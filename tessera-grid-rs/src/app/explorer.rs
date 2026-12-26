use super::*;
use crate::explorer::{Bookmarks, Lab, Rule, N};
use std::path::PathBuf;
const MODES: [&str; 6] = [
    "Birth / Survival",
    "Anisotropic",
    "Isotropic",
    "Totalistic",
    "Shell-totalistic",
    "State-totalistic",
];
const STOPS: [&str; 4] = [
    "Manual",
    "Steady population",
    "Exact repeat",
    "Motion-aware repeat",
];
const BLINKER: &str = "x = 3, y = 1, rule = B3/S23\n3o!";
const GLIDER: &str = "x = 3, y = 3, rule = B3/S23\nbo$2bo$3o!";
#[derive(Default)]
pub(super) struct Explorer {
    pub open: bool,
    lab: Lab,
    edit: Rule,
    stop: u8,
    playing: bool,
    tick: Option<Instant>,
    message: String,
    transfer: String,
    bookmarks: Bookmarks,
    bookmark_path: Option<PathBuf>,
    bookmark_error: Option<String>,
    bookmark_name: String,
}
impl Explorer {
    pub(super) fn load_bookmarks(&mut self) {
        let path = AppConfig::config_path().with_file_name("explorer-bookmarks.json");
        match Bookmarks::load(&path) {
            Ok(shelf) => {
                self.bookmarks = shelf;
                self.bookmark_path = Some(path);
            }
            Err(err) => {
                self.bookmark_error = Some(format!(
                    "Bookmarks unavailable; original file preserved: {err}"
                ));
            }
        }
    }

    fn save_bookmarks(&mut self, proposed: Bookmarks) -> Result<(), String> {
        let path = self
            .bookmark_path
            .as_ref()
            .ok_or("Bookmark storage unavailable")?;
        if Bookmarks::load(path)? != self.bookmarks {
            return Err("Bookmarks changed on disk; restart the app before saving".into());
        }
        proposed.save(path)?;
        self.bookmarks = proposed;
        Ok(())
    }

    fn ui_bookmarks(&mut self, ui: &mut egui::Ui) {
        ui.collapsing("Experiment bookmarks", |ui| {
            if let Some(err) = &self.bookmark_error {
                ui.label(err);
                return;
            }
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.bookmark_name)
                        .char_limit(64)
                        .hint_text("Bookmark name"),
                );
                if ui.button("Bookmark").clicked() {
                    let mut proposed = self.bookmarks.clone();
                    self.message = match proposed
                        .add(&self.bookmark_name, &self.lab)
                        .and_then(|_| self.save_bookmarks(proposed))
                    {
                        Ok(()) => {
                            self.bookmark_name.clear();
                            "Selected frame bookmarked".into()
                        }
                        Err(err) => err,
                    };
                }
            });
            if self.bookmarks.entries().is_empty() {
                ui.weak("No saved experiments");
            }
            let mut restore = None;
            let mut remove = None;
            let mut export = None;
            egui::ScrollArea::vertical()
                .max_height(160.)
                .show(ui, |ui| {
                    for (i, entry) in self.bookmarks.entries().iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{} · gen {}", entry.name(), entry.generation()));
                            if ui.small_button("Restore").clicked() {
                                restore = Some(i);
                            }
                            if ui.small_button("Copy RLE").clicked() {
                                export = Some(i);
                            }
                            if ui.small_button("Remove").clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                });
            if let Some(i) = restore {
                self.lab = self.bookmarks.entries()[i].restore();
                self.load(Ok(()));
                self.message = "Bookmark restored as generation 0".into();
            }
            if let Some(i) = export {
                ui.ctx()
                    .copy_text(self.bookmarks.entries()[i].restore().rle());
                self.message = "Bookmarked board RLE copied".into();
            }
            if let Some(i) = remove {
                let mut proposed = self.bookmarks.clone();
                proposed.remove(i);
                self.message = match self.save_bookmarks(proposed) {
                    Ok(()) => "Bookmark removed".into(),
                    Err(err) => err,
                };
            }
        });
    }

    fn advance(&mut self) {
        if let Some(reason) = self.lab.advance(self.stop) {
            self.message = reason;
            self.playing = false;
        }
    }
    fn load(&mut self, res: Result<(), String>) {
        self.playing = false;
        match res {
            Ok(()) => {
                self.edit = self.lab.rule.clone();
                self.message.clear()
            }
            Err(s) => self.message = s,
        }
    }
    fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Rule Explorer");
            ui.label("48 × 48 · wrap");
            if ui.button("Close").clicked() {
                self.open = false
            }
        });
        ui.separator();
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(285.);
                let r = &mut self.edit;
                egui::ComboBox::from_id_salt("explorer-kind")
                    .selected_text(MODES[r.mode as usize])
                    .show_ui(ui, |ui| {
                        for (i, label) in MODES.iter().enumerate() {
                            ui.selectable_value(&mut r.mode, i as u8, *label);
                        }
                    });
                if r.mode == 0 {
                    ui.label("Birth / Survival · Generations");
                    ui.add(egui::TextEdit::singleline(&mut r.notation).char_limit(32));
                    ui.weak("B3/S23  ·  B2/S/C3  ·  23/3/4");
                    ui.horizontal(|ui| {
                        for (label, s) in [
                            ("Life", "B3/S23"),
                            ("HighLife", "B36/S23"),
                            ("Brain", "B2/S/C3"),
                        ] {
                            if ui.button(label).clicked() {
                                r.notation = s.into();
                            }
                        }
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut r.diamond, false, "Moore");
                        ui.selectable_value(&mut r.diamond, true, "von Neumann");
                    });
                    ui.add(egui::Slider::new(&mut r.radius, 1..=3).text("Radius"));
                    ui.add(egui::Slider::new(&mut r.states, 2..=8).text("States"));
                    ui.add(egui::Slider::new(&mut r.activation, 0..=100).text("Activation %"));
                    ui.checkbox(&mut r.quiet, "Keep empty neighborhoods empty");
                }
                ui.add(egui::Slider::new(&mut r.density, 0..=100).text("Density %"));
                ui.horizontal(|ui| {
                    ui.label("Seed");
                    ui.add(egui::DragValue::new(&mut r.seed));
                });
                let mut apply = false;
                ui.horizontal(|ui| {
                    apply = ui.button("Apply").clicked();
                    if ui
                        .button(if r.mode == 0 { "New board" } else { "New rule" })
                        .clicked()
                    {
                        r.seed = rand::random();
                        apply = true;
                    }
                });
                if apply {
                    let res = self.lab.apply(r.clone());
                    self.load(res);
                }
                ui.separator();
                ui.label("Pause automatically");
                for (i, s) in STOPS.iter().enumerate() {
                    ui.radio_value(&mut self.stop, i as u8, *s);
                }
                ui.weak("5 unchanged counts or a repeat within 256 steps. Motion-aware also checks wraparound translations.");
                ui.horizontal(|ui| {
                    for (label, s) in [
                        ("Blinker", BLINKER),
                        ("Glider", GLIDER),
                        ("Collision", crate::explorer::COLLISION),
                    ] {
                        if ui.button(label).clicked() {
                            let res = self.lab.import(s);
                            self.load(res);
                        }
                    }
                });
                ui.separator();
                ui.label("Copy current experiment");
                ui.horizontal(|ui| {
                    for (label, kind) in [("Code", 0), ("JSON", 1), ("Board RLE", 2)] {
                        if ui.button(label).clicked() {
                            let s = match kind {
                                0 => self.lab.rule.code(),
                                1 => self.lab.rule.json(),
                                _ => self.lab.rle(),
                            };
                            ui.ctx().copy_text(s);
                            self.message = format!("{label} copied");
                        }
                    }
                });
                if ui.button("Save board RLE…").clicked() {
                    self.playing = false;
                    if let Some(path) = rfd::FileDialog::new().add_filter("RLE pattern", &["rle"]).set_file_name("experiment.rle").save_file() {
                        self.message = match crate::persist::write_atomic(&path, self.lab.rle().as_bytes()) {
                            Ok(()) => "Board RLE saved".into(),
                            Err(err) => err,
                        };
                    }
                }
                self.ui_bookmarks(ui);
                ui.add(
                    egui::TextEdit::multiline(&mut self.transfer)
                        .desired_rows(2)
                        .char_limit(32768)
                        .hint_text("Paste TG1, JSON, RLE or B/S"),
                );
                if ui.button("Import").clicked() {
                    let res = self.lab.import(&self.transfer);
                    self.load(res);
                }
            });
            ui.vertical(|ui| {
                ui.set_width(350.);
                let r = &self.lab.rule;
                ui.strong(if r.mode == 0 {
                    r.notation.clone()
                } else {
                    format!("{} · {} states", MODES[r.mode as usize], r.states)
                });
                ui.monospace(r.code());
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(348.), Sense::hover());
                let p = ui.painter();
                p.rect_filled(rect, 3., Color32::from_rgb(18, 34, 48));
                let size = rect.width() / N as f32;
                let palette = [
                    0x122230, 0x67e3c1, 0xffbd65, 0x88aaff, 0xf17798, 0xd7a2ff, 0xffef98, 0xdbefff,
                ];
                for (i, &v) in self
                    .lab
                    .cells()
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| **v != 0)
                {
                    let pos = rect.min + Vec2::new((i % N) as f32, (i / N) as f32) * size;
                    let c = palette[v as usize];
                    p.rect_filled(
                        Rect::from_min_size(pos, Vec2::splat(size - 0.5)),
                        0.,
                        Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8),
                    );
                }
                ui.label(format!(
                    "Generation {}   ·   Population {}",
                    self.lab.generation(),
                    self.lab.population()
                ));
                let end = self.lab.count() - 1;
                if ui
                    .add(
                        egui::Slider::new(&mut self.lab.cursor, 0..=end)
                            .show_value(false)
                            .text("History"),
                    )
                    .changed()
                {
                    self.playing = false;
                    self.message.clear()
                }
                ui.horizontal(|ui| {
                    if ui
                        .button(if self.playing { "Pause" } else { "Run" })
                        .clicked()
                    {
                        self.message.clear();
                        self.playing = !self.playing;
                        self.tick = None
                    }
                    if ui.button("Step").clicked() {
                        self.playing = false;
                        self.message.clear();
                        self.advance()
                    }
                    if ui.button("Restart").clicked() {
                        self.playing = false;
                        self.lab.reset();
                        self.message.clear()
                    }
                });
                ui.label(&self.message);
            });
        });
    }
}
impl TesseraGridApp {
    pub(super) fn ui_explorer(&mut self, ctx: &egui::Context) {
        let e = &mut self.explorer;
        if !e.open {
            return;
        }
        if e.playing {
            let interval = Duration::from_millis(100);
            if e.tick.is_none_or(|t| t.elapsed() >= interval) {
                e.advance();
                e.tick = Some(Instant::now())
            }
            ctx.request_repaint_after(interval);
        }
        let response = egui::Modal::new(egui::Id::unique("rule-explorer")).show(ctx, |ui| {
            egui::ScrollArea::both()
                .max_width(680.)
                .max_height(580.)
                .show(ui, |ui| e.show(ui));
        });
        if response.should_close() || !e.open {
            e.open = false;
            e.playing = false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_aware_modal_stops_at_glider_period() {
        let mut app = TesseraGridApp::from_config(AppConfig::default(), None);
        let before = app.sim.population();
        app.explorer.open = true;
        app.explorer.lab.import(GLIDER).unwrap();
        app.explorer.stop = 3;
        let ctx = egui::Context::default();
        app.explorer.playing = true;
        for _ in 0..4 {
            app.explorer.tick = None;
            let mut result = ctx.run_ui(Default::default(), |ui| app.ui_explorer(ui.ctx()));
            assert!(!result.shapes.is_empty());
            result.textures_delta.clear();
        }
        assert_eq!(
            app.explorer.message,
            "Translating repeat · period 4 · shift (+1,+1) · matches generation 0"
        );
        assert!(!app.explorer.playing);
        assert_eq!(app.sim.population(), before);
    }

    #[test]
    fn bookmark_changes_do_not_overwrite_a_changed_or_invalid_store() {
        let dir = std::env::temp_dir().join(format!(
            "tessera-explorer-store-{}-{}",
            std::process::id(),
            rand::random::<u64>()
        ));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("bookmarks.json");
        let mut explorer = Explorer {
            bookmark_path: Some(path.clone()),
            ..Explorer::default()
        };
        let mut proposal = explorer.bookmarks.clone();
        proposal.add("first", &explorer.lab).unwrap();
        explorer.save_bookmarks(proposal).unwrap();
        let mut external = explorer.bookmarks.clone();
        external.add("second instance", &explorer.lab).unwrap();
        external.save(&path).unwrap();
        let mut proposal = explorer.bookmarks.clone();
        proposal.add("stale instance", &explorer.lab).unwrap();
        assert!(explorer.save_bookmarks(proposal).is_err());
        assert_eq!(Bookmarks::load(&path).unwrap(), external);
        std::fs::write(&path, b"broken").unwrap();
        assert!(explorer.save_bookmarks(explorer.bookmarks.clone()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"broken");
        assert_eq!(explorer.bookmarks.entries().len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn desktop_modal_keeps_the_main_board() {
        let mut app = TesseraGridApp::from_config(AppConfig::default(), None);
        let before = app.sim.population();
        app.explorer.open = true;
        app.explorer.lab.import(BLINKER).unwrap();
        app.explorer.stop = 2;
        let ctx = egui::Context::default();
        for _ in 0..2 {
            app.explorer.tick = None;
            app.explorer.playing = true;
            let mut result = ctx.run_ui(Default::default(), |ui| app.ui_explorer(ui.ctx()));
            assert!(!result.shapes.is_empty());
            // Headless UI test: deliberately discard renderer texture updates.
            result.textures_delta.clear();
        }
        assert_eq!(app.explorer.message, "Period 2 · matches generation 0");
        assert!(!app.explorer.playing);
        assert_eq!(app.sim.population(), before);
    }
}
