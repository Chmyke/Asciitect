//! The Asciitect desktop editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use asciitect_app::failure;
    // A release build has no console: a window that cannot open, or dies, is told in a box.
    // The two variables let the end-to-end test provoke that and read the message (see `failure`).
    let test_crash =
        failure::TestCrash::parse(std::env::var("ASCIITECT_TEST_CRASH").ok().as_deref());
    let report = std::env::var_os("ASCIITECT_TEST_REPORT").map(std::path::PathBuf::from);
    match failure::supervise(|created| run(created, test_crash)) {
        None => std::process::ExitCode::SUCCESS,
        Some(message) => {
            match report {
                Some(path) => failure::write_report(&message, &path),
                None => failure::announce(&message),
            }
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn run(
    created: &asciitect_app::failure::AppCreated,
    test_crash: Option<asciitect_app::failure::TestCrash>,
) -> eframe::Result {
    use asciitect_app::failure::{PanicsAtFirstFrame, TestCrash};
    use asciitect_app::preferences::{self, DEFAULT_WINDOW_SIZE};
    let file = preferences::file();
    let prefs = file.as_deref().map(preferences::load).unwrap_or_default();
    let placement = prefs.window;
    let document = asciitect_app::startup::document(
        std::env::args_os().skip(1),
        &std::env::current_dir().unwrap_or_default(),
    );
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Asciitect")
        .with_icon(std::sync::Arc::new(eframe::egui::IconData {
            rgba: asciitect_app::icon::rgba(256),
            width: 256,
            height: 256,
        }))
        .with_inner_size(placement.map_or(DEFAULT_WINDOW_SIZE, |placement| placement.size))
        .with_min_inner_size(asciitect_app::layout::MIN_WINDOW);
    // The position is recorded but not restored: a screen unplugged since would leave the
    // window out of sight with no visible way back, so the system places it.
    if let Some(placement) = placement {
        viewport = viewport.with_maximized(placement.maximized);
    }
    if test_crash.is_some() {
        // The test needs no window to look at.
        viewport = viewport.with_visible(false);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Asciitect",
        options,
        Box::new({
            let created = created.clone();
            move |cc| {
                if test_crash == Some(TestCrash::Start) {
                    panic!("ASCIITECT_TEST_CRASH=start");
                }
                asciitect_app::theme::apply(&cc.egui_ctx);
                let mut app = asciitect_app::App::new();
                // Before the preferences, which tell the picker the folder of the last run.
                app.picker = Box::new(asciitect_app::files::NativePicker::with_parent(cc));
                let app = app.with_preferences(prefs, file);
                // After the preferences: the folder of a drawing opened this way wins.
                let app = match &document {
                    Some(path) => app.with_document(path),
                    None => app,
                };
                let app = match asciitect_app::recovery::recovery_dir() {
                    Some(dir) => app.with_recovery(dir),
                    None => app,
                };
                created.mark();
                if test_crash == Some(TestCrash::Frame) {
                    return Ok(Box::new(PanicsAtFirstFrame::new(app)));
                }
                Ok(Box::new(app))
            }
        }),
    )
}

// ---- Browser build (lot 5 b) -------------------------------------------------------------
// The page `index.html` owns the canvas and every message; this code only drives the canvas
// and tells the page in which state it is (`<body data-state="...">`). The files, the settings
// and the warning before leaving go through `web_browser`.

#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

#[cfg(target_arch = "wasm32")]
mod web {
    use std::rc::Rc;

    use asciitect_app::web_browser::WebBrowser;
    use asciitect_app::{App, theme, web_keys};
    use eframe::wasm_bindgen::{JsCast as _, JsValue};
    use eframe::{WebGlContextOption, WebOptions, WebRunner, egui};

    const CANVAS_ID: &str = "asciitect_canvas";

    pub fn start() {
        // Before eframe installs its own hook (it chains to this one), so that even a panic
        // during start-up replaces the canvas with the stop panel.
        std::panic::set_hook(Box::new(chain_panic_hook(std::panic::take_hook())));
        eframe::WebLogger::init(log::LevelFilter::Warn).ok();
        web_keys::install();
        wasm_bindgen_futures::spawn_local(async {
            if let Err(error) = run().await {
                // No WebGL 2 (or no WebGL at all): there is no degraded rendering to fall back on.
                log::warn!("Asciitect cannot start: {error:?}");
                set_state("unsupported");
            }
        });
    }

    async fn run() -> Result<(), JsValue> {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(CANVAS_ID))
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .ok_or_else(|| JsValue::from_str("the page has no canvas"))?;
        let options = WebOptions {
            webgl_context_option: WebGlContextOption::WebGl2,
            ..Default::default()
        };
        WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(|creation| {
                    // The tab has no window theme to follow: without this, egui sends `SetTheme`
                    // and eframe's web backend logs a warning.
                    creation
                        .egui_ctx
                        .options_mut(|o| o.sync_window_theme = false);
                    theme::apply(&creation.egui_ctx);
                    // The chooser, the downloads, the settings and the warning before leaving.
                    let browser = WebBrowser::new(creation.egui_ctx.clone())
                        .map_err(|error| format!("{error:?}"))?;
                    Ok(Box::new(WebApp {
                        app: App::new().with_browser(Rc::new(browser)),
                        tab_title: String::new(),
                        first_frame: true,
                    }))
                }),
            )
            .await
    }

    /// The desktop application, plus what only a page has: a tab title and a loading state.
    struct WebApp {
        app: App,
        tab_title: String,
        first_frame: bool,
    }

    impl eframe::App for WebApp {
        fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
            eframe::App::ui(&mut self.app, ui, frame);
            let title = self.app.window_title();
            if title != self.tab_title {
                if let Some(document) = web_sys::window().and_then(|window| window.document()) {
                    document.set_title(title);
                }
                self.tab_title = title.to_owned();
            }
            if std::mem::take(&mut self.first_frame) {
                // The page drops its loading text.
                set_state("running");
            }
        }
    }

    /// Tells the page which of its panels to show (the markup and style live in `index.html`).
    fn set_state(state: &str) {
        let body = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.body());
        if let Some(body) = body {
            let _ = body.set_attribute("data-state", state);
        }
    }

    type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static>;

    /// A hook that shows the stop panel, then lets the previous hook do its work.
    fn chain_panic_hook(
        previous: PanicHook,
    ) -> impl Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static {
        move |info| {
            set_state("stopped");
            previous(info);
        }
    }
}
