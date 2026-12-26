//! Containers and their style methods.

use guirs_render::{Color, FontKind, FontWeight};

use super::scroll::{ScrollSetup, Scrollbar};
use super::text::InheritedFont;
use super::{Kind, OverlayPlace, Response, Ui};
use crate::element::Content;
use crate::layout::{Place, TrackSizing};
use crate::style::{Align, BoxShadow, Edges, Gradient, Length, Look, Sizing, Style};
use crate::theme::Theme;

#[derive(Debug, Clone, Copy)]
enum Mode {
    Plain,
    Scroll,
    Overlay(OverlayPlace),
}

#[derive(Debug, Clone, Copy)]
enum AnimPreset {
    Pulse,
    Bounce,
    Ping,
}

documented! {
    "A container being declared: chain style methods, then call [`children`](Container::children).\n\nDropped without `children`, it is placed empty."; "ui.row().w_fill().px(16).py(8).gap(8).children(|ui| {\n    ui.heading(\"Files\");\n    ui.spacer();\n    ui.button(\"New\").primary();\n});";
    pub struct Container<'u, 'a> {
        ui: &'u mut Ui<'a>,
        style: Style,
        mode: Mode,
        disabled: bool,
        text_color: Option<Color>,
        text_size: Option<f32>,
        line_height: Option<f32>,
        tabular_nums: Option<bool>,
        font: InheritedFont,
        /// Looks for hover, press and focus within.
        hover: Look,
        active: Look,
        focus: Look,
        /// A scroll area keeps to its end while there.
        stick_to_end: bool,
        both_axes: bool,
        setup: ScrollSetup,
        drag_window: bool,
        placed: bool,
        /// Explicit grid tracks, when the container is an explicit grid.
        tracks: Option<(Vec<TrackSizing>, Vec<TrackSizing>)>,
        /// Rows of an explicit grid spanned by the container, 1 by default.
        row_span: u32,
        /// Built-in looping keyframe animation preset (`animate-*`).
        anim_preset: Option<AnimPreset>,
    }
}

/// Generates methods forwarding to [`Style`].
macro_rules! styled {
    ($($(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) => $example:literal;)*) => {
        $(
            #[doc = concat!("Same as [`Style::", stringify!($name), "`].")]
            ///
            /// # Examples
            ///
            /// ```
            #[doc = concat!("# guirs::doctest::show(move |ui| {\nui.row()", $example, ".children(|ui| {\n    ui.text(\"Content\");\n});\n# });")]
            /// ```
            pub fn $name(mut self, $($arg: $ty),*) -> Self {
                self.style = self.style.$name($($arg),*);
                self
            }
        )*
    };
}

/// Rounds some corners with a theme radius, as the `rounded_sm` family does all of them.
macro_rules! themed_corners {
    ($($name:ident => $side:ident($radius:expr), $size:literal, $which:literal;)*) => {
        $(
            #[doc = concat!("Rounds ", $which, " with ", $size, ".")]
            ///
            /// # Examples
            ///
            /// ```
            #[doc = concat!("# guirs::doctest::show(move |ui| {\nui.row().p(8).bg_muted().", stringify!($name), "().children(|ui| {\n    ui.text(\"Content\");\n});\n# });")]
            /// ```
            pub fn $name(self) -> Self {
                let radius: fn(&Theme) -> f32 = $radius;
                let radius = radius(&self.ui.ctx.theme);
                self.$side(radius)
            }
        )*
    };
}

impl<'u, 'a> Container<'u, 'a> {
    fn new(ui: &'u mut Ui<'a>, style: Style, mode: Mode) -> Container<'u, 'a> {
        Container {
            ui,
            style,
            mode,
            disabled: false,
            text_color: None,
            text_size: None,
            line_height: None,
            tabular_nums: None,
            font: InheritedFont::default(),
            hover: Look::default(),
            active: Look::default(),
            focus: Look::default(),
            stick_to_end: false,
            both_axes: false,
            setup: ScrollSetup::default(),
            drag_window: false,
            placed: false,
            tracks: None,
            row_span: 1,
            anim_preset: None,
        }
    }

    styled! {
        w(width: impl Into<Sizing>) => ".w(240)";
        h(height: impl Into<Sizing>) => ".h(48)";
        size(width: impl Into<Sizing>, height: impl Into<Sizing>) => ".size(240, 48)";
        w_fill() => ".w_fill()";
        w_pct(fraction: f32) => ".w_pct(0.5)";
        h_pct(fraction: f32) => ".h_pct(0.5)";
        w_fit() => ".w_fit()";
        h_fill() => ".h_fill()";
        h_fit() => ".h_fit()";
        fill() => ".fill()";
        min_w(size: impl Length) => ".min_w(200)";
        max_w(size: impl Length) => ".max_w(320)";
        min_h(size: impl Length) => ".min_h(48)";
        max_h(size: impl Length) => ".max_h(240)";
        p(padding: impl Length) => ".p(16)";
        px(padding: impl Length) => ".px(16)";
        py(padding: impl Length) => ".py(8)";
        pt(padding: impl Length) => ".pt(8)";
        pr(padding: impl Length) => ".pr(8)";
        pb(padding: impl Length) => ".pb(8)";
        pl(padding: impl Length) => ".pl(8)";
        padding(padding: Edges) => ".padding(guirs::Edges::xy(16, 8))";
        gap(gap: impl Length) => ".gap(8)";
        justify_start() => ".justify_start()";
        justify_center() => ".w_fill().justify_center()";
        justify_end() => ".w_fill().justify_end()";
        justify_between() => ".w_fill().justify_between()";
        justify_around() => ".w_fill().justify_around()";
        justify_evenly() => ".w_fill().justify_evenly()";
        items_baseline() => ".items_baseline()";
        self_start() => ".self_start()";
        self_center() => ".self_center()";
        self_end() => ".self_end()";
        self_stretch() => ".self_stretch()";
        justify_self_start() => ".justify_self_start()";
        justify_self_center() => ".justify_self_center()";
        justify_self_end() => ".justify_self_end()";
        justify_self_stretch() => ".justify_self_stretch()";
        aspect_ratio(ratio: f32) => ".w(160).aspect_ratio(16.0 / 9.0)";
        gap_x(gap: impl Length) => ".flex_wrap().gap_x(6)";
        gap_y(gap: impl Length) => ".flex_wrap().gap_y(12)";
        layout_priority(priority: f32) => ".layout_priority(1.0)";
        col_span(columns: u32) => ".col_span(2)";
        offset(x: impl Length, y: impl Length) => ".offset(4, -4)";
        m(margin: impl Length) => ".m(8)";
        mx(margin: impl Length) => ".mx(8)";
        my(margin: impl Length) => ".my(8)";
        mt(margin: impl Length) => ".mt(8)";
        mr(margin: impl Length) => ".mr(8)";
        mb(margin: impl Length) => ".mb(8)";
        ml(margin: impl Length) => ".ml(8)";
        margin(margin: Edges) => ".margin(guirs::Edges::xy(16, 8))";
        absolute() => ".absolute().top(0).right(0)";
        top(distance: impl Length) => ".absolute().top(8)";
        right(distance: impl Length) => ".absolute().right(8)";
        bottom(distance: impl Length) => ".absolute().bottom(8)";
        left(distance: impl Length) => ".absolute().left(8)";
        inset(distance: impl Length) => ".absolute().inset(0)";
        inset_x(distance: impl Length) => ".absolute().inset_x(0).bottom(0)";
        inset_y(distance: impl Length) => ".absolute().inset_y(0).left(0)";
        items_start() => ".items_start()";
        items_center() => ".items_center()";
        items_end() => ".items_end()";
        items_stretch() => ".items_stretch()";
        center() => ".size(200, 80).center()";
        flex_row() => ".flex_row()";
        flex_col() => ".flex_col()";
        flex_wrap() => ".flex_wrap().gap(4)";
        flex_nowrap() => ".flex_wrap().flex_nowrap()";
        flex_none() => ".flex_none()";
        bg(color: Color) => ".bg(guirs::Color::hex(0xf4f4f5))";
        bg_gradient(gradient: Gradient) => ".bg_gradient(guirs::Gradient::linear(90.0, guirs::Color::hex(0xf4f4f5), guirs::Color::hex(0xe4e4e7)))";
        rounded(radius: impl Length) => ".rounded(6)";
        rounded_t(radius: impl Length) => ".rounded(6).rounded_t(0)";
        rounded_r(radius: impl Length) => ".rounded(6).rounded_r(0)";
        rounded_b(radius: impl Length) => ".rounded(6).rounded_b(0)";
        rounded_l(radius: impl Length) => ".rounded(6).rounded_l(0)";
        rounded_tl(radius: impl Length) => ".rounded(6).rounded_tl(0)";
        rounded_tr(radius: impl Length) => ".rounded(6).rounded_tr(0)";
        rounded_br(radius: impl Length) => ".rounded(6).rounded_br(0)";
        rounded_bl(radius: impl Length) => ".rounded(6).rounded_bl(0)";
        border(width: impl Length, color: Color) => ".border(1, guirs::Color::hex(0xe4e4e7))";
        border_dashed() => ".border(1, guirs::Color::hex(0xa1a1aa)).border_dashed()";
        border_dotted() => ".border(2, guirs::Color::hex(0xa1a1aa)).border_dotted()";
        border_solid() => ".border(1, guirs::Color::hex(0xe4e4e7)).border_dashed().border_solid()";
        border_none() => ".border(1, guirs::Color::hex(0xe4e4e7)).border_none()";
        border_t(width: impl Length, color: Color) => ".border_t(1, guirs::Color::hex(0xe4e4e7))";
        border_r(width: impl Length, color: Color) => ".border_r(1, guirs::Color::hex(0xe4e4e7))";
        border_b(width: impl Length, color: Color) => ".border_b(1, guirs::Color::hex(0xe4e4e7))";
        border_l(width: impl Length, color: Color) => ".border_l(1, guirs::Color::hex(0xe4e4e7))";
        border_x(width: impl Length, color: Color) => ".border_x(1, guirs::Color::hex(0xe4e4e7))";
        border_y(width: impl Length, color: Color) => ".border_y(1, guirs::Color::hex(0xe4e4e7))";
        overflow_hidden() => ".w(80).overflow_hidden()";
        overflow_visible() => ".overflow_hidden().overflow_visible()";
        shadow(blur: impl Length, offset: impl Length, color: Color) => ".shadow(12, 2, guirs::Color::hex(0x000000).alpha(0.1))";
        box_shadow(shadow: BoxShadow) => ".box_shadow(guirs::BoxShadow::new(8, guirs::Color::hex(0x000000).alpha(0.1)).offset(4, 2))";
        ring(width: impl Length, color: Color) => ".ring(3, guirs::Color::hex(0x2563eb).alpha(0.3))";
        opacity(opacity: f32) => ".opacity(0.5)";
        scale(factor: f32) => ".scale(0.95)";
        scale_x(factor: f32) => ".scale_x(1.1)";
        scale_y(factor: f32) => ".scale_y(0.9)";
        rotate(degrees: f32) => ".rotate(45.0)";
        translate(x: f32, y: f32) => ".translate(12.0, -4.0)";
        translate_x(x: f32) => ".translate_x(8.0)";
        translate_y(y: f32) => ".translate_y(8.0)";
        skew_x(degrees: f32) => ".skew_x(6.0)";
        skew_y(degrees: f32) => ".skew_y(6.0)";
        origin(x: f32, y: f32) => ".origin(0.0, 0.0)";
        invisible() => ".invisible()";
        visible() => ".visible()";
        shadow_none() => ".shadow_none()";
        blur(px: f32) => ".blur(4.0)";
        backdrop_blur(px: f32) => ".backdrop_blur(8.0)";
        grayscale(amount: f32) => ".grayscale(1.0)";
        brightness(factor: f32) => ".brightness(1.2)";
        contrast(factor: f32) => ".contrast(1.2)";
        saturate(factor: f32) => ".saturate(1.5)";
        sepia(amount: f32) => ".sepia(1.0)";
        invert(amount: f32) => ".invert(1.0)";
        hue_rotate(degrees: f32) => ".hue_rotate(90.0)";
        backdrop_grayscale(amount: f32) => ".backdrop_grayscale(1.0)";
        backdrop_brightness(factor: f32) => ".backdrop_brightness(1.2)";
        backdrop_contrast(factor: f32) => ".backdrop_contrast(1.2)";
        backdrop_saturate(factor: f32) => ".backdrop_saturate(1.5)";
        backdrop_sepia(amount: f32) => ".backdrop_sepia(1.0)";
        backdrop_invert(amount: f32) => ".backdrop_invert(1.0)";
        backdrop_hue_rotate(degrees: f32) => ".backdrop_hue_rotate(90.0)";
        z(index: i32) => ".z(10)";
        overflow_x_hidden() => ".overflow_x_hidden()";
        overflow_y_hidden() => ".overflow_y_hidden()";
        pointer_events_none() => ".pointer_events_none()";
        pointer_events_auto() => ".pointer_events_auto()";
        cursor(icon: crate::input::CursorIcon) => ".cursor(guirs::CursorIcon::Pointer)";
        place_items_center() => ".place_items_center()";
        place_items_start() => ".place_items_start()";
        place_items_end() => ".place_items_end()";
        place_items_stretch() => ".place_items_stretch()";
        place_self_center() => ".place_self_center()";
        place_self_start() => ".place_self_start()";
        place_self_end() => ".place_self_end()";
        place_self_stretch() => ".place_self_stretch()";
    }

    /// Smoothly pulses opacity between `0.5` and `1.0` (`animate-pulse`).
    #[must_use]
    pub fn animate_pulse(mut self) -> Self {
        self.anim_preset = Some(AnimPreset::Pulse);
        self
    }

    /// Smoothly bounces vertically (`animate-bounce`).
    #[must_use]
    pub fn animate_bounce(mut self) -> Self {
        self.anim_preset = Some(AnimPreset::Bounce);
        self
    }

    /// Expands and fades out repeatedly (`animate-ping`).
    #[must_use]
    pub fn animate_ping(mut self) -> Self {
        self.anim_preset = Some(AnimPreset::Ping);
        self
    }

    /// Replaces the whole style. Later methods adjust it.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::{Style, Theme};
    /// fn panel(t: &Theme) -> Style {
    ///     Style::column().w(280).p(16).gap(12).bg(t.muted)
    /// }
    /// # guirs::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// ui.column().style(panel(&t)).h_fill().children(|ui| {
    ///     ui.heading("Rules");
    /// });
    /// # });
    /// ```
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    self_method! { (self); doc "Fills remaining space along both axes (`flex-1`)."; ex "ui.row().flex_1().children(|ui| { ui.text(\"Flexible\"); });";
        flex_1() {
            self.fill()
        }
    }

    self_method! { (self); doc "Raises layout priority so this node resists shrinking (`shrink-0`)."; ex "ui.row().shrink_0().children(|ui| { ui.text(\"Fixed\"); });";
        shrink_0() {
            self.layout_priority(100.0)
        }
    }

    self_method! { (self); doc "Alias for [`w_fill`](Self::w_fill) (`w-full`)."; ex "ui.row().w_full().children(|ui| { ui.text(\"Full width\"); });";
        w_full() {
            self.w_fill()
        }
    }

    self_method! { (self); doc "Alias for [`h_fill`](Self::h_fill) (`h-full`)."; ex "ui.column().h_full().children(|ui| { ui.text(\"Full height\"); });";
        h_full() {
            self.h_fill()
        }
    }

    self_method! { (self); doc "Zero minimum width (`min-w-0`), allowing shrinking inside flex rows."; ex "ui.row().min_w_0().children(|ui| { ui.text(\"Shrinkable\"); });";
        min_w_0() {
            self.min_w(0)
        }
    }

    self_method! { (self); doc "Zero minimum height (`min-h-0`), allowing shrinking inside flex columns."; ex "ui.column().min_h_0().children(|ui| { ui.text(\"Shrinkable\"); });";
        min_h_0() {
            self.min_h(0)
        }
    }

    self_method! { (self); doc "Removes corner rounding (`rounded-none`)."; ex "ui.row().p(8).bg_muted().rounded_none().children(|ui| {\n    ui.text(\"Sharp\");\n});";
        rounded_none() {
            self.rounded(0)
        }
    }

    self_method! { (self); doc "The theme's [`radius_sm`](crate::Theme::radius_sm)."; ex "ui.row().px(6).bg_muted().rounded_sm().children(|ui| {\n    ui.text(\"Tag\").text_sm();\n});";
        rounded_sm() {
            let r = self.ui.ctx.theme.radius_sm;
            self.rounded(r)
        }
    }

    self_method! { (self); doc "The theme's control [`radius`](crate::Theme::radius)."; ex "ui.row().p(8).bordered().rounded_md().children(|ui| {\n    ui.text(\"Framed\");\n});";
        rounded_md() {
            let r = self.ui.ctx.theme.radius;
            self.rounded(r)
        }
    }

    self_method! { (self); doc "The theme's [`radius_lg`](crate::Theme::radius_lg)."; ex "ui.column().p(16).bg_muted().rounded_lg().children(|ui| {\n    ui.text(\"A panel\");\n});";
        rounded_lg() {
            let r = self.ui.ctx.theme.radius_lg;
            self.rounded(r)
        }
    }

    self_method! { (self); doc "Extra-large rounded corners (`rounded-xl`)."; ex "ui.column().p(16).bg_muted().rounded_xl().children(|ui| {\n    ui.text(\"Rounded card\");\n});";
        rounded_xl() {
            let r = self.ui.ctx.theme.radius_lg + 4.0;
            self.rounded(r)
        }
    }

    self_method! { (self); doc "Fully rounded ends."; ex "ui.row().px(10).py(2).bg_muted().rounded_full().children(|ui| {\n    ui.text(\"12\").text_sm();\n});";
        rounded_full() {
            self.rounded(9999)
        }
    }

    themed_corners! {
        rounded_t_sm => rounded_t(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the top corners";
        rounded_t_md => rounded_t(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the top corners";
        rounded_t_lg => rounded_t(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the top corners";
        rounded_t_full => rounded_t(|_| 9999.0), "a radius large enough to round them fully", "the top corners";
        rounded_r_sm => rounded_r(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the right corners";
        rounded_r_md => rounded_r(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the right corners";
        rounded_r_lg => rounded_r(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the right corners";
        rounded_r_full => rounded_r(|_| 9999.0), "a radius large enough to round them fully", "the right corners";
        rounded_b_sm => rounded_b(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the bottom corners";
        rounded_b_md => rounded_b(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the bottom corners";
        rounded_b_lg => rounded_b(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the bottom corners";
        rounded_b_full => rounded_b(|_| 9999.0), "a radius large enough to round them fully", "the bottom corners";
        rounded_l_sm => rounded_l(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the left corners";
        rounded_l_md => rounded_l(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the left corners";
        rounded_l_lg => rounded_l(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the left corners";
        rounded_l_full => rounded_l(|_| 9999.0), "a radius large enough to round them fully", "the left corners";
        rounded_tl_sm => rounded_tl(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the top left corner";
        rounded_tl_md => rounded_tl(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the top left corner";
        rounded_tl_lg => rounded_tl(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the top left corner";
        rounded_tl_full => rounded_tl(|_| 9999.0), "a radius large enough to round them fully", "the top left corner";
        rounded_tr_sm => rounded_tr(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the top right corner";
        rounded_tr_md => rounded_tr(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the top right corner";
        rounded_tr_lg => rounded_tr(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the top right corner";
        rounded_tr_full => rounded_tr(|_| 9999.0), "a radius large enough to round them fully", "the top right corner";
        rounded_br_sm => rounded_br(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the bottom right corner";
        rounded_br_md => rounded_br(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the bottom right corner";
        rounded_br_lg => rounded_br(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the bottom right corner";
        rounded_br_full => rounded_br(|_| 9999.0), "a radius large enough to round them fully", "the bottom right corner";
        rounded_bl_sm => rounded_bl(|t| t.radius_sm), "the theme's [`radius_sm`](crate::Theme::radius_sm)", "the bottom left corner";
        rounded_bl_md => rounded_bl(|t| t.radius), "the theme's control [`radius`](crate::Theme::radius)", "the bottom left corner";
        rounded_bl_lg => rounded_bl(|t| t.radius_lg), "the theme's [`radius_lg`](crate::Theme::radius_lg)", "the bottom left corner";
        rounded_bl_full => rounded_bl(|_| 9999.0), "a radius large enough to round them fully", "the bottom left corner";
    }

    self_method! { (self); doc "A 1 logical pixel border in the theme's [`border`](crate::Theme::border) color."; ex "ui.row().p(8).bordered().rounded_md().children(|ui| {\n    ui.text(\"Outlined\");\n});";
        bordered() {
            let c = self.ui.ctx.theme.border;
            self.border(1, c)
        }
    }

    self_method! { (self); doc "Fills with the theme's [`muted`](crate::Theme::muted) color, for quiet areas."; ex "ui.row().p(8).bg_muted().rounded_md().children(|ui| {\n    ui.text(\"Note\").muted();\n});";
        bg_muted() {
            let c = self.ui.ctx.theme.muted;
            self.bg(c)
        }
    }

    self_method! { (self); doc "Fills with the theme's [`surface`](crate::Theme::surface) color, as cards and popups do."; ex "ui.column().p(12).bg_surface().bordered().rounded_lg().children(|ui| {\n    ui.text(\"Panel\");\n});";
        bg_surface() {
            let c = self.ui.ctx.theme.surface;
            self.bg(c)
        }
    }

    self_method! { (self); doc "A small theme-colored shadow."; ex "ui.row().p(8).bg_surface().rounded_md().shadow_sm().children(|ui| {\n    ui.text(\"Slightly raised\");\n});";
        shadow_sm() {
            let c = self.ui.ctx.theme.shadow;
            self.shadow(4, 1, c)
        }
    }

    self_method! { (self); doc "A medium theme-colored shadow, as on cards."; ex "ui.column().p(16).bg_surface().rounded_lg().shadow_md().children(|ui| {\n    ui.text(\"Raised\");\n});";
        shadow_md() {
            let c = self.ui.ctx.theme.shadow;
            self.shadow(12, 2, c)
        }
    }

    self_method! { (self); doc "A large theme-colored shadow, as on popovers and dialogs."; ex "ui.column().p(16).bg_surface().rounded_lg().shadow_lg().children(|ui| {\n    ui.text(\"Floating\");\n});";
        shadow_lg() {
            let c = self.ui.ctx.theme.shadow;
            self.shadow(16, 4, c)
        }
    }

    self_method! { (self); doc "An extra-large theme-colored shadow (`shadow-xl`)."; ex "ui.column().p(16).bg_surface().rounded_xl().shadow_xl().children(|ui| {\n    ui.text(\"Elevated\");\n});";
        shadow_xl() {
            let c = self.ui.ctx.theme.shadow;
            self.shadow(24, 6, c)
        }
    }

    mut_method! {
        (mut self); doc "The color of text and icons inside, unless they set their own."; ex "let danger = ui.theme().danger;\nui.row().gap(6).text_color(danger).children(|ui| {\n    ui.icon(guirs::IconName::Warning);\n    ui.text(\"Two files conflict\");\n});";
        text_color(color: Color) {
            self.text_color = Some(color);
            self
        }
    }

    self_method! { (self); doc "Gives text and icons inside the [`muted_foreground`](crate::Theme::muted_foreground) color."; ex "ui.row().gap(16).text_sm().muted().children(|ui| {\n    ui.text(\"Scanned in 1.2 s\");\n    ui.text(\"3 items unreadable\");\n});";
        muted() {
            let c = self.ui.ctx.theme.muted_foreground;
            self.text_color(c)
        }
    }

    mut_method! {
        (mut self); doc "Gives text inside the theme's small font size."; ex "ui.column().text_sm().children(|ui| {\n    ui.text(\"A note in the small size\");\n});";
        text_sm() {
            self.text_size = Some(self.ui.ctx.theme.font_size_sm);
            self
        }
    }

    mut_method! {
        (mut self); doc "The font size of text inside, in logical pixels."; ex "ui.column().text_size(16).children(|ui| {\n    ui.text(\"Slightly larger text\");\n});";
        text_size(size: impl Length) {
            self.text_size = Some(self.ui.ctx.theme.text_size(size));
            self
        }
    }

    mut_method! {
        (mut self); doc "Whether the digits of text and rich text inside have one width, so that numbers line up in\ncolumns and keep their place as they change, as in a table. Fonts without tabular figures\nkeep their digits. `false` keeps the font's own digits inside, where a container around\ngives them one width."; ex "ui.column().tabular_nums(true).children(|ui| {\n    ui.text(\"1,111.00\");\n    ui.text(\"8,888.00\");\n});";
        tabular_nums(tabular: bool) {
            self.tabular_nums = Some(tabular);
            self
        }
    }

    mut_method! {
        (mut self); doc "The weight of text and rich text inside, unless it sets its own: from the font's own weights, and a\nfont without a heavier one gets wider strokes. The text of built-in widgets that have a\nweight of their own, such as headings and titles, keeps it."; setup ""; ex "ui.column().font_weight(FontWeight(650)).children(|ui| {\n    ui.text(\"Total\");\n    ui.text(\"$120\");\n});";
        font_weight(weight: FontWeight) {
            self.font.weight = Some(weight);
            self
        }
    }

    self_method! { (self); doc "Weight 100 ([`FontWeight::THIN`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_thin().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_thin() {
            self.font_weight(FontWeight::THIN)
        }
    }

    self_method! { (self); doc "Weight 200 ([`FontWeight::EXTRA_LIGHT`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_extralight().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_extralight() {
            self.font_weight(FontWeight::EXTRA_LIGHT)
        }
    }

    self_method! { (self); doc "Weight 300 ([`FontWeight::LIGHT`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_light().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_light() {
            self.font_weight(FontWeight::LIGHT)
        }
    }

    self_method! { (self); doc "Weight 400 ([`FontWeight::NORMAL`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_normal().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_normal() {
            self.font_weight(FontWeight::NORMAL)
        }
    }

    self_method! { (self); doc "Weight 500 ([`FontWeight::MEDIUM`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_medium().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_medium() {
            self.font_weight(FontWeight::MEDIUM)
        }
    }

    self_method! { (self); doc "Weight 600 ([`FontWeight::SEMIBOLD`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_semibold().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_semibold() {
            self.font_weight(FontWeight::SEMIBOLD)
        }
    }

    self_method! { (self); doc "Weight 700 ([`FontWeight::BOLD`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_bold().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_bold() {
            self.font_weight(FontWeight::BOLD)
        }
    }

    self_method! { (self); doc "Weight 800 ([`FontWeight::EXTRA_BOLD`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_extrabold().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_extrabold() {
            self.font_weight(FontWeight::EXTRA_BOLD)
        }
    }

    self_method! { (self); doc "Weight 900 ([`FontWeight::BLACK`]) for text inside; see\n[`font_weight`](Container::font_weight)."; ex "ui.column().font_black().children(|ui| {\n    ui.text(\"Every line of this group\");\n    ui.text(\"has the same weight.\");\n});";
        font_black() {
            self.font_weight(FontWeight::BLACK)
        }
    }

    mut_method! {
        (mut self); doc "Italic text inside."; ex "ui.column().italic().children(|ui| {\n    ui.text(\"A quotation\");\n    ui.text(\"and its source\");\n});";
        italic() {
            self.font.italic = Some(true);
            self
        }
    }

    mut_method! {
        (mut self); doc "Upright text inside, in place of the italic a container around gives."; ex "ui.column().italic().children(|ui| {\n    ui.text(\"A quotation\");\n    ui.row().not_italic().children(|ui| {\n        ui.text(\"Its source\");\n    });\n});";
        not_italic() {
            self.font.italic = Some(false);
            self
        }
    }

    self_method! { (self); doc "Monospaced font for text inside; short for `.font(FontKind::Mono)`."; ex "ui.column().mono().children(|ui| {\n    ui.text(\"let x = 42;\");\n    ui.text(\"let y = x + 1;\");\n});";
        mono() {
            self.font(FontKind::Mono)
        }
    }

    mut_method! {
        (mut self); doc "The font of text inside: a built-in kind, or a stack registered with\n[`Options::fonts`](crate::Options::fonts)."; setup ""; ex "ui.column().font(FontKind::Math).children(|ui| {\n    ui.text(\"∑ aᵢ ≤ ∫ f(x) dx\");\n});";
        font(font: FontKind) {
            self.font.kind = Some(font);
            self
        }
    }

    mut_method! {
        (mut self); doc "The height of each line of the text and rich text inside, in logical pixels. Headings,\ntitles and the text of built-in widgets keep their own."; ex "ui.column().line_height(22).children(|ui| {\n    ui.heading(\"Release notes\");\n    ui.text(\"Each line of this paragraph and the next is 22 pixels tall.\");\n    ui.text(\"The heading keeps its own.\");\n});";
        line_height(height: impl Length) {
            self.line_height = Some(height.px() * self.ui.ctx.theme.text_scale);
            self
        }
    }

    mut_method! {
        (mut self); doc "Disables every widget inside when true: dimmed, no pointer or keyboard, skipped by Tab."; setup "# let mut locked = true;\n# let mut name = String::new();"; ex "ui.checkbox(&mut locked, \"Locked\");\nui.column().gap(8).disabled(locked).children(|ui| {\n    ui.text_input(&mut name).placeholder(\"Name\");\n    ui.button(\"Save\");\n});";
        disabled(disabled: bool) {
            self.disabled |= disabled;
            self
        }
    }

    mut_method! {
        (mut self); doc "Keeps a scroll area at its end while it is there: the bottom, or the right of a horizontal\narea. Content added at the end stays in view, as in a chat or a log, until the user\nscrolls away, and follows again once they scroll back. The area starts at its end. Other\ncontainers ignore it."; setup "# let lines = vec![\"Build started\", \"Compiling guirs\", \"Finished\"];"; ex "ui.scroll().w_fill().h(160).stick_to_end().children(|ui| {\n    for line in &lines {\n        ui.text(line);\n    }\n});";
        stick_to_end() {
            self.stick_to_end = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Makes a scroll area scroll down and across at once, for content larger than it both ways,\nsuch as a sheet or a diagram. Its content sizes it neither way, and a trackpad or finger\nmoves it diagonally. [`Ui::scroll_offset_x`](crate::Ui::scroll_offset_x) reads how far it\nis scrolled across. Other containers ignore it."; ex "ui.scroll().both_axes().w_fill().h(200).children(|ui| {\n    for row in 1..=40 {\n        ui.row().gap(8).children(|ui| {\n            for column in 1..=12 {\n                ui.text(format_args!(\"R{row}C{column}\")).w(64);\n            }\n        });\n    }\n});";
        both_axes() {
            self.both_axes = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Sets when the scrollbar of a scroll area shows: by default while the pointer is over the\narea and while it scrolls. Other containers ignore it."; setup ""; ex "// Shown while scrolling, or when the pointer reaches the edge to grab it.\nui.scroll().w_fill().h(160).scrollbar(Scrollbar::Scroll).children(|ui| {\n    for n in 1..=50 {\n        ui.text(format_args!(\"Line {n}\"));\n    }\n});";
        scrollbar(show: Scrollbar) {
            self.setup.show = show;
            self
        }
    }

    mut_method! {
        (mut self); doc "Keeps a strip of a scroll area for its scrollbar, so that the bar covers no content, and\nshowing or hiding it moves nothing: for rows with buttons at their far edge. Other\ncontainers, and a [never shown](Scrollbar::Never) scrollbar, ignore it."; setup ""; ex "ui.scroll().w_fill().h(160).scrollbar_gutter().children(|ui| {\n    for n in 1..=20 {\n        ui.row().w_fill().justify_between().children(|ui| {\n            ui.text(format_args!(\"Process {n}\"));\n            ui.button(\"Remove\").icon(IconName::Close).icon_only().tooltip(\"Remove\");\n        });\n    }\n});";
        scrollbar_gutter() {
            self.setup.gutter = true;
            self
        }
    }

    mut_method! {
        (mut self); doc "Brings a scroll area to rest with a child's start at its start: once the user stops\nscrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from\ncode leaves it where it puts it. Other containers, and an area\nscrolling both ways, ignore it."; ex "ui.scroll().flex_row().w(320).gap(8).snap_start().children(|ui| {\n    for n in 1..=6 {\n        ui.column().size(240, 120).p(16).bg_muted().rounded_lg().children(|ui| {\n            ui.text(format_args!(\"Slide {n}\"));\n        });\n    }\n});";
        snap_start() {
            self.setup.snap = Some(Align::Start);
            self
        }
    }

    mut_method! {
        (mut self); doc "Brings a scroll area to rest with a child's center at its center: once the user stops\nscrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from\ncode leaves it where it puts it. Other containers, and an area\nscrolling both ways, ignore it."; ex "ui.scroll().flex_row().w(320).gap(8).snap_center().children(|ui| {\n    for n in 1..=6 {\n        ui.column().size(240, 120).p(16).bg_muted().rounded_lg().children(|ui| {\n            ui.text(format_args!(\"Slide {n}\"));\n        });\n    }\n});";
        snap_center() {
            self.setup.snap = Some(Align::Center);
            self
        }
    }

    mut_method! {
        (mut self); doc "Brings a scroll area to rest with a child's end at its end: once the user stops\nscrolling it, it glides to the nearest, as a carousel or a paged list does. Scrolling from\ncode leaves it where it puts it. Other containers, and an area\nscrolling both ways, ignore it."; ex "ui.scroll().flex_row().w(320).gap(8).snap_end().children(|ui| {\n    for n in 1..=6 {\n        ui.column().size(240, 120).p(16).bg_muted().rounded_lg().children(|ui| {\n            ui.text(format_args!(\"Slide {n}\"));\n        });\n    }\n});";
        snap_end() {
            self.setup.snap = Some(Align::End);
            self
        }
    }

    mut_method! {
        (mut self); doc "Makes the container work as a title bar: dragging its empty space moves the window, a\ndouble click there does what it does on the title bar, such as zoom or maximize, and a\nright click shows the [window menu](Ui::show_window_menu). The\nwidgets inside keep their clicks. Disabled, it does neither; a scroll area or an overlay\nignores it. What only moves the window, with clicks of its own, calls\n[`Ui::drag_window`] instead."; ex "let bar = ui.title_bar_insets();\nui.row().w_fill().min_h(bar.height).pl(bar.left).drag_window().children(|ui| {\n    ui.button(\"Sidebar\").ghost();\n});";
        drag_window() {
            self.drag_window = true;
            self
        }
    }

    self_method! { (self); doc "Applies `f` when `condition` is true."; setup "# let selected = true;"; ex "ui.row().p(8).when(selected, |c| c.bg_muted()).children(|ui| {\n    ui.text(\"Inbox\");\n});";
        when(condition: bool, f: impl FnOnce(Self) -> Self) {
            if condition { f(self) } else { self }
        }
    }

    /// Gives the container explicit grid tracks: each column and row is `TrackSizing::Fr`,
    /// a weighted share of the space left after the other tracks, `TrackSizing::Px`, fixed
    /// pixels, or `TrackSizing::Auto`, as large as its content. Children fill the cells row
    /// by row; [`col_span`](Container::col_span) and [`row_span`](Container::row_span) span a
    /// child across cells. [`Ui::grid_cols`](Ui::grid_cols) instead makes the columns equal.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// // TrackSizing is not exported from the crate root yet.
    /// ui.grid_tracks(&[TrackSizing::Fr(1.0), TrackSizing::Px(80.0)], &[TrackSizing::Auto])
    ///     .gap(8)
    ///     .children(|ui| {
    ///         ui.text("One");
    ///         ui.text("Two");
    ///     });
    /// ```
    pub fn grid_tracks(mut self, columns: &[TrackSizing], rows: &[TrackSizing]) -> Self {
        self.tracks = Some((columns.to_vec(), rows.to_vec()));
        self
    }

    mut_method! {
        (mut self); doc "Spans `rows` rows of an [explicit grid](Ui::grid_tracks), as
[`col_span`](Container::col_span) spans columns. Other containers ignore it."; ex "ui.grid_cols(3).children(|ui| {
    ui.card().row_span(2).children(|ui| {
        ui.text(\"Two rows tall\");
    });
    ui.card().children(|ui| {
        ui.text(\"One\");
    });
});";
        row_span(rows: u32) {
            self.row_span = rows.max(1);
            self
        }
    }

    documented! {
        "Applies `f` to the value when there is one."; "# let width: Option<f32> = Some(200.0);"; "ui.column().when_some(width, |c, w| c.w(w)).children(|ui| {\n    ui.text(\"Sized when a width is given\");\n});";
        pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
            match value {
                Some(v) => f(self, v),
                None => self,
            }
        }
    }

    mut_method! {
        (mut self); doc "The look while the mouse pointer is over the container or a widget inside; a touch does\nnot hover. `f` may change the background, border, radius, shadow, ring or opacity, eased\nover the theme's motion duration. Call it after the other style methods. Scroll areas and\noverlays ignore it."; ex "let t = ui.theme();\nui.row().w_fill().p(8).rounded_md().hover(|s| s.bg(t.muted)).children(|ui| {\n    ui.text(\"Highlighted on hover\");\n});";
        hover(f: impl FnOnce(Style) -> Style) {
            self.hover = Look::diff(&self.style, &f(self.style));
            self
        }
    }

    mut_method! {
        (mut self); doc "The look while the primary button is held on the container or a widget inside, on top of\n[`hover`](Container::hover)."; ex "let t = ui.theme();\nlet card = ui.column().p(12).bordered().rounded_lg();\ncard.hover(|s| s.border(1, t.border_strong)).active(|s| s.bg(t.muted)).children(|ui| {\n    ui.text(\"Pressed look\");\n});";
        active(f: impl FnOnce(Style) -> Style) {
            self.active = Look::diff(&self.style, &f(self.style));
            self
        }
    }

    mut_method! {
        (mut self); doc "The look while a control inside has the keyboard focus."; setup "# let mut query = String::new();"; ex "let t = ui.theme();\nlet group = ui.row().w_fill().h(32).px(8).gap(6).items_center().bordered().rounded_md();\ngroup.focus_within(|s| s.ring(3, t.ring)).children(|ui| {\n    ui.icon(IconName::Search).text_color(t.muted_foreground);\n    ui.text_input(&mut query).placeholder(\"Search\").w_fill().unframed();\n});";
        focus_within(f: impl FnOnce(Style) -> Style) {
            self.focus = Look::diff(&self.style, &f(self.style));
            self
        }
    }

    documented! {
        "Places the container with the children declared by `f`, and returns the result of `f`."; "# let mut count = 0;"; "let clicked = ui.row().gap(8).children(|ui| {\n    ui.text(format_args!(\"{count}\"));\n    ui.button(\"Add\").clicked()\n});\nif clicked {\n    count += 1;\n}";
        pub fn children<R>(mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
            self.place(f, false).0
        }
    }

    documented! {
        "Like [`children`](Container::children), also returning the container's interaction result.\nIt is hovered and pressed while the pointer is over it or a widget inside. A click on a\ncontrol inside, such as a button, belongs to that control; one on an image, icon, avatar,\nbadge, key, progress bar or spinner inside belongs to the container."; "# let mut opened = false;"; "let t = ui.theme();\nlet card = ui.card().hover(|s| s.border(1, t.border_strong));\nlet (_, card) = card.children_with_response(|ui| {\n    ui.heading(\"Report\");\n    ui.text(\"Updated today\").muted();\n});\nif card.hovered() {\n    ui.set_cursor(CursorIcon::Pointer);\n}\nif card.clicked() {\n    opened = true;\n}";
        pub fn children_with_response<R>(mut self, f: impl FnOnce(&mut Ui<'a>) -> R) -> (R, Response) {
            self.place(f, true)
        }
    }

    /// The container takes the pointer if `respond` or it has an interaction look.
    fn place<R>(&mut self, f: impl FnOnce(&mut Ui<'a>) -> R, respond: bool) -> (R, Response) {
        self.placed = true;
        if let Some(preset) = self.anim_preset
            && self.ui.ctx.theme.motion > 0.0
        {
            let t = self.ui.elapsed().as_secs_f32();
            self.ui.request_repaint();
            match preset {
                AnimPreset::Pulse => {
                    let phase = (t * std::f32::consts::PI).cos();
                    self.style.opacity *= 0.75 + 0.25 * phase;
                }
                AnimPreset::Bounce => {
                    let s = (t * std::f32::consts::PI).sin();
                    self.style.translate.1 -= 8.0 * s * s;
                }
                AnimPreset::Ping => {
                    let p = t.rem_euclid(1.0);
                    let scale = 1.0 + 0.8 * p;
                    self.style.scale_x *= scale;
                    self.style.scale_y *= scale;
                    self.style.opacity *= 0.75 * (1.0 - p);
                }
            }
        }
        let ui = &mut *self.ui;
        let disabled = ui.disabled;
        let outer = (
            ui.text_color,
            ui.text_size,
            ui.line_height,
            ui.tabular_nums,
            ui.font,
        );
        ui.disabled |= self.disabled;
        ui.tabular_nums = self.tabular_nums.unwrap_or(ui.tabular_nums);
        ui.text_color = self.text_color.or(ui.text_color);
        ui.text_size = self.text_size.or(ui.text_size);
        ui.line_height = self.line_height.or(ui.line_height);
        ui.font = self.font.over(ui.font);
        let states = !(self.hover.is_empty() && self.active.is_empty() && self.focus.is_empty());
        let (result, response) = match self.mode {
            Mode::Plain => {
                let id = ui.next_id(Kind::Container);
                let disabled = ui.disabled;
                let mut response = ui.respond(id);
                let node = ui.open(self.style, Content::Box);
                if self.row_span > 1 {
                    ui.ctx.tree.nodes[node as usize].row_span = self.row_span;
                }
                if let Some((columns, rows)) = &self.tracks {
                    ui.ctx.tree.grid_tracks(node, columns, rows);
                }
                let (widgets, focusables) = (ui.ctx.widgets.len(), ui.ctx.focusables.len());
                let hover_cursor = self.style.cursor;
                let interactive = respond || states || self.drag_window || hover_cursor.is_some();
                if interactive && !disabled {
                    ui.ctx.widgets.push((id, node));
                }
                let result = ui.nested(id, f);
                ui.ctx.tree.close();
                if let Some(icon) = hover_cursor
                    && !disabled
                    && ui.within(id, widgets, ui.ctx.hovered())
                {
                    ui.set_cursor(icon);
                }
                if self.drag_window && !disabled {
                    let ctx = &mut *ui.ctx;
                    let inside = ctx.widgets[widgets + 1..].iter().map(|&(w, _)| w);
                    ctx.title_bar_widgets.extend(inside);
                    if ui.ctx.active == Some(id) && ui.ctx.dragged() {
                        (ui.ctx.drag_window, ui.ctx.active) = (true, None);
                    } else if response.double_clicked() {
                        ui.ctx.title_bar_double_click = true;
                    } else if ui.ctx.secondary == Some(id) {
                        ui.ctx.window_menu = ui.ctx.input.pointer;
                    }
                }
                if respond || states {
                    let live = !disabled;
                    response.hovered = live && ui.within(id, widgets, ui.ctx.hovered());
                    let pressed = ui.ctx.active.or(ui.ctx.touched);
                    response.pressed = live && ui.within(id, widgets, pressed);
                }
                if states {
                    let ctx = &mut *ui.ctx;
                    let focused = ctx
                        .focus
                        .is_some_and(|f| ctx.focusables[focusables..].iter().any(|&(w, _)| w == f));
                    let on = |b: bool| if b { 1.0 } else { 0.0 };
                    let hover = ctx.animate(id, 0, on(response.hovered));
                    let active = ctx.animate(id, 1, on(response.pressed));
                    let focus = ctx.animate(id, 2, on(focused));
                    let style = self.hover.blend(self.style, hover);
                    let style = self.active.blend(style, active);
                    let style = self.focus.blend(style, focus);
                    ctx.tree.nodes[node as usize].style = style;
                }
                (result, response)
            }
            Mode::Scroll => {
                let id = ui.peek_id(Kind::Scroll);
                if self.stick_to_end {
                    ui.ctx.sticky.push(id);
                }
                let response = ui.respond(id);
                (
                    ui.scroll_area(self.style, self.both_axes, self.setup, f),
                    response,
                )
            }
            Mode::Overlay(place) => {
                let (result, id, _) = ui.float_layer(place, self.style, true, f);
                (result, ui.respond(id))
            }
        };
        ui.disabled = disabled;
        (
            ui.text_color,
            ui.text_size,
            ui.line_height,
            ui.tabular_nums,
            ui.font,
        ) = outer;
        (result, response)
    }
}

impl Drop for Container<'_, '_> {
    fn drop(&mut self) {
        if !self.placed && !std::thread::panicking() {
            self.place(|_| {}, false);
        }
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A row, its children centered vertically and wrapping when full. Call [`Container::flex_nowrap`] to keep children on one line."; "ui.row().gap(8).children(|ui| {\n    ui.text(\"Name\");\n    ui.button(\"Edit\");\n});";
        pub fn row(&mut self) -> Container<'_, 'a> {
            Container::new(self, Style::row().flex_wrap(), Mode::Plain)
        }
    }

    documented! {
        "A column, its children aligned left."; "ui.column().gap(4).children(|ui| {\n    ui.text(\"First line\");\n    ui.text(\"Second line\");\n});";
        pub fn column(&mut self) -> Container<'_, 'a> {
            Container::new(self, Style::column(), Mode::Plain)
        }
    }

    documented! {
        "A full-width grid of `columns` equal columns, filled row by row. A child spans several with\n`.col_span(n)`. [`Ui::grid`] instead picks the column count from the width."; "ui.grid_cols(3).gap(8).children(|ui| {\n    ui.card().col_span(2).children(|ui| {\n        ui.text(\"Two columns wide\");\n    });\n    ui.card().children(|ui| {\n        ui.text(\"One\");\n    });\n});";
        pub fn grid_cols(&mut self, columns: u32) -> Container<'_, 'a> {
            Container::new(self, Style::grid_cols(columns), Mode::Plain)
        }
    }

    documented! {
        "Children on top of each other, later ones above. The stack is as large as its largest child.\nChildren are top left unless the stack (`justify_*` horizontal, `items_*` vertical) or\nthe child (`self_*`, `justify_self_*`) aligns them."; "// A count in the top right corner of an avatar.\nui.stack().children(|ui| {\n    ui.row().size(40, 40).rounded(20).bg_muted().children(|_| {});\n    ui.badge(3).self_start().justify_self_end();\n});";
        pub fn stack(&mut self) -> Container<'_, 'a> {
            Container::new(self, Style::stack(), Mode::Plain)
        }
    }

    documented! {
        "A row that wraps when full. Children keep their own widths."; "ui.flow().gap(4).children(|ui| {\n    for tag in [\"Design\", \"Build\", \"Test\", \"Release\"] {\n        ui.button(tag).outline().small();\n    }\n});";
        pub fn flow(&mut self) -> Container<'_, 'a> {
            Container::new(self, Style::row().flex_wrap(), Mode::Plain)
        }
    }

    documented! {
        "A grid of equal columns at least `column_min` wide, as many as fit."; "ui.grid(160).gap(16).children(|ui| {\n    for name in [\"Network\", \"Display\", \"Sound\", \"Battery\"] {\n        ui.card().children(|ui| {\n            ui.heading(name);\n        });\n    }\n});";
        pub fn grid(&mut self, column_min: impl Length) -> Container<'_, 'a> {
            Container::new(self, Style::grid(column_min), Mode::Plain)
        }
    }

    /// A grid with explicit column and row tracks: each is `TrackSizing::Fr`, a weighted
    /// share of the space left after the other tracks, `TrackSizing::Px`, fixed pixels, or
    /// `TrackSizing::Auto`, as large as its content. Children fill the cells row by row;
    /// `.col_span(n)` and `.row_span(n)` span a child across cells. [`Ui::grid_cols`] instead
    /// makes the columns equal.
    pub fn grid_tracks(
        &mut self,
        columns: &[TrackSizing],
        rows: &[TrackSizing],
    ) -> Container<'_, 'a> {
        Container::new(self, Style::grid_cols(1), Mode::Plain).grid_tracks(columns, rows)
    }

    /// A container with a reusable `style`.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::{Style, Theme};
    /// fn badge(t: &Theme) -> Style {
    ///     Style::row().px(8).py(2).bg(t.muted).rounded(t.radius_sm)
    /// }
    /// # guirs::doctest::show(move |ui| {
    /// let t = ui.theme();
    /// ui.container(badge(&t)).children(|ui| {
    ///     ui.text("Beta").text_sm();
    /// });
    /// # });
    /// ```
    pub fn container(&mut self, style: Style) -> Container<'_, 'a> {
        Container::new(self, style, Mode::Plain)
    }

    documented! {
        "A scroll area, vertical, or horizontal after [`flex_row`](Container::flex_row). Overflow is\nclipped and gets a draggable scrollbar.\n\nIts size along the scroll axis does not grow with the content: fill or fix it."; "ui.scroll().w_fill().h(200).gap(4).children(|ui| {\n    for i in 1..=50 {\n        ui.text(format_args!(\"Line {i}\"));\n    }\n});";
        pub fn scroll(&mut self) -> Container<'_, 'a> {
            Container::new(self, Style::column(), Mode::Scroll)
        }
    }

    documented! {
        "A full-width column with the theme's card padding, gap, surface, border, radius and shadow."; "ui.card().children(|ui| {\n    ui.heading(\"Storage\");\n    ui.text(\"12 GB of 64 GB used\");\n});";
        pub fn card(&mut self) -> Container<'_, 'a> {
            let t = self.ctx.theme;
            let style = Style::column()
                .w_fill()
                .p(t.spacing * 2.0)
                .gap(t.spacing * 1.5)
                .bg(t.surface)
                .border(1, t.border)
                .rounded(t.radius_lg)
                .shadow(12, 2, t.shadow);
            Container::new(self, style, Mode::Plain)
        }
    }

    documented! {
        "A skeleton: a soft block that stands in for content still loading, and pulses while it\nwaits. It is as wide as its container and one line of text high until sized, with the\ncorners of a control; size and round it as any container.\n\nDeclare it in place of the content, with about the same size, so that nothing moves when\nthe content arrives. It redraws continuously, unless the theme has no motion."; "# let loaded: Option<&str> = None;"; "match loaded {\n    Some(name) => drop(ui.text(name)),\n    None => drop(ui.skeleton().w(160)),\n}\n// A round one for a picture.\nui.skeleton().w(40).h(40).rounded_full();";
        pub fn skeleton(&mut self) -> Container<'_, 'a> {
            let t = self.ctx.theme;
            let strength = if t.motion > 0.0 {
                let elapsed = self.elapsed().as_secs_f32();
                self.ctx.repaint = true;
                0.75 + 0.25 * (elapsed * std::f32::consts::PI).cos()
            } else {
                1.0
            };
            let color = t.secondary.alpha(t.secondary.a * strength);
            let line = self.glyph_height(t.font_size);
            let style = Style::default().w_fill().h(line).rounded(t.radius).bg(color);
            Container::new(self, style, Mode::Plain)
        }
    }

    /// A floating layer positioned by `place`. It takes no space, is not clipped by its container,
    /// stays inside the window, and its widgets get the pointer first.
    /// Use [`Self::overlay_for`] when the placement should track a particular widget.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::Place;
    /// # guirs::doctest::show(move |ui| {
    /// ui.overlay(Place::At(16.0, 16.0)).p(8).bg_surface().children(|ui| {
    ///     ui.text("Above everything else");
    /// });
    /// # });
    /// ```
    ///
    /// The layer shows while you declare it. To fade it in and out, declare it for as long as an
    /// [animated](Ui::animate) value is above zero:
    ///
    /// ```
    /// # use guirs::Place;
    /// # let open = true;
    /// # guirs::doctest::show(move |ui| {
    /// let shown = ui.animate("hint", if open { 1.0 } else { 0.0 });
    /// if shown > 0.0 {
    ///     ui.overlay(Place::At(16.0, 16.0)).p(8).bg_surface().opacity(shown).children(|ui| {
    ///         ui.text("Fades in and out");
    ///     });
    /// }
    /// # });
    /// ```
    pub fn overlay(&mut self, place: Place) -> Container<'_, 'a> {
        Container::new(self, Style::column(), Mode::Overlay(place.into()))
    }

    documented! {
        "Declares a floating container that follows `anchor`. `place` still sets its geometry:\nderive it from `anchor.rect()` in `App::ui`, even if the rectangle needs to be adjusted.\nIf the widget moves or changes size during layout, the overlay is rebuilt in that frame."; ""; "let help = ui.button(\"Help\").response();\nlet place = Place::Below(help.rect().inset(2.0, 0.0));\nui.overlay_for(&help, place).p(8).bg_surface().children(|ui| {\n    ui.text(\"Use F1 for more help\");\n});";
        pub fn overlay_for(&mut self, anchor: &Response, place: Place) -> Container<'_, 'a> {
            Container::new(
                self,
                Style::column(),
                Mode::Overlay(place.following(anchor.id)),
            )
        }
    }
}
