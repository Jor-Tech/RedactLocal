use super::*;
use ai::{Engine, Profile};

impl Engine {
    fn license(self) -> (&'static str, &'static str) {
        match self {
            Self::Piiranha => (
                "CC BY-NC-ND 4.0",
                "https://creativecommons.org/licenses/by-nc-nd/4.0/",
            ),
            Self::WikiNeural => (
                "CC BY-NC-SA 4.0",
                "https://creativecommons.org/licenses/by-nc-sa/4.0/",
            ),
            Self::TrOcr | Self::Glm => ("MIT", "https://opensource.org/license/mit"),
            Self::Lines | Self::Small | Self::Paddle => {
                ("Apache-2.0", "https://www.apache.org/licenses/LICENSE-2.0")
            }
        }
    }

    fn license_row(self, ui: &mut Ui) {
        let (license, url) = self.license();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().interact_size.y = 17.;
            ui.spacing_mut().item_spacing.x = 6.;
            if matches!(self, Self::Piiranha | Self::WikiNeural) {
                ui.label(title(
                    tr("Alleen niet-commercieel", "Noncommercial only"),
                    12.,
                    Color32::from_rgb(151, 70, 5),
                ));
            }
            if matches!(self, Self::Piiranha | Self::WikiNeural | Self::Glm) {
                ui.label(muted(tr("Basismodel", "Base model")).size(12.));
            }
            ui.hyperlink_to(title(license, 12., TEAL), url);
            ui.label(muted("·").size(12.));
            ui.hyperlink_to(
                title(tr("Bron  \u{f08e}", "Source  \u{f08e}"), 12., TEAL),
                self.model_card(),
            );
        });
    }

    fn description(self) -> (&'static str, &'static str) {
        match self {
            Self::Piiranha => (
                tr(
                    "Vindt onder meer adressen, geboortedata en rekeningnummers.",
                    "Finds addresses, dates of birth, account numbers and other personal data.",
                ),
                "340 MB",
            ),
            Self::WikiNeural => (
                tr(
                    "Herkent namen van personen en organisaties in de tekst.",
                    "Identifies people and organizations by name in the text.",
                ),
                "180 MB",
            ),
            Self::Small => (
                tr(
                    "Snelle lezer voor Nederlands en Engels.",
                    "Fast reader for Dutch and English.",
                ),
                "21 MB",
            ),
            Self::Glm => (
                tr(
                    "Controleert ook datums en Nederlandse postcodes.",
                    "Also checks dates and Dutch postcodes.",
                ),
                "1.46 GB",
            ),
            Self::Paddle => (
                tr(
                    "Medium voor Nederlands en Engels.",
                    "Medium for Dutch and English.",
                ),
                "77 MB",
            ),
            Self::Lines => (
                tr(
                    "Vindt tekstregels op alle pagina’s. Vereist de handschriftlezer.",
                    "Finds text lines on every page. Requires the handwriting reader.",
                ),
                "10 MB",
            ),
            Self::TrOcr => (
                tr(
                    "Helpt bij Engels lopend schrift. Werkt ook los op een selectie.",
                    "Helps with English cursive. Can also read manual selections on its own.",
                ),
                "68 MB",
            ),
        }
    }
}

pub(super) fn section(
    ui: &mut Ui,
    heading: &str,
    status: &str,
    active: bool,
    body: impl FnOnce(&mut Ui),
) {
    card()
        .corner_radius(10)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 4.;
            ui.horizontal(|ui| {
                ui.label(title(heading, 17., INK));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    Frame::new()
                        .fill(if active { PALE } else { BG })
                        .corner_radius(6)
                        .inner_margin(Margin::symmetric(9, 4))
                        .show(ui, |ui| {
                            ui.label(title(status, 13., if active { TEAL } else { SUB }));
                        });
                });
            });
            body(ui);
        });
}

impl App {
    fn model_row(&mut self, ui: &mut Ui, engine: Engine) {
        let installed = ai::installed(engine);
        let (description, size) = engine.description();
        let restricted = matches!(engine, Engine::Piiranha | Engine::WikiNeural);
        let download = if restricted {
            tr("Downloaden en activeren", "Download and enable").to_owned()
        } else {
            format!("Download  ·  {size}")
        };
        let enabled = match engine {
            Engine::Glm => None,
            Engine::Paddle | Engine::Small => Some(&mut self.cfg.handwriting.paddle),
            Engine::Lines => Some(&mut self.cfg.handwriting.lines),
            Engine::TrOcr => Some(&mut self.cfg.handwriting.trocr),
            Engine::Piiranha => Some(&mut self.cfg.ai),
            Engine::WikiNeural => Some(&mut self.cfg.wiki),
        };
        ui.horizontal(|ui| {
            let width = ui.available_width()
                - if restricted && installed.is_none() {
                    210.
                } else {
                    175.
                };
            ui.allocate_ui_with_layout(vec2(width, 26.), Layout::top_down(Align::Min), |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing.y = 0.;
                let name = title(engine.name(), 15., INK);
                if let Some(enabled) = enabled.filter(|_| installed.is_some()) {
                    ui.checkbox(enabled, name);
                } else {
                    ui.label(name);
                }
                if restricted && installed.is_none() {
                    ui.label(muted(format!("{description}  ·  {size}")));
                } else {
                    ui.label(muted(description));
                }
                engine.license_row(ui);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(model) = installed {
                    if button(ui, tr("Deïnstalleren", "Uninstall"), false).clicked() {
                        self.uninstall = Some(model);
                    }
                } else if button(ui, &download, false).clicked() {
                    let mut job = Job::new(
                        tr("Model downloaden", "Downloading model"),
                        move |progress| {
                            ai::download(engine, |i, n| {
                                let _ = progress(i, n);
                            })?;
                            Ok(Done::Installed(engine))
                        },
                    );
                    job.cancellable = false;
                    self.job = Some(job);
                }
            });
        });
    }

    pub(super) fn model_settings(&mut self, ui: &mut Ui) {
        let available = Self::tesseract_available();
        section(
            ui,
            tr("Gedrukte tekst lezen", "Read printed text"),
            self.printed_status(),
            available,
            |ui| {
                ui.label(muted(self.printed_description()));
                ui.add_enabled(
                    available,
                    Checkbox::new(
                        &mut self.ocr,
                        tr(
                            "Ook gebruiken op pagina’s met een tekstlaag",
                            "Also use on pages with a text layer",
                        ),
                    ),
                );
            },
        );
        let hand = self.cfg.handwriting;
        section(
            ui,
            tr("Handschrift lezen", "Read handwriting"),
            Self::handwriting_status(hand),
            hand.enabled(),
            |ui| {
                ui.horizontal(|ui| {
                    for profile in [Profile::Fast, Profile::Balanced, Profile::HighAccuracy] {
                        if ui
                            .selectable_value(
                                &mut self.cfg.handwriting.profile,
                                profile,
                                profile.name(),
                            )
                            .changed()
                        {
                            self.cfg.handwriting.paddle = ai::installed(profile.reader()).is_some();
                        }
                    }
                });
                let profile = self.cfg.handwriting.profile;
                ui.label(muted(match profile {
                    Profile::Fast => tr(
                        "Sneller scannen met Small. Controleer oranje velden.",
                        "Scan faster with Small. Check orange fields.",
                    ),
                    Profile::Balanced => tr(
                        "Medium voor dagelijks gebruik. Controleer oranje velden.",
                        "Medium for everyday use. Check orange fields.",
                    ),
                    Profile::HighAccuracy => tr(
                        "GLM-OCR leest twijfelgevallen opnieuw. Controleer oranje velden.",
                        "GLM-OCR rereads uncertain fields. Review orange highlights.",
                    ),
                }));
                self.model_row(ui, profile.reader());
                if profile == Profile::HighAccuracy {
                    self.model_row(ui, Engine::Glm);
                    ui.label(
                        muted(tr(
                            "De GGUF-versie vermeldt geen eigen licentie.",
                            "The GGUF conversion lists no separate licence.",
                        ))
                        .size(12.5),
                    );
                    if ai::installed(Engine::Glm).is_none() {
                        ui.colored_label(Color32::from_rgb(157,72,8),tr("Download GLM-OCR voor de tweede lezing. Tot die tijd werkt alleen Medium.","Download GLM-OCR for a second reading. Until then only Medium runs."));
                    }
                }
                ui.separator();
                self.model_row(ui, Engine::Lines);
                if self.cfg.handwriting.lines && !self.cfg.handwriting.paddle {
                    ui.colored_label(
                        Color32::from_rgb(157, 72, 8),
                        tr(
                            "Voor automatisch scannen moet ook de PP-OCRv6-lezer aanstaan.",
                            "Automatic scanning also requires the PP-OCRv6 reader to be on.",
                        ),
                    );
                }
                ui.separator();
                self.model_row(ui, Engine::TrOcr);
            },
        );
        let extra = self.cfg.ai || self.cfg.wiki;
        section(
            ui,
            tr("Persoonsgegevens herkennen", "Detect personal data"),
            if extra {
                tr("Regels + modellen", "Rules + models")
            } else {
                tr("Alleen regels", "Rules only")
            },
            extra,
            |ui| {
                ui.label(muted(tr(
                    "De ingebouwde regels controleren ook zonder modellen alle herkende en getypte tekst.",
                    "Built-in rules check typed and recognized text even when both models are off.",
                )));
                ui.label(muted(tr(
                    "Alleen voor niet-commercieel gebruik. Controleer de voorwaarden vóór je het model downloadt en activeert.",
                    "Noncommercial use only. Check the terms before downloading and enabling a model.",
                )).size(13.));
                self.model_row(ui, Engine::Piiranha);
                ui.separator();
                self.model_row(ui, Engine::WikiNeural);
                ui.add_space(2.);
                ui.label(muted(tr(
                    "De ONNX-versies van Piiranha en WikiNeural vermelden geen aparte licentie.",
                    "The Piiranha and WikiNeural ONNX conversions list no separate licence.",
                )).size(12.5));
            },
        );
        self.storage_section(ui);
        ui.label(muted(tr(
            "Je documenten blijven op dit apparaat. Modeldownloads en handmatige updatecontroles gebruiken internet.",
            "Documents stay on this device. Model downloads and manual update checks use the internet.",
        )));
    }
}
