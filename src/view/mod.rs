//! Native wizard. It never enumerates devices or writes settings.
mod chrome;
mod pages;
use bd_gui::ui::{
    App, AppContext, AsyncApp, Context, Entity, Focusable, KeyDownEvent, KeyUpEvent, Keystroke,
    PlatformInput, Window, WindowHandle,
};
use bd_gui::{DesktopTheme, TextField};
use bd_installer::{
    fixture::{self, Receipt},
    plan::{Draft, KEYMAPS, Mode, Plan, TIMEZONES},
};
use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

const CONFIRMATION: &str = "CREATE VIRTUAL IMAGE";
#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Target,
    Configuration,
    Review,
    Result,
}
struct Wizard {
    page: Page,
    mode: Mode,
    destination: Entity<TextField>,
    username: Entity<TextField>,
    timezone: usize,
    keymap: usize,
    confirmation: Entity<TextField>,
    reviewed: Option<(Plan, String)>,
    busy: bool,
    status: String,
    receipt: Option<Receipt>,
}

impl Wizard {
    fn new(cx: &mut Context<Self>) -> Self {
        let field = |cx: &mut Context<Self>,
                     label: &'static str,
                     hint: &'static str,
                     text: &'static str| {
            cx.new(|cx| TextField::new(label, hint, text, 256, cx).expect("valid fixture input"))
        };
        let destination = field(
            cx,
            "New output directory",
            "/tmp/vesper-installer-NAME",
            "/tmp/vesper-installer-preview",
        );
        let username = field(cx, "Proposed username", "lowercase username", "vesper");
        let confirmation = field(cx, "Confirm virtual image creation", CONFIRMATION, "");
        for f in [&destination, &username, &confirmation] {
            cx.observe(f, |_, _, cx| cx.notify()).detach();
        }
        Self {
            page: Page::Target,
            mode: Mode::FullDisk,
            destination,
            username,
            timezone: 0,
            keymap: 0,
            confirmation,
            reviewed: None,
            busy: false,
            status: "Development preview. No devices have been opened.".into(),
            receipt: None,
        }
    }
    fn draft(&self, cx: &App) -> Draft {
        Draft {
            mode: self.mode,
            destination: PathBuf::from(self.destination.read(cx).text()),
            timezone: TIMEZONES[self.timezone].into(),
            keymap: KEYMAPS[self.keymap].into(),
            username: self.username.read(cx).text().into(),
        }
    }
    fn review(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.receipt = None;
        match Plan::from_draft(&self.draft(cx)).and_then(|p| Ok((p.clone(), p.digest()?))) {
            Ok(reviewed) => {
                self.reviewed = Some(reviewed);
                self.page = Page::Review;
                self.confirmation.update(cx, |f, cx| {
                    let _ = f.set_text("", cx);
                });
                self.status = "Plan reviewed. Nothing has been written.".into();
            }
            Err(e) => self.status = e,
        }
        cx.notify();
    }
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.reviewed = None;
        self.page = Page::Configuration;
        self.confirmation.update(cx, |f, cx| {
            let _ = f.set_text("", cx);
        });
        self.status = "Review cancelled. Nothing has been written.".into();
        cx.notify();
    }
    fn can_apply(&self, cx: &App) -> bool {
        !self.busy
            && self.page == Page::Review
            && self.confirmation.read(cx).text() == CONFIRMATION
            && self.reviewed.as_ref().is_some_and(|(plan, digest)| {
                plan.confirm(digest).is_ok()
                    && Plan::from_draft(&self.draft(cx)).as_ref() == Ok(plan)
            })
    }
    fn apply(&mut self, cx: &mut Context<Self>) {
        if !self.can_apply(cx) {
            self.status = "Plan is stale, unconfirmed, or not executable. Review again.".into();
            cx.notify();
            return;
        }
        let Some((plan, digest)) = self.reviewed.clone() else {
            return;
        };
        self.busy = true;
        self.status =
            "Creating and verifying new temporary image. No physical device is open.".into();
        cx.notify();
        cx.spawn(async move|weak,cx|{
            let result=cx.background_executor().spawn(async move{fixture::apply(&plan,&digest)}).await;
            let _=weak.update(cx,|v,cx|{
                v.busy=false;
                v.page=Page::Result;
                match result{
                    Ok(receipt)=>{v.receipt=Some(receipt);v.status="Verified virtual image created. It is NOT bootable and no OS was installed.".into();}
                    Err(e)=>{v.status=format!("Fixture refused or interrupted: {e}. No physical device was touched; any new partial directory is left for inspection.");}
                }
                cx.notify();
            });
        }).detach();
    }
}
pub fn run(headless: bool) {
    let app = if headless {
        bd_gui::headless_application()
    } else {
        bd_gui::application()
    };
    let passed = Rc::new(Cell::new(false));
    let finish = passed.clone();
    app.run(move |cx: &mut App| {
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        // Explicit local theme, no theme-store watcher or writes from installer.
        bd_gui::start_theme_sync_with_preview(cx, Some(DesktopTheme::Vesper));
        let spec = bd_gui::AppWindowSpec::standard("org.babydragon.installer").expect("valid ID");
        let opening = cx.open_window(spec.options(cx, None), |w, cx| {
            w.set_window_title("Vesper Linux Installer · Development");
            cx.new(Wizard::new)
        });
        cx.spawn(async move |cx| {
            let handle = opening.await.expect("installer window");
            cx.update(|cx| cx.activate(true));
            if headless {
                private_flow(handle, cx).await;
                finish.set(true);
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    if headless && !passed.get() {
        std::process::exit(1);
    }
}
fn press(w: &mut Window, app: &mut App, key: &'static str) {
    let stroke = Keystroke::parse(key).expect("valid fixture key");
    w.dispatch_event(
        PlatformInput::KeyDown(KeyDownEvent {
            keystroke: stroke.clone(),
            is_held: false,
            prefer_character_input: false,
        }),
        app,
    );
    w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke: stroke }), app);
    w.draw(app).clear(app);
}
async fn private_flow(handle: WindowHandle<Wizard>, cx: &mut AsyncApp) {
    let destination = format!("/tmp/vesper-installer-gui-{}", std::process::id());
    let execute = std::env::var("BD_INSTALLER_CHECK").as_deref() == Ok("private");
    cx.update(|app| {
        app.update_window(handle.into(), |root, w, app| {
            let view = root.downcast::<Wizard>().unwrap();
            w.draw(app).clear(app);
            // Real keyboard events navigate the actual controls and invoke their
            // click handlers. Explicit focus on the field removes window-manager
            // variability from the deterministic headless fixture.
            let destination_field = view.read(app).destination.clone();
            w.focus(&destination_field.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "shift-tab");
            press(w, app, "enter");
            assert!(
                view.read(app).mode == Mode::Sibling,
                "Sibling button was not activated"
            );
            w.focus(&destination_field.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "enter");
            assert!(view.read(app).page == Page::Configuration);
            let user = view.read(app).username.clone();
            w.focus(&user.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "tab");
            press(w, app, "enter");
            assert!(view.read(app).page == Page::Review);
            assert_eq!(
                view.read(app).reviewed.as_ref().unwrap().0.subvolumes[1].name,
                "@vesper-home"
            );
            assert!(!view.read(app).can_apply(app));
            view.update(app, |v, cx| v.cancel(cx));
            assert!(view.read(app).reviewed.is_none());
            // Return to mode selection; select full disk with real keyboard
            // navigation, and fill the private fixture directory.
            w.draw(app).clear(app);
            w.focus(&user.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "enter");
            assert!(view.read(app).page == Page::Target);
            destination_field.update(app, |f, cx| f.set_text(&destination, cx).unwrap());
            w.draw(app).clear(app);
            w.focus(&destination_field.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "shift-tab");
            press(w, app, "shift-tab");
            press(w, app, "enter");
            assert!(view.read(app).mode == Mode::FullDisk);
            w.focus(&destination_field.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "enter");
            w.focus(&user.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "tab");
            press(w, app, "enter");
            assert!(view.read(app).page == Page::Review);
            assert!(!view.read(app).can_apply(app));
            let confirmation = view.read(app).confirmation.clone();
            confirmation.update(app, |f, cx| f.set_text(CONFIRMATION, cx).unwrap());
            assert!(view.read(app).can_apply(app));
            user.update(app, |f, cx| f.set_text("changed", cx).unwrap());
            assert!(!view.read(app).can_apply(app));
            w.draw(app).clear(app);
            w.focus(&confirmation.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "enter");
            assert!(view.read(app).page == Page::Configuration);
            assert!(!std::path::Path::new(&destination).exists());
            w.focus(&user.read(app).focus_handle(app), app);
            w.draw(app).clear(app);
            press(w, app, "tab");
            press(w, app, "tab");
            press(w, app, "enter");
            assert!(view.read(app).page == Page::Review);
            confirmation.update(app, |f, cx| f.set_text(CONFIRMATION, cx).unwrap());
            assert!(view.read(app).can_apply(app));
            w.draw(app).clear(app);
            if execute {
                w.focus(&confirmation.read(app).focus_handle(app), app);
                w.draw(app).clear(app);
                press(w, app, "tab");
                press(w, app, "tab");
                press(w, app, "enter");
                assert!(
                    view.read(app).busy,
                    "Confirmed image button was not activated"
                );
            }
        })
    })
    .unwrap();
    if execute {
        for _ in 0..900 {
            if !handle.update(cx, |v, _, _| v.busy).unwrap() {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
        }
        handle
            .update(cx, |v, _, _| {
                assert!(!v.busy, "fixture timed out");
                let receipt = v.receipt.as_ref().unwrap_or_else(|| panic!("{}", v.status));
                assert!(!receipt.bootable);
                assert!(receipt.image.is_file());
                assert!(receipt.image.starts_with(&destination));
            })
            .unwrap();
        println!(
            "PASS actual GPUI keyboard selection, review, cancel, stale refusal and explicit confirmed regular-file creation"
        );
    } else {
        assert!(!std::path::Path::new(&destination).exists());
        println!(
            "PASS actual GPUI keyboard selection, review, cancel and stale refusal; no image created"
        );
    }
}
