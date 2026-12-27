//! Windows: identity, opening and closing, the title bar, focus, asking for attention, the
//! screens, the native handle, and the application badge.

use std::fmt::Display;
use std::hash::Hash;

use guirs_render::Rect;
use winit::raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle,
};

use crate::app::Options;
use crate::id::Id;
use crate::platform;
use crate::style::Length;
use crate::ui::{Bitmap, Ui};

fenced! {
    "Where the window buttons of an [integrated title bar](Options::integrated_title_bar) are, in\nlogical pixels; returned by [`Ui::title_bar_insets`].\n\nKeep the controls of a bar at the top of the window [`left`](Self::left) and\n[`right`](Self::right) clear of the buttons, and make the bar at least [`height`](Self::height)\ntall so that its contents line up with them. All are zero with the system title bar and in\nfull screen."; "use guirs::TitleBarInsets;\n\nlet insets = TitleBarInsets::new(78.0, 0.0, 28.0);\nassert_eq!((insets.left, insets.right, insets.height), (78.0, 0.0, 28.0));";
    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    #[non_exhaustive]
    pub struct TitleBarInsets {
        /// The width the window buttons take at the left, with their margins.
        pub left: f32,
        /// The width the window buttons take at the right, with their margins.
        pub right: f32,
        /// The height of the title bar.
        pub height: f32,
    }
}

impl TitleBarInsets {
    fenced! {
        "Insets of `left`, `right` and `height`, as a host sets with\n[`Context::set_title_bar_insets`](crate::Context::set_title_bar_insets)."; "use guirs::TitleBarInsets;\n\nlet insets = TitleBarInsets::new(72.0, 0.0, 28.0);\nassert_eq!(insets.height, 28.0);";
        pub const fn new(left: f32, right: f32, height: f32) -> TitleBarInsets {
            TitleBarInsets {
                left,
                right,
                height,
            }
        }
    }
}

documented! {
    "A screen, in logical pixels as [`Ui::window_position`] counts them; returned by\n[`Ui::monitors`] and [`Ui::window_monitor`].\n\nScreens of different scales sit side by side in these coordinates, as they are arranged in\nthe system's settings, each as many logical pixels wide as its scale gives it."; "// A panel at the top right of the screen the window is on, clear of the menu bar and Dock.\nif let Some(monitor) = ui.window_monitor() {\n    let area = monitor.work_area;\n    ui.set_window_position(area.right() - 320.0 - 16.0, area.y + 16.0);\n}";
    #[derive(Debug, Clone, Copy, PartialEq)]
    #[non_exhaustive]
    pub struct Monitor {
        /// The whole screen.
        pub bounds: Rect,
        /// The part of it windows go in: without the menu bar, the Dock or the taskbar. The whole
        /// screen where the system does not tell, as on Wayland.
        pub work_area: Rect,
        /// Physical pixels per logical pixel: 2 on a Retina screen.
        pub scale: f32,
        /// Whether it is the main screen. None is on Wayland.
        pub primary: bool,
    }
}

fenced! {
    "A window of the application.\n\nThe main window opened by [`run`](crate::run) is [`Window::MAIN`]. Other windows are opened by\nname with [`Ui::open_window`], or with [`AppControl::open_window`](crate::AppControl::open_window)\nwhen no window is being built.\n\nAll windows share one [`App`](crate::App): every window calls [`App::ui`](crate::App::ui) when\nit draws a frame, and [`Ui::window`] tells which window is being built."; "use guirs::{App, Options, Ui, Window};\n\n#[derive(Default)]\nstruct Notes {\n    autosave: bool,\n}\n\nimpl App for Notes {\n    fn ui(&mut self, ui: &mut Ui<'_>) {\n        if ui.window() == Window::named(\"settings\") {\n            ui.switch(&mut self.autosave, \"Autosave\");\n            return;\n        }\n        if ui.button(\"Settings…\").clicked() {\n            ui.open_window(Window::named(\"settings\"), Options::new(\"Settings\").size(360, 240));\n        }\n    }\n}\n# guirs::doctest::run(Notes::default());";
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Window(Id);
}

impl Window {
    /// The main window: the one opened by [`run`](crate::run).
    pub const MAIN: Window = Window(Id::ROOT);

    fenced! {
        "Returns the window named `key`. The same name is always the same window."; "use guirs::Window;\n\nassert_eq!(Window::named(\"settings\"), Window::named(\"settings\"));\nassert_ne!(Window::named(\"settings\"), Window::MAIN);\n// Several windows of the same kind can be told apart by number.\nassert_ne!(Window::named((\"document\", 1)), Window::named((\"document\", 2)));";
        pub fn named(key: impl Hash) -> Window {
            Window(Id::ROOT.with(("window", key)))
        }
    }
}

impl Ui<'_> {
    documented! {
        "Returns the window being built."; ""; "if ui.window() == Window::MAIN {\n    ui.title(\"Main window\");\n} else {\n    ui.title(\"Settings\");\n}";
        pub fn window(&self) -> Window {
            self.ctx.window
        }
    }

    documented! {
        "Opens `window` after this frame, or raises it if open, showing it if\n[hidden](Self::hide_window).\n\nThe settings of the window itself in `options` apply to the new window, such as its title,\nsize, position and decorations. All windows share the theme, appearance, fonts, keymap and\nlocale, and these settings in `options` are ignored. iOS and Android have a single window,\nand the request is ignored there."; ""; "if ui.button(\"About\").clicked() {\n    let options = Options::new(\"About\").size(320, 200).resizable(false);\n    ui.open_window(Window::named(\"about\"), options);\n}";
        pub fn open_window(&mut self, window: Window, options: Options) {
            self.ctx.open_windows.push((window, options));
        }
    }

    documented! {
        "Closes this window after the frame without asking\n[`App::close_requested`](crate::App::close_requested). After the last one, the app quits\nunless [`App::update`](crate::App::update) keeps it running. The close button of a title\nbar of the app's own asks with [`Self::request_close`] instead."; "if ui.button(\"Done\").clicked() {\n    ui.close_window();\n}";
        pub fn close_window(&mut self) {
            self.ctx.close_window = true;
        }
    }

    documented! {
        "Closes this window after the frame as the close button of the system's title bar does:\n[`App::close_requested`](crate::App::close_requested) is asked first, for the windows\n[over it](crate::Options::parent) and then this one, and either all close or none does.\nUse it for the close button of a title bar of the app's own."; "if ui.button(\"Close\").ghost().clicked() {\n    ui.request_close();\n}";
        pub fn request_close(&mut self) {
            self.ctx.request_close = true;
        }
    }

    documented! {
        "Hides this window after the frame without closing it: it keeps its state, such as scroll\npositions and text being edited, and the windows [over it](crate::Options::parent) hide\nwith it. It stays open, so the app keeps running, as one in the tray or menu bar does.\n[`AppControl::show_window`](crate::AppControl::show_window),\n[`AppControl::focus_window`](crate::AppControl::focus_window) and opening it again show it.\nIgnored on Wayland, which cannot hide a window once shown, on the web and on mobile."; "if ui.button(\"Hide to tray\").clicked() {\n    ui.hide_window();\n}";
        pub fn hide_window(&mut self) {
            self.ctx.hide_window = true;
        }
    }

    documented! {
        "Returns whether the window `window` is open."; ""; "let settings = Window::named(\"settings\");\nlet open = ui.is_window_open(settings);\nif ui.button(\"Settings…\").disabled(open).clicked() {\n    ui.open_window(settings, Options::new(\"Settings\"));\n}";
        pub fn is_window_open(&self, window: Window) -> bool {
            self.ctx.windows.contains(&window)
        }
    }

    documented! {
        "Where the window buttons of an [integrated title bar](Options::integrated_title_bar) are.\nAll are zero with the system title bar and in full screen."; "let bar = ui.title_bar_insets();\nui.row().min_h(bar.height).pl(bar.left).pr(bar.right).drag_window().children(|ui| {\n    ui.text(\"Notes\");\n});";
        pub fn title_bar_insets(&self) -> TitleBarInsets {
            self.ctx.title_bar_insets
        }
    }

    documented! {
        "Returns where the window is on the screen: its top left corner, with the title bar, in\nlogical pixels, as [`Options::position`] takes it. Keep it to open the window at the same\nplace the next time. `None` where the system does not tell: on Wayland, the web and mobile."; "# let mut saved = None;"; "if let Some(position) = ui.window_position() {\n    saved = Some((position, ui.window_size()));\n}";
        pub fn window_position(&self) -> Option<(f32, f32)> {
            self.ctx.position_read.set(true);
            self.ctx.window_position
        }
    }

    documented! {
        "Returns the screens, the main one among them, read when first asked for and again when\nscreens are connected, removed or rearranged, or their work areas change. Empty where the\nsystem does not tell: on the web and mobile, and without a window."; "# let saved = (2400.0, 300.0);"; "// Back from a screen that is no longer connected.\nlet monitors = ui.monitors();\nlet shown = monitors.iter().any(|m| m.work_area.contains(saved.0, saved.1));\nif !monitors.is_empty() && !shown {\n    ui.set_window_position(64, 64);\n}";
        pub fn monitors(&self) -> &[Monitor] {
            self.screens().map_or(&[], |(monitors, _)| monitors)
        }
    }

    documented! {
        "Returns the screen the window is on, the one with most of it. `None` where\n[`monitors`](Self::monitors) is empty."; "if let Some(monitor) = ui.window_monitor() {\n    let (w, h) = (monitor.work_area.w * 0.8, monitor.work_area.h * 0.8);\n    ui.set_window_size(w, h);\n}";
        pub fn window_monitor(&self) -> Option<Monitor> {
            let bounds = platform::screens::bounds(&self.ctx.native.as_ref()?.current_monitor()?);
            let (monitors, physical) = self.screens()?;
            let at = physical.iter().position(|&b| b == bounds)?;
            monitors.get(at).copied()
        }
    }

    /// The screens and their bounds in physical pixels, read once until they change.
    fn screens(&self) -> Option<&(Vec<Monitor>, Vec<Rect>)> {
        let window = self.ctx.native.as_ref()?;
        Some(self.ctx.monitors.get_or_init(|| platform::monitors(window)))
    }

    documented! {
        "Moves the window after the frame, so that its top left corner is at (`x`, `y`) on the\nscreen, in logical pixels. Ignored on Wayland, where a window cannot place itself, and on\nmobile."; "if ui.button(\"Move to the corner\").clicked() {\n    ui.set_window_position(24, 24);\n}";
        pub fn set_window_position(&mut self, x: impl Length, y: impl Length) {
            self.ctx.move_window = Some((x.px(), y.px()));
        }
    }

    documented! {
        "Resizes the window after the frame, so that its content is `width` × `height` logical\npixels, within its minimum and maximum size. Ignored on mobile."; "# let mut compact = false;"; "if ui.checkbox(&mut compact, \"Compact\").changed() {\n    let (width, height) = if compact { (240, 120) } else { (560, 460) };\n    ui.set_window_size(width, height);\n}";
        pub fn set_window_size(&mut self, width: impl Length, height: impl Length) {
            self.ctx.resize_window = Some((width.px(), height.px()));
        }
    }

    documented! {
        "Sets the smallest size of the content, in logical pixels, after the frame, as
[`Options::min_size`] does when the window opens. A limit set stays until it is set to
another; the window never shrinks below it, and [`Self::set_window_size`] keeps within it.
Ignored on mobile."; "if ui.button(\"Compact mode\").clicked() {
    ui.set_window_min_size(240, 160);
    ui.set_window_max_size(240, 160);
}";
        pub fn set_window_min_size(&mut self, width: impl Length, height: impl Length) {
            self.ctx.min_window = Some((width.px(), height.px()));
        }
    }

    documented! {
        "Sets the largest size of the content, in logical pixels, after the frame, as
[`Options::max_size`] does when the window opens. A limit set stays until it is set to
another; the window never grows beyond it, and [`Self::set_window_size`] keeps within it.
Ignored on mobile."; "if ui.button(\"Limit size\").clicked() {
    ui.set_window_max_size(480, 640);
}";
        pub fn set_window_max_size(&mut self, width: impl Length, height: impl Length) {
            self.ctx.max_window = Some((width.px(), height.px()));
        }
    }

    documented! {
        "Sets whether the user can resize the window after the frame, as [`Options::resizable`]
does when the window opens. The window keeps resizable by [`Self::set_window_size`].
Ignored on the web and mobile."; "# let mut locked = false;"; "if ui.checkbox(&mut locked, \"Lock the layout\").changed() {
    ui.set_window_resizable(!locked);
}";
        pub fn set_window_resizable(&mut self, resizable: bool) {
            self.ctx.resizable_window = Some(resizable);
            self.ctx.window_resizable = resizable;
        }
    }

    documented! {
        "Sets whether the window has the system's title bar and border after the frame, as
[`Options::decorations`] does when the window opens. Without them, let a part of the
interface move the window with [`Container::drag_window`](crate::Container::drag_window).
Ignored on the web and mobile."; "# let mut chromeless = false;"; "if ui.checkbox(&mut chromeless, \"Hide the title bar\").changed() {
    ui.set_window_decorations(!chromeless);
}";
        pub fn set_window_decorations(&mut self, decorations: bool) {
            self.ctx.decorations_window = Some(decorations);
            self.ctx.window_decorations = decorations;
        }
    }

    documented! {
        "Sets the title bar and taskbar icon after the frame, as [`Options::icon`] does when the
window opens, or with [`None`] removes it. Windows and Linux; macOS uses the app bundle's
icon."; "use guirs::Bitmap;

let blue = [37_u8, 99, 235, 255].repeat(16 * 16);
let icon = Bitmap::from_rgba(16, 16, blue).unwrap();
ui.set_window_icon(Some(icon));";
        pub fn set_window_icon(&mut self, icon: Option<Bitmap>) {
            self.ctx.icon_window = Some(icon);
        }
    }

    documented! {
        "Minimizes the window after the frame, as the minimize button of the system's title bar\ndoes. [`Self::focus_window`] brings it back. Ignored on the web and mobile, and for a window\nopened over another with [`Options::parent`], which minimizes with it."; "if ui.button(\"Minimize\").clicked() {\n    ui.minimize_window();\n}";
        pub fn minimize_window(&mut self) {
            self.ctx.minimize_window = true;
        }
    }

    documented! {
        "Returns whether the window is maximized, or on macOS zoomed, so that a title bar of the\napp's own shows its maximize button as a restore button. Always `false` on the web and\nmobile."; "let maximized = ui.window_maximized();\nif ui.button(if maximized { \"Restore\" } else { \"Maximize\" }).clicked() {\n    ui.set_window_maximized(!maximized);\n}";
        pub fn window_maximized(&self) -> bool {
            self.ctx.window_maximized
        }
    }

    documented! {
        "Maximizes the window after the frame, or with `false` restores it, as the maximize button\nof the system's title bar does. On macOS the window zooms to fill the screen apart from\nthe menu bar and the Dock; full screen is [`Self::set_fullscreen`]. To open a window\nmaximized, use [`Options::maximized`]. Ignored on the web and mobile."; "if ui.button(\"Maximize\").clicked() {\n    ui.set_window_maximized(true);\n}";
        pub fn set_window_maximized(&mut self, maximized: bool) {
            self.ctx.maximize_window = Some(maximized);
        }
    }

    /// Returns whether the window was last set to full screen via [`Self::set_fullscreen`].
    pub fn window_fullscreen(&self) -> bool {
        self.ctx.window_fullscreen
    }

    /// Returns whether the window was last set to stay on top via [`Self::set_always_on_top`].
    pub fn window_always_on_top(&self) -> bool {
        self.ctx.window_always_on_top
    }

    /// Returns whether the window was last set to show system decorations via
    /// [`Self::set_window_decorations`].
    pub fn window_decorations(&self) -> bool {
        self.ctx.window_decorations
    }

    /// Returns whether the window was last set to be user-resizable via
    /// [`Self::set_window_resizable`].
    pub fn window_resizable(&self) -> bool {
        self.ctx.window_resizable
    }

    /// Toggles between maximized/zoomed and restored window states.
    pub fn toggle_window_maximized(&mut self) {
        self.set_window_maximized(!self.window_maximized());
    }

    /// Toggles full screen mode using the last requested state.
    pub fn toggle_fullscreen(&mut self) {
        self.set_fullscreen(!self.window_fullscreen());
    }

    /// Toggles always-on-top mode using the last requested state.
    pub fn toggle_always_on_top(&mut self) {
        self.set_always_on_top(!self.window_always_on_top());
    }

    /// Centers the window on its current monitor's work area, when monitor info is available.
    pub fn center_window(&mut self) {
        if let Some(monitor) = self.window_monitor() {
            let (w, h) = self.window_size();
            let area = monitor.work_area;
            let x = area.x + ((area.w - w) * 0.5).max(0.0);
            let y = area.y + ((area.h - h) * 0.5).max(0.0);
            self.set_window_position(x, y);
        }
    }

    documented! {
        "Lets the pointer through the window to what is behind it, or stops doing so; see\n[`Options::click_through`]. A window the pointer goes through gets no clicks to turn this\noff with: do it from another window, a shortcut or a timer, through the state the windows\nshare. Ignored on the web and mobile."; "# let mut locked = false;"; "if ui.window() == Window::named(\"overlay\") {\n    ui.set_click_through(locked);\n} else {\n    ui.switch(&mut locked, \"Lock the overlay\");\n}";
        pub fn set_click_through(&mut self, click_through: bool) {
            self.ctx.click_through = Some(click_through);
        }
    }

    documented! {
        "Moves the window with the pointer while it is held down, as dragging a title bar does. Call\nit while something of the app's own is pressed, such as a drawn handle or the body of a\nsmall floating window: the window moves once the pointer has gone further than a click\nmoves, so a press let go before that is still a click, and a right click stays the app's.\nFor a title bar, use [`Container::drag_window`](crate::Container::drag_window). Mobile and\nthe web ignore it."; "let (_, body) = ui.column().w(48).h(48).children_with_response(|_| {});\nif body.pressed() {\n    ui.drag_window();\n}\nif body.clicked() {\n    // Open the main window.\n}\nif body.secondary_clicked() {\n    // Show a menu of the app's own.\n}";
        pub fn drag_window(&mut self) {
            if !platform::MOBILE && cfg!(not(target_arch = "wasm32")) {
                self.ctx.move_window_with_press();
            }
        }
    }

    documented! {
        "Shows the window's system menu after the frame, with its top left corner at (`x`, `y`) in\nthe window, in logical pixels: restore, move, size, minimize, maximize and close, as the\ntitle bar's menu on Windows. A right click on the empty space of a\n[title bar](crate::Container::drag_window) and Alt + Space show it already; call it for an\napp icon in a title bar of the app's own. Ignored elsewhere than on Windows."; ""; "let icon = ui.button(\"Window menu\").icon(IconName::Menu).icon_only().ghost();\nlet icon = icon.tooltip(\"Window menu\").response();\nif icon.clicked() {\n    let at = icon.rect();\n    ui.show_window_menu(at.x, at.bottom());\n}";
        pub fn show_window_menu(&mut self, x: impl Length, y: impl Length) {
            self.ctx.window_menu = Some((x.px(), y.px()));
        }
    }

    documented! {
        "Returns whether this window has the keyboard, that is, whether it is the active window. A\ntitle bar of the app's own can dim when it is not, as the system's does."; "let focused = ui.window_focused();\nui.text(\"Notes\").when(!focused, |title| title.muted());";
        pub fn window_focused(&self) -> bool {
            self.ctx.window_focused
        }
    }

    documented! {
        "Brings this window to the front and gives it the keyboard after the frame, restoring it if\nit is minimized: for example when the user picks a notification about it. Call it once,\nwhen that happens.\n\nWayland lets a window take focus only from the user's own action, so there the window\nasks for attention instead, as with [`Attention::Informational`]. Ignored on the web and\nmobile."; "# let mut picked_notification = true;"; "if std::mem::take(&mut picked_notification) {\n    ui.focus_window();\n}";
        pub fn focus_window(&mut self) {
            self.ctx.focus_window = true;
        }
    }

    documented! {
        "Asks for the user's attention without taking focus, for example while waiting for their\napproval. See [`Attention`] for what each system shows. The request ends when the window\nis focused or with [`Self::cancel_attention`].\n\nAsking again while a request is on does not restart it, so it can be asked every frame\nwhile waiting; once the window has been focused, asking again makes a new request. A\nfocused window does not ask. Ignored on the web and mobile."; "# let waiting = true;"; "if waiting {\n    ui.request_attention(Attention::Critical);\n}";
        pub fn request_attention(&mut self, attention: Attention) {
            self.ctx.attention = Some(Some(attention));
        }
    }

    documented! {
        "Stops asking for attention, as requested with [`Self::request_attention`]. Wayland ends a\nrequest only when the window is focused."; "if ui.button(\"Approve\").clicked() {\n    ui.cancel_attention();\n}";
        pub fn cancel_attention(&mut self) {
            self.ctx.attention = Some(None);
        }
    }

    documented! {
        "Shows `text`, such as a count of unread items, on the application's icon after the frame:\nin the Dock on macOS, and over each window's taskbar button on Windows, where it fits\nabout two characters. The badge stays until changed or [`Self::clear_badge`]. Setting the\nsame text again, as every frame may, costs nothing. Ignored on Linux, which has no common\nbadge, on the web and on mobile."; "# let unread = 3;"; "if unread > 0 {\n    ui.set_badge(unread);\n} else {\n    ui.clear_badge();\n}";
        pub fn set_badge(&mut self, text: impl Display) {
            self.ctx.badge.set(text);
        }
    }

    documented! {
        "Removes the badge shown with [`Self::set_badge`]."; "if ui.button(\"Mark all as read\").clicked() {\n    ui.clear_badge();\n}";
        pub fn clear_badge(&mut self) {
            self.ctx.badge.clear();
        }
    }
}

fenced! {
    "How a window asks for attention with [`Ui::request_attention`]."; "use guirs::Attention;\n\nassert_ne!(Attention::Informational, Attention::Critical);";
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum Attention {
        /// A passing signal: the Dock icon bounces once on macOS, and the taskbar button flashes on
        /// Windows. Linux marks the window as urgent.
        Informational,
        /// Until the user responds: the Dock icon bounces until the application is active on macOS,
        /// and the window and its taskbar button flash on Windows. Linux marks the window as urgent.
        Critical,
    }
}

/// The native window being drawn, for platform APIs and libraries that take one: to parent a
/// system dialog, or to bring the window forward from code of the app's own. Unavailable without
/// a window.
///
/// # Examples
///
/// ```
/// use guirs::raw_window_handle::{HasWindowHandle, RawWindowHandle};
///
/// # guirs::doctest::show(move |ui| {
/// if let Ok(handle) = ui.window_handle() {
///     if let RawWindowHandle::Win32(win32) = handle.as_raw() {
///         let _hwnd = win32.hwnd;
///     }
/// }
/// # });
/// ```
impl HasWindowHandle for Ui<'_> {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        self.ctx.native.as_ref().ok_or(HandleError::Unavailable)?.window_handle()
    }
}

/// The display connection of the window being drawn, which a Wayland or X11 handle needs along
/// with it. Unavailable without a window.
impl HasDisplayHandle for Ui<'_> {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        self.ctx.native.as_ref().ok_or(HandleError::Unavailable)?.display_handle()
    }
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::context::Context;
    use crate::offscreen::Offscreen;
    use crate::theme::Theme;
    use crate::ui::{Bitmap, Ui};

    /// Sets each dynamic window setting on its first frame, then keeps still; `clear` drops the
    /// icon on a later frame.
    struct Sizer {
        set: bool,
        clear: bool,
    }

    impl App for Sizer {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if self.set {
                ui.set_window_min_size(480, 320);
                ui.set_window_max_size(960, 640);
                ui.set_window_resizable(false);
                ui.set_window_decorations(false);
                let blue = [37_u8, 99, 235, 255].repeat(4);
                ui.set_window_icon(Some(Bitmap::from_rgba(2, 2, blue).unwrap()));
                self.set = false;
            }
            if self.clear {
                ui.set_window_icon(None);
                self.clear = false;
            }
        }
    }

    #[test]
    fn dynamic_window_setters_reach_the_frame_output_once() {
        let mut target = Offscreen::new(200.0, 100.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::light());
        let mut app = Sizer {
            set: true,
            clear: false,
        };

        let output = ctx.frame(&mut target, &mut app);
        assert_eq!(output.window_min_size, Some((480.0, 320.0)));
        assert_eq!(output.window_max_size, Some((960.0, 640.0)));
        assert_eq!(output.window_resizable, Some(false));
        assert_eq!(output.window_decorations, Some(false));
        assert!(matches!(output.window_icon, Some(Some(_))));

        // Set once, not every frame, and the icon can be removed again.
        app.clear = true;
        let output = ctx.frame(&mut target, &mut app);
        assert_eq!(output.window_min_size, None);
        assert_eq!(output.window_max_size, None);
        assert_eq!(output.window_resizable, None);
        assert_eq!(output.window_decorations, None);
        assert_eq!(output.window_icon, Some(None));
    }

    #[test]
    fn lock_and_unlock_resizable_updates_state_and_output() {
        struct LockToggle {
            step: u8,
            seen_resizable: bool,
        }
        impl App for LockToggle {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                match self.step {
                    0 => {
                        ui.set_window_resizable(false);
                        self.seen_resizable = ui.window_resizable();
                    }
                    1 => {
                        assert!(!ui.window_resizable());
                        ui.set_window_resizable(true);
                        self.seen_resizable = ui.window_resizable();
                    }
                    _ => {
                        self.seen_resizable = ui.window_resizable();
                    }
                }
            }
        }

        let mut target = Offscreen::new(200.0, 100.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::light());
        let mut app = LockToggle {
            step: 0,
            seen_resizable: true,
        };

        let out1 = ctx.frame(&mut target, &mut app);
        assert_eq!(out1.window_resizable, Some(false));
        assert!(!app.seen_resizable);

        app.step = 1;
        let out2 = ctx.frame(&mut target, &mut app);
        assert_eq!(out2.window_resizable, Some(true));
        assert!(app.seen_resizable);

        app.step = 2;
        let out3 = ctx.frame(&mut target, &mut app);
        assert_eq!(out3.window_resizable, None);
        assert!(app.seen_resizable);
    }
}
