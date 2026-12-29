mod release;

use crate::{
    i18n::{english, tr},
    style::*,
};
use chrono::{DateTime, Local, NaiveDate};
use eframe::egui::*;
use release::{INSTALLED, Note, Problem, RELEASES, Release};
use std::{
    cmp::Ordering,
    sync::mpsc::{self, Receiver, TryRecvError},
};

struct Checked {
    at: DateTime<Local>,
    result: Result<Release, Problem>,
}

#[derive(Default)]
pub(super) struct Updates {
    pending: Option<Receiver<Checked>>,
    last: Option<Checked>,
    icon: Option<TextureHandle>,
}

impl Updates {
    fn start(
        &mut self,
        ctx: &Context,
        fetch: impl FnOnce() -> Result<Release, Problem> + Send + 'static,
    ) {
        if self.pending.is_some() {
            return;
        }
        let (sender, receiver) = mpsc::channel();
        self.pending = Some(receiver);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = fetch();
            let _ = sender.send(Checked {
                at: Local::now(),
                result,
            });
            ctx.request_repaint();
        });
    }

    fn poll(&mut self) {
        let Some(receiver) = &self.pending else {
            return;
        };
        let checked = match receiver.try_recv() {
            Ok(checked) => checked,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Checked {
                at: Local::now(),
                result: Err(Problem::Connection),
            },
        };
        self.pending = None;
        self.last = Some(checked);
    }

    pub(super) fn show(&mut self, ui: &mut Ui) {
        self.poll();
        let working = self.pending.is_some();
        let icon = self.icon.get_or_insert_with(|| {
            let image = image::load_from_memory(include_bytes!("../assets/redactlocal.png"))
                .expect("bundled RedactLocal icon")
                .thumbnail(108, 108)
                .into_rgba8();
            ui.ctx().load_texture(
                "updates-icon",
                ColorImage::from_rgba_unmultiplied(
                    [image.width() as usize, image.height() as usize],
                    &image,
                ),
                TextureOptions::LINEAR,
            )
        });
        let mut check = false;
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.image((icon.id(), vec2(54., 54.)));
                ui.add_space(3.);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.;
                    ui.label(title("RedactLocal", 21., INK));
                    ui.label(muted(format!(
                        "{}  ·  v{INSTALLED}",
                        tr("Geïnstalleerde versie", "Installed version")
                    )));
                });
                ui.with_layout(Layout::top_down(Align::Max), |ui| {
                    ui.spacing_mut().item_spacing.y = 3.;
                    ui.label(muted(tr("Laatst gecontroleerd", "Last checked")).size(13.));
                    let stamp = self
                        .last
                        .as_ref()
                        .map(|last| {
                            format!(
                                "{}  ·  {}",
                                date(last.at.date_naive()),
                                last.at.format("%H:%M")
                            )
                        })
                        .unwrap_or_else(|| {
                            tr("Nog niet deze sessie", "Not yet this session").to_owned()
                        });
                    ui.label(title(stamp, 14., INK));
                });
            });
            ui.add_space(4.);
            ui.horizontal_wrapped(|ui| {
                check = ui
                    .add_enabled_ui(!working, |ui| {
                        button(
                            ui,
                            if working {
                                tr("Controleren…", "Checking…")
                            } else {
                                tr(
                                    "\u{f021}   Controleren op updates",
                                    "\u{f021}   Check for updates",
                                )
                            },
                            true,
                        )
                    })
                    .inner
                    .clicked();
                if button(
                    ui,
                    tr("\u{f08e}   Releases bekijken", "\u{f08e}   View releases"),
                    false,
                )
                .clicked()
                {
                    ui.ctx().open_url(OpenUrl::new_tab(RELEASES));
                }
            });
        });
        if check {
            self.start(ui.ctx(), release::check);
        }

        if self.pending.is_some() {
            panel(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add(Spinner::new().size(18.).color(TEAL));
                    ui.label(muted(tr(
                        "Nieuwste release ophalen van GitHub…",
                        "Checking GitHub for the latest release…",
                    )));
                });
            });
        } else if let Some(last) = &self.last {
            panel(ui, |ui| match &last.result {
                Ok(release) => show_release(ui, release),
                Err(problem) => show_problem(ui, problem),
            });
        } else {
            ui.label(muted(tr(
                "Controleer of er een nieuwe stabiele versie is en lees hier wat er is veranderd.",
                "Check for the latest stable version and read what’s new here.",
            )));
        }
        ui.horizontal_top(|ui| {
            ui.label(title("\u{f023}", 16., TEAL));
            ui.label(muted(tr(
                "Je controleert zelf op updates via GitHub. Je documenten blijven op dit apparaat.",
                "Update checks contact GitHub only when you request them. Your documents stay on this device.",
            )).size(13.));
        });
    }
}

fn panel(ui: &mut Ui, content: impl FnOnce(&mut Ui)) {
    card()
        .corner_radius(12)
        .inner_margin(Margin::symmetric(16, 14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            content(ui);
        });
}

fn date(d: NaiveDate) -> String {
    d.format(if english() { "%b %-d, %Y" } else { "%d-%m-%Y" })
        .to_string()
}

fn show_problem(ui: &mut Ui, problem: &Problem) {
    let (heading, detail) = match problem {
        Problem::Unavailable => (
            tr("Geen openbare release gevonden", "No public release found"),
            tr(
                "Er is nog geen release of de repository is privé. Open GitHub in je browser om releases te bekijken met je eigen account.",
                "There may be no releases yet, or the repository may be private. View releases in your browser using your GitHub account.",
            ),
        ),
        Problem::NoStableRelease => (
            tr(
                "Geen stabiele release beschikbaar",
                "No stable release available",
            ),
            tr(
                "Testversies worden overgeslagen.",
                "Pre-release versions are excluded.",
            ),
        ),
        Problem::RateLimit => (
            tr("GitHub beperkt de toegang", "GitHub is limiting access"),
            tr(
                "Probeer het later opnieuw of bekijk de releases in je browser.",
                "Try again later or view releases in your browser.",
            ),
        ),
        Problem::MissingCurl => (
            tr(
                "Updatecontrole niet beschikbaar",
                "Update check unavailable",
            ),
            tr(
                "Installeer curl of bekijk de releases in je browser.",
                "Install curl or view releases in your browser.",
            ),
        ),
        Problem::InvalidResponse => (
            tr(
                "Releasegegevens niet leesbaar",
                "Unable to read the release details",
            ),
            tr(
                "Bekijk de release op GitHub voor meer informatie.",
                "View the release on GitHub for more information.",
            ),
        ),
        Problem::Connection => (
            tr("Kan GitHub niet bereiken", "Couldn’t reach GitHub"),
            tr(
                "Controleer je internetverbinding en probeer het opnieuw.",
                "Check your internet connection and try again.",
            ),
        ),
    };
    ui.label(title(
        format!("\u{f05a}   {heading}"),
        17.,
        Color32::from_rgb(157, 72, 8),
    ));
    ui.label(muted(detail));
}

fn show_release(ui: &mut Ui, release: &Release) {
    let (message, color, background) = match release.comparison {
        Ordering::Greater => (
            tr(
                "\u{f0aa}   Update beschikbaar",
                "\u{f0aa}   Update available",
            ),
            Color32::from_rgb(151, 70, 5),
            Color32::from_rgb(255, 242, 217),
        ),
        Ordering::Equal => (
            tr(
                "\u{f058}   Je hebt de nieuwste versie",
                "\u{f058}   You’re up to date",
            ),
            TEAL,
            PALE,
        ),
        Ordering::Less => (
            tr(
                "\u{f121}   Ontwikkelversie",
                "\u{f121}   Development version",
            ),
            Color32::from_rgb(30, 79, 156),
            Color32::from_rgb(229, 239, 255),
        ),
    };
    ui.horizontal_wrapped(|ui| {
        Frame::new()
            .fill(background)
            .corner_radius(7)
            .inner_margin(Margin::symmetric(9, 5))
            .show(ui, |ui| {
                ui.label(title(message, 14., color));
            });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.hyperlink_to(
                title(
                    tr(
                        "Release op GitHub  \u{f08e}",
                        "View release on GitHub  \u{f08e}",
                    ),
                    14.,
                    TEAL,
                ),
                format!("{RELEASES}/tag/{}", release.tag),
            );
        });
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(title(
            format!(
                "{}  {}",
                tr("Nieuwste release", "Latest release"),
                release.tag
            ),
            18.,
            INK,
        ));
        if let Some(d) = release.published {
            ui.label(muted(format!("·  {}", date(d))));
        }
    });
    ui.separator();
    ui.label(title(tr("Wat is er nieuw?", "What’s new"), 16., INK));
    if release.notes.is_empty() {
        ui.label(muted(tr(
            "Bij deze release is geen toelichting gepubliceerd.",
            "No release notes were published for this version.",
        )));
        return;
    }
    ui.spacing_mut().scroll = style::ScrollStyle::solid();
    ui.spacing_mut().scroll.bar_width = 5.;
    ui.visuals_mut().extreme_bg_color = BG;
    ui.visuals_mut().widgets.inactive.bg_fill = SUB;
    ui.visuals_mut().widgets.hovered.bg_fill = TEAL;
    ScrollArea::vertical()
        .id_salt(("release-notes", &release.tag))
        .auto_shrink([false, true])
        // Leave room for the privacy notice below the release card.
        .max_height((ui.available_height() - 30.).max(60.))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 5.;
            for note in &release.notes {
                match note {
                    Note::Heading(text) => {
                        ui.add_space(3.);
                        ui.label(title(text, 15., INK));
                    }
                    Note::Bullet(text) => {
                        ui.horizontal_top(|ui| {
                            ui.label(title("•", 15., TEAL));
                            ui.add(Label::new(text).wrap());
                        });
                    }
                    Note::Paragraph(text) => {
                        ui.add(Label::new(text).wrap());
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_updates_and_browser_links_never_starts_a_check() {
        let ctx = Context::default();
        setup(&ctx);
        let mut updates = Updates::default();
        let mut links = Vec::new();
        let mut click = |updates: &mut Updates, label: &str| {
            crate::click_label(label, |events| {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(675., 815.))),
                    events,
                    ..Default::default()
                };
                let output = ctx.run(input, |ctx| {
                    CentralPanel::default().show(ctx, |ui| updates.show(ui));
                });
                for command in output.platform_output.commands {
                    if let OutputCommand::OpenUrl(url) = command {
                        links.push(url.url);
                    }
                }
                output.shapes
            });
        };
        click(&mut updates, "\u{f08e}   Releases bekijken");
        assert!(updates.last.is_none() && updates.pending.is_none());
        updates.last = Some(Checked {
            at: Local::now(),
            result: Ok(Release {
                tag: "v1.2.3".into(),
                comparison: Ordering::Equal,
                published: None,
                notes: vec![Note::Paragraph("Bug fixes".into())],
            }),
        });
        click(&mut updates, "Release op GitHub  \u{f08e}");
        assert!(updates.pending.is_none());
        assert_eq!(
            links,
            [RELEASES.to_owned(), format!("{RELEASES}/tag/v1.2.3")]
        );
    }

    #[test]
    fn a_second_check_cannot_replace_the_pending_result() {
        let ctx = Context::default();
        let mut updates = Updates::default();
        updates.start(&ctx, || Err(Problem::Unavailable));
        updates.start(&ctx, || Err(Problem::RateLimit));
        let checked = updates
            .pending
            .as_ref()
            .unwrap()
            .recv_timeout(std::time::Duration::from_secs(3))
            .unwrap();
        assert_eq!(checked.result.unwrap_err(), Problem::Unavailable);
    }
}
