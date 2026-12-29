//! Optional cleanup runs in the app, with the same manifest as Settings.
//! No command-line option authorizes deletion without an interactive choice.
use crate::{
    ai::storage::{self, Inventory},
    i18n::tr,
};
use anyhow::Result;

#[derive(Default, Clone, Copy)]
struct Choice {
    models: bool,
    settings: bool,
}

fn cleanup(inventory: &Inventory, choice: Choice) -> Result<()> {
    if choice.models {
        inventory.remove(|_, _| {})?;
    }
    if choice.settings {
        storage::reset_settings()?;
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn ask(
    input: &mut impl std::io::BufRead,
    output: &mut impl std::io::Write,
    question: &str,
) -> Result<bool> {
    loop {
        write!(output, "{question} {} ", tr("[j/N]", "[y/N]"))?;
        output.flush()?;
        let mut line = String::new();
        anyhow::ensure!(
            input.read_line(&mut line)? > 0,
            tr("Geannuleerd", "Cancelled")
        );
        match line.trim().to_ascii_lowercase().as_str() {
            "y" | "yes" | "j" | "ja" => return Ok(true),
            "n" | "no" | "nee" | "" => return Ok(false),
            _ => {}
        }
    }
}

#[cfg(target_os = "linux")]
fn terminal(input: &mut impl std::io::BufRead, output: &mut impl std::io::Write) -> Result<()> {
    let inventory = Inventory::scan()?;
    let settings = storage::has_settings()?;
    if inventory.empty() && !settings {
        return Ok(());
    }
    writeln!(
        output,
        "{}",
        tr("RedactLocal verwijderen", "Uninstall RedactLocal")
    )?;
    writeln!(
        output,
        "{}",
        tr(
            "Bewaarde modellen kun je na herinstallatie opnieuw gebruiken.",
            "You can reuse any models you keep after reinstalling."
        )
    )?;
    let mut choice = Choice::default();
    if !inventory.empty() {
        writeln!(
            output,
            "{}  ·  {}",
            inventory.summary(),
            inventory.root.display()
        )?;
        choice.models = ask(
            input,
            output,
            tr(
                "Gedownloade AI- en OCR-modellen verwijderen?",
                "Remove downloaded AI and OCR models?",
            ),
        )?;
    }
    if settings {
        choice.settings = ask(
            input,
            output,
            tr(
                "Persoonlijke instellingen verwijderen?",
                "Remove personal settings?",
            ),
        )?;
    }
    anyhow::ensure!(
        ask(
            input,
            output,
            tr("Doorgaan met verwijderen?", "Proceed with uninstall?")
        )?,
        tr("Geannuleerd", "Cancelled")
    );
    cleanup(&inventory, choice)
}

#[cfg(target_os = "linux")]
pub fn prompt() -> i32 {
    use std::io::{self, IsTerminal};
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return 0;
    }
    match terminal(&mut io::stdin().lock(), &mut io::stdout().lock()) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("RedactLocal · {e:#}");
            1
        }
    }
}

// Exercise the Windows dialog in Linux unit tests as well.
#[cfg(any(windows, test))]
mod dialog {
    use super::*;
    use crate::style::*;
    use eframe::egui::*;

    #[derive(Default)]
    pub(super) struct Options {
        pub choice: Choice,
        pub has_settings: bool,
    }
    impl Options {
        pub fn show(&mut self, ui: &mut Ui, inventory: &Inventory) -> Option<bool> {
            ui.label(title(
                tr("RedactLocal verwijderen", "Uninstall RedactLocal"),
                22.,
                INK,
            ));
            ui.label(tr("De app wordt verwijderd. Kies wat je daarnaast wilt wissen voor je eigen account.",
                "The app is being uninstalled. Choose which additional data to remove for your account."));
            ui.add_space(5.);
            if !inventory.empty() {
                ui.checkbox(
                    &mut self.choice.models,
                    tr(
                        "Gedownloade AI- en OCR-modellen verwijderen",
                        "Remove downloaded AI and OCR models",
                    ),
                );
                ui.label(title(inventory.summary(), 16., TEAL));
                ui.label(muted(inventory.root.display().to_string()));
                ui.label(muted(tr(
                    "Bewaarde modellen zijn na herinstallatie weer beschikbaar.",
                    "Models you keep will be available after reinstalling.",
                )));
            }
            if self.has_settings {
                ui.checkbox(
                    &mut self.choice.settings,
                    tr(
                        "Persoonlijke instellingen verwijderen",
                        "Remove personal settings",
                    ),
                );
            }
            ui.add_space(8.);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if button(ui, tr("Alles behouden", "Keep all"), true).clicked() {
                    return Some(false);
                }
                if ui
                    .add_enabled_ui(self.choice.models || self.choice.settings, |ui| {
                        destructive_button(ui, tr("Selectie verwijderen", "Remove selected"))
                    })
                    .inner
                    .clicked()
                {
                    return Some(true);
                }
                None
            })
            .inner
        }
    }

    pub(super) fn run() -> Result<()> {
        let inventory = Inventory::scan()?;
        let has_settings = storage::has_settings()?;
        if inventory.empty() && !has_settings {
            return Ok(());
        }
        let mut options = Options {
            has_settings,
            ..Default::default()
        };
        let (tx, selected) = std::sync::mpsc::channel();
        let preview = inventory.clone();
        eframe::run_simple_native(
            "RedactLocal",
            eframe::NativeOptions {
                viewport: ViewportBuilder::default()
                    .with_inner_size([540., 390.])
                    .with_min_inner_size([460., 350.]),
                centered: true,
                ..Default::default()
            },
            move |ctx, _| {
                if ctx.cumulative_frame_nr() == 0 {
                    setup(ctx);
                    ctx.request_repaint();
                    return;
                }
                CentralPanel::default().frame(card()).show(ctx, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        if let Some(remove) = options.show(ui, &preview) {
                            if remove {
                                let _ = tx.send(options.choice);
                            }
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                        }
                    });
                });
            },
        )
        .map_err(|e| anyhow::anyhow!("{e}"))?;
        if let Ok(choice) = selected.try_recv() {
            cleanup(&inventory, choice)?;
        }
        Ok(())
    }
}

#[cfg(windows)]
pub fn prompt() -> i32 {
    if let Err(e) = dialog::run() {
        rfd::MessageDialog::new()
            .set_title("RedactLocal")
            .set_description(format!(
                "{}\n{e:#}",
                tr(
                    "Opruimen niet voltooid. De app wordt wel verwijderd.",
                    "Cleanup incomplete. The app will still be uninstalled."
                )
            ))
            .set_level(rfd::MessageLevel::Warning)
            .show();
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{App, ai, click_label, i18n, style::setup};
    use eframe::egui::*;
    use std::{fs, process::Command};

    #[test]
    fn cleanup_choices() -> Result<()> {
        // Use a separate process to isolate both preferences and the GUI language.
        let Some(root) = std::env::var_os("REDACTLOCAL_CLEANUP_TEST") else {
            let tmp = tempfile::tempdir()?;
            let status = Command::new(std::env::current_exe()?)
                .args(["--exact", "uninstall::tests::cleanup_choices"])
                .env("REDACTLOCAL_CLEANUP_TEST", tmp.path())
                .env("XDG_CONFIG_HOME", tmp.path().join("config"))
                .env("REDACTLOCAL_CACHE", tmp.path().join("cache"))
                .env_remove("REDACTLOCAL_BUNDLED_CACHE")
                .status()?;
            assert!(status.success());
            return Ok(());
        };
        let root = std::path::PathBuf::from(root);
        let config = crate::config_dir()?;
        assert_eq!(config, root.join("config/redactlocal"));
        assert_eq!(ai::cache(), root.join("cache"));
        i18n::choose(false)?;
        ai::save_model_choices(
            false,
            false,
            ai::Handwriting {
                profile: ai::Profile::Fast,
                ..Default::default()
            },
        )?;
        let document = config.join("notes.txt");
        fs::write(&document, "keep")?;
        let model = ai::cache().join("ppocrv6-det/inference.onnx");
        fs::create_dir_all(model.parent().unwrap())?;
        fs::write(&model, "unknown")?;
        let inventory = Inventory::scan()?;
        assert_eq!(inventory.count, 1);
        assert!(storage::has_settings()?);
        cleanup(&inventory, Choice::default())?;
        assert!(storage::has_settings()?);
        let _native_window: fn() -> Result<()> = dialog::run;
        let mut options = dialog::Options {
            has_settings: true,
            ..Default::default()
        };
        let ctx = Context::default();
        setup(&ctx);
        let click = |options: &mut dialog::Options, label| {
            let mut outcome = None;
            click_label(label, |events| {
                ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(540., 390.))),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default()
                            .frame(crate::style::card())
                            .show(ctx, |ui| {
                                outcome = options.show(ui, &inventory);
                            });
                    },
                )
                .shapes
            });
            outcome
        };
        assert_eq!(click(&mut options, "Selectie verwijderen"), None);
        assert!(!options.choice.models && !options.choice.settings);
        click(&mut options, "Gedownloade AI- en OCR-modellen verwijderen");
        assert!(options.choice.models && !options.choice.settings);
        assert_eq!(click(&mut options, "Alles behouden"), Some(false));
        assert_eq!(click(&mut options, "Selectie verwijderen"), Some(true));
        assert!(
            cleanup(
                &inventory,
                Choice {
                    models: true,
                    settings: true
                }
            )
            .is_err()
        );
        assert!(storage::has_settings()?);
        #[cfg(target_os = "linux")]
        {
            assert!(terminal(&mut &b"j\nj\nn\n"[..], &mut vec![]).is_err());
            assert!(terminal(&mut &b"\n\n"[..], &mut vec![]).is_err());
            terminal(&mut &b"\n\nj\n"[..], &mut vec![])?;
            assert!(storage::has_settings()?);
        }
        let mut app = App::with_preferences();
        app.settings = true;
        app.cfg.custom = "redact".into();
        app.cfg.allowed = "visible".into();
        app.cfg.off.insert("name".into());
        app.ocr = true;
        let ctx = Context::default();
        setup(&ctx);
        let frame = |app: &mut App, events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1210., 815.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.preferences(ctx),
            )
            .shapes
        };
        // The centered settings window sizes the scrolling grid before the footer.
        for _ in 0..5 {
            frame(&mut app, vec![]);
        }
        let click = |app: &mut App, label| click_label(label, |events| frame(app, events));
        click(&mut app, "Instellingen herstellen");
        click(&mut app, "Annuleren");
        assert!(storage::has_settings()?);
        assert_eq!(app.cfg.handwriting.profile, ai::Profile::Fast);
        click(&mut app, "Instellingen herstellen");
        click(&mut app, "Herstellen");
        assert!(!storage::has_settings()?);
        assert!(i18n::english());
        assert!(app.cfg.off.is_empty() && !app.ocr);
        assert_eq!(app.cfg.handwriting, ai::Handwriting::default());
        assert_eq!(app.cfg.allowed, "visible");
        assert_eq!(app.cfg.custom, "redact");
        let ctx = Context::default();
        setup(&ctx);
        let click = |app: &mut App, label| {
            click_label(label, |events| {
                ctx.run(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900., 650.))),
                        events,
                        ..Default::default()
                    },
                    |ctx| {
                        CentralPanel::default().show(ctx, |ui| app.storage_section(ui));
                        app.confirm_storage(ctx);
                    },
                )
                .shapes
            })
        };
        click(&mut app, "Remove all models");
        click(&mut app, "Cancel");
        assert!(app.job.is_none() && app.storage_action.is_none());
        click(&mut app, "Remove all models");
        click(&mut app, "Remove all");
        let done = app
            .job
            .take()
            .unwrap()
            .rx
            .recv_timeout(std::time::Duration::from_secs(10))??;
        let crate::Done::RemovedModels(result) = done else {
            panic!("expected model cleanup")
        };
        assert!(result.is_err());
        app.removed_models(result);
        assert!(
            app.settings && app.settings_tab == crate::SettingsTab::Models && !app.error.is_empty()
        );
        assert!(!storage::has_settings()?);
        assert_eq!(fs::read_to_string(document)?, "keep");
        assert_eq!(fs::read_to_string(model)?, "unknown");
        fs::write(config.join("language"), "nl")?;
        fs::write(config.join("models"), "unrelated text")?;
        assert!(storage::reset_settings().is_err());
        assert_eq!(fs::read_to_string(config.join("language"))?, "nl");
        assert_eq!(fs::read_to_string(config.join("models"))?, "unrelated text");
        Ok(())
    }
}
