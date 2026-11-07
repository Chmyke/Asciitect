//! The Asciitect desktop editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> std::process::ExitCode {
    use asciitect_app::failure;
    use asciitect_app::startup::{self, Launch};
    use std::io::Write as _;
    use std::process::ExitCode;
    // What the program answers by itself comes first: it needs no window, no backup and no
    // setting.
    let cwd = std::env::current_dir().unwrap_or_default();
    let document = match startup::parse(std::env::args_os().skip(1), &cwd) {
        Launch::Open(document) => document,
        Launch::Help => return say(startup::HELP),
        Launch::Version => return say(startup::VERSION),
        Launch::Unknown(argument) => {
            let _ = writeln!(std::io::stderr(), "{}", startup::unknown_message(&argument));
            return ExitCode::from(2);
        }
    };
    #[cfg(target_os = "linux")]
    asciitect_app::files::watch_dialogs();
    // A release build has no console: a window that cannot open, or dies, is told in a box. The
    // hooks let the end-to-end test provoke that and read the message (see `failure`); the program
    // to ship has none.
    let hooks = failure::Hooks::from_env();
    match failure::supervise(|created| run(created, hooks.clone(), document)) {
        None => ExitCode::SUCCESS,
        Some(message) => {
            hooks.tell(&message);
            ExitCode::FAILURE
        }
    }
}

/// Prints `text` for a person or a script that asked a question, and ends the program well. A
/// release build on Windows has no console: what it says reaches a pipe or a file, not a
/// terminal.
#[cfg(not(target_arch = "wasm32"))]
fn say(text: &str) -> std::process::ExitCode {
    use std::io::Write as _;
    // A reader that has gone (`asciitect --help | head -0`) is no reason to panic, as `println!`
    // would.
    let _ = writeln!(std::io::stdout(), "{text}");
    std::process::ExitCode::SUCCESS
}

#[cfg(not(target_arch = "wasm32"))]
fn run(
    created: &asciitect_app::failure::AppCreated,
    hooks: asciitect_app::failure::Hooks,
    document: Option<std::path::PathBuf>,
) -> eframe::Result {
    use asciitect_app::preferences;
    let file = preferences::file();
    let prefs = file.as_deref().map(preferences::load).unwrap_or_default();
    // Before anything shows a text, the window title included.
    let lang = asciitect_app::language::start(&prefs);
    // The test needs no window to look at.
    let viewport = asciitect_app::startup::viewport(prefs.window, hooks.hides_the_window());
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        &asciitect_text::FileText::AppName.to_string(),
        options,
        Box::new({
            let created = created.clone();
            move |cc| {
                hooks.at_start();
                asciitect_app::theme::apply(&cc.egui_ctx);
                let mut app = asciitect_app::App::new();
                // Before the preferences, which tell the picker the folder of the last run.
                app.picker = Box::new(asciitect_app::files::NativePicker::with_parent(cc));
                let app = app.with_preferences(prefs, file).speaking(lang);
                // After the preferences: the folder of a drawing opened this way wins.
                let app = match &document {
                    Some(path) => app.with_document(path),
                    None => app,
                };
                let app = match asciitect_app::recovery::recovery_dir() {
                    Some(dir) => app.with_recovery(dir),
                    None => app,
                };
                let app = match asciitect_app::fonts::default_library_dir() {
                    Some(dir) => app.with_font_library(dir),
                    None => app,
                };
                created.mark();
                Ok(hooks.app(app))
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
    use asciitect_app::browser::Browser as _;
    use asciitect_app::preferences::Preferences;
    use asciitect_app::{App, theme, web_keys};
    use eframe::wasm_bindgen::{JsCast as _, JsValue};
    use eframe::{WebGlContextOption, WebOptions, WebRunner, egui};

    const CANVAS_ID: &str = "asciitect_canvas"; // text-ok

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
                set_state("unsupported"); // text-ok
            }
        });
    }

    async fn run() -> Result<(), JsValue> {
        let canvas = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(CANVAS_ID))
            .and_then(|element| element.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .ok_or_else(|| JsValue::from_str("the page has no canvas"))?; // text-ok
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
                    // Before the editor is built: the first layer is named in this language.
                    let stored = browser
                        .read_preferences()
                        .map(|text| Preferences::from_text(&text))
                        .unwrap_or_default();
                    let lang = asciitect_app::language::start(&stored);
                    Ok(Box::new(WebApp {
                        app: App::new().with_browser(Rc::new(browser)).speaking(lang),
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
                set_state("running"); // text-ok
            }
        }
    }

    /// Tells the page which of its panels to show (the markup and style live in `index.html`).
    fn set_state(state: &str) {
        let body = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.body());
        if let Some(body) = body {
            let _ = body.set_attribute("data-state", state); // text-ok
        }
    }

    type PanicHook = Box<dyn Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static>;

    /// A hook that shows the stop panel, then lets the previous hook do its work.
    fn chain_panic_hook(
        previous: PanicHook,
    ) -> impl Fn(&std::panic::PanicHookInfo<'_>) + Sync + Send + 'static {
        move |info| {
            set_state("stopped"); // text-ok
            previous(info);
        }
    }
}
