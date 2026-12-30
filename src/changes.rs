//! Navigation is deferred until the user discards edits or a copy was actually
//! written. Keep the current review intact while a replacement scan is running.
use super::*;

pub(super) enum Leave {
    New,
    Open(PathBuf),
    Rescan,
    EditWord,
    Close,
}

pub(super) struct Checkpoint {
    marks: Vec<Mark>,
    allowed: String,
    tags: bool,
}

impl App {
    pub(super) fn checkpoint(&mut self, r: &Review) {
        self.clean = Some(Checkpoint {
            marks: r.marks.clone(),
            allowed: self.cfg.allowed.clone(),
            tags: self.tags,
        });
    }

    pub(super) fn changed(&self, r: &Review) -> bool {
        self.clean.as_ref().is_some_and(|c| {
            c.tags != self.tags || c.allowed != self.cfg.allowed || c.marks != r.marks
        }) || self.edit.as_ref().is_some_and(|edit| edit.modified(r))
    }

    pub(super) fn open(&mut self, path: PathBuf) {
        if self.rev.as_ref().is_some_and(|r| self.changed(r)) {
            self.leave = Some(Leave::Open(path));
        } else {
            self.open_now(path)
        }
    }

    pub(super) fn rescan(&mut self) {
        if self.rev.as_ref().is_some_and(|r| self.changed(r)) {
            self.leave = Some(Leave::Rescan);
        } else {
            self.rescan_now()
        }
    }

    fn rescan_now(&mut self) {
        // Word text may have been edited after import. Keep those changes on rescan.
        let path = self.file.clone().filter(|_| self.word_draft.is_none());
        self.scan(path);
    }

    pub(super) fn guard_close(&mut self, ctx: &Context) {
        if self.closing || !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.rev.as_ref().is_some_and(|r| self.changed(r)) || self.after_export.is_some() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.job.is_none() && self.after_export.is_none() {
                self.leave = Some(Leave::Close);
            }
        }
    }

    fn proceed(&mut self, ctx: &Context, leave: Leave) {
        match leave {
            Leave::New => self.clear(),
            Leave::Open(path) => self.open_now(path),
            Leave::Rescan => self.rescan_now(),
            Leave::EditWord => {
                if let Some(review) = self.rev.as_ref() {
                    let text = review.word_original_text();
                    self.rev = None;
                    self.clean = None;
                    self.word_draft = self.file.clone();
                    self.text = text;
                    self.typing = true;
                }
            }
            Leave::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }

    pub(super) fn exported(&mut self, ctx: &Context, path: PathBuf) {
        if let Some(review) = self.rev.take() {
            self.checkpoint(&review);
            self.rev = Some(review);
        }
        if let Some(next) = self.after_export.take() {
            self.proceed(ctx, next);
        } else {
            self.saved = Some(path);
        }
    }

    pub(super) fn confirm_leave(&mut self, ctx: &Context) {
        let Some(next) = self.leave.as_ref() else {
            return;
        };
        let draft = self
            .edit
            .as_ref()
            .is_some_and(|edit| self.rev.as_ref().is_some_and(|r| edit.modified(r)));
        let editing_word = matches!(next, Leave::EditWord);
        let copy_only = self
            .rev
            .as_ref()
            .is_some_and(|r| r.source.export_extension().is_none());
        let dialog=Modal::new(Id::new("discard-work")).frame(card()).show(ctx,|ui|{
            ui.set_width(490.);
            ui.horizontal(|ui|{
                ui.label(title("\u{f071}",19.,Color32::from_rgb(180,92,18)));
                ui.label(title(if editing_word {
                    tr("Overschakelen naar tekst?", "Switch to text only?")
                } else { tr("Niet-opgeslagen wijzigingen","Unsaved changes") },21.,INK));
            });
            ui.add_space(6.);
            ui.label(match next {
                Leave::EditWord=>tr("Je gaat verder met de oorspronkelijke tekst zonder opmaak, afbeeldingen of markeringen. Na het scannen kun je de afgeschermde tekst alleen kopiëren.", "Continue with the original text without layout, images or highlights. After rescanning, you can only copy the redacted text."),
                Leave::Rescan if copy_only=>tr("Opnieuw scannen vervangt je markeringen en correcties.", "Rescanning replaces your highlights and corrections."),
                Leave::Rescan=>tr("Opnieuw scannen vervangt je markeringen en correcties. Wil je eerst de huidige versie exporteren?","Rescanning replaces your highlights and corrections. Export the current version first?"),
                Leave::Close=>tr("Als je RedactLocal afsluit, gaan je laatste wijzigingen verloren.","Closing RedactLocal will discard your latest changes."),
                Leave::Open(_)=>tr("Als je een ander document opent, gaan je laatste wijzigingen verloren.","Opening another document will discard your latest changes."),
                Leave::New=>tr("Als je teruggaat naar het startscherm, gaan je laatste wijzigingen verloren.","Returning to the home screen will discard your latest changes."),
            });
            ui.label(muted(if copy_only {
                tr("Ga terug om de afgeschermde tekst te kopiëren.", "Go back to copy the redacted text.")
            } else if draft {
                tr("Rond de open bewerking eerst af om deze mee te nemen in de export.","Finish the current edit before exporting to include it in the copy.")
            } else {
                tr("Een export bewaart een afgeschermde kopie. Je kunt de markeringen daarin niet meer bewerken.","Export saves a redacted copy. Its highlights can no longer be edited.")
            }));
            ui.add_space(10.);
            ui.horizontal_wrapped(|ui|{
                let cancel=button(ui,if draft {tr("Verder bewerken","Continue editing")} else {tr("Annuleren","Cancel")},false).clicked();
                let discard=destructive_button(ui,if editing_word {
                    tr("Naar teksteditor", "Switch to text editor")
                } else {tr("Wijzigingen verwerpen","Discard changes")}).clicked();
                let export=!copy_only && !draft && button(ui,tr("Eerst exporteren","Export first"),true).clicked();
                (cancel,discard,export)
            }).inner
        });
        let (cancel, discard, export) = dialog.inner;
        if cancel || dialog.should_close() {
            self.leave = None;
        } else if discard {
            let action = self.leave.take().unwrap();
            self.proceed(ctx, action);
        } else if export && let Some(review) = self.rev.take() {
            self.after_export = self.leave.take();
            self.request_export(ctx, &review);
            self.rev = Some(review);
        }
    }

    pub(super) fn request_export(&mut self, ctx: &Context, r: &Review) {
        if r.pages.iter().any(|p| p.warning.is_some()) || !r.marks.iter().any(|m| m.on) {
            ctx.data_mut(|d| d.insert_temp(Id::new("confirm"), true));
        } else {
            self.save(r);
        }
    }

    pub(super) fn scanned(&mut self, r: Review) {
        let replacing = self.replacement.take();
        let fallback = replacing.is_some() || self.word_draft.is_none();
        let file = replacing.clone().or_else(|| self.file.clone());
        let tags = if self.rev.is_some() && replacing.is_none() {
            self.tags
        } else {
            file.is_none()
        };
        let settings = self.cfg.clone();
        let text = std::mem::take(&mut self.text);
        self.clear();
        if replacing.is_none() {
            self.cfg = settings;
        }
        self.file = file;
        if let Source::WordText(content) = &r.source {
            if fallback {
                self.error = tr(
                    "De Word-opmaak kon niet worden geladen. Alleen de uitgelezen tekst is gescand. Afbeeldingen ontbreken. Je kunt de afgeschermde tekst kopiëren.",
                    "Could not load the Word layout. Only the extracted text was scanned. Images are omitted. You can copy the redacted text."
                ).into();
            }
            self.word_draft = self.file.clone();
            self.text = content.clone();
            self.typing = true;
        } else if self.file.is_none() {
            self.text = text;
            self.typing = true;
        }
        self.tags = tags;
        self.checkpoint(&r);
        self.rev = Some(r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn review() -> Result<Review> {
        Review::analyze(
            Source::Text("mail test@example.org".into()),
            &Settings::default(),
            false,
            |_, _| Ok(()),
        )
    }

    #[test]
    fn only_actual_edits_need_a_prompt() -> Result<()> {
        let ctx = Context::default();
        let mut app = App::default();
        let mut r = review()?;
        app.checkpoint(&r);
        app.zoom = 1.5;
        app.query = "mail".into();
        app.selected = Some(0);
        app.edit = document::TextSelection::new(&r, 0);
        assert!(!app.changed(&r));
        app.edit.as_mut().unwrap().kind = "PERSON";
        assert!(app.changed(&r));
        app.edit = None;
        app.snapshot(&r);
        r.marks[0].on = false;
        assert!(app.changed(&r));
        app.history(&mut r, true);
        assert!(!app.changed(&r));
        app.history(&mut r, false);
        assert!(app.changed(&r));
        app.rev = Some(r);
        app.exported(&ctx, "copy.txt".into());
        let mut r = app.rev.take().unwrap();
        assert!(!app.changed(&r));
        app.history(&mut r, true);
        assert!(app.changed(&r));
        app.history(&mut r, false);
        assert!(!app.changed(&r));
        app.tags = !app.tags;
        assert!(app.changed(&r));
        Ok(())
    }

    fn edited() -> Result<App> {
        let mut app = App::default();
        app.scanned(review()?);
        app.rev.as_mut().unwrap().marks[0].on = false;
        Ok(app)
    }

    fn confirm(ctx: &Context, app: &mut App, label: &str) {
        crate::click_label(label, |events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1050., 800.))),
                    events,
                    ..Default::default()
                },
                |ctx| app.confirm_leave(ctx),
            )
            .shapes
        })
    }

    #[test]
    fn cancel_new_open_rescan_and_native_close() -> Result<()> {
        let ctx = Context::default();
        style::setup(&ctx);
        let mut app = edited()?;
        crate::click_label("\u{f060}   Nieuw", |events| {
            ctx.run(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1210., 815.))),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    let mut r = app.rev.take().unwrap();
                    assert!(app.workspace(ctx, &mut r, false));
                    app.rev = Some(r);
                },
            )
            .shapes
        });
        assert!(matches!(app.leave, Some(Leave::New)));
        confirm(&ctx, &mut app, "Annuleren");
        assert!(app.leave.is_none() && !app.rev.as_ref().unwrap().marks[0].on);
        app.open("other.pdf".into());
        assert!(matches!(app.leave.take(), Some(Leave::Open(_))));
        app.rescan();
        assert!(matches!(app.leave.take(), Some(Leave::Rescan)));
        assert!(app.job.is_none());
        let mut input = RawInput::default();
        input
            .viewports
            .get_mut(&ViewportId::ROOT)
            .unwrap()
            .events
            .push(ViewportEvent::Close);
        let output = ctx.run(input, |ctx| app.guard_close(ctx));
        assert!(
            output.viewport_output[&ViewportId::ROOT]
                .commands
                .contains(&ViewportCommand::CancelClose)
        );
        assert!(matches!(app.leave, Some(Leave::Close)));
        confirm(&ctx, &mut app, "Wijzigingen verwerpen");
        assert!(app.closing);
        Ok(())
    }

    #[test]
    fn failed_replacement_and_cancelled_export_keep_edits() -> Result<()> {
        let mut app = edited()?;
        let ctx = Context::default();
        let tmp = tempfile::tempdir()?;
        app.proceed(&ctx, Leave::Open(tmp.path().join("missing.pdf")));
        assert!(app.rev.is_some());
        for _ in 0..100 {
            app.poll_job(&ctx);
            if app.job.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!app.error.is_empty() && app.replacement.is_none());
        app.error.clear();
        assert!(app.file.is_none() && app.changed(app.rev.as_ref().unwrap()));
        for cancel in [true, false] {
            app.after_export = Some(Leave::New);
            let (tx, rx) = mpsc::channel();
            let mut job = Job::new("Export", |_| anyhow::bail!("unused"));
            job.rx = rx;
            if cancel {
                job.cancel.store(true, Ordering::Relaxed);
                tx.send(Ok(Done::Saved("unused".into()))).unwrap();
            } else {
                tx.send(Err(anyhow::anyhow!("Write failed"))).unwrap();
            }
            app.job = Some(job);
            app.poll_job(&ctx);
            assert!(app.after_export.is_none() && app.changed(app.rev.as_ref().unwrap()));
        }
        app.after_export = Some(Leave::New);
        app.exported(&ctx, "copy.txt".into());
        assert!(app.rev.is_none());
        Ok(())
    }
}
