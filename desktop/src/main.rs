//! Quantika desktop: the window of the glass screen, on Windows, macOS and Linux. The page in it is
//! drawn by the system's own web engine, and the program behind it is `quantika-cli glass`, which
//! says what to show and hears what's touched: see `engine.rs`.

// Started from a menu on Windows, it opens no console.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod engine;
#[cfg(target_os = "macos")]
mod menu;

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::window::{Fullscreen, Icon, Window, WindowBuilder};
use wry::http::{Request, Response};
use wry::{NewWindowResponse, WebContext, WebView, WebViewBuilder};

use engine::{Engine, Heard};

/// The page's own scheme, and its address as each system writes it.
const SCHEME: &str = "quantika";
const HOME: &str = match cfg!(windows) {
    true => "http://quantika.localhost/",
    false => "quantika://localhost/",
};
/// How the page tells the engine something.
const TELLS: &str = "window.quantika = text => window.ipc.postMessage(text);";
/// Asked to close again within this, the window closes without the engine's say.
const INSIST: Duration = Duration::from_secs(5);
/// The color behind the page, until it's drawn.
const BEHIND: (u8, u8, u8, u8) = (6, 8, 14, 255);

/// What the threads tell the window.
enum Told {
    /// By the engine of this number.
    Heard(u64, Heard),
    /// By the page, or by the menu as if it were.
    Touched(String),
}

/// The page to serve, which the engine gives.
type Page = Arc<Mutex<Vec<u8>>>;

/// The page, what it's drawn with, which is to last as long, and the window it's in.
struct Shown {
    view: WebView,
    _context: WebContext,
    window: Window,
}

struct App {
    proxy: EventLoopProxy<Told>,
    engine: Option<Engine>,
    /// How many engines there were: what one that ended still says isn't for the next.
    engines: u64,
    page: Page,
    shown: Option<Shown>,
    /// The project to go to once the engine ends.
    next: Option<PathBuf>,
    closing: Option<Instant>,
}

impl App {
    fn start(&mut self, folder: Option<&Path>) -> Result<(), String> {
        self.engines += 1;
        let (proxy, number) = (self.proxy.clone(), self.engines);
        let hears = move |heard| proxy.send_event(Told::Heard(number, heard)).is_ok();
        self.engine = Some(Engine::start(&engine::cli(), folder, hears)?);
        Ok(())
    }

    fn tell(&self, message: String) {
        if let Some(engine) = &self.engine {
            engine.tell(message);
        }
    }

    /// Shows `page`, in the window there is or else a new one, as `said` has it.
    fn show(
        &mut self,
        page: &str,
        said: &Value,
        on: &EventLoopWindowTarget<Told>,
    ) -> wry::Result<()> {
        *self.page.lock().unwrap_or_else(PoisonError::into_inner) = page.into();
        match &self.shown {
            Some(shown) => shown.view.load_url(HOME),
            None => {
                let (page, proxy) = (self.page.clone(), self.proxy.clone());
                self.shown = Some(open(on, page, proxy, said)?);
                Ok(())
            }
        }
    }

    /// Does what the engine said, or takes that it ended. Returns whether to go on.
    fn hear(&mut self, heard: Heard, on: &EventLoopWindowTarget<Told>) -> Result<bool, String> {
        let said = match heard {
            Heard::Said(said) => said,
            Heard::Ended(why) => {
                self.engine = None;
                if let Some(next) = self.next.take() {
                    self.start(Some(&next))?;
                    return Ok(true);
                }
                return why.map_or(Ok(false), Err);
            }
        };
        let window = self.shown.as_ref().map(|shown| &shown.window);
        if let Some(page) = said["page"].as_str() {
            let shown = self.show(page, &said, on);
            shown.map_err(|err| format!("the system's web engine doesn't start: {err}"))?;
        } else if let Some(folder) = said["open"].as_str() {
            self.next = Some(folder.into());
        } else if let (Some(script), Some(shown)) = (said["run"].as_str(), &self.shown) {
            let _ = shown.view.evaluate_script(script);
        } else if let Some(window) = window {
            if said["front"] == true {
                window.set_minimized(false);
                window.set_focus();
            }
            if said["fill"] == true {
                let full = window.fullscreen().is_none();
                window.set_fullscreen(full.then_some(Fullscreen::Borderless(None)));
                self.tell(json!({"do": "filled", "full": full}).to_string());
            }
        }
        Ok(true)
    }

    /// Closes the window once the engine agrees, which asks its user if programs still run.
    /// Returns whether to go on.
    fn close(&mut self) -> bool {
        let insists = self.closing.is_some_and(|at| at.elapsed() < INSIST);
        self.closing = Some(Instant::now());
        self.tell(json!({"do": "quit"}).to_string());
        self.engine.is_some() && !insists
    }
}

/// A window with the page in it. It fills the screen if `said` has `full`, and what the web engine
/// keeps goes in the folder `keeps`.
fn open(
    on: &EventLoopWindowTarget<Told>,
    page: Page,
    proxy: EventLoopProxy<Told>,
    said: &Value,
) -> wry::Result<Shown> {
    let full = said["full"] == true;
    let keeps = said["keeps"]
        .as_str()
        .map_or_else(std::env::temp_dir, PathBuf::from);
    let mut context = WebContext::new(Some(keeps));
    let window = WindowBuilder::new()
        .with_title("Quantika")
        .with_window_icon(icon())
        .with_inner_size(LogicalSize::new(1440.0, 900.0))
        .with_min_inner_size(LogicalSize::new(900.0, 600.0))
        .with_maximized(true)
        .with_background_color(BEHIND)
        .with_fullscreen(full.then_some(Fullscreen::Borderless(None)))
        .build(on)
        .map_err(|err| wry::Error::Io(std::io::Error::other(err)))?;
    let serve = move |_: &str, _: Request<Vec<u8>>| {
        let page = page.lock().unwrap_or_else(PoisonError::into_inner);
        let answer = Response::builder().header("Content-Type", "text/html; charset=utf-8");
        answer.body(Cow::Owned(page.clone())).unwrap_or_default()
    };
    let view = WebViewBuilder::new_with_web_context(&mut context)
        .with_background_color(BEHIND)
        .with_clipboard(true)
        .with_initialization_script(TELLS)
        .with_custom_protocol(SCHEME.into(), serve)
        .with_ipc_handler(move |told| {
            let _ = proxy.send_event(Told::Touched(told.into_body()));
        })
        // Nothing but the page is shown here: what's of the web opens in the user's browser.
        .with_navigation_handler(|url| url.starts_with(HOME))
        .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
        .with_url(HOME);
    #[cfg(windows)]
    let view = wry::WebViewBuilderExtWindows::with_browser_accelerator_keys(view, false);
    #[cfg(target_os = "linux")]
    let view = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        match window.default_vbox() {
            Some(all) => view.build_gtk(all)?,
            None => view.build(&window)?,
        }
    };
    #[cfg(not(target_os = "linux"))]
    let view = view.build(&window)?;
    window.set_focus();
    Ok(Shown {
        view,
        _context: context,
        window,
    })
}

fn icon() -> Option<Icon> {
    let icon = include_bytes!("../../assets/brand/icon.png");
    let icon = image::load_from_memory(icon).ok()?.into_rgba8();
    let (width, height) = icon.dimensions();
    Icon::from_rgba(icon.into_raw(), width, height).ok()
}

/// The page that says `why` there's nothing else.
fn sorry(why: &str) -> String {
    let why = (why.replace('&', "&amp;")).replace('<', "&lt;");
    format!(
        "<!doctype html><meta charset=utf-8><title>Quantika</title>\
         <style>body{{margin:0;height:100vh;display:grid;place-content:center;gap:12px;\
         text-align:center;background:#06080e;color:#e8edf7;font:16px system-ui}}\
         p{{margin:0;max-width:60ch;color:#9aa6bd}}</style>\
         <strong>Quantika stopped</strong><p>{why}</p><p>Close this window and open it again.</p>"
    )
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if (args.first()).is_some_and(|arg| arg == "-V" || arg == "--version") {
        println!("quantika {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    let folder = args.first().map(PathBuf::from);
    if let Some(folder) = folder.as_deref().filter(|folder| !folder.is_dir()) {
        let folder = folder.display();
        return Err(format!("{folder} isn't a folder\nusage: quantika [folder]"));
    }
    // Away from the shell it was typed in, which gets its prompt back at once, and whose end
    // leaves the window open. What goes wrong still shows there.
    #[cfg(unix)]
    if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
        use std::os::unix::process::CommandExt;
        use std::process::{Command, Stdio};
        let this = std::env::current_exe().map_err(|err| err.to_string())?;
        let mut again = Command::new(this);
        again
            .args(&folder)
            .stdin(Stdio::null())
            .stdout(Stdio::null());
        let again = again.process_group(0).spawn();
        return again.map(drop).map_err(|err| err.to_string());
    }

    let events = EventLoopBuilder::<Told>::with_user_event().build();
    #[cfg(target_os = "macos")]
    let _menu = menu::show(events.create_proxy());
    let mut app = App {
        proxy: events.create_proxy(),
        engine: None,
        engines: 0,
        page: Page::default(),
        shown: None,
        next: None,
        closing: None,
    };
    app.start(folder.as_deref())?;
    events.run(move |event, on, flow| {
        *flow = ControlFlow::Wait;
        let goes_on = match event {
            Event::UserEvent(Told::Touched(message)) => {
                app.tell(message);
                Ok(true)
            }
            Event::UserEvent(Told::Heard(number, heard)) if number == app.engines => {
                app.hear(heard, on)
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => Ok(app.close()),
            _ => Ok(true),
        };
        let goes_on = goes_on.unwrap_or_else(|why| {
            eprintln!("quantika: {why}");
            app.engine = None;
            app.show(&sorry(&why), &Value::Null, on).is_ok()
        });
        if !goes_on {
            *flow = ControlFlow::Exit;
        }
    });
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("quantika: {err}");
            ExitCode::FAILURE
        }
    }
}
