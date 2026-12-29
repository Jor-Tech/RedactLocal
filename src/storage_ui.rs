use super::*;
use ai::storage::{self, Inventory};

pub(super) enum Action {
    Reset,
    Remove(Inventory),
}

impl App {
    pub(super) fn storage_section(&mut self, ui: &mut Ui) {
        let inventory = Inventory::scan();
        let size = inventory
            .as_ref()
            .map(|i| i.size())
            .unwrap_or_else(|_| "—".into());
        model_settings::section(
            ui,
            tr("Opslagbeheer", "Storage management"),
            &size,
            false,
            |ui| {
                let inventory = match inventory {
                    Ok(value) => value,
                    Err(err) => {
                        ui.colored_label(
                            Color32::from_rgb(157, 72, 8),
                            format!(
                                "{} · {err:#}",
                                tr("Kan de opslag niet controleren", "Could not check storage")
                            ),
                        );
                        return;
                    }
                };
                ui.label(format!(
                    "{}  ·  {}",
                    tr("Geïnstalleerde modellen", "Installed models"),
                    inventory.count
                ));
                ui.label(muted(inventory.root.display().to_string()).size(13.));
                if std::env::var_os("REDACTLOCAL_BUNDLED_CACHE").is_some() {
                    ui.label(muted(tr(
                        "Meegeleverde modellen buiten deze map blijven behouden.",
                        "Bundled models outside this folder are kept.",
                    )));
                }
                ui.add_space(4.);
                ui.horizontal_wrapped(|ui| {
                    if button(ui, tr("Opslagmap openen", "Open storage folder"), false).clicked() {
                        let result = std::fs::create_dir_all(&inventory.root)
                            .and_then(|_| platform::open(&inventory.root));
                        if let Err(e) = result {
                            self.error = format!(
                                "{}\n{}\n{e}",
                                tr("Kan de map niet openen", "Could not open folder"),
                                inventory.root.display()
                            );
                        }
                    }
                    if ui
                        .add_enabled_ui(!inventory.empty(), |ui| {
                            button(
                                ui,
                                tr("Alle modellen verwijderen", "Remove all models"),
                                false,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        self.storage_action = Some(Action::Remove(inventory));
                    }
                });
            },
        );
    }

    pub(super) fn confirm_storage(&mut self, ctx: &Context) {
        let Some(action) = self.storage_action.as_ref() else {
            return;
        };
        let prompt = Modal::new(Id::new("confirm-storage")).frame(card()).show(ctx, |ui| {
            ui.set_width(440.);
            let label = match action {
                Action::Reset => {
                    ui.label(title(tr("Standaardinstellingen herstellen?", "Reset settings?"), 20., INK));
                    ui.label(tr(
                        "De interface wordt Engels. Alle categorieën gaan aan. OCR en modelkeuzes gaan terug naar de standaardinstellingen. Gedownloade modellen blijven op je computer.",
                        "The interface will switch to English. All categories will be enabled. OCR and model choices will return to their defaults. Downloaded models will stay on this device.",
                    ));
                    ui.label(muted(tr(
                        "Je huidige markeringen, eigen termen en uitzonderingen blijven behouden.",
                        "Your current highlights, custom terms and exceptions will be kept.",
                    )));
                    tr("Herstellen", "Reset")
                }
                Action::Remove(items) => {
                    ui.label(title(tr("Alle modellen verwijderen?", "Remove all models?"), 20., INK));
                    ui.label(title(items.summary(), 16., TEAL));
                    ui.label(tr(
                        "Je verwijdert de gedownloade AI- en OCR-bestanden voor alle profielen in deze map. Je kunt ze later opnieuw downloaden.",
                        "This removes downloaded AI and OCR files in this folder across all profiles. You can download them again later.",
                    ));
                    ui.label(muted(items.root.display().to_string()));
                    ui.label(muted(tr(
                        "Documenten, markeringen, Tesseract en ONNX Runtime blijven behouden.",
                        "Documents, highlights, Tesseract and ONNX Runtime will be kept.",
                    )));
                    tr("Alles verwijderen", "Remove all")
                }
            };
            ui.add_space(6.);
            ui.horizontal(|ui| {
                let cancel = button(ui, tr("Annuleren", "Cancel"), false).clicked();
                (cancel, destructive_button(ui, label).clicked())
            }).inner
        });
        let (cancel, yes) = prompt.inner;
        if cancel || prompt.should_close() {
            self.storage_action = None;
        } else if yes {
            match self.storage_action.take().unwrap() {
                Action::Remove(items) => {
                    let mut job = Job::new(
                        tr("Modellen verwijderen", "Removing models"),
                        move |progress| {
                            Ok(Done::RemovedModels(items.remove(|i, n| {
                                let _ = progress(i, n);
                            })))
                        },
                    );
                    job.cancellable = false;
                    self.settings = false;
                    self.job = Some(job);
                }
                Action::Reset => {
                    if let Err(e) = storage::reset_settings() {
                        self.error = format!(
                            "{} · {e:#}",
                            tr(
                                "Instellingen herstellen mislukt",
                                "Could not reset settings"
                            )
                        );
                        return;
                    }
                    i18n::init();
                    self.cfg = Settings {
                        allowed: std::mem::take(&mut self.cfg.allowed),
                        custom: std::mem::take(&mut self.cfg.custom),
                        ..Default::default()
                    };
                    self.ocr = false;
                    if self.pdf_tool == workspace::PdfTool::Handwriting {
                        self.pdf_tool = workspace::PdfTool::Text;
                    }
                    ctx.request_repaint();
                }
            }
        }
    }

    pub(super) fn removed_models(&mut self, result: Result<()>) {
        self.settings = true;
        self.settings_tab = SettingsTab::Models;
        let before = (self.cfg.ai, self.cfg.wiki, self.cfg.handwriting);
        // Keep choices for any unaffected models, including launcher fallbacks.
        let present = |engine| ai::installed(engine).is_some();
        self.cfg.ai &= present(ai::Engine::Piiranha);
        self.cfg.wiki &= present(ai::Engine::WikiNeural);
        self.cfg.handwriting.trocr &= present(ai::Engine::TrOcr);
        self.cfg.handwriting.paddle &= present(self.cfg.handwriting.profile.reader());
        self.cfg.handwriting.lines &= present(ai::Engine::Lines);
        if before != (self.cfg.ai, self.cfg.wiki, self.cfg.handwriting) {
            self.remember_models();
        }
        if let Err(e) = result {
            self.error = format!(
                "{} · {e:#}",
                tr(
                    "Niet alle modellen konden worden verwijderd",
                    "Could not remove all models"
                )
            );
        }
    }
}
