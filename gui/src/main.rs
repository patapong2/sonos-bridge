//! sonos-bridge-gui - desktop panel with the daemon integrated.
//!
//! The audio core (the `sonos-bridge` crate) is linked in, so this one
//! executable carries both the daemon and the window:
//!
//!   * on startup it makes sure the daemon is running, spawning *itself*
//!     detached (`--daemon`, setsid) if no daemon is reachable - so the
//!     routing survives closing the window;
//!   * the window itself stays a thin client: it reads `/api/state` and posts
//!     commands to `/api/cmd`, so the audio path never depends on the window.
//!
//! The daemon can also be driven headless: `sonos-bridge-gui --daemon`.
//!
//! Run:  cargo run --release            (optionally: -- http://127.0.0.1:8688)

mod view;

use gpui::{px, size, App, AppContext, Application, Bounds, Entity, WindowBounds, WindowOptions,
    WindowDecorations};
use sonos_bridge_gui::{base_url, ensure_daemon};
use view::BridgeView;

/// Embedded-daemon mode: run the audio core with no window. This is what the
/// app spawns to itself at startup; it is also a supported way to run the
/// daemon on its own (`sonos-bridge-gui --daemon`).
fn run_embedded_daemon() -> ! {
    let cfg = match sonos_bridge::config::Config::load().and_then(|mut c| {
        c.validate().map(|_| c)
    }) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("daemon error: {}", e);
            std::process::exit(1);
        }
    };
    match sonos_bridge::daemon::start(cfg) {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            eprintln!("daemon error: {}", e);
            std::process::exit(1);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("--daemon") {
        run_embedded_daemon();
    }

    // Daemon integration: one click, everything runs. If a daemon is already
    // up (CLI `sonos-bridge start`, systemd unit, another GUI) we leave it
    // alone; otherwise start our own embedded copy before the window opens,
    // so the first status poll finds it online instead of showing an error.
    if let Err(e) = ensure_daemon() {
        eprintln!("warning: could not start the daemon: {}", e);
    }

    let explicit = args.get(1).cloned().unwrap_or_default();
    let base = base_url(&explicit);

    Application::new().run(move |cx: &mut App| {
        let model: Entity<BridgeView> = cx.new(|cx| BridgeView::new(base, cx));

        let bounds = Bounds::centered(None, size(px(980.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("sonos-bridge".into()),
                    ..Default::default()
                }),
                // the compositor is told not to decorate: the app draws its own
                // titlebar (see view::titlebar), so this avoids a double bar
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("sonos-bridge".into()),
                window_min_size: Some(size(px(560.0), px(360.0))),
                ..Default::default()
            },
            |_, _| model.clone(),
        )
        .expect("could not open the sonos-bridge window");

        cx.activate(true);
    });
}
