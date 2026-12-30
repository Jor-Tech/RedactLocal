#![cfg_attr(
    all(windows, not(test), not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod platform;
use crate::i18n::tr;
use platform::config_dir;
mod ai;
#[cfg(test)]
mod benchmark;
mod changes;
mod detect;
mod document;
mod i18n;
mod model_settings;
mod storage_ui;
mod style;
#[cfg(any(windows, target_os = "linux", test))]
mod uninstall;
mod updates;
mod workspace;
use anyhow::{Result, ensure};
use changes::Leave;
use detect::Settings;
use document::{Mark, Review, Source};
use eframe::egui::{self, *};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc,
    },
    time::Duration,
};
use style::*;

fn main() -> eframe::Result {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--check-package")) {
        if let Err(e) = platform::check_package() {
            eprintln!("{e:#}");
            std::process::exit(1);
        }
        return Ok(());
    }
    i18n::init();
    #[cfg(any(windows, target_os = "linux"))]
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--uninstall-options")) {
        std::process::exit(uninstall::prompt());
    }
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_app_id("redactlocal")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/redactlocal.png"))
                    .expect("bundled RedactLocal icon"),
            )
            .with_drag_and_drop(true)
            .with_inner_size([1210., 815.])
            .with_min_inner_size([900., 640.]),
        // winit 0.30 delivers Linux file drops through X11 only. Prefer
        // XWayland if available, keeping native Wayland as a fallback.
        #[cfg(target_os = "linux")]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::x11::EventLoopBuilderExtX11;
            if std::env::var_os("WAYLAND_DISPLAY").is_some()
                && std::env::var_os("DISPLAY").is_some()
                && x11rb::connect(None).is_ok()
            {
                builder.with_x11();
            }
        })),
        ..Default::default()
    };
    eframe::run_native(
        "RedactLocal",
        options,
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}
const DEMO: &str = "Onderwerp  •  Bevestiging afspraak\n\nBeste Sofie van Dijk,\n\nJe afspraak op 16 december 2026 is bevestigd. Hieronder staan de gegevens die we voor je hebben genoteerd.\n\nAdres: Prinsengracht 42, 1015 AB Amsterdam\nE-mail: sofie@example.org\nTelefoon: 06 12345678\nGeboortedatum: 12-05-1990\n\nHet afgesproken bedrag van € 245,00 wordt overgemaakt naar NL91 ABNA 0417 1643 00.\n\nMet vriendelijke groet,\nPieter de Vries\nBlue Oak Consulting B.V.";
fn demo() -> &'static str {
    tr(
        DEMO,
        "Subject  •  Appointment confirmation\n\nDear Sophie Wilson,\n\nYour appointment on 16 December 2026 is confirmed. Here are the details we have on file.\n\nAddress: 41 Willow Road, London\nEmail: sophie@example.org\nPhone: +44 7700 900123\nDate of birth: 12-05-1990\n\nThe agreed amount of € 245.00 will be transferred to NL91 ABNA 0417 1643 00.\n\nKind regards,\nPeter Jones\nBlue Oak Consulting Ltd.",
    )
}
enum Done {
    Scan(Review),
    Region {
        page: usize,
        drawing: Option<usize>,
        text: document::Page,
    },
    Saved(PathBuf),
    Installed(ai::Engine),
    Uninstalled,
    RemovedModels(Result<()>),
}
struct Job {
    rx: mpsc::Receiver<Result<Done>>,
    cancel: Arc<AtomicBool>,
    percent: Arc<AtomicUsize>,
    displayed: f32,
    name: &'static str,
    cancellable: bool,
}
type Progress<'a> = &'a dyn Fn(usize, usize) -> Result<()>;
impl Job {
    fn new(name: &'static str, f: impl FnOnce(Progress) -> Result<Done> + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let c = cancel.clone();
        let percent = Arc::new(AtomicUsize::new(0));
        let p = percent.clone();
        std::thread::spawn(move || {
            let result = f(&|i, n| {
                ensure!(!c.load(Ordering::Relaxed), tr("Geannuleerd", "Cancelled"));
                p.fetch_max(
                    (i.saturating_mul(100) / n.max(1)).min(99),
                    Ordering::Relaxed,
                );
                Ok(())
            });
            if result
                .as_ref()
                .is_ok_and(|done| !matches!(done, Done::RemovedModels(Err(_))))
            {
                p.store(100, Ordering::Relaxed);
            }
            let _ = tx.send(result);
        });
        Self {
            rx,
            cancel,
            percent,
            displayed: 0.,
            name,
            cancellable: true,
        }
    }
    fn show(&mut self, ctx: &Context) {
        let percent = self.percent.load(Ordering::Relaxed).min(100);
        let target = percent as f32 / 100.;
        // Smooth changes between real milestones. Never animate past reported work.
        let dt = ctx.input(|i| i.stable_dt);
        self.displayed += (target - self.displayed) * (1. - (-14. * dt).exp());
        if (target - self.displayed).abs() < 0.001 {
            self.displayed = target;
        } else {
            ctx.request_repaint();
        }
        let cancelling = self.cancel.load(Ordering::Relaxed);
        Modal::new(Id::new("working"))
            .frame(card())
            .backdrop_color(Color32::from_rgba_unmultiplied(11, 26, 44, 106))
            .show(ctx, |ui| {
                ui.set_width(404.);
                ui.horizontal(|ui| {
                    ui.add(Spinner::new().size(18.).color(TEAL));
                    ui.label(title(
                        if cancelling {
                            tr("Annuleren…", "Cancelling…")
                        } else {
                            self.name
                        },
                        19.,
                        INK,
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(title(format!("{percent}%"), 20., TEAL));
                    });
                });
                ui.add_space(5.);
                let (track, response) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 10.), Sense::hover());
                response.widget_info(|| {
                    WidgetInfo::labeled(
                        WidgetType::ProgressIndicator,
                        true,
                        format!("{} {percent}%", self.name),
                    )
                });
                ui.painter().rect_filled(track, 5., LINE);
                if self.displayed > 0. {
                    let mut fill = track;
                    fill.max.x = track.left() + track.width() * self.displayed;
                    ui.painter().rect_filled(fill, 5., TEAL);
                }
                if self.cancellable {
                    ui.add_space(5.);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled_ui(!cancelling, |ui| {
                                button(ui, tr("Annuleren", "Cancel"), false)
                            })
                            .inner
                            .clicked()
                        {
                            self.cancel.store(true, Ordering::Relaxed);
                        }
                    });
                }
            });
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum SettingsTab {
    #[default]
    General,
    Models,
    Updates,
}

#[derive(Default)]
struct App {
    cfg: Settings,
    ocr: bool,
    settings: bool,
    settings_tab: SettingsTab,
    updates: updates::Updates,
    uninstall: Option<ai::Installation>,
    storage_action: Option<storage_ui::Action>,
    typing: bool,
    text: String,
    file: Option<PathBuf>,
    word_draft: Option<PathBuf>,
    rev: Option<Review>,
    clean: Option<changes::Checkpoint>,
    leave: Option<Leave>,
    after_export: Option<Leave>,
    replacement: Option<PathBuf>,
    closing: bool,
    origin_filter: workspace::OriginFilter,
    job: Option<Job>,
    error: String,
    saved: Option<PathBuf>,
    page: usize,
    zoom: f32,
    texture: Option<(usize, TextureHandle, Rect)>,
    preview_labels: Option<Vec<(Rect, String)>>,
    tags: bool,
    hide: bool,
    query: String,
    search: workspace::Search,
    clipboard: Option<arboard::Clipboard>,
    copy_notice: Option<(f64, &'static str)>,
    delete_all: bool,
    selected: Option<usize>,
    pending_delete: Option<usize>,
    undo: Vec<(Vec<Mark>, String)>,
    redo: Vec<(Vec<Mark>, String)>,
    pdf_tool: workspace::PdfTool,
    drag: Option<workspace::Drag>,
    edit: Option<document::TextSelection>,
    filter: String,
}
impl App {
    fn with_preferences() -> Self {
        let (ai, wiki, handwriting) = ai::model_choices();
        Self {
            cfg: Settings {
                handwriting,
                ai,
                wiki,
                ..Default::default()
            },
            zoom: 1.,
            ..Default::default()
        }
    }
    fn new() -> Self {
        let mut a = Self::with_preferences();
        if let Some(path) = std::env::args_os().nth(1) {
            if path == "--demo" {
                a.text = demo().into();
                a.scan(None)
            } else {
                a.open(path.into())
            }
        }
        a
    }
    fn clear(&mut self) {
        let mut cfg = self.cfg.clone();
        cfg.allowed.clear();
        cfg.custom.clear();
        let ocr = self.ocr;
        *self = Self {
            cfg,
            ocr,
            clipboard: self.clipboard.take(),
            zoom: 1.,
            ..Default::default()
        };
    }
    fn open_now(&mut self, path: PathBuf) {
        if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("txt"))
        {
            match std::fs::read_to_string(path) {
                Ok(s) => {
                    if self.rev.is_some() {
                        self.clear();
                    }
                    self.word_draft = None;
                    self.text = s;
                    self.typing = true
                }
                Err(e) => self.error = e.to_string(),
            }
        } else {
            if self.rev.is_some() {
                self.replacement = Some(path.clone());
            }
            self.scan(Some(path))
        }
    }
    fn handle_drop(&mut self, ctx: &Context) {
        let supported = |path: &std::path::Path| {
            path.extension().is_some_and(|ext| {
                ["pdf", "txt", "docx"]
                    .iter()
                    .any(|kind| ext.eq_ignore_ascii_case(kind))
            })
        };
        let files = ctx.input_mut(|input| std::mem::take(&mut input.raw.dropped_files));
        if !files.is_empty() {
            if let [file] = files.as_slice()
                && let Some(path) = &file.path
                && supported(path)
                && path.is_file()
            {
                self.open(path.clone());
            } else {
                self.error = tr(
                    "Sleep één lokaal PDF-, DOCX- of TXT-bestand naar het venster.",
                    "Drop one local PDF, DOCX or TXT file into the window.",
                )
                .into();
            }
            return;
        }
        let hover = ctx.input(|input| match input.raw.hovered_files.as_slice() {
            [] => None,
            [file] => Some(file.path.as_deref().is_none_or(supported)),
            _ => Some(false),
        });
        let Some(valid) = hover else { return };
        let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("drop-file")));
        let screen = ctx.screen_rect();
        let card = Rect::from_center_size(screen.center(), vec2(440., 174.));
        let accent = if valid {
            TEAL
        } else {
            Color32::from_rgb(179, 43, 51)
        };
        painter.rect_filled(screen, 0., NAVY.gamma_multiply(0.65));
        painter.rect(
            card,
            16.,
            WHITE,
            Stroke::new(2., accent),
            StrokeKind::Inside,
        );
        painter.text(
            card.center() - vec2(0., 42.),
            Align2::CENTER_CENTER,
            if valid { "\u{f019}" } else { "\u{f071}" },
            font(30.),
            accent,
        );
        painter.text(
            card.center() + vec2(0., 4.),
            Align2::CENTER_CENTER,
            if valid {
                tr("Laat los om te openen", "Drop to open")
            } else {
                tr(
                    "Kies één PDF-, DOCX- of TXT-bestand",
                    "Choose one PDF, DOCX or TXT file",
                )
            },
            font(22.),
            INK,
        );
        painter.text(
            card.center() + vec2(0., 39.),
            Align2::CENTER_CENTER,
            tr(
                "PDF, DOCX of TXT   ·   Lokale verwerking",
                "PDF, DOCX or TXT   ·   Processed locally",
            ),
            FontId::proportional(15.),
            SUB,
        );
    }

    fn pick(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Document", &["pdf", "docx", "txt"])
            .pick_file()
        {
            self.open(path)
        }
    }
    fn scan(&mut self, file: Option<PathBuf>) {
        let mut cfg = self.cfg.clone();
        let ocr = self.ocr;
        let s = self.text.clone();
        let word_draft = file.is_none() && self.word_draft.is_some();
        if self.replacement.is_some() {
            cfg.allowed.clear();
            cfg.custom.clear();
        }
        if self.rev.is_none() {
            self.file = file.clone().or_else(|| self.word_draft.clone());
        }
        let layout = file
            .as_deref()
            .and_then(|path| path.extension())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("docx"));
        self.job = Some(Job::new(
            if layout {
                tr("Word-document scannen", "Scanning Word document")
            } else {
                tr("Gegevens zoeken", "Scanning document")
            },
            move |f| {
                let source = if let Some(path) = file {
                    if layout {
                        f(1, 100)?;
                        document::docx::open(&path)?
                    } else {
                        Source::Pdf(Arc::new(std::fs::read(path)?))
                    }
                } else {
                    ensure!(
                        !s.trim().is_empty(),
                        tr("Voer eerst tekst in.", "Enter some text first.")
                    );
                    if word_draft {
                        Source::WordText(s)
                    } else {
                        Source::Text(s)
                    }
                };
                Ok(Done::Scan(Review::analyze(source, &cfg, ocr, |i, n| {
                    if layout { f(n + 4 * i, 5 * n) } else { f(i, n) }
                })?))
            },
        ));
    }
    fn read_region(&mut self, r: &Review, page: usize, area: Rect, drawing: Option<usize>) {
        let Some(data) = r.source.page_bytes().cloned() else {
            return;
        };
        let models = self.cfg.handwriting;
        let handwriting = drawing.is_none()
            && models.enabled()
            && self.pdf_tool == workspace::PdfTool::Handwriting;
        self.job = Some(Job::new(
            if handwriting {
                tr("Handschrift lezen", "Reading handwriting")
            } else {
                tr("Tekst herkennen in selectie", "Reading selection with OCR")
            },
            move |progress| {
                progress(0, 1)?;
                let text = if handwriting {
                    document::Page::handwriting_region(&data, page, area, models, progress)?
                } else {
                    document::Page::ocr_region(&data, page, area, progress)?
                };
                progress(1, 1)?;
                Ok(Done::Region {
                    page,
                    drawing,
                    text,
                })
            },
        ));
    }
    fn save(&mut self, review: &Review) {
        let Some(ext) = review.source.export_extension() else {
            self.after_export = None;
            return;
        };
        let name = self
            .file
            .as_ref()
            .and_then(|p| p.file_stem())
            .unwrap_or(tr("tekst", "text").as_ref())
            .to_string_lossy();
        let mut dialog = rfd::FileDialog::new()
            .set_file_name(format!("{name}_redacted.{ext}"))
            .add_filter(ext, &[ext]);
        if let Some(parent) = self.file.as_ref().and_then(|p| p.parent()) {
            dialog = dialog.set_directory(parent)
        }
        if let Some(mut path) = dialog.save_file() {
            if matches!(review.source, Source::Word(_))
                && !path
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case(ext))
            {
                path.set_extension(ext);
            }
            let copy = Review {
                source: review.source.clone(),
                pages: review.pages.clone(),
                marks: review.marks.clone(),
            };
            let tags = self.tags;
            self.job = Some(Job::new(
                tr("Kopie opslaan", "Saving copy"),
                move |progress| Ok(Done::Saved(copy.export(&path, tags, progress)?)),
            ));
        } else {
            self.after_export = None;
        }
    }
    fn paste_editor(&mut self, ui: &mut Ui) {
        let mut clear = false;
        let mut paste = false;
        ui.horizontal(|ui| {
            ui.label(title(tr("Tekst invoeren", "Enter text"), 18., INK));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                clear = ui
                    .add_enabled(!self.text.is_empty(), Button::new(tr("Wissen", "Clear")))
                    .on_hover_text(tr("Maak het tekstveld leeg", "Clear the text field"))
                    .clicked();
                paste = ui
                    .button(tr("Plakken van klembord", "Paste from clipboard"))
                    .clicked();
            });
        });

        // TextEdit sizes itself to its wrapped lines. Limit only the viewport
        // and reserve space for the actions below it.
        let actions = 35. + ui.spacing().item_spacing.y;
        let editor = ScrollArea::vertical()
            .id_salt("input")
            .max_height((ui.available_height() - actions).max(100.))
            .show(ui, |ui| {
                let response = ui.add(
                    TextEdit::multiline(&mut self.text)
                        .id(Id::new("paste-text"))
                        .hint_text(tr(
                            "Plak of typ hier je tekst…",
                            "Paste or type your text here…",
                        ))
                        .desired_rows(5)
                        .desired_width(f32::INFINITY)
                        .margin(12),
                );
                response.context_menu(|ui| {
                    if ui.button(tr("Plakken", "Paste")).clicked() {
                        paste = true;
                        ui.close();
                    }
                });
                if response.enabled() && ui.memory(|m| m.focused().is_none()) {
                    response.request_focus();
                }
                response
            });
        let mut back = false;
        ui.horizontal(|ui| {
            back = button(ui, tr("Terug", "Back"), false).clicked();
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if button(
                    ui,
                    tr("Tekst scannen   \u{f061}", "Scan text   \u{f061}"),
                    true,
                )
                .clicked()
                {
                    self.scan(None);
                }
            });
        });

        if paste {
            // Use the same native clipboard and TextEdit selection/undo as Ctrl+V.
            editor.inner.request_focus();
            ui.ctx().send_viewport_cmd(ViewportCommand::RequestPaste);
        }
        if clear || back {
            self.text.clear();
            // The editor keeps its own undo buffer and scroll position.
            // Neither should bring back a discarded paste in a new draft.
            TextEdit::store_state(ui.ctx(), editor.inner.id, Default::default());
            scroll_area::State::default().store(ui.ctx(), editor.id);
            if back {
                editor.inner.surrender_focus();
                self.typing = false;
                self.word_draft = None;
                self.file = None;
            } else {
                editor.inner.request_focus();
            }
            ui.ctx().request_repaint();
        }
    }

    fn tesseract_available() -> bool {
        static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *AVAILABLE.get_or_init(|| {
            platform::tesseract()
                .arg("--list-langs")
                .output()
                .is_ok_and(|o| {
                    let langs = String::from_utf8_lossy(&o.stdout);
                    o.status.success()
                        && ["eng", "nld"]
                            .iter()
                            .all(|l| langs.lines().any(|line| line.trim() == *l))
                })
        })
    }

    fn printed_description(&self) -> &'static str {
        if !Self::tesseract_available() {
            tr(
                "Installeer Tesseract met Nederlandse en Engelse taalbestanden.",
                "Install Tesseract with Dutch and English language data.",
            )
        } else if self.ocr {
            tr(
                "Tesseract leest Nederlands en Engels op alle PDF- en Word-pagina’s, ook die met een tekstlaag.",
                "Tesseract reads Dutch and English on all PDF and Word pages, including those with a text layer.",
            )
        } else {
            tr(
                "Tesseract leest Nederlands en Engels op PDF- en Word-pagina’s zonder tekstlaag.",
                "Tesseract reads Dutch and English on PDF and Word pages without a text layer.",
            )
        }
    }

    fn printed_status(&self) -> &'static str {
        if !Self::tesseract_available() {
            tr("Niet beschikbaar", "Unavailable")
        } else if self.ocr {
            tr("Alle pagina’s", "All pages")
        } else {
            tr("Alleen scans", "Scans only")
        }
    }

    fn handwriting_status(models: ai::Handwriting) -> &'static str {
        if models.automatic() {
            tr("Alle pagina’s + selectie", "All pages + selection")
        } else if models.enabled() {
            tr("Alleen selectie", "Selection only")
        } else {
            tr("Uit", "Off")
        }
    }

    fn ocr_status(&self) -> String {
        let models = self.cfg.handwriting;
        let mut readers = String::new();
        if models.paddle {
            let name = match models.profile {
                ai::Profile::Fast => "PP-OCRv6 Small",
                ai::Profile::Balanced => "PP-OCRv6 Medium",
                ai::Profile::HighAccuracy if ai::installed(ai::Engine::Glm).is_some() => {
                    "PP-OCRv6 + GLM-OCR"
                }
                ai::Profile::HighAccuracy => {
                    tr("Medium · GLM-OCR ontbreekt", "Medium · GLM-OCR missing")
                }
            };
            readers = format!("  ·  {}  ·  {name}", models.profile.name());
        }
        if models.trocr {
            readers.push_str(if models.paddle {
                " + TrOCR"
            } else {
                "  ·  TrOCR"
            });
        }
        if models.paddle {
            let mode = if models.automatic() {
                tr("Alle pagina’s", "All pages")
            } else {
                tr("Selectie", "Selection")
            };
            return format!("{mode}{readers}");
        }
        format!(
            "{}  ·  {}{readers}",
            tr("Handschrift", "Handwriting"),
            Self::handwriting_status(models)
        )
    }

    fn home(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let h = ui.available_height();
        let top = if self.typing {
            ((h - 440.) * 0.18).clamp(10., 75.)
        } else {
            ((h - 535.) * 0.42).max(2.)
        };
        ui.add_space(top);
        ui.vertical_centered(|ui| {
            ui.label(title(
                tr(
                    "Persoonsgegevens verwijderen",
                    "Remove personal information",
                ),
                32.,
                INK,
            ));
            ui.label(muted(tr(
                "Open een document, controleer de markeringen en bewaar een bewerkte kopie.",
                "Open a document, review the highlights and save a redacted copy.",
            )));
            ui.add_space(if h < 600. { 6. } else { 19. });
            let footer = 86. + 6. + 2. * ui.spacing().item_spacing.y;
            let height = (ui.available_height() - footer).max(0.);
            ui.allocate_ui_with_layout(
                vec2(w.min(680.), height),
                Layout::top_down(Align::Center),
                |ui| {
                    card().inner_margin(28).show(ui, |ui| {
                        ui.set_width(600.);
                        if !self.typing {
                            illustration(ui);
                            ui.add_space(3.);
                            ui.label(title(
                                tr("Sleep je bestand hierheen", "Drop your file here"),
                                22.,
                                INK,
                            ));
                            ui.label(muted(tr(
                                "PDF, Word (.docx) of TXT     •     OCR voor PDF en Word",
                                "PDF, Word (.docx) or TXT     •     OCR for PDF and Word",
                            )));
                            ui.add_space(12.);
                            ui.horizontal(|ui| {
                                ui.add_space(154.);
                                if button(
                                    ui,
                                    tr("\u{f07c}   Bestand kiezen", "\u{f07c}   Choose file"),
                                    true,
                                )
                                .clicked()
                                {
                                    self.pick()
                                }
                                if button(
                                    ui,
                                    tr("\u{f0ea}   Tekst plakken", "\u{f0ea}   Paste text"),
                                    false,
                                )
                                .clicked()
                                {
                                    self.typing = true
                                }
                            });
                            ui.add_space(11.);
                            ui.separator();
                            ui.add_space(4.);
                            if ui
                                .link(title(
                                    tr(
                                        "Probeer een voorbeeld   \u{f178}",
                                        "Try a sample   \u{f178}",
                                    ),
                                    14.,
                                    TEAL,
                                ))
                                .clicked()
                            {
                                self.text = demo().into();
                                self.scan(None)
                            }
                        } else {
                            self.paste_editor(ui);
                        }
                    });
                },
            );
            ui.add_space(6.);
            self.settings_links(ui);
        });
    }

    fn settings_links(&mut self, ui: &mut Ui) {
        let n = detect::CATEGORIES.lines().count() - self.cfg.off.len();
        let models = match (self.cfg.ai, self.cfg.wiki) {
            (true, true) => "Piiranha + WikiNeural",
            (true, false) => "Piiranha",
            (false, true) => "WikiNeural",
            _ => tr("Alleen regels", "Rules only"),
        };
        let categories = format!("{n} {}", tr("actieve categorieën", "active categories"));
        let detection = format!(
            "PII  ·  {models}     |     Tesseract  ·  {}",
            self.printed_status()
        );
        let handwriting = self.ocr_status();
        ui.allocate_ui_with_layout(
            vec2(658., 86.),
            Layout::left_to_right(Align::Center),
            |ui| {
                let general = settings_link(
                    ui,
                    190.,
                    "\u{f1de}",
                    tr("Algemeen", "General"),
                    [
                        tr("Taal  ·  Nederlands", "Language  ·  English"),
                        &categories,
                    ],
                );
                let local = settings_link(
                    ui,
                    459.,
                    "\u{f1b3}",
                    tr("Lokale modellen", "Local models"),
                    [&detection, &handwriting],
                );
                if general.clicked() || local.clicked() {
                    self.settings_tab = if local.clicked() {
                        SettingsTab::Models
                    } else {
                        SettingsTab::General
                    };
                    self.settings = true;
                }
            },
        );
    }

    fn confirm_uninstall(&mut self, ctx: &Context) {
        let Some(model) = &self.uninstall else { return };
        let prompt = Modal::new(Id::new("uninstall-model")).show(ctx, |ui| {
            ui.set_width(410.);
            let name = model.engine.name();
            let heading = if i18n::english() {
                format!("Uninstall {name}?")
            } else {
                format!("{name} deïnstalleren?")
            };
            ui.label(title(heading, 20., INK));
            ui.label(tr(
                "De lokale modelbestanden worden verwijderd. Je huidige markeringen, andere modellen en ONNX Runtime blijven behouden.",
                "The local model files will be removed. Current highlights, other models and ONNX Runtime will be kept.",
            ));
            ui.label(muted(model.path().display().to_string()));
            ui.label(tr(
                "Je kunt het model later opnieuw downloaden.",
                "You can download the model again later.",
            ));
            ui.horizontal(|ui| {
                let cancel = button(ui, tr("Annuleren", "Cancel"), false).clicked();
                let remove = destructive_button(ui, tr("Deïnstalleren", "Uninstall")).clicked();
                (cancel, remove)
            })
            .inner
        });
        let (cancel, remove) = prompt.inner;
        if remove {
            let model = self.uninstall.take().unwrap();
            match model.engine {
                ai::Engine::Piiranha => self.cfg.ai = false,
                ai::Engine::WikiNeural => self.cfg.wiki = false,
                ai::Engine::TrOcr => self.cfg.handwriting.trocr = false,
                ai::Engine::Paddle | ai::Engine::Small => self.cfg.handwriting.paddle = false,
                ai::Engine::Glm => self.cfg.handwriting.profile = ai::Profile::Balanced,
                ai::Engine::Lines => self.cfg.handwriting.lines = false,
            }
            let mut job = Job::new(
                tr("Model deïnstalleren", "Uninstalling model"),
                move |_| {
                    model.uninstall()?;
                    Ok(Done::Uninstalled)
                },
            );
            job.cancellable = false;
            self.job = Some(job);
            self.settings = false;
        } else if cancel || prompt.should_close() {
            self.uninstall = None;
        }
    }

    fn remember_models(&mut self) {
        if !self.cfg.handwriting.enabled() && self.pdf_tool == workspace::PdfTool::Handwriting {
            self.pdf_tool = workspace::PdfTool::Text;
        }
        if ai::save_model_choices(self.cfg.ai, self.cfg.wiki, self.cfg.handwriting).is_err() {
            self.error = tr(
                "De keuze voor lokale modellen geldt alleen voor deze sessie. Opslaan is mislukt.",
                "Could not save local model preferences. Changes apply to this session only.",
            )
            .into();
        }
    }

    fn preferences(&mut self, ctx: &Context) {
        let previous_models = (self.cfg.ai, self.cfg.wiki, self.cfg.handwriting);
        let mut open = true;
        let mut close = false;
        let id = Id::new("settings");
        let previous_rect = ctx.memory(|m| m.area_rect(id));
        let window = Window::new(tr("Instellingen", "Settings"))
            .id(id)
            .enabled(self.uninstall.is_none() && self.storage_action.is_none())
            .open(&mut open)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.set_width(675.);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings_tab, SettingsTab::General, title(tr("Algemeen", "General"), 15., INK));
                    ui.selectable_value(&mut self.settings_tab, SettingsTab::Models, title(tr("Lokale modellen", "Local models"), 15., INK));
                    ui.selectable_value(&mut self.settings_tab, SettingsTab::Updates, title("Updates", 15., INK));
                });
                ui.separator();
                let can_rescan = self.rev.is_some() && self.settings_tab != SettingsTab::Updates;
                // Keep the tabs and action row fixed, including during document review.
                // The rescan warning shares the space available to the active tab.
                let warning = can_rescan.then(|| ui.painter().layout(
                    tr("Detectie-instellingen gelden vanaf de volgende scan. Opnieuw scannen wist je correcties.", "Detection settings apply to the next scan. Rescanning discards manual changes.").into(),
                    FontId::proportional(14.), SUB, ui.available_width(),
                ));
                let body_height = (ctx.screen_rect().height() - 260.).clamp(150., 550.);
                let height = body_height - warning.as_ref().map_or(0., |text| text.size().y + ui.spacing().item_spacing.y);
                ui.spacing_mut().scroll = egui::style::ScrollStyle {
                    floating_width: 4.,
                    bar_width: 7.,
                    dormant_handle_opacity: 0.45,
                    ..egui::style::ScrollStyle::floating()
                };
                let tab_area = ScrollArea::vertical()
                    .id_salt(("settings", self.settings_tab))
                    .auto_shrink([false, false])
                    .min_scrolled_height(height)
                    .max_height(height);
                tab_area.show(ui, |ui| {
                    if self.settings_tab == SettingsTab::Updates {
                        self.updates.show(ui);
                        return;
                    }
                    // Keep the floating scrollbar clear of the controls without reflowing them.
                    ui.set_max_width(ui.available_width() - ui.spacing().item_spacing.x);
                    if self.settings_tab == SettingsTab::Models {
                        self.model_settings(ui);
                        close = self.job.is_some();
                        return;
                    }
                    ui.horizontal(|ui| {
                        ui.label(title(tr("Taal", "Language"), 16., INK));
                        let current = i18n::english();
                        let mut english = current;
                        ui.selectable_value(&mut english, false, "Nederlands");
                        ui.selectable_value(&mut english, true, "English");
                        if english != current {
                            if i18n::choose(english).is_err() {
                                self.error = tr("De taalkeuze geldt alleen voor deze sessie. Opslaan is mislukt.", "Could not save your language preference. It applies to this session only.").into();
                            }
                            ctx.request_repaint();
                        }
                    });
                    ui.label(muted(tr("Detectie en OCR werken in beide talen.", "Detection and OCR work in both languages.")));
                    ui.separator();
                    ui.horizontal(|ui| {
                        ui.label(title(tr("Categorieën", "Categories"), 16., INK));
                        if ui.link(tr("Alles", "All")).clicked() {
                            self.cfg.off.clear()
                        }
                        if ui.link(tr("Geen", "None")).clicked() {
                            self.cfg.off = detect::CATEGORIES.lines().map(String::from).collect()
                        }
                    });
                    Grid::new("types").num_columns(3).spacing([14., 2.]).show(ui, |ui| {
                        for (i, k) in detect::CATEGORIES.lines().enumerate() {
                            let mut on = !self.cfg.off.contains(k);
                            if ui.checkbox(&mut on, category(k)).changed() {
                                if on {
                                    self.cfg.off.remove(k);
                                } else {
                                    self.cfg.off.insert(k.into());
                                }
                            }
                            if i % 3 == 2 {
                                ui.end_row()
                            }
                        }
                    });
                    ui.separator();
                    ui.columns(2, |cols| {
                        for (ui, (label, s)) in cols
                            .iter_mut()
                            .zip([(tr("Altijd lakken", "Always redact"), &mut self.cfg.custom), (tr("Zichtbaar houden", "Keep visible"), &mut self.cfg.allowed)])
                        {
                            ui.label(title(label, 15., INK));
                            ui.add(TextEdit::multiline(s).desired_width(f32::INFINITY).desired_rows(3).hint_text(tr("Eén waarde per regel", "One value per line")).margin(7));
                        }
                    });
                    ui.label(muted(tr(
                        "Eigen termen krijgen voorrang. Uitzonderingen gelden voor hele gevonden waarden.",
                        "Custom terms take priority. Exceptions apply to complete matches.",
                    )));

                });
                ui.separator();
                if let Some(warning) = warning {
                    ui.label(warning);
                }
                ui.horizontal(|ui| {
                    if button(ui, tr("Gereed", "Done"), true).clicked() {
                        close = true;
                    }
                    if can_rescan && button(ui, tr("Opnieuw scannen", "Rescan"), false).clicked() {
                        close = true;
                        self.rescan()
                    }
                    if self.settings_tab == SettingsTab::General {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, tr("Instellingen herstellen", "Reset settings"), false).clicked() {
                                self.storage_action = Some(storage_ui::Action::Reset);
                            }
                        });
                    }
                });
            });
        // egui centers using the previous size. Recenter before painting after a resize.
        if let (Some(previous), Some(window)) = (previous_rect, window)
            && (previous.height() - window.response.rect.height()).abs() > 0.5
        {
            ctx.request_discard("Recenter settings after resizing");
        }
        if previous_models != (self.cfg.ai, self.cfg.wiki, self.cfg.handwriting) {
            self.remember_models();
        }
        self.settings = open && !close;
        self.confirm_uninstall(ctx);
        self.confirm_storage(ctx);
    }
}
impl App {
    fn poll_job(&mut self, ctx: &Context) {
        if let Some(job) = &self.job {
            let outcome = match job.rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!(tr(
                    "Verwerking afgebroken",
                    "Processing interrupted"
                )))),
                _ => None,
            };
            if let Some(result) = outcome {
                // A late cancellation must never carry out a deferred close or rescan.
                let cancelled = job.cancel.load(Ordering::Relaxed);
                self.job = None;
                if cancelled {
                    self.after_export = None;
                    self.replacement = None;
                    ctx.request_repaint();
                    return;
                }
                match result {
                    Ok(Done::Scan(r)) => self.scanned(r),
                    Ok(Done::Region {
                        page,
                        drawing,
                        text,
                    }) => {
                        if let Some(mut review) = self.rev.take() {
                            if let Some(index) = drawing {
                                self.snapshot(&review);
                                review.link_crop(index, text);
                            } else {
                                let mark = review.manual_text(
                                    page,
                                    0..text.text.len(),
                                    Some(Arc::new(text)),
                                );
                                self.edit = document::TextSelection::add(&review, mark);
                                ctx.data_mut(|d| d.insert_temp(Id::new("focus_edge"), true));
                            }
                            self.rev = Some(review);
                        }
                    }
                    Ok(Done::Installed(engine)) => {
                        match engine {
                            ai::Engine::Piiranha => self.cfg.ai = true,
                            ai::Engine::WikiNeural => self.cfg.wiki = true,
                            ai::Engine::TrOcr => self.cfg.handwriting.trocr = true,
                            ai::Engine::Paddle | ai::Engine::Small => {
                                self.cfg.handwriting.paddle = true
                            }
                            ai::Engine::Glm => {}
                            ai::Engine::Lines => self.cfg.handwriting.lines = true,
                        }
                        self.remember_models();
                        self.settings = true
                    }
                    Ok(Done::Uninstalled) => {
                        self.remember_models();
                        self.settings = true
                    }
                    Ok(Done::RemovedModels(result)) => self.removed_models(result),
                    Ok(Done::Saved(p)) => self.exported(ctx, p),
                    Err(e) => {
                        self.after_export = None;
                        self.replacement = None;
                        self.error = format!("{e:#}");
                    }
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(75))
            }
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.poll_job(ctx);
        self.guard_close(ctx);
        let free = self.leave.is_none()
            && !ctx.data(|d| d.get_temp::<bool>(Id::new("confirm")).unwrap_or(false))
            && self.pending_delete.is_none()
            && self.job.is_none()
            && !self.settings
            && self.saved.is_none()
            && self.error.is_empty();
        if free && self.edit.is_none() {
            if ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::O)) {
                self.pick()
            }
            if self.job.is_none() {
                self.handle_drop(ctx);
            }
            if self.typing
                && self.rev.is_none()
                && ctx.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter))
            {
                self.scan(None)
            }
        }
        TopBottomPanel::top("brand")
            .frame(
                Frame::new()
                    .fill(NAVY)
                    .inner_margin(Margin::symmetric(26, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(38.);
                    ui.label(title("\u{f132}", 29., MINT));
                    ui.label(title("RedactLocal", 21., WHITE));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add_enabled(
                                free && self.edit.is_none(),
                                Button::new(title(
                                    tr("\u{f1de}    Instellingen", "\u{f1de}    Settings"),
                                    14.,
                                    WHITE,
                                ))
                                .fill(Color32::from_rgb(44, 61, 81))
                                .corner_radius(8)
                                .stroke(Stroke::NONE),
                            )
                            .clicked()
                        {
                            self.settings_tab = SettingsTab::General;
                            self.settings = true
                        }
                        ui.add_space(13.);
                        ui.label(title(
                            tr(
                                "\u{f023}   Lokale verwerking",
                                "\u{f023}   Local processing",
                            ),
                            13.,
                            MINT,
                        ));
                    });
                });
            });
        let blocked = !free || self.settings || self.leave.is_some() || self.job.is_some();
        if let Some(mut r) = self.rev.take() {
            let keep = self.workspace(ctx, &mut r, blocked);
            if keep {
                self.rev = Some(r)
            }
        } else {
            CentralPanel::default().show(ctx, |ui| {
                ui.add_enabled_ui(!blocked, |ui| self.home(ui));
            });
        }
        if self.settings && self.leave.is_none() {
            self.preferences(ctx)
        }
        self.confirm_leave(ctx);
        if let Some(job) = &mut self.job {
            job.show(ctx);
        }
        if !self.error.is_empty() {
            Modal::new(Id::new("oops")).show(ctx, |ui| {
                ui.set_width(420.);
                ui.label(title(tr("Melding", "Notice"), 18., INK));
                ui.label(&self.error);
                if button(ui, tr("Sluiten", "Close"), true).clicked() {
                    self.error.clear()
                }
            });
        }
        if let Some(path) = self.saved.clone() {
            Modal::new(Id::new("saved")).show(ctx, |ui| {
                ui.set_width(390.);
                ui.label(title(
                    tr("\u{f058}   Kopie opgeslagen", "\u{f058}   Copy saved"),
                    21.,
                    TEAL,
                ));
                ui.label(muted(path.display().to_string()));
                if let Some(r) = &self.rev {
                    ScrollArea::vertical().max_height(280.).show(ui, |ui| {
                        for (k, v) in r.counts() {
                            ui.label(format!("{}    {v}", category(k)));
                        }
                    });
                }
                ui.horizontal(|ui| {
                    if button(ui, tr("Open bestand", "Open file"), true).clicked() {
                        if let Err(e) = platform::open(&path) {
                            self.error = format!(
                                "{}\n{}\n{e}",
                                tr("Kan het bestand niet openen", "Could not open file"),
                                path.display()
                            );
                        }
                        self.saved = None
                    }
                    if button(ui, tr("Open map", "Open folder"), false).clicked() {
                        let folder = path
                            .parent()
                            .filter(|p| !p.as_os_str().is_empty())
                            .unwrap_or_else(|| std::path::Path::new("."));
                        if let Err(e) = platform::open(folder) {
                            self.error = format!(
                                "{}\n{}\n{e}",
                                tr("Kan de map niet openen", "Could not open folder"),
                                folder.display()
                            );
                        }
                        self.saved = None
                    }
                    if button(ui, tr("Sluiten", "Close"), false).clicked() {
                        self.saved = None
                    }
                });
            });
        }
    }
}

#[cfg(test)]
fn click_label(label: &str, mut frame: impl FnMut(Vec<Event>) -> Vec<epaint::ClippedShape>) {
    frame(vec![]);
    frame(vec![]);
    let pos = frame(vec![])
        .into_iter()
        .find_map(|s| match s.shape {
            Shape::Text(t) if t.galley.text() == label => Some(t.visual_bounding_rect().center()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("Missing {label}"));
    for pressed in [true, false] {
        frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Primary,
                modifiers: Default::default(),
            },
        ]);
    }
}

#[test]
fn job_percent_is_monotone_and_only_completes_on_success() {
    let (release, wait) = mpsc::channel();
    let (ready, started) = mpsc::channel();
    let job = Job::new("Test", move |progress| {
        progress(3, 4)?;
        progress(1, 4)?;
        ready.send(())?;
        wait.recv()?;
        Ok(Done::Uninstalled)
    });
    let ctx = Context::default();
    setup(&ctx);
    let mut job = job;
    started.recv_timeout(Duration::from_secs(5)).unwrap();
    let mut frame = || ctx.run(RawInput::default(), |ctx| job.show(ctx)).shapes;
    frame();
    frame();
    assert!(
        frame()
            .iter()
            .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="75%"))
    );
    release.send(()).unwrap();
    assert!(job.rx.recv_timeout(Duration::from_secs(5)).unwrap().is_ok());
    assert_eq!(job.percent.load(Ordering::Relaxed), 100);
}

#[test]
fn paste_grows_scrolls_and_discards_text() {
    let ctx = Context::default();
    setup(&ctx);
    let mut app = App::default();
    let frame = |app: &mut App, height: f32, events| {
        ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., height))),
                events,
                ..Default::default()
            },
            |ctx| {
                TopBottomPanel::top("brand")
                    .exact_height(62.)
                    .show(ctx, |_| {});
                CentralPanel::default().show(ctx, |ui| {
                    ui.add_enabled_ui(true, |ui| app.home(ui));
                });
            },
        )
        .shapes
    };
    let click = |app: &mut App, label: &str| {
        click_label(label, |events| frame(app, 640., events));
    };
    let action_position = |app: &mut App, height: f32| {
        frame(app, height, vec![]);
        let shapes = frame(app, height, vec![]);
        let label = |prefix: &str| {
            shapes
                .iter()
                .find_map(|s| match &s.shape {
                    Shape::Text(t) if t.galley.text().starts_with(prefix) => {
                        Some(t.visual_bounding_rect())
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing {prefix}"))
        };
        let scan = label("Tekst scannen");
        assert!(scan.bottom() < height && label("\u{f1de}").bottom() <= height);
        scan.top()
    };
    let undo = || Event::Key {
        key: Key::Z,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    };
    click(&mut app, "Algemeen");
    assert!(app.settings && app.settings_tab == SettingsTab::General);
    app.settings = false;
    click(&mut app, "Lokale modellen");
    assert!(app.settings && app.settings_tab == SettingsTab::Models);
    app.settings = false;
    click(&mut app, "\u{f0ea}   Tekst plakken");
    let empty = action_position(&mut app, 640.);
    frame(
        &mut app,
        640.,
        vec![Event::Paste("Een kort bericht.".into())],
    );
    assert_eq!(app.text, "Een kort bericht.");
    assert_eq!(action_position(&mut app, 640.), empty);
    frame(
        &mut app,
        640.,
        vec![Event::Paste(" Een alinea die vanzelf omloopt.".repeat(25))],
    );
    let wrapped = action_position(&mut app, 640.);
    assert!(wrapped > empty);
    frame(
        &mut app,
        640.,
        vec![Event::Paste("\nNog een regel".repeat(150))],
    );
    let full = action_position(&mut app, 640.);
    assert!(full >= wrapped && full > empty + 70.);
    assert!(action_position(&mut app, 960.) > full + 150.);
    click(&mut app, "Wissen");
    assert!(app.typing && app.text.is_empty());
    assert_eq!(action_position(&mut app, 640.), empty);
    frame(&mut app, 640., vec![undo()]);
    assert!(app.text.is_empty());
    frame(&mut app, 640., vec![Event::Paste("Nieuwe tekst".into())]);
    assert_eq!(app.text, "Nieuwe tekst");
    click(&mut app, "Terug");
    assert!(!app.typing && app.text.is_empty());
    click(&mut app, "\u{f0ea}   Tekst plakken");
    assert_eq!(action_position(&mut app, 640.), empty);
    frame(&mut app, 640., vec![undo()]);
    assert!(app.text.is_empty());
}

#[test]
fn settings_tabs_keep_the_window_and_done_button_in_place() -> Result<()> {
    let ctx = Context::default();
    setup(&ctx);
    let mut app = App {
        settings: true,
        ..Default::default()
    };
    let review = Review::analyze(
        Source::Text("test@example.org".into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    for doc in [None, Some(review)] {
        app.rev = doc;
        for size in [vec2(900., 640.), vec2(1210., 815.), vec2(1920., 1080.)] {
            let screen = Rect::from_min_size(Pos2::ZERO, size);
            let mut reference = None;
            for tab in [
                SettingsTab::General,
                SettingsTab::Models,
                SettingsTab::Updates,
                SettingsTab::General,
            ] {
                app.settings_tab = tab;
                let mut frame = || {
                    ctx.run(
                        RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        },
                        |ctx| app.preferences(ctx),
                    )
                };
                // Allow the centered window to settle after a viewport resize.
                frame();
                frame();
                let done = frame()
                    .shapes
                    .into_iter()
                    .find_map(|s| match s.shape {
                        Shape::Text(t) if t.galley.text() == "Gereed" => {
                            Some(t.visual_bounding_rect())
                        }
                        _ => None,
                    })
                    .expect("visible Done button");
                let window = ctx.memory(|m| m.area_rect(Id::new("settings")).unwrap());
                assert!(screen.contains_rect(window) && window.contains_rect(done));
                assert_eq!(
                    *reference.get_or_insert((window, done)),
                    (window, done),
                    "{tab:?} at {size:?}"
                );
            }
        }
    }
    Ok(())
}

#[test]
fn language_switch_preserves_review() -> Result<()> {
    // Isolate both the global UI language and the real user preference file.
    if std::env::var_os("REDACT_LANGUAGE_TEST").is_none() {
        let config = tempfile::tempdir()?;
        let status = std::process::Command::new(std::env::current_exe()?)
            .args(["--exact", "language_switch_preserves_review", "--nocapture"])
            .env("XDG_CONFIG_HOME", config.path())
            .env("REDACT_LANGUAGE_TEST", "1")
            .status()?;
        assert!(status.success());
        return Ok(());
    }
    let ctx = Context::default();
    setup(&ctx);
    let mut review = Review::analyze(
        Source::Text("Contact me at test@example.org".into()),
        &Settings::default(),
        false,
        |_, _| Ok(()),
    )?;
    review.marks[0].on = false;
    let mut app = App {
        settings: true,
        rev: Some(review),
        ..Default::default()
    };
    let frame = |app: &mut App, events| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1210., 815.))),
            events,
            ..Default::default()
        };
        ctx.run(input, |ctx| app.preferences(ctx)).shapes
    };
    let click = |app: &mut App, label: &str| {
        click_label(label, |events| frame(app, events));
    };
    i18n::init();
    assert_eq!(category("PERSON"), "Name");
    click(&mut app, "Nederlands");
    i18n::init();
    assert_eq!(category("PERSON"), "Naam");
    click(&mut app, "Lokale modellen");
    assert!(app.settings_tab == SettingsTab::Models);
    assert_eq!(ai::Engine::Lines.name(), "PP-OCRv6 · Regeldetectie");
    assert!(app.ocr_status().contains("Handschrift  ·  Uit"));
    if App::tesseract_available() {
        assert!(app.printed_description().contains("zonder tekstlaag"));
        click(&mut app, "Ook gebruiken op pagina’s met een tekstlaag");
        assert!(
            app.printed_description()
                .contains("alle PDF- en Word-pagina’s")
        );
    }
    click(&mut app, "Updates");
    assert!(app.settings_tab == SettingsTab::Updates);
    click(&mut app, "Algemeen");
    assert!(app.settings_tab == SettingsTab::General);
    click(&mut app, "English");
    i18n::init();
    assert!(i18n::english());
    click(&mut app, "Local models");
    assert!(app.settings_tab == SettingsTab::Models);
    assert_eq!(ai::Engine::Paddle.name(), "PP-OCRv6 · Handwriting reader");
    if App::tesseract_available() {
        assert!(app.printed_description().contains("all PDF and Word pages"));
        click(&mut app, "Also use on pages with a text layer");
        assert!(app.printed_description().contains("without a text layer"));
    }
    let mut models = ai::Handwriting {
        lines: true,
        ..Default::default()
    };
    assert_eq!(App::handwriting_status(models), "Off");
    models.trocr = true;
    assert_eq!(App::handwriting_status(models), "Selection only");
    models.paddle = true;
    assert_eq!(App::handwriting_status(models), "All pages + selection");
    click(&mut app, "Updates");
    assert!(app.settings_tab == SettingsTab::Updates);
    click(&mut app, "Done");
    assert!(!app.settings && app.job.is_none());
    assert!(!app.rev.as_ref().unwrap().marks[0].on);
    Ok(())
}

#[test]
fn editor_requests_native_paste_from_button_and_context_menu() {
    let ctx = Context::default();
    setup(&ctx);
    let mut app = App::default();
    let mut requests = 0;
    let mut frame = |events| {
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(780., 560.))),
                events,
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| app.paste_editor(ui));
            },
        );
        if output.viewport_output[&ViewportId::ROOT]
            .commands
            .contains(&ViewportCommand::RequestPaste)
        {
            assert!(ctx.memory(|m| m.has_focus(Id::new("paste-text"))));
            requests += 1;
        }
        output.shapes
    };
    click_label("Plakken van klembord", &mut frame);
    frame(vec![Event::Paste("Zoë".into())]);
    let pos = pos2(150., 72.);
    for pressed in [true, false] {
        frame(vec![
            Event::PointerMoved(pos),
            Event::PointerButton {
                pos,
                pressed,
                button: PointerButton::Secondary,
                modifiers: Default::default(),
            },
        ]);
    }
    click_label("Plakken", &mut frame);
    frame(vec![Event::Paste(" en Jan".into())]);
    assert_eq!(requests, 2);
    assert_eq!(app.text, "Zoë en Jan");
}
