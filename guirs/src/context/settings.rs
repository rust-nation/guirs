//! Interface settings: theme, appearance, locale, insets, keymap, waker and windows.

use std::sync::Arc;

use guirs_render::TextAntialias;

use super::Context;
use crate::action::Keymap;
use crate::app::{Appearance, TextScale, Waker};
use crate::locale::Locale;
use crate::theme::{TEXT_SCALES, Theme};
use crate::window::Window;

impl Context {
    fenced! {
        "Returns the current theme."; "use guirs::{Context, Theme};\n\nlet ctx = Context::new(Theme::light());\nassert_eq!(ctx.theme().accent, Theme::light().accent);";
        pub fn theme(&self) -> &Theme {
            &self.theme
        }
    }

    fenced! {
        "Replaces the theme with `theme` for both light and dark appearance."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_theme(Theme::dark());\nassert!(ctx.theme().is_dark());";
        pub fn set_theme(&mut self, theme: Theme) {
            self.set_themes(theme, theme);
        }
    }

    fenced! {
        "Sets the light and dark themes. The appearance picks one of them."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_themes(Theme::light(), Theme::dark());\nctx.set_system_dark(true);\nassert!(ctx.theme().is_dark());";
        pub fn set_themes(&mut self, light: Theme, dark: Theme) {
            self.themes = [light, dark].map(|theme| theme.with_text_scale(1.0));
            self.resolve_theme();
        }
    }

    fenced! {
        "Sets the window of this interface and the application's open windows.\n\nNew interface state belongs to [`Window::MAIN`], the only window open."; "use guirs::{Context, Theme, Window};\n\nlet mut ctx = Context::new(Theme::light());\nlet settings = Window::named(\"settings\");\nctx.set_windows(settings, &[Window::MAIN, settings]);";
        pub fn set_windows(&mut self, window: Window, open: &[Window]) {
            self.window = window;
            self.windows.clear();
            self.windows.extend_from_slice(open);
        }
    }

    fenced! {
        "Sets the text the framework shows by itself. See [`Locale`]."; "use guirs::{Context, Locale, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_locale(Locale::zh_cn());\nassert_eq!(ctx.locale().cancel, \"取消\");";
        pub fn set_locale(&mut self, locale: Locale) {
            self.settle |= locale != self.locale;
            self.locale = locale;
        }
    }

    fenced! {
        "Returns the text the framework shows by itself."; "use guirs::{Context, Locale, Theme};\n\nlet ctx = Context::new(Theme::light());\nassert_eq!(ctx.locale(), Locale::en());";
        pub fn locale(&self) -> Locale {
            self.locale
        }
    }

    fenced! {
        "Returns the interface zoom factor (1.0 for none)."; "use guirs::{Context, Theme};\n\nlet ctx = Context::new(Theme::light());\nassert_eq!(ctx.zoom(), 1.0);";
        pub fn zoom(&self) -> f32 {
            self.zoom
        }
    }

    fenced! {
        "Sets the interface zoom factor (1.0 for none), scaling everything drawn: from 0.5 to 3, as\nthe text size is, and 1 when not finite. Positions in [`Input`](crate::Input), such as the\npointer, are in the zoomed interface's logical pixels: a host divides its own by the zoom."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_zoom(1.5);\nassert_eq!(ctx.zoom(), 1.5);";
        pub fn set_zoom(&mut self, zoom: f32) {
            let zoom = zoom_within(zoom);
            if zoom != self.zoom {
                self.zoom = zoom;
                self.settle = true;
            }
        }
    }

    pub(crate) fn themes(&self) -> (Theme, Theme) {
        (self.themes[0], self.themes[1])
    }

    fenced! {
        "Returns the current appearance setting."; "use guirs::{Appearance, Context, Theme};\n\nlet ctx = Context::new(Theme::light());\nassert_eq!(ctx.appearance(), Appearance::System);";
        pub fn appearance(&self) -> Appearance {
            self.appearance
        }
    }

    fenced! {
        "Sets the appearance: always light, always dark, or following the system."; "use guirs::{Appearance, Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_themes(Theme::light(), Theme::dark());\nctx.set_appearance(Appearance::Dark);\nassert!(ctx.theme().is_dark());";
        pub fn set_appearance(&mut self, appearance: Appearance) {
            self.appearance = appearance;
            self.resolve_theme();
        }
    }

    fenced! {
        "Returns the text size setting."; "use guirs::{Context, TextScale, Theme};\n\nlet ctx = Context::new(Theme::light());\nassert_eq!(ctx.text_scale(), TextScale::System);";
        pub fn text_scale(&self) -> TextScale {
            self.text_scale
        }
    }

    fenced! {
        "Sets the text size: the system's, as by default, or a fixed scale. The themes' text is\nscaled by it, as [`Theme::with_text_scale`] scales it."; "use guirs::{Context, TextScale, Theme};\n\nlet mut ctx = Context::new(Theme::light().with_font_size(14));\nctx.set_text_scale(TextScale::Fixed(1.5));\nassert_eq!(ctx.theme().font_size, 21.0);";
        pub fn set_text_scale(&mut self, scale: TextScale) {
            self.text_scale = scale;
            self.resolve_theme();
        }
    }

    fenced! {
        "Sets the system's text size, as a scale where 1 gives the platform's sizes. It applies\nwhen the text size follows the system. A window reads it from the platform; an\n[`Offscreen`](crate::Offscreen) target's stays 1 until this is called."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light().with_font_size(14));\n// Windows' text size at 150%.\nctx.set_system_text_scale(1.5);\nassert_eq!(ctx.theme().font_size, 21.0);\nassert_eq!(ctx.theme().text_scale, 1.5);";
        pub fn set_system_text_scale(&mut self, scale: f32) {
            self.system_text_scale = scale;
            self.resolve_theme();
        }
    }

    /// The text scale the themes are shown at.
    pub(crate) fn text_scale_now(&self) -> f32 {
        match self.text_scale {
            TextScale::System => self.system_text_scale,
            TextScale::Fixed(scale) => scale,
        }
    }

    fenced! {
        "Sets how text is antialiased. A window follows the system until this is called."; "use guirs::{Context, TextAntialias, Theme};\n\nlet mut ctx = Context::new(Theme::light());\n// Grayscale whatever the system's settings.\nctx.set_text_antialias(TextAntialias::Grayscale);";
        pub fn set_text_antialias(&mut self, antialias: TextAntialias) {
            self.text_antialias = Some(antialias);
        }
    }

    fenced! {
        "Sets whether the system currently uses a dark appearance.\n\nIt applies when the appearance follows the system."; "use guirs::{Appearance, Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_themes(Theme::light(), Theme::dark());\nctx.set_system_dark(true);\nassert!(ctx.theme().is_dark());\n// A fixed light appearance does not follow the system.\nctx.set_appearance(Appearance::Light);\nassert!(!ctx.theme().is_dark());";
        pub fn set_system_dark(&mut self, dark: bool) {
            self.system_dark = dark;
            self.resolve_theme();
        }
    }

    /// A change during a build triggers another pass.
    pub(super) fn resolve_theme(&mut self) {
        let dark = match self.appearance {
            Appearance::System => self.system_dark,
            Appearance::Light => false,
            Appearance::Dark => true,
        };
        let theme = self.themes[usize::from(dark)].with_text_scale(self.text_scale_now());
        let shown = self.app_theme.unwrap_or(self.theme);
        let heading = self.theme_fade.map_or(shown, |(_, to, _)| to);
        if theme == heading {
            return;
        }
        self.settle = true;
        let recolored = theme.blend(&shown, 0.0) != shown;
        let fades = theme.motion > 0.0 && self.painted_with.is_some() && recolored;
        self.theme_fade = fades.then_some((shown, theme, 0.0));
        let next = if fades {
            shown.blend(&theme, 0.0)
        } else {
            theme
        };
        match &mut self.app_theme {
            Some(app) => *app = next,
            None => self.theme = next,
        }
    }

    /// Moves a theme fade on by the frame's time, over twice the theme's motion.
    pub(super) fn fade_theme(&mut self) {
        let Some((from, to, done)) = &mut self.theme_fade else {
            return;
        };
        *done += self.dt / (2.0 * to.motion);
        if *done >= 1.0 {
            self.theme = *to;
            self.theme_fade = None;
        } else {
            let eased = 1.0 - (1.0 - *done) * (1.0 - *done);
            self.theme = from.blend(to, eased);
        }
    }

    fenced! {
        "Sets the clear insets at the window edges in logical pixels, such as a safe area.\n\nThe background still fills the window."; "use guirs::{Context, Edges, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_insets(Edges {\n    top: 44.0,\n    bottom: 34.0,\n    ..Edges::default()\n});";
        pub fn set_insets(&mut self, insets: crate::style::Edges) {
            self.reveal_focus |= insets != self.insets && self.focus.is_some();
            self.insets = insets;
        }
    }

    fenced! {
        "Sets where the window buttons of an integrated title bar are, in logical pixels, for\n[`Ui::title_bar_insets`](crate::Ui::title_bar_insets). Update it when the window resizes\nor enters full screen."; "use guirs::{Context, Theme, TitleBarInsets};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_title_bar_insets(TitleBarInsets::new(78.0, 0.0, 28.0));";
        pub fn set_title_bar_insets(&mut self, insets: crate::window::TitleBarInsets) {
            self.title_bar_insets = insets;
        }
    }

    fenced! {
        "Sets where the window is on the screen, which\n[`Ui::window_position`](crate::Ui::window_position) returns: its top left corner in logical\npixels, or `None` if unknown. A host sets it when the window opens and whenever it moves."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_window_position(Some((120.0, 80.0)));";
        pub fn set_window_position(&mut self, position: Option<(f32, f32)>) {
            self.window_position = position;
        }
    }

    fenced! {
        "Sets whether the window is maximized, which\n[`Ui::window_maximized`](crate::Ui::window_maximized) returns; `false` until set. A host\nsets it when the window opens and whenever it resizes."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_window_maximized(true);";
        pub fn set_window_maximized(&mut self, maximized: bool) {
            self.window_maximized = maximized;
        }
    }

    fenced! {
        "Sets whether the window has the keyboard, which\n[`Ui::window_focused`](crate::Ui::window_focused) returns; `true` until set. A host sets\nit when the window opens and whenever it gains or loses focus."; "use guirs::{Context, Theme};\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_window_focused(false);";
        pub fn set_window_focused(&mut self, focused: bool) {
            self.window_focused = focused;
        }
    }

    fenced! {
        "Returns the application's keymap. See [`Keymap`]."; "use guirs::{Context, Keymap, Theme};\n\nlet ctx = Context::new(Theme::light());\nassert_eq!(ctx.keymap(), &Keymap::new());";
        pub fn keymap(&self) -> &Keymap {
            &self.keymap
        }
    }

    fenced! {
        "Replaces the keymap. See [`Ui::set_keymap`](crate::Ui::set_keymap)."; "use guirs::{Context, Keymap, Theme};\n\nguirs::actions! {\n    enum Command {\n        Save = \"save\",\n    }\n}\n\nlet mut ctx = Context::new(Theme::light());\nctx.set_keymap(Keymap::new().bind(\"mod-s\", Command::Save));\nassert_eq!(ctx.keymap().keys(Command::Save).count(), 1);";
        pub fn set_keymap(&mut self, keymap: Keymap) {
            if *self.keymap != keymap {
                self.keymap = Arc::new(keymap);
                self.settle = true;
            }
        }
    }

    pub(crate) fn shared_keymap(&self) -> &Arc<Keymap> {
        &self.keymap
    }

    /// Takes another window's keymap.
    pub(crate) fn share_keymap(&mut self, keymap: Arc<Keymap>) {
        self.keymap = keymap;
    }

    fenced! {
        "Sets how other threads request a redraw.\n\nThe window layer connects it to the event loop."; "use std::sync::Arc;\nuse std::sync::atomic::{AtomicBool, Ordering};\n\nuse guirs::{Context, Theme, Waker};\n\nlet woken = Arc::new(AtomicBool::new(false));\nlet flag = Arc::clone(&woken);\nlet mut ctx = Context::new(Theme::light());\nctx.set_waker(Waker::new(move || flag.store(true, Ordering::Relaxed)));";
        pub fn set_waker(&mut self, waker: Waker) {
            self.waker = waker;
        }
    }
}

/// The zoom kept within the range the text size has: 1 when not finite.
pub(crate) fn zoom_within(zoom: f32) -> f32 {
    match zoom.is_finite() {
        true => zoom.clamp(TEXT_SCALES.0, TEXT_SCALES.1),
        false => 1.0,
    }
}
