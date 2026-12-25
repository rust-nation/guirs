//! Application entry point, window options and [`run`].

mod runner;
mod touch;
mod view;

use std::sync::Arc;

use guirs_render::{FontSet, FontSpec, Frame, Rect};
use winit::event_loop::EventLoop;

use crate::action::Keymap;
use crate::locale::Locale;
use crate::style::Length;
use crate::theme::Theme;
use crate::ui::{Bitmap, Ui};
use crate::window::Window;
use runner::Runner;

fenced! {
    "An application."; "use guirs::{App, Ui, Window};\n\nstruct Editor {\n    dirty: bool,\n    confirming: bool,\n}\n\nimpl App for Editor {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.checkbox(&mut self.dirty, \"Unsaved changes\");\n        if std::mem::take(&mut self.confirming) {\n            ui.open_dialog(\"discard\");\n        }\n        let discard = ui\n            .alert_dialog(\"discard\", \"Discard changes?\")\n            .confirm(\"Discard\")\n            .danger();\n        if discard.confirmed() {\n            self.dirty = false;\n            ui.quit();\n        }\n    }\n\n    fn close_requested(&mut self, _window: Window) -> bool {\n        self.confirming = self.dirty;\n        !self.dirty\n    }\n}\n# guirs::doctest::run(Editor { dirty: false, confirming: false });";
    pub trait App: 'static {
        /// Declares the interface of this frame.
        fn ui(&mut self, ui: &mut Ui<'_>);

        /// Paints an area declared with [`Ui::custom_area`].
        ///
        /// It runs only while some of the area is redrawn, which a change elsewhere in the window need
        /// not cause, and may run more than once in a frame. So only draw here, the same each time, and
        /// leave changes of state to [`ui`](Self::ui).
        fn paint(&mut self, tag: u32, frame: &mut Frame<'_>, rect: Rect) {
            let _ = (tag, frame, rect);
        }

        /// Called when the user closes a window; false keeps it open. Once it closes,
        /// [`update`](Self::update) runs, which by default quits after the last window.
        ///
        /// On macOS, quitting with the Quit menu item, Command + Q or the Dock asks each open window in
        /// turn, and the app exits only if all agree; one that refuses keeps every window open. A
        /// logout, restart or shutdown quits without asking.
        fn close_requested(&mut self, window: Window) -> bool {
            let _ = window;
            true
        }

        fenced! {
            doc "Runs when the app starts, when a [`Waker`] wakes it and after a window closes, before any\nwindow draws, and also with no window open. Here the app reads what other threads sent it,\nsuch as the clicks on a tray icon, and opens or closes windows.\n\nBy default it quits once no window is open. An app that keeps running without windows,\nsuch as one in the tray or menu bar, quits with [`AppControl::quit`] instead."; tag "no_run"; ex "use std::sync::mpsc::{Receiver, channel};\n\nuse guirs::{App, AppControl, Options, Ui, Window};\n\n#[derive(Default)]\nstruct Tray {\n    clicks: Option<Receiver<()>>,\n}\n\nimpl App for Tray {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.text(\"Messages received today\");\n    }\n\n    fn update(&mut self, app: &mut AppControl<'_>) {\n        let clicks = self.clicks.get_or_insert_with(|| {\n            let (sender, clicks) = channel();\n            let waker = app.waker();\n            // Hand both to whatever reports the clicks, such as a tray icon.\n            std::thread::spawn(move || {\n                let _ = sender.send(());\n                waker.wake();\n            });\n            clicks\n        });\n        if clicks.try_iter().count() > 0 {\n            app.open_window(Window::named(\"history\"), Options::new(\"History\"));\n        }\n        // Without a quit here, closing the last window keeps the app running.\n    }\n}\n\nfn main() -> Result<(), guirs::Error> {\n    guirs::run_in_background(Options::new(\"Tray\"), Tray::default())\n}";
            fn update(&mut self, app: &mut AppControl<'_>) {
                if app.windows().is_empty() {
                    app.quit();
                }
            }
        }
    }
}

/// Opens and closes windows and quits from [`App::update`], where no window is being built.
///
/// # Examples
///
/// ```
/// use guirs::{Options, Window};
///
/// # guirs::doctest::update(|app| {
/// let reminder = Window::named("reminder");
/// if !app.windows().contains(&reminder) {
///     app.open_window(reminder, Options::new("Reminder").size(240, 120));
/// }
/// # });
/// ```
pub struct AppControl<'a> {
    windows: &'a [Window],
    /// The open windows that are hidden.
    hidden: &'a [Window],
    /// Asked of the system only when the app asks.
    minimized: &'a (dyn Fn(Window) -> bool + Sync),
    waker: &'a Waker,
    reopened: bool,
    requests: &'a mut Requests,
}

const _: fn() = || {
    fn shared<T: Send + Sync>() {}
    shared::<AppControl<'_>>();
};

/// What [`App::update`] or a frame asked for, carried out after it returns.
#[derive(Default)]
pub(crate) struct Requests {
    pub(crate) open: Vec<(Window, Options)>,
    pub(crate) close: Vec<Window>,
    /// Windows to close if the app agrees.
    pub(crate) request_close: Vec<Window>,
    pub(crate) focus: Vec<Window>,
    pub(crate) minimize: Vec<Window>,
    /// Windows to hide or, with `true`, show.
    pub(crate) show: Vec<(Window, bool)>,
    pub(crate) quit: bool,
}

impl<'a> AppControl<'a> {
    pub(crate) fn new(
        windows: &'a [Window],
        hidden: &'a [Window],
        minimized: &'a (dyn Fn(Window) -> bool + Sync),
        waker: &'a Waker,
        reopened: bool,
        requests: &'a mut Requests,
    ) -> AppControl<'a> {
        AppControl {
            windows,
            hidden,
            minimized,
            waker,
            reopened,
            requests,
        }
    }

    /// Returns the open windows.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// // Quit once the main window closes, even with other windows open.
    /// if !app.windows().contains(&Window::MAIN) {
    ///     app.quit();
    /// }
    /// # });
    /// ```
    pub fn windows(&self) -> &[Window] {
        self.windows
    }

    /// Returns whether `window` is open and shown: not hidden with [`Self::hide_window`], nor
    /// over a window that is. A minimized window counts as shown.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// // The tray icon was clicked.
    /// match app.is_window_visible(Window::MAIN) {
    ///     true => app.hide_window(Window::MAIN),
    ///     false => app.focus_window(Window::MAIN),
    /// }
    /// # });
    /// ```
    pub fn is_window_visible(&self, window: Window) -> bool {
        self.windows.contains(&window) && !self.hidden.contains(&window)
    }

    fenced! {
        "Whether `window` is minimized, as by its minimize button or [`minimize_window`]. Where the\nsystem does not say, as on Wayland, it is false.\n\nAsk here: on Windows, [`ui`](App::ui) does not run for a minimized window.\n\n[`minimize_window`]: AppControl::minimize_window"; "use guirs::{App, AppControl, Ui, Window};\n\n/// A hotkey that puts the window away and brings it back. The thread that hears it sets\n/// the flag and calls `Waker::wake`, which runs `update`.\nstruct Notes {\n    hotkey_pressed: bool,\n}\n\nimpl App for Notes {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.text(\"Notes\");\n    }\n\n    fn update(&mut self, app: &mut AppControl<'_>) {\n        if std::mem::take(&mut self.hotkey_pressed) {\n            if app.is_window_minimized(Window::MAIN) {\n                app.focus_window(Window::MAIN);\n            } else {\n                app.minimize_window(Window::MAIN);\n            }\n        }\n        if app.windows().is_empty() {\n            app.quit();\n        }\n    }\n}";
        pub fn is_window_minimized(&self, window: Window) -> bool {
            (self.minimized)(window)
        }
    }

    /// Returns whether the user opened the app again while it runs, by clicking its Dock icon on
    /// macOS; an app without a window usually opens one then. Always false elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::{Options, Window};
    /// # guirs::doctest::update(|app| {
    /// if app.reopened() && app.windows().is_empty() {
    ///     app.open_window(Window::MAIN, Options::new("Notes"));
    /// }
    /// # });
    /// ```
    pub fn reopened(&self) -> bool {
        self.reopened
    }

    /// Opens `window` after `update` returns, or raises it if open, showing it if hidden, as
    /// [`Ui::open_window`] does.
    /// The main window can open again as [`Window::MAIN`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::{Options, Window};
    /// # guirs::doctest::update(|app| {
    /// app.open_window(Window::named("history"), Options::new("History").size(360, 480));
    /// # });
    /// ```
    pub fn open_window(&mut self, window: Window, options: Options) {
        self.requests.open.push((window, options));
    }

    /// Closes `window` after `update` returns, without asking [`App::close_requested`]. A
    /// window that is not open is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// app.close_window(Window::named("toast"));
    /// # });
    /// ```
    pub fn close_window(&mut self, window: Window) {
        self.requests.close.push(window);
    }

    /// Closes `window` after `update` returns if the app agrees, as
    /// [`Ui::request_close`](crate::Ui::request_close) does for the current window. A window that
    /// is not open is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// // Picked "Close window" in the tray menu.
    /// app.request_close(Window::MAIN);
    /// # });
    /// ```
    pub fn request_close(&mut self, window: Window) {
        self.requests.request_close.push(window);
    }

    /// Hides `window` after `update` returns without closing it, as
    /// [`Ui::hide_window`](crate::Ui::hide_window) does for the current window. A window that is
    /// not open is ignored, as are Wayland once the window has shown, the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// app.hide_window(Window::named("palette"));
    /// # });
    /// ```
    pub fn hide_window(&mut self, window: Window) {
        self.requests.show.push((window, false));
    }

    /// Shows `window` after `update` returns, hidden with [`Self::hide_window`] or opened with
    /// [`Options::visible`] off, with the windows over it that hid with it. It takes the keyboard
    /// as when it opened, as set with [`Options::focused`]; [`Self::focus_window`] shows it and
    /// gives it the keyboard. A window over a hidden window shows once that one does, and a
    /// window that is not open is ignored, as are the web and mobile.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// // On macOS, the user clicked the Dock icon.
    /// if app.reopened() {
    ///     app.show_window(Window::MAIN);
    /// }
    /// # });
    /// ```
    pub fn show_window(&mut self, window: Window) {
        self.requests.show.push((window, true));
    }

    /// Brings `window` to the front with the keyboard after `update` returns, showing it if hidden
    /// and restoring it if minimized, as [`Ui::focus_window`](crate::Ui::focus_window) does for the current window. A
    /// window that is not open is ignored. On Wayland it asks for attention instead, and on the
    /// web and mobile it is ignored.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Window;
    /// # guirs::doctest::update(|app| {
    /// let settings = Window::named("settings");
    /// if app.windows().contains(&settings) {
    ///     app.focus_window(settings);
    /// }
    /// # });
    /// ```
    pub fn focus_window(&mut self, window: Window) {
        self.requests.focus.push(window);
    }

    fenced! {
        "Minimizes `window`; [`focus_window`](AppControl::focus_window) brings it back. A hidden\nwindow, or one not yet on screen, is left as it is, and a window that stays over another\nminimizes only with it."; "# struct Notes;\n# impl App for Notes {\n#     fn ui(&mut self, _: &mut Ui<'_>) {}\nfn update(&mut self, app: &mut AppControl<'_>) {\n    app.minimize_window(Window::MAIN);\n}\n# }";
        pub fn minimize_window(&mut self, window: Window) {
            self.requests.minimize.push(window);
        }
    }

    /// Closes all windows and returns from [`run`] or [`run_in_background`] after `update`
    /// returns.
    ///
    /// # Examples
    ///
    /// ```
    /// # guirs::doctest::update(|app| {
    /// app.quit();
    /// # });
    /// ```
    pub fn quit(&mut self) {
        self.requests.quit = true;
    }

    /// Returns a waker that runs `update` and then draws the open windows, from any thread.
    ///
    /// # Examples
    ///
    /// ```
    /// # guirs::doctest::update(|app| {
    /// let waker = app.waker();
    /// std::thread::spawn(move || {
    ///     // Wake the app when the server reports a change.
    ///     waker.wake();
    /// });
    /// # });
    /// ```
    pub fn waker(&self) -> Waker {
        self.waker.clone()
    }
}

impl std::fmt::Debug for AppControl<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppControl")
            .field("windows", &self.windows)
            .finish_non_exhaustive()
    }
}

fenced! {
    "Wakes the app from any thread, such as when background work finishes: [`App::update`] runs,\nthen the open windows draw. See [`Ui::waker`] and [`AppControl::waker`]."; "use std::sync::Arc;\nuse std::sync::atomic::{AtomicBool, Ordering};\n\nuse guirs::Waker;\n\nlet woken = Arc::new(AtomicBool::new(false));\nlet flag = woken.clone();\nlet waker = Waker::new(move || flag.store(true, Ordering::Relaxed));\nstd::thread::spawn(move || waker.wake()).join().unwrap();\nassert!(woken.load(Ordering::Relaxed));";
    #[derive(Clone)]
    pub struct Waker(Arc<dyn Fn() + Send + Sync>);
}

impl Waker {
    fenced! {
        "Creates a waker that calls `wake`."; "use guirs::Waker;\n\nlet waker = Waker::new(|| println!(\"redraw requested\"));\nwaker.wake();";
        pub fn new(wake: impl Fn() + Send + Sync + 'static) -> Waker {
            Waker(Arc::new(wake))
        }
    }

    documented! {
        "Wakes the app."; "if ui.button(\"Start\").clicked() {\n    let waker = ui.waker();\n    std::thread::spawn(move || {\n        // Request a redraw once the computation is done.\n        waker.wake();\n    });\n}";
        pub fn wake(&self) {
            (self.0)();
        }
    }
}

impl std::fmt::Debug for Waker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Waker")
    }
}

fenced! {
    "Light, dark or system appearance."; "use guirs::{Appearance, Options};\n\nlet options = Options::new(\"Reader\").appearance(Appearance::Light);";
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub enum Appearance {
        /// System.
        #[default]
        System,
        /// Light.
        Light,
        /// Dark.
        Dark,
    }
}

fenced! {
    "The text size: the system's, or a fixed scale.\n\nThe system's is Windows' text size, GNOME's text scaling factor on Wayland, Android's font size\nand the text size of iOS. Elsewhere it is 1: macOS has no such setting, and on X11 and the web\nit is part of the display scale. A window scales its themes' text by it with\n[`Theme::with_text_scale`], so built-in widgets follow it."; "use guirs::{Options, TextScale};\n\n// Text at the platform's sizes, whatever the system's setting.\nlet options = Options::new(\"Kiosk\").text_scale(TextScale::Fixed(1.0));";
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub enum TextScale {
        /// The system's.
        #[default]
        System,
        /// A scale from 0.5 to 3; 1 gives the platform's sizes.
        Fixed(f32),
    }
}

fenced! {
    "Window options. Fields may be added: use the methods or `..Options::default()`."; "use guirs::{Appearance, Color, FontSpec, Options, Theme};\n\nlet accent = Color::hex(0x16a34a);\nlet options = Options::new(\"Notes\")\n    .size(960, 640)\n    .min_size(480, 320)\n    .appearance(Appearance::Dark)\n    .themes(\n        Theme::light().with_accent(accent),\n        Theme::dark().with_accent(accent),\n    )\n    .font(FontSpec::Name(\"Menlo\".into()));";
    #[derive(Debug, Clone, PartialEq)]
    pub struct Options {
        /// Window title.
        pub title: String,
        /// Content size in logical pixels.
        pub size: (f32, f32),
        /// Position in logical pixels, `None` for the system default.
        pub position: Option<(f32, f32)>,
        /// Open in the middle of the screen, or of the parent. See [`Options::centered`].
        pub centered: bool,
        /// Minimum content size in logical pixels.
        pub min_size: Option<(f32, f32)>,
        /// Maximum content size in logical pixels.
        pub max_size: Option<(f32, f32)>,
        /// User resizable.
        pub resizable: bool,
        /// Start in full screen.
        pub fullscreen: bool,
        /// Open maximized. See [`Options::maximized`].
        pub maximized: bool,
        /// Keep above other windows. See [`Options::always_on_top`].
        pub always_on_top: bool,
        /// The system's title bar and border. See [`Options::decorations`].
        pub decorations: bool,
        /// Show what is behind the window where nothing is drawn. See [`Options::transparent`].
        pub transparent: bool,
        /// Let the pointer through to what is behind. See [`Options::click_through`].
        pub click_through: bool,
        /// Take the keyboard focus when opening. See [`Options::focused`].
        pub focused: bool,
        /// Show the window when it opens. See [`Options::visible`].
        pub visible: bool,
        /// Leave the window out of the taskbar. See [`Options::skip_taskbar`].
        pub skip_taskbar: bool,
        /// The window it stays over and closes with. See [`Options::parent`].
        pub parent: Option<Window>,
        /// Extend the content into the title bar. See [`Options::integrated_title_bar`].
        pub integrated_title_bar: bool,
        /// Title bar and taskbar icon (Windows, Linux). macOS uses the app bundle's.
        pub icon: Option<Bitmap>,
        /// The application's identity to the desktop, shared by all windows. See [`Options::app_id`].
        pub app_id: Option<String>,
        /// Appearance.
        pub appearance: Appearance,
        /// Text size. See [`TextScale`].
        pub text_scale: TextScale,
        /// Light and dark themes.
        pub themes: (Theme, Theme),
        /// The fonts and their weights; what is left empty uses the platform's.
        pub fonts: FontSet,
        /// Key bindings, shared by all windows. Only the main window's are used.
        pub keymap: Keymap,
        /// Built-in text, such as alert dialog buttons.
        pub locale: Locale,
        /// Interface zoom factor (1.0 for none), shared by all windows. See [`Options::zoom`].
        pub zoom: f32,
        /// Presentation backend (`Auto`, `Cpu`, or `Gpu`). See [`Options::backend`].
        pub backend: crate::RenderBackend,
        /// `id` of the page's `<canvas>` to draw into (web only). See [`Options::canvas`].
        #[cfg(target_arch = "wasm32")]
        pub canvas: Option<String>,
    }
}

impl Default for Options {
    fn default() -> Options {
        Options {
            title: "GUIRS".into(),
            size: (800.0, 600.0),
            position: None,
            centered: false,
            min_size: None,
            max_size: None,
            resizable: true,
            fullscreen: false,
            maximized: false,
            always_on_top: false,
            decorations: true,
            transparent: false,
            click_through: false,
            focused: true,
            visible: true,
            skip_taskbar: false,
            parent: None,
            integrated_title_bar: false,
            icon: None,
            app_id: None,
            appearance: Appearance::System,
            text_scale: TextScale::System,
            themes: (Theme::light(), Theme::dark()),
            fonts: FontSet::default(),
            keymap: Keymap::new(),
            locale: Locale::en(),
            zoom: 1.0,
            backend: crate::RenderBackend::Auto,
            #[cfg(target_arch = "wasm32")]
            canvas: None,
        }
    }
}

impl Options {
    fenced! {
        "Creates default options with `title`."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\");\nassert_eq!(options.title, \"Notes\");";
        pub fn new(title: impl Into<String>) -> Options {
            Options {
                title: title.into(),
                ..Options::default()
            }
        }
    }

    /// Selects the presentation backend (`Auto`, `Cpu`, or `Gpu`).
    ///
    /// `Gpu` uses `wgpu` when the `gpu` feature is enabled and falls back to CPU (`softbuffer`)
    /// if no compatible GPU adapter is available. `Cpu` always uses `softbuffer`.
    #[must_use]
    pub fn backend(mut self, backend: crate::RenderBackend) -> Options {
        self.backend = backend;
        self
    }

    /// Forces CPU software presentation (`softbuffer`).
    #[must_use]
    pub fn cpu(self) -> Options {
        self.backend(crate::RenderBackend::Cpu)
    }

    /// Prefers GPU presentation (`wgpu`) when the `gpu` feature is enabled, falling back to CPU
    /// if unavailable.
    #[must_use]
    pub fn gpu(self) -> Options {
        self.backend(crate::RenderBackend::Gpu)
    }

    fenced! {
        doc "Draws into the page's `<canvas>` with this `id` (web only).\n\nThe page sizes the canvas with CSS and the window follows it. Without this, the window\nuses `<canvas id=\"guirs\">`; if the canvas is missing, one of the size in [`Options::size`]\nis appended to the page. Give each window of [`Ui::open_window`] its own canvas. A canvas\nnamed here gets the keyboard focus when clicked, not when its window opens."; tag "ignore"; ex "use guirs::Options;\n\n// <canvas id=\"preview\" style=\"width: 100%; height: 320px\"></canvas>\nlet options = Options::new(\"Preview\").canvas(\"preview\");";
        #[cfg(target_arch = "wasm32")]
        #[must_use]
        pub fn canvas(mut self, id: impl Into<String>) -> Options {
            self.canvas = Some(id.into());
            self
        }
    }

    fenced! {
        "Sets the content size in logical pixels."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\").size(960, 640);\nassert_eq!(options.size, (960.0, 640.0));";
        #[must_use]
        pub fn size(mut self, width: impl Length, height: impl Length) -> Options {
            self.size = (width.px(), height.px());
            self
        }
    }

    fenced! {
        "Sets the window position in logical pixels: where its top left corner is on the screen,\nwith the title bar. It replaces [`Options::centered`]."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\").position(120, 80);\nassert_eq!(options.position, Some((120.0, 80.0)));";
        #[must_use]
        pub fn position(mut self, x: impl Length, y: impl Length) -> Options {
            self.position = Some((x.px(), y.px()));
            self.centered = false;
            self
        }
    }

    fenced! {
        "Opens the window in the middle of the main screen's work area, the part that the taskbar,\nthe Dock and the menu bar leave, with its title bar and border; a window opened over a\n[`parent`](Options::parent) opens in the middle of that instead. A window too large for\nthe work area keeps its top left corner in it. It replaces [`Options::position`].\n\nIgnored on Wayland, where the compositor places windows, on mobile and on the web."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\").size(860, 580).centered();\nassert!(options.centered);";
        #[must_use]
        pub fn centered(mut self) -> Options {
            self.centered = true;
            self.position = None;
            self
        }
    }

    fenced! {
        "Sets the minimum content size in logical pixels."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\").min_size(480, 320);\nassert_eq!(options.min_size, Some((480.0, 320.0)));";
        #[must_use]
        pub fn min_size(mut self, width: impl Length, height: impl Length) -> Options {
            self.min_size = Some((width.px(), height.px()));
            self
        }
    }

    fenced! {
        "Sets the maximum content size in logical pixels."; "use guirs::Options;\n\nlet options = Options::new(\"Palette\").min_size(240, 160).max_size(480, 640);\nassert_eq!(options.max_size, Some((480.0, 640.0)));";
        #[must_use]
        pub fn max_size(mut self, width: impl Length, height: impl Length) -> Options {
            self.max_size = Some((width.px(), height.px()));
            self
        }
    }

    fenced! {
        "Sets whether the user can resize."; "use guirs::Options;\n\nlet options = Options::new(\"About\").size(360, 240).resizable(false);\nassert!(!options.resizable);";
        #[must_use]
        pub fn resizable(mut self, resizable: bool) -> Options {
            self.resizable = resizable;
            self
        }
    }

    fenced! {
        "Sets whether to start in full screen."; "use guirs::Options;\n\nlet options = Options::new(\"Presentation\").fullscreen(true);\nassert!(options.fullscreen);";
        #[must_use]
        pub fn fullscreen(mut self, fullscreen: bool) -> Options {
            self.fullscreen = fullscreen;
            self
        }
    }

    fenced! {
        "Sets whether to open the window maximized, or on macOS zoomed, with [`size`](Self::size)\nand [`position`](Self::position) as the place it returns to when restored. Keep\n[`Ui::window_maximized`](crate::Ui::window_maximized) with the window's position and size\nto open it as it was left.\n\nFull screen takes precedence over it, and it leaves [`centered`](Self::centered) nothing\nto do: a window restored is where the system places it, unless it has a position.\nIgnored on the web and mobile."; "use guirs::Options;\n\nlet options = Options::new(\"Editor\").size(960, 640).maximized(true);\nassert!(options.maximized);";
        #[must_use]
        pub fn maximized(mut self, maximized: bool) -> Options {
            self.maximized = maximized;
            self
        }
    }

    /// Whether the window opens maximized: not in full screen, nor where the system has no such
    /// state.
    pub(crate) fn fills_screen(&self) -> bool {
        self.maximized
            && !self.fullscreen
            && !crate::platform::MOBILE
            && cfg!(not(target_arch = "wasm32"))
    }

    fenced! {
        "Sets whether to keep the window above other windows. Change it later with\n[`Ui::set_always_on_top`](crate::Ui::set_always_on_top).\n\nIgnored on Wayland, the web and mobile."; "use guirs::Options;\n\nlet options = Options::new(\"Timer\").size(240, 120).always_on_top(true);\nassert!(options.always_on_top);";
        #[must_use]
        pub fn always_on_top(mut self, always_on_top: bool) -> Options {
            self.always_on_top = always_on_top;
            self
        }
    }

    fenced! {
        "Sets whether the window has the system's title bar and border.\n\nWithout them, let a part of the interface move the window with\n[`Container::drag_window`](crate::Container::drag_window), and draw the window's buttons\nwith [`Ui::minimize_window`](crate::Ui::minimize_window),\n[`Ui::set_window_maximized`](crate::Ui::set_window_maximized) and\n[`Ui::close_window`](crate::Ui::close_window). A [resizable](Self::resizable) window is\nstill resized by its edges, and [`Options::integrated_title_bar`] has nothing to extend\ninto. Ignored on the web and mobile.\n\nOn Windows, a resizable window has the system's shadow, and on Windows 11 its rounded\ncorners, and is resized from just outside its sides and bottom, so content there takes\npresses. A [transparent](Self::transparent) one has neither and is resized from inside\nits edges."; "use guirs::Options;\n\nlet options = Options::new(\"Timer\").size(240, 120).decorations(false);\nassert!(!options.decorations);";
        #[must_use]
        pub fn decorations(mut self, decorations: bool) -> Options {
            self.decorations = decorations;
            self
        }
    }

    fenced! {
        "Sets whether the window shows what is behind it wherever the interface draws nothing or\ndraws with alpha: it then has no background of its own, so give the parts that need one a\nbackground, such as [`Container::bg_surface`](crate::Container::bg_surface).\n\nA frame is drawn once, into a canvas that keeps alpha, and only where it changes, so it\ncosts about as much as an opaque one; a frame without a change is not drawn. On Windows\nthe window has no [decorations](Self::decorations), and the pointer goes through fully\ntransparent pixels to what is behind. X11 needs a compositing manager. Without one, and\non the web and mobile, the window stays opaque, with the theme's background."; "use guirs::Options;\n\nlet overlay = Options::new(\"Overlay\").size(320, 120).decorations(false).transparent(true);\nassert!(overlay.transparent);";
        #[must_use]
        pub fn transparent(mut self, transparent: bool) -> Options {
            self.transparent = transparent;
            self
        }
    }

    fenced! {
        "Sets whether the pointer goes through the window to what is behind it, as for an overlay\nthat only shows something. Change it later with\n[`Ui::set_click_through`](crate::Ui::set_click_through).\n\nIgnored on the web and mobile."; "use guirs::Options;\n\nlet options = Options::new(\"Overlay\").always_on_top(true).click_through(true);\nassert!(options.click_through);";
        #[must_use]
        pub fn click_through(mut self, click_through: bool) -> Options {
            self.click_through = click_through;
            self
        }
    }

    fenced! {
        "Sets whether the window takes the keyboard focus when it opens. One that does not, such\nas a notification, leaves the focus where the user is working, also when it is opened\nagain while open.\n\nOnly Windows and macOS can open a window without focusing it."; "use guirs::Options;\n\nlet options = Options::new(\"Reminder\").size(320, 96).focused(false);\nassert!(!options.focused);";
        #[must_use]
        pub fn focused(mut self, focused: bool) -> Options {
            self.focused = focused;
            self
        }
    }

    fenced! {
        "Sets whether the window shows when it opens. One that does not opens hidden, as\n[`Ui::hide_window`](crate::Ui::hide_window) leaves it, until\n[`AppControl::show_window`] or [`AppControl::focus_window`] shows it: for an app that\nstarts in the tray, or a window kept ready to show at once. It draws nothing until then.\n\nIgnored on the web and mobile."; "use guirs::Options;\n\nlet options = Options::new(\"Clipboard history\").visible(false);\nassert!(!options.visible);";
        #[must_use]
        pub fn visible(mut self, visible: bool) -> Options {
            self.visible = visible;
            self
        }
    }

    fenced! {
        "Sets whether the window is left out of the taskbar, as suits an overlay or a notification\nthat belongs to another window (Windows). Ignored elsewhere."; "use guirs::Options;\n\nlet options = Options::new(\"Overlay\").skip_taskbar(true);\nassert!(options.skip_taskbar);";
        #[must_use]
        pub fn skip_taskbar(mut self, skip_taskbar: bool) -> Options {
            self.skip_taskbar = skip_taskbar;
            self
        }
    }

    fenced! {
        "Opens the window over `parent`, an open window: it stays above it, minimizes with it rather\nthan on its own, and closes before it. When the user closes `parent`, [`App::close_requested`]\nis asked for this window first, and either both close or neither does. Use it for a\nwindow that belongs to another, such as its settings or a tool palette; to keep the user\nin one window until they answer, use a [dialog](crate::Ui::dialog) in it instead.\n\nOn macOS it moves with `parent`, as the system's child windows do, and on Windows it has no\ntaskbar button of its own. Ignored on mobile and the web, and when `parent` is not open or\nis the window itself."; "use guirs::{Options, Window};\n\nlet options = Options::new(\"Find\").size(320, 120).parent(Window::MAIN);\nassert_eq!(options.parent, Some(Window::MAIN));";
        #[must_use]
        pub fn parent(mut self, parent: Window) -> Options {
            self.parent = Some(parent);
            self
        }
    }

    fenced! {
        "Extends the content into the title bar (macOS): the title bar turns transparent and shows\nonly the window buttons, over the top of the content. Keep controls clear of the buttons\nwith [`Ui::title_bar_insets`](crate::Ui::title_bar_insets), and let a bar of your own move\nthe window with [`Container::drag_window`](crate::Container::drag_window). Other platforms\nkeep the system title bar, with zero insets."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\").size(960, 640).integrated_title_bar(true);\nassert!(options.integrated_title_bar);";
        #[must_use]
        pub fn integrated_title_bar(mut self, integrated: bool) -> Options {
            self.integrated_title_bar = integrated;
            self
        }
    }

    fenced! {
        "Identifies the application to the desktop, which then shows its icon and name, groups its\nwindows and keeps it pinned. It applies to every window: only the options the application\nstarts with set it.\n\nOn Linux it is the Wayland `app_id` and the X11 `WM_CLASS`, which the desktop matches with\nthe name of the application's `.desktop` file without the extension, such as\n`com.example.Notes`. Without it, they are the executable's name, as packages usually name\nthat file. On Windows it is the `AppUserModelID`, by which the taskbar and notifications\nknow the application: at most 128 characters and no spaces; without it, Windows knows the\napplication by its executable. macOS, iOS and Android know it by its bundle or package."; "use guirs::Options;\n\nlet options = Options::new(\"Notes\").app_id(\"com.example.Notes\");\nassert_eq!(options.app_id.as_deref(), Some(\"com.example.Notes\"));";
        #[must_use]
        pub fn app_id(mut self, id: impl Into<String>) -> Options {
            self.app_id = Some(id.into());
            self
        }
    }

    fenced! {
        "Sets the window icon. See [`Options::icon`]."; "use guirs::{Bitmap, Options};\n\nlet blue = [37_u8, 99, 235, 255].repeat(16 * 16);\nlet icon = Bitmap::from_rgba(16, 16, blue).unwrap();\nlet options = Options::new(\"Notes\").icon(icon);\nassert!(options.icon.is_some());";
        #[must_use]
        pub fn icon(mut self, icon: Bitmap) -> Options {
            self.icon = Some(icon);
            self
        }
    }

    fenced! {
        "Sets the appearance."; "use guirs::{Appearance, Options};\n\nlet options = Options::new(\"Reader\").appearance(Appearance::Dark);\nassert_eq!(options.appearance, Appearance::Dark);";
        #[must_use]
        pub fn appearance(mut self, appearance: Appearance) -> Options {
            self.appearance = appearance;
            self
        }
    }

    fenced! {
        "Sets the text size: the system's, as by default, or a fixed scale."; "use guirs::{Options, TextScale};\n\nlet options = Options::new(\"Kiosk\").text_scale(TextScale::Fixed(1.0));\nassert_eq!(options.text_scale, TextScale::Fixed(1.0));";
        #[must_use]
        pub fn text_scale(mut self, scale: TextScale) -> Options {
            self.text_scale = scale;
            self
        }
    }

    fenced! {
        "Sets one theme for both light and dark appearance."; "use guirs::{Color, Options, Theme};\n\nlet brand = Theme::light().with_accent(Color::hex(0x16a34a));\nlet options = Options::new(\"Notes\").theme(brand);\nassert_eq!(options.themes, (brand, brand));";
        #[must_use]
        pub fn theme(self, theme: Theme) -> Options {
            self.themes(theme, theme)
        }
    }

    fenced! {
        "Sets the light and dark themes."; "use guirs::{Color, Options, Theme};\n\nlet accent = Color::hex(0x16a34a);\nlet light = Theme::light().with_accent(accent);\nlet dark = Theme::dark().with_accent(accent);\nlet options = Options::new(\"Notes\").themes(light, dark);\nassert!(options.themes.1.is_dark());";
        #[must_use]
        pub fn themes(mut self, light: Theme, dark: Theme) -> Options {
            self.themes = (light, dark);
            self
        }
    }

    fenced! {
        "Sets the [`Keymap`]. Only the main window's is used."; "use guirs::{Keymap, Options};\n\nguirs::actions! {\n    enum Command {\n        Save = \"save\",\n    }\n}\n\nlet options = Options::new(\"Notes\").keymap(Keymap::new().bind(\"mod-s\", Command::Save));\nassert_eq!(options.keymap.keys(Command::Save).count(), 1);";
        #[must_use]
        pub fn keymap(mut self, keymap: Keymap) -> Options {
            self.keymap = keymap;
            self
        }
    }

    fenced! {
        "Sets the built-in [`Locale`] text."; "use guirs::{Locale, Options};

let options = Options::new(\"Notes\").locale(Locale::en());
assert_eq!(options.locale.cancel, \"Cancel\");";
        #[must_use]
        pub fn locale(mut self, locale: Locale) -> Options {
            self.locale = locale;
            self
        }
    }

    fenced! {
        "Sets the interface zoom factor (1.0 for none), shared by all windows: from 0.5 to 3, as the\ntext size is, and 1 when not finite. Change it later with\n[`Ui::set_zoom`](crate::Ui::set_zoom)."; "use guirs::Options;\n\nlet options = Options::new(\"Editor\").zoom(1.25);\nassert_eq!(options.zoom, 1.25);";
        #[must_use]
        pub fn zoom(mut self, zoom: f32) -> Options {
            self.zoom = crate::context::zoom_within(zoom);
            self
        }
    }

    fenced! {
        "Appends a fallback font."; "use guirs::{FontSpec, Options};\n\nlet options = Options::new(\"Editor\")\n    .font(FontSpec::Name(\"Menlo\".into()))\n    .font(FontSpec::Path(\"fonts/Custom.ttf\".into()));\nassert_eq!(options.fonts.ui.len(), 2);";
        #[must_use]
        pub fn font(mut self, font: FontSpec) -> Options {
            self.fonts.ui.push(font);
            self
        }
    }

    fenced! {
        "Appends a font for monospaced text; the first that opens is used and the rest cover the\ncharacters it lacks."; "use guirs::{FontSpec, Options};\n\nlet options = Options::new(\"Editor\").mono_font(FontSpec::Name(\"Menlo\".into()));\nassert_eq!(options.fonts.mono.len(), 1);";
        #[must_use]
        pub fn mono_font(mut self, font: FontSpec) -> Options {
            self.fonts.mono.push(font);
            self
        }
    }

    fenced! {
        "Sets all the fonts: the interface and monospaced lists, their weights, and the stacks\nof the app's own kinds of text."; "use guirs::{FontSet, FontSpec, FontStack, FontWeight, FontWeights, Options};\n\nlet mut fonts = FontSet::default();\nfonts.weights = FontWeights::uniform(FontWeight(450));\nlet body = fonts.add(FontStack::proportional(vec![FontSpec::Name(\"Georgia\".into())]));\nlet options = Options::new(\"Reader\").fonts(fonts);\nassert_eq!(options.fonts.stacks.len(), 1);\n# let _ = body;";
        #[must_use]
        pub fn fonts(mut self, fonts: FontSet) -> Options {
            self.fonts = fonts;
            self
        }
    }
}

fenced! {
    "Why running failed."; "use guirs::Offscreen;\n\nif let Err(error) = Offscreen::new(200.0, 100.0, 1.0) {\n    eprintln!(\"cannot create the drawing target: {error}\");\n}";
    /// Why running failed.
    ///
    /// Since roadmap phase 5.4 this is a typed enum; before, it was a struct
    /// wrapping a string. This is a public API change: code that relied on the
    /// struct must now match the variants below. New variants may be added over
    /// time, so match with a wildcard arm (`_`) to stay forward-compatible.
    ///
    /// # Examples
    ///
    /// ```
    /// use guirs::Error;
    ///
    /// if let Err(error) = guirs::Offscreen::new(200.0, 100.0, 1.0) {
    ///     match error {
    ///         Error::Font(reason) => eprintln!("no font: {reason}"),
    ///         _ => eprintln!("cannot run: {error}"),
    ///     }
    /// }
    /// ```
    #[derive(Debug)]
    #[non_exhaustive]
    pub enum Error {
        /// No usable font was found; the reason.
        Font(String),
        /// A window could not be created or run; the platform's description.
        Window(String),
        /// The event loop could not be created or run; the platform's description.
        EventLoop(String),
        /// Reading or writing a file failed.
        Io(std::io::Error),
        /// Anything else, with the platform's or renderer's description.
        Other(String),
    }
}

impl Error {
    /// Builds an [`Error::Other`] from any message, so a caller that only has
    /// a description needs no variant choice.
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other(message.into())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Font(reason)
            | Error::Window(reason)
            | Error::EventLoop(reason)
            | Error::Other(reason) => f.write_str(reason),
            Error::Io(error) => std::fmt::Display::fmt(error, f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<guirs_render::Error> for Error {
    fn from(error: guirs_render::Error) -> Self {
        match error {
            guirs_render::Error::NoFont { .. } => Self::Font(error.to_string()),
            _ => Self::Other(error.to_string()),
        }
    }
}

impl From<String> for Error {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

impl From<&str> for Error {
    fn from(message: &str) -> Self {
        Self::Other(message.to_string())
    }
}

fenced! {
    doc "Opens the main window and runs `app` until it quits: by default once all windows close (see\n[`App::update`]), or with [`Ui::quit`].\n\n# Errors\n\nIf the event loop, window or renderer cannot be created, for example without a font."; tag "no_run"; ex "use guirs::{App, Options, Ui};\n\nstruct Hello;\n\nimpl App for Hello {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.heading(\"Hello\");\n    }\n}\n\nfn main() -> Result<(), guirs::Error> {\n    guirs::run(Options::new(\"Hello\").size(480, 320), Hello)\n}";
    #[cfg(not(target_os = "android"))]
    pub fn run(options: Options, app: impl App) -> Result<(), Error> {
        let mut builder = EventLoop::<runner::Event>::with_user_event();
        crate::platform::prepare_event_loop(&mut builder);
        let event_loop = builder
            .build()
            .map_err(|e| Error::EventLoop(e.to_string()))?;
        drive(event_loop, options, app)
    }
}

fenced! {
    doc "Runs `app` without opening a window, for an app that lives in the tray or menu bar: its\n[`App::update`] opens windows when needed and keeps it running while none is open.\n\n`options` gives the theme, appearance, fonts, keymap and locale that all windows share; the\nrest applies to no window. With the default `update`, the app quits at once.\n\nOn macOS, an app bundle whose `Info.plist` sets `LSUIElement` shows no Dock icon. Not available\non iOS, Android and the web, where the system shows the app in a window.\n\n# Errors\n\nIf the event loop cannot be created; a window that cannot open later is reported on standard\nerror."; tag "no_run"; ex "use guirs::{App, AppControl, Options, Ui, Window};\n\nstruct Reminder {\n    opened: bool,\n}\n\nimpl App for Reminder {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.text(\"Time for a break\");\n    }\n\n    fn update(&mut self, app: &mut AppControl<'_>) {\n        // Open the window once, then keep running after it closes.\n        if !std::mem::replace(&mut self.opened, true) {\n            app.open_window(Window::named(\"reminder\"), Options::new(\"Reminder\"));\n        }\n    }\n}\n\nfn main() -> Result<(), guirs::Error> {\n    guirs::run_in_background(Options::new(\"Reminder\"), Reminder { opened: false })\n}";
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32")))]
    pub fn run_in_background(options: Options, app: impl App) -> Result<(), Error> {
        let mut builder = EventLoop::<runner::Event>::with_user_event();
        crate::platform::prepare_event_loop(&mut builder);
        let event_loop = builder
            .build()
            .map_err(|e| Error::EventLoop(e.to_string()))?;
        let runner = Runner::new(options, app, event_loop.create_proxy(), false);
        run_loop(event_loop, runner)
    }
}

/// The Android application handle.
#[cfg(target_os = "android")]
pub use winit::platform::android::activity::AndroidApp;

fenced! {
    doc "Runs `app` on Android until the activity ends.\n\n`android` comes from `android_main`. Suspending releases the window but keeps interface state.\n\n# Errors\n\nIf the event loop, window or renderer cannot be created, for example without a font."; tag "no_run"; ex "use guirs::{AndroidApp, App, Options, Ui};\n\nstruct Hello;\n\nimpl App for Hello {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        ui.heading(\"Hello\");\n    }\n}\n\n#[unsafe(no_mangle)]\nfn android_main(android: AndroidApp) {\n    guirs::run(android, Options::new(\"Hello\"), Hello).unwrap();\n}";
    #[cfg(target_os = "android")]
    pub fn run(android: AndroidApp, options: Options, app: impl App) -> Result<(), Error> {
        use winit::platform::android::EventLoopBuilderExtAndroid;
        crate::platform::android::set_app(&android);
        let event_loop = EventLoop::<runner::Event>::with_user_event()
            .with_android_app(android)
            .build()
            .map_err(|e| Error::EventLoop(e.to_string()))?;
        drive(event_loop, options, app)
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn drive(
    event_loop: EventLoop<runner::Event>,
    options: Options,
    app: impl App,
) -> Result<(), Error> {
    let runner = Runner::new(options, app, event_loop.create_proxy(), true);
    run_loop(event_loop, runner)
}

#[cfg(not(target_arch = "wasm32"))]
fn run_loop<A: App>(
    event_loop: EventLoop<runner::Event>,
    mut runner: Runner<A>,
) -> Result<(), Error> {
    event_loop.run_app(&mut runner).map_err(|e| Error::EventLoop(e.to_string()))?;
    runner.error.take().map_or(Ok(()), Err)
}

/// The browser owns the event loop, so this returns once the app is scheduled.
#[cfg(target_arch = "wasm32")]
fn drive(
    event_loop: EventLoop<runner::Event>,
    options: Options,
    app: impl App,
) -> Result<(), Error> {
    use winit::platform::web::EventLoopExtWebSys;
    crate::platform::web::log_panics();
    let runner = Runner::new(options, app, event_loop.create_proxy(), true);
    event_loop.spawn_app(runner);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Plain;

    impl App for Plain {
        fn ui(&mut self, _: &mut Ui<'_>) {}
    }

    #[test]
    fn by_default_an_app_quits_once_no_window_is_open() {
        let waker = Waker::new(|| {});
        let quits = |windows: &[Window]| {
            let mut requests = Requests::default();
            Plain.update(&mut AppControl::new(
                windows,
                &[],
                &|_| false,
                &waker,
                false,
                &mut requests,
            ));
            requests.quit
        };
        assert!(!quits(&[Window::MAIN]));
        assert!(quits(&[]));
    }

    #[test]
    fn a_window_closes_after_the_windows_over_it() {
        let (settings, find, palette) = (
            Window::named("settings"),
            Window::named("find"),
            Window::named("palette"),
        );
        let windows = [
            (Window::MAIN, None),
            (settings, Some(Window::MAIN)),
            (find, Some(settings)),
            (palette, None),
        ];
        assert_eq!(
            runner::closing(&windows, Window::MAIN),
            [find, settings, Window::MAIN]
        );
        assert_eq!(runner::closing(&windows, palette), [palette]);
    }

    #[test]
    fn a_window_over_a_hidden_one_hides_with_it() {
        let (settings, find) = (Window::named("settings"), Window::named("find"));
        let windows = |main_hidden, find_hidden| {
            runner::visible(&[
                (Window::MAIN, None, main_hidden),
                (settings, Some(Window::MAIN), false),
                (find, Some(settings), find_hidden),
            ])
        };
        assert_eq!(windows(false, false), [true, true, true]);
        assert_eq!(windows(true, false), [false, false, false]);
        assert_eq!(
            windows(false, true),
            [true, true, false],
            "hidden on its own"
        );
    }

    #[test]
    fn error_variants_hold_their_reasons() {
        assert!(matches!(Error::Font("no font".into()), Error::Font(_)));
        assert!(matches!(
            Error::Window("cannot create".into()),
            Error::Window(_)
        ));
        assert!(matches!(
            Error::EventLoop("cannot build".into()),
            Error::EventLoop(_)
        ));
        assert!(matches!(Error::Other("surprise".into()), Error::Other(_)));
        let io = Error::Io(std::io::Error::other("disk full"));
        assert!(matches!(io, Error::Io(_)));
    }

    #[test]
    fn error_display_prints_the_reason() {
        assert_eq!(Error::Font("no font".into()).to_string(), "no font");
        assert_eq!(
            Error::Window("cannot create".into()).to_string(),
            "cannot create"
        );
        assert_eq!(
            Error::EventLoop("cannot build".into()).to_string(),
            "cannot build"
        );
        assert_eq!(Error::Other("surprise".into()).to_string(), "surprise");
        let io = Error::Io(std::io::Error::other("disk full"));
        assert_eq!(io.to_string(), "disk full");
    }

    #[test]
    fn io_errors_convert_into_the_io_variant() {
        use std::error::Error as _;
        let error = Error::from(std::io::Error::other("disk full"));
        match &error {
            Error::Io(inner) => {
                assert_eq!(inner.to_string(), "disk full");
                assert_eq!(
                    error.source().map(|s| s.to_string()),
                    Some("disk full".into())
                );
            }
            _ => panic!("expected the Io variant"),
        }
    }

    #[test]
    fn renderer_errors_map_by_kind() {
        let no_font = Error::from(guirs_render::Error::NoFont { tried: vec![] });
        assert!(matches!(no_font, Error::Font(_)));
        let surface = Error::from(guirs_render::Error::Surface("broken".into()));
        assert!(matches!(surface, Error::Other(_)));
    }

    #[test]
    fn other_builds_from_any_message() {
        assert!(matches!(Error::other("a message"), Error::Other(_)));
        assert!(matches!(Error::from("owned".to_string()), Error::Other(_)));
        assert!(matches!(Error::from("borrowed"), Error::Other(_)));
        assert_eq!(Error::other("a message").to_string(), "a message");
    }
}
