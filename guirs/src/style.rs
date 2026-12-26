//! Layout and appearance styles. Lengths are logical pixels.

use guirs_render::{Color, ColorStop, Corners, GradientShape, Rect};

use crate::theme::Theme;

style_set! {
    "A length in logical pixels."; "let style = Style::row().gap(8).p(12.5);\nassert_eq!((style.gap, style.padding.left), (8.0, 12.5));";
    pub trait Length: Copy {
        /// Converts to logical pixels.
        fn px(self) -> f32;
    }
}

impl Length for f32 {
    fn px(self) -> f32 {
        self
    }
}

impl Length for f64 {
    fn px(self) -> f32 {
        self as f32
    }
}

impl Length for i32 {
    fn px(self) -> f32 {
        self as f32
    }
}

impl Length for u32 {
    fn px(self) -> f32 {
        self as f32
    }
}

impl Length for usize {
    fn px(self) -> f32 {
        self as f32
    }
}

documented! {
    "A sizing rule along one direction."; ""; "ui.row().w_fill().gap(8).children(|ui| {\n    ui.column().w(120).children(|ui| {\n        ui.text(\"Fixed 120\");\n    });\n    ui.column().w(Sizing::Percent(0.25)).children(|ui| {\n        ui.text(\"A quarter\");\n    });\n    ui.column().w(Sizing::Grow(2.0)).children(|ui| {\n        ui.text(\"The rest\");\n    });\n});";
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Sizing {
        /// Just fits the content.
        Fit,
        /// Fits the content, then takes a weighted share of the parent's remaining space.
        Grow(f32),
        /// A fixed size.
        Fixed(f32),
        /// A fraction (0–1) of the parent's content area.
        Percent(f32),
    }
}

impl Sizing {
    documented! {
        "Same as [`Sizing::Grow`] with weight 1.\n\nA parent sized to its content (the default) has no remaining space to give."; ""; "ui.row().w_fill().children(|ui| {\n    ui.column().w(Sizing::FILL).children(|ui| {\n        ui.text(\"Takes the remaining width\");\n    });\n    ui.button(\"OK\");\n});";
        pub const FILL: Sizing = Sizing::Grow(1.0);
    }
}

/// A plain length is a fixed size.
impl<L: Length> From<L> for Sizing {
    fn from(length: L) -> Sizing {
        Sizing::Fixed(length.px())
    }
}

fenced! {
    "A layout direction."; "use guirs::{Direction, Style};\n\nassert_eq!(Style::row().direction, Direction::Row);\nassert_eq!(Style::column().direction, Direction::Column);";
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Direction {
        /// Left to right.
        Row,
        /// Top to bottom.
        Column,
        /// On top of each other.
        ///
        /// Children align individually, later ones on top. Fits the largest child.
        Stack,
    }
}

fenced! {
    "Alignment of children along or across the layout direction.\n\n`Between` applies only along it, and `Stretch` and `Baseline` only across it. Elsewhere they\nact as `Start`. Across it, `Around` and `Evenly` center."; "let toolbar = Style::row().justify_between();\nassert_eq!((toolbar.main, toolbar.cross), (Align::Between, Align::Center));";
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Align {
        /// Start.
        Start,
        /// Center.
        Center,
        /// End.
        End,
        /// Free space between the children, none at the ends.
        Between,
        /// Fills the cross size.
        Stretch,
        /// In a row, aligns first text baselines. A child without text aligns its bottom edge.
        Baseline,
        /// Equal space on both sides of each child, so the ends get half.
        Around,
        /// Equal space between the children and at both ends.
        Evenly,
    }
}

style_set! {
    "Distances of an [absolute](Style::absolute) node from its parent's edges, in logical\npixels; each side is `None` when not set."; "let badge = Style::row().absolute().top(-4).right(-4);\nassert_eq!((badge.inset.top, badge.inset.left), (Some(-4.0), None));";
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Inset {
        /// From the left edge.
        pub left: Option<f32>,
        /// From the right edge.
        pub right: Option<f32>,
        /// From the top edge.
        pub top: Option<f32>,
        /// From the bottom edge.
        pub bottom: Option<f32>,
    }
}

fenced! {
    "Four side distances in logical pixels."; "use guirs::{Edges, Style};\n\nlet padding = Edges {\n    top: 24.0,\n    ..Edges::xy(16, 8)\n};\nlet page = Style::column().padding(padding);";
    #[derive(Debug, Clone, Copy, PartialEq, Default)]
    pub struct Edges {
        /// Left.
        pub left: f32,
        /// Right.
        pub right: f32,
        /// Top.
        pub top: f32,
        /// Bottom.
        pub bottom: f32,
    }
}

impl Edges {
    fenced! {
        "Returns edges with the same distance on all four sides."; "use guirs::{Edges, Style};\n\nlet style = Style::column().padding(Edges::all(16));\nassert_eq!(style.padding.left, 16.0);";
        pub fn all(v: impl Length) -> Edges {
            let v = v.px();
            Edges {
                left: v,
                right: v,
                top: v,
                bottom: v,
            }
        }
    }

    fenced! {
        "Returns edges with `x` on the left and right and `y` on the top and bottom."; "use guirs::Edges;\n\nlet edges = Edges::xy(16, 8);\nassert_eq!((edges.left, edges.top), (16.0, 8.0));";
        pub fn xy(x: impl Length, y: impl Length) -> Edges {
            let (x, y) = (x.px(), y.px());
            Edges {
                left: x,
                right: x,
                top: y,
                bottom: y,
            }
        }
    }
}

documented! {
    "A shadow, in logical pixels."; ""; "let color = ui.theme().shadow;\nlet panel = Style::column().p(12).shadow(12, 4, color);\nlet shadow = Shadow {\n    blur: 12.0,\n    offset: 4.0,\n    color,\n};\nassert_eq!(panel.shadow, Some(shadow));\nui.container(panel).children(|ui| {\n    ui.text(\"A raised panel\");\n});";
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Shadow {
        /// Distance over which the shadow fades at its edge.
        pub blur: f32,
        /// Downward offset.
        pub offset: f32,
        /// Color.
        pub color: Color,
    }
}

documented! {
    "A single outer box shadow, with lengths in logical pixels."; ""; "let shadow = BoxShadow::new(12, ui.theme().shadow).offset(6, 2).spread(-2);\nui.column().size(160, 80).bg_surface().rounded_md().box_shadow(shadow);";
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct BoxShadow {
        pub(crate) blur: f32,
        pub(crate) offset: (f32, f32),
        pub(crate) spread: f32,
        pub(crate) color: Color,
    }
}

impl BoxShadow {
    fenced! {
        "Returns a shadow with `blur` and `color`, centered on the box without spread.\nWith zero blur the edge is sharp. A negative blur or a non-finite length draws nothing."; "use guirs::{BoxShadow, Color, Style};\n\nlet raised = Style::column().box_shadow(BoxShadow::new(12, Color::hex(0).alpha(0.15)));";
        pub fn new(blur: impl Length, color: Color) -> Self {
            Self {
                blur: blur.px(),
                offset: (0.0, 0.0),
                spread: 0.0,
                color,
            }
        }
    }

    fenced! {
        "Moves the shadow by `x` to the right and `y` down, without moving the box."; "let shadow = BoxShadow::new(8, Color::hex(0).alpha(0.15)).offset(-4, 2);";
        pub fn offset(mut self, x: impl Length, y: impl Length) -> Self {
            self.offset = (x.px(), y.px());
            self
        }
    }

    fenced! {
        "Expands the shape that casts the shadow by `distance` on each side, before blurring it.\nA negative value shrinks it; if either side reaches zero, the shadow stops drawing."; "let tight = BoxShadow::new(12, Color::hex(0).alpha(0.15)).spread(-4);";
        pub fn spread(mut self, distance: impl Length) -> Self {
            self.spread = distance.px();
            self
        }
    }

    /// The box casting the shadow, after spread and offset and before blur.
    pub(crate) fn caster(self, rect: Rect) -> Option<Rect> {
        let mut caster = rect.inset(-self.spread, -self.spread);
        caster.x += self.offset.0;
        caster.y += self.offset.1;
        let edges = [
            caster.x - self.blur,
            caster.y - self.blur,
            caster.right() + self.blur,
            caster.bottom() + self.blur,
        ];
        (caster.w > 0.0 && caster.h > 0.0 && edges.into_iter().all(f32::is_finite))
            .then_some(caster)
    }

    /// The caster's radii, leaving sharp corners sharp when the shadow expands.
    pub(crate) fn caster_radii(self, rect: Rect, radii: Corners) -> Corners {
        if self.spread == 0.0 {
            return radii;
        }
        let limit = rect.w.min(rect.h) / 2.0;
        radii.map(|r| {
            let r = r.min(limit).max(0.0);
            let added = if r < self.spread {
                let q = r / self.spread - 1.0;
                self.spread * (1.0 + q * q * q)
            } else {
                self.spread
            };
            (r + added).max(0.0)
        })
    }
}

fenced! {
    "A background gradient: from one color through an optional middle one to another, laid out\nover the box; see [`Style::bg_gradient`].\n\nColors blend with premultiplied alpha, so a transparent end fades its neighbor without turning\ngray. It is kept small, as every node's style holds one: colors at 8 bits per channel, as they\nare drawn, and positions from 0 to 1. For more stops, draw with\n[`Painter::fill_gradient`](crate::Painter::fill_gradient)."; "use guirs::{Color, Gradient};\n\n// Left to right, reaching white early.\nlet blue = Color::hex(0x2563eb);\nlet fade = Gradient::linear(90.0, blue, blue.alpha(0.0)).via(Color::hex(0xffffff)).via_at(0.3);";
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub struct Gradient {
        pub(crate) shape: GradientShape,
        /// The first, middle and last colors, as `0xAARRGGBB`.
        pub(crate) colors: [u32; 3],
        /// Where they are, in 1/65535 of the way.
        pub(crate) at: [u16; 3],
        /// Whether it has a middle color.
        pub(crate) via: bool,
    }
}

impl Gradient {
    fenced! {
        "From `from` to `to` along a line at `angle` degrees, clockwise from pointing up: 90 runs\nleft to right, 180 top to bottom."; "use guirs::{Color, Gradient};\n\nlet shade = Gradient::linear(180.0, Color::hex(0xffffff), Color::hex(0xf4f4f5));";
        pub fn linear(angle: f32, from: Color, to: Color) -> Gradient {
            Gradient::new(GradientShape::Linear(angle), from, to)
        }
    }

    fenced! {
        "From `from` at the center to `to` at the corners."; "use guirs::{Color, Gradient};\n\nlet blue = Color::hex(0x2563eb);\nlet glow = Gradient::radial(blue.alpha(0.3), blue.alpha(0.0));";
        pub fn radial(from: Color, to: Color) -> Gradient {
            Gradient::new(GradientShape::Radial, from, to)
        }
    }

    fn new(shape: GradientShape, from: Color, to: Color) -> Gradient {
        Gradient {
            shape,
            colors: [pack(from), pack(from), pack(to)],
            at: [0, u16::MAX / 2, u16::MAX],
            via: false,
        }
    }

    fenced! {
        "Passes through `color`, halfway unless [`via_at`](Self::via_at) says where."; "use guirs::{Color, Gradient};\n\nlet black = Color::hex(0x000000);\nlet band = Gradient::linear(90.0, black, black).via(Color::hex(0xffffff));";
        pub fn via(mut self, color: Color) -> Gradient {
            (self.colors[1], self.via) = (pack(color), true);
            self
        }
    }

    fenced! {
        "Starts the first color at `at`, from 0 to 1, keeping it before."; "use guirs::{Color, Gradient};\n\n// Solid for the first fifth.\nlet fade = Gradient::linear(90.0, Color::hex(0x2563eb), Color::hex(0xffffff)).from_at(0.2);";
        pub fn from_at(mut self, at: f32) -> Gradient {
            self.at[0] = position(at);
            self
        }
    }

    fenced! {
        "Puts the middle color at `at`, from 0 to 1."; "use guirs::{Color, Gradient};\n\nlet white = Color::hex(0xffffff);\nlet early = Gradient::linear(90.0, white, white).via(Color::hex(0x2563eb)).via_at(0.25);";
        pub fn via_at(mut self, at: f32) -> Gradient {
            self.at[1] = position(at);
            self
        }
    }

    fenced! {
        "Ends the last color at `at`, from 0 to 1, keeping it after."; "use guirs::{Color, Gradient};\n\n// Faded out by four fifths of the way.\nlet blue = Color::hex(0x2563eb);\nlet fade = Gradient::linear(90.0, blue, blue.alpha(0.0)).to_at(0.8);";
        pub fn to_at(mut self, at: f32) -> Gradient {
            self.at[2] = position(at);
            self
        }
    }

    /// Along a line or out from the center.
    pub fn shape(&self) -> GradientShape {
        self.shape
    }

    /// The same gradient with a middle color: without one, the color it already passes through
    /// halfway between its ends.
    fn with_middle(mut self) -> Gradient {
        if !self.via {
            let at = (self.at[0] as f32 + self.at[2] as f32) / 2.0;
            let [from, _, to] = self.colors.map(unpack);
            let alpha = (from.a + to.a) / 2.0;
            let channel = |f: f32, t: f32| match alpha {
                a if a > 0.0 => (f * from.a + t * to.a) / 2.0 / a,
                _ => (f + t) / 2.0,
            };
            let middle = Color {
                r: channel(from.r, to.r),
                g: channel(from.g, to.g),
                b: channel(from.b, to.b),
                a: alpha,
            };
            (self.colors[1], self.at[1], self.via) = (pack(middle), at.round() as u16, true);
        }
        self
    }

    /// Its stops in order, in the first `.1` of `.0`.
    pub(crate) fn stops(&self) -> ([ColorStop; 3], usize) {
        let stop = |i: usize| ColorStop::new(unpack(self.colors[i]), self.at[i] as f32 / 65535.0);
        match self.via {
            true => ([stop(0), stop(1), stop(2)], 3),
            false => ([stop(0), stop(2), stop(2)], 2),
        }
    }
}

/// `color` as `0xAARRGGBB`.
fn pack(color: Color) -> u32 {
    let level = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    level(color.a) << 24 | level(color.r) << 16 | level(color.g) << 8 | level(color.b)
}

/// The color `0xAARRGGBB`.
fn unpack(argb: u32) -> Color {
    Color::hex(argb & 0xff_ffff).alpha((argb >> 24) as f32 / 255.0)
}

/// `at`, from 0 to 1, in 1/65535 of the way.
fn position(at: f32) -> u16 {
    (at.clamp(0.0, 1.0) * 65535.0).round() as u16
}

/// How a border is drawn; see [`Style::border_dashed`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum BorderStyle {
    /// One line.
    #[default]
    Solid,
    /// Dashes about three times as long as the border is wide, with gaps as long.
    Dashed,
    /// Round dots as wide as the border, about as far apart.
    Dotted,
}

/// A node style, reusable with [`Ui::container`](crate::Ui::container).
///
/// [`Ui::row`](crate::Ui::row) and other containers take the same methods. New versions may add
/// fields, so end struct literals with `..Style::default()`.
///
/// # Examples
///
/// ```
/// # use guirs::{Style, Theme};
/// fn toolbar(t: &Theme) -> Style {
///     Style::row()
///         .w_fill()
///         .px(16)
///         .py(8)
///         .gap(8)
///         .bg(t.surface)
///         .border(1, t.border)
///         .rounded(t.radius)
/// }
/// # guirs::doctest::show(move |ui| {
/// let t = ui.theme();
/// ui.container(toolbar(&t)).children(|ui| {
///     ui.text("File");
///     ui.spacer();
///     ui.button("New");
/// });
/// # });
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Style {
    /// Layout direction.
    pub direction: Direction,
    /// Width rule.
    pub width: Sizing,
    /// Height rule.
    pub height: Sizing,
    /// Minimum width, including padding. Wins over `max_width`.
    pub min_width: f32,
    /// Maximum width, including padding. Infinite by default.
    pub max_width: f32,
    /// Minimum height, including padding. Wins over `max_height`.
    pub min_height: f32,
    /// Maximum height, including padding. Infinite by default.
    pub max_height: f32,
    /// Padding.
    pub padding: Edges,
    /// Spacing between adjacent children.
    pub gap: f32,
    /// Alignment along the layout direction.
    pub main: Align,
    /// Alignment across the layout direction.
    pub cross: Align,
    /// Background color.
    pub background: Option<Color>,
    /// Gradient over the background color, inside a solid border.
    pub gradient: Option<Gradient>,
    /// Corner radii.
    pub radius: Corners,
    /// Border width and color.
    pub border: Option<(f32, Color)>,
    /// Optional per-side borders: `(top, right, bottom, left)`.
    pub border_sides: [Option<(f32, Color)>; 4],
    /// Whether the border is solid, dashed or dotted.
    pub border_style: BorderStyle,
    /// Whether children are clipped to the node.
    ///
    /// For sizing, see [`overflow_hidden`](Style::overflow_hidden).
    pub clip: bool,
    /// The outer shadow, with its vertical offset. `None` disables it.
    pub shadow: Option<Shadow>,
    /// The shadow's horizontal offset, ignored when `shadow` is `None`.
    pub shadow_offset_x: f32,
    /// Distance to grow the shadow on each side before blurring, ignored when `shadow` is `None`.
    /// Negative values shrink it.
    pub shadow_spread: f32,
    /// Focus ring outside the border: width and color.
    pub ring: Option<(f32, Color)>,
    /// Subtree opacity, 0–1.
    pub opacity: f32,
    /// Horizontal scale factor around the node's center (1.0 by default).
    pub scale_x: f32,
    /// Vertical scale factor around the node's center (1.0 by default).
    pub scale_y: f32,
    /// Clockwise rotation in degrees around the node's center (0.0 by default).
    pub rotate: f32,
    /// Horizontal and vertical translation in logical pixels (`translate-x-*`, `translate-y-*`).
    pub translate: (f32, f32),
    /// Horizontal and vertical skew in degrees (`skew-x-*`, `skew-y-*`).
    pub skew: (f32, f32),
    /// Normalized transform origin in `0.0..=1.0` (`origin-*`), default `(0.5, 0.5)` (center).
    pub origin: (f32, f32),
    /// Whether the node is invisible while still taking up layout space (`invisible`).
    pub invisible: bool,
    /// Gaussian-like blur radius in logical pixels applied to the node (`blur-*`).
    pub blur: f32,
    /// Blur radius in logical pixels applied behind the node (`backdrop-blur-*`).
    pub backdrop_blur: f32,
    /// Grayscale factor in `0.0..=1.0` (`grayscale-*`).
    pub grayscale: f32,
    /// Brightness multiplier (`1.0` unchanged, `brightness-*`).
    pub brightness: f32,
    /// Contrast multiplier (`1.0` unchanged, `contrast-*`).
    pub contrast: f32,
    /// Saturation multiplier (`1.0` unchanged, `saturate-*`).
    pub saturate: f32,
    /// Sepia amount in `0.0..=1.0` (`sepia-*`).
    pub sepia: f32,
    /// Color inversion amount in `0.0..=1.0` (`invert-*`).
    pub invert: f32,
    /// Hue rotation in degrees (`hue-rotate-*`).
    pub hue_rotate: f32,
    /// Backdrop grayscale factor in `0.0..=1.0` (`backdrop-grayscale-*`).
    pub backdrop_grayscale: f32,
    /// Backdrop brightness multiplier (`1.0` unchanged, `backdrop-brightness-*`).
    pub backdrop_brightness: f32,
    /// Backdrop contrast multiplier (`1.0` unchanged, `backdrop-contrast-*`).
    pub backdrop_contrast: f32,
    /// Backdrop saturation multiplier (`1.0` unchanged, `backdrop-saturate-*`).
    pub backdrop_saturate: f32,
    /// Backdrop sepia amount in `0.0..=1.0` (`backdrop-sepia-*`).
    pub backdrop_sepia: f32,
    /// Backdrop invert amount in `0.0..=1.0` (`backdrop-invert-*`).
    pub backdrop_invert: f32,
    /// Backdrop hue rotation in degrees (`backdrop-hue-rotate-*`).
    pub backdrop_hue_rotate: f32,
    /// Explicit stacking order within the same layer (`z-*`, 0 by default).
    pub z_index: i32,
    /// Whether horizontal overflow is clipped (`overflow-x-hidden`).
    pub clip_x: bool,
    /// Whether vertical overflow is clipped (`overflow-y-hidden`).
    pub clip_y: bool,
    /// Whether the node and its descendants receive pointer events (`pointer-events-auto` vs
    /// `pointer-events-none`).
    pub pointer_events: bool,
    /// Hover cursor shown when the pointer is over this container (`cursor-*`).
    pub cursor: Option<crate::input::CursorIcon>,
    /// Whether a row wraps when full. Lines are `gap_y`, or else `gap`, apart.
    pub wrap: bool,
    /// Minimum column width of a wrapping row. 0 keeps each child's own width.
    pub column_min: f32,
    /// Overrides the container's cross alignment. Vertical in a [stack](Direction::Stack).
    pub align_self: Option<Align>,
    /// Horizontal alignment in a [stack](Direction::Stack). Ignored elsewhere.
    pub justify_self: Option<Align>,
    /// Width to height ratio, applied to a side that would otherwise fit the content.
    pub aspect_ratio: Option<f32>,
    /// Horizontal gap, overriding `gap`.
    pub gap_x: Option<f32>,
    /// Vertical gap, overriding `gap`.
    pub gap_y: Option<f32>,
    /// Priority for keeping width in a narrow row, 0 by default. The lowest narrow first.
    pub layout_priority: f32,
    /// Grid column count. 0 leaves it to `column_min`.
    pub columns: u32,
    /// Grid columns spanned, capped at the column count. 1 by default.
    pub col_span: u32,
    /// Rightward and downward shift that does not move the space taken.
    pub offset: (f32, f32),
    /// Space outside the node, kept from its neighbors and its parent's edges. Negative margins
    /// pull them closer.
    pub margin: Edges,
    /// Taken out of the parent's layout and placed in it by [`inset`](Style::inset). See
    /// [`absolute`](Style::absolute).
    pub absolute: bool,
    /// Distances from the parent's edges for an [absolute](Style::absolute) node; each side is
    /// `None` when not set.
    pub inset: Inset,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            direction: Direction::Column,
            width: Sizing::Fit,
            height: Sizing::Fit,
            min_width: 0.0,
            max_width: f32::INFINITY,
            min_height: 0.0,
            max_height: f32::INFINITY,
            padding: Edges::default(),
            gap: 0.0,
            main: Align::Start,
            cross: Align::Start,
            background: None,
            gradient: None,
            radius: Corners::all(0.0),
            border_style: BorderStyle::Solid,
            border: None,
            border_sides: [None; 4],
            clip: false,
            shadow: None,
            shadow_offset_x: 0.0,
            shadow_spread: 0.0,
            ring: None,
            opacity: 1.0,
            scale_x: 1.0,
            scale_y: 1.0,
            rotate: 0.0,
            translate: (0.0, 0.0),
            skew: (0.0, 0.0),
            origin: (0.5, 0.5),
            invisible: false,
            blur: 0.0,
            backdrop_blur: 0.0,
            grayscale: 0.0,
            brightness: 1.0,
            contrast: 1.0,
            saturate: 1.0,
            sepia: 0.0,
            invert: 0.0,
            hue_rotate: 0.0,
            backdrop_grayscale: 0.0,
            backdrop_brightness: 1.0,
            backdrop_contrast: 1.0,
            backdrop_saturate: 1.0,
            backdrop_sepia: 0.0,
            backdrop_invert: 0.0,
            backdrop_hue_rotate: 0.0,
            z_index: 0,
            clip_x: false,
            clip_y: false,
            pointer_events: true,
            cursor: None,
            wrap: false,
            column_min: 0.0,
            align_self: None,
            justify_self: None,
            aspect_ratio: None,
            gap_x: None,
            gap_y: None,
            layout_priority: 0.0,
            columns: 0,
            col_span: 1,
            offset: (0.0, 0.0),
            margin: Edges::default(),
            absolute: false,
            inset: Inset::default(),
        }
    }
}

/// Responsive viewport breakpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Breakpoint {
    /// Narrow phones (`< 640px`).
    Xs,
    /// Small screens (`>= 640px`).
    Sm,
    /// Tablets (`>= 768px`).
    Md,
    /// Laptops / small desktops (`>= 1024px`).
    Lg,
    /// Desktops (`>= 1280px`).
    Xl,
    /// Wide screens (`>= 1536px`).
    Xxl,
}

impl Breakpoint {
    /// Classifies a logical viewport width into its breakpoint.
    pub fn from_width(width: f32) -> Breakpoint {
        if width >= 1536.0 {
            Breakpoint::Xxl
        } else if width >= 1280.0 {
            Breakpoint::Xl
        } else if width >= 1024.0 {
            Breakpoint::Lg
        } else if width >= 768.0 {
            Breakpoint::Md
        } else if width >= 640.0 {
            Breakpoint::Sm
        } else {
            Breakpoint::Xs
        }
    }

    /// Returns the minimum logical width in pixels for this breakpoint.
    pub const fn min_width(self) -> f32 {
        match self {
            Breakpoint::Xs => 0.0,
            Breakpoint::Sm => 640.0,
            Breakpoint::Md => 768.0,
            Breakpoint::Lg => 1024.0,
            Breakpoint::Xl => 1280.0,
            Breakpoint::Xxl => 1536.0,
        }
    }

    /// Returns `true` when this breakpoint is at least as wide as `other`.
    pub const fn at_least(self, other: Breakpoint) -> bool {
        self as u8 >= other as u8
    }
}

impl Style {
    style_set! {
        "Returns a row, its children centered vertically."; "let style = Style::row();\nassert_eq!(style.cross, guirs::Align::Center);";
        pub fn row() -> Style {
            Style {
                direction: Direction::Row,
                cross: Align::Center,
                ..Style::default()
            }
        }
    }

    fenced! {
        "Returns a [stack](Direction::Stack), aligned top left by default."; "use guirs::{Direction, Style};\n\nlet style = Style::stack().center();\nassert_eq!(style.direction, Direction::Stack);";
        pub fn stack() -> Style {
            Style {
                direction: Direction::Stack,
                ..Style::default()
            }
        }
    }

    /// Horizontal and vertical gaps.
    pub(crate) fn gaps(&self) -> (f32, f32) {
        (
            self.gap_x.unwrap_or(self.gap),
            self.gap_y.unwrap_or(self.gap),
        )
    }

    /// Gap along the layout direction.
    pub(crate) fn main_gap(&self) -> f32 {
        match self.direction {
            Direction::Row => self.gaps().0,
            Direction::Column => self.gaps().1,
            Direction::Stack => 0.0,
        }
    }

    style_set! {
        "Returns a full-width grid of `columns` equal columns, filled row by row.\n\n[`col_span`](Style::col_span) makes a child take several columns."; "let style = Style::grid_cols(3).gap(8);\nassert_eq!((style.columns, style.wrap), (3, true));";
        pub fn grid_cols(columns: u32) -> Style {
            Style {
                direction: Direction::Row,
                width: Sizing::FILL,
                wrap: true,
                columns: columns.max(1),
                ..Style::default()
            }
        }
    }

    style_set! {
        "Returns a column, aligned top left."; "assert_eq!(Style::column().direction, guirs::Direction::Column);";
        pub fn column() -> Style {
            Style::default()
        }
    }

    style_set! {
        "Returns a full-width grid of as many equal columns as fit, each at least `column_min` wide."; "let style = Style::grid(160).gap(12);\nassert!(style.wrap);";
        pub fn grid(column_min: impl Length) -> Style {
            Style {
                direction: Direction::Row,
                width: Sizing::FILL,
                wrap: true,
                column_min: column_min.px().max(1.0),
                ..Style::default()
            }
        }
    }

    style_set! {
        "Sets the width rule."; "assert_eq!(Style::column().w(240).width, guirs::Sizing::Fixed(240.0));";
        pub fn w(mut self, width: impl Into<Sizing>) -> Style {
            self.width = width.into();
            self
        }
    }

    style_set! {
        "Sets the height rule."; "assert_eq!(Style::column().h(32).height, guirs::Sizing::Fixed(32.0));";
        pub fn h(mut self, height: impl Into<Sizing>) -> Style {
            self.height = height.into();
            self
        }
    }

    style_set! {
        "Sets the width and height rules."; "let style = Style::column().size(120, 80);\nassert_eq!(style.height, guirs::Sizing::Fixed(80.0));";
        pub fn size(mut self, width: impl Into<Sizing>, height: impl Into<Sizing>) -> Style {
            (self.width, self.height) = (width.into(), height.into());
            self
        }
    }

    style_set! {
        "Takes the remaining width ([`Sizing::FILL`])."; "assert_eq!(Style::row().w_fill().width, guirs::Sizing::FILL);";
        pub fn w_fill(self) -> Style {
            self.w(Sizing::FILL)
        }
    }

    style_set! {
        "Sets width to a fraction of the parent's inner width (`0.0..=1.0`)."; "assert_eq!(Style::row().w_pct(0.5).width, guirs::Sizing::Percent(0.5));";
        pub fn w_pct(self, fraction: f32) -> Style {
            self.w(Sizing::Percent(fraction.clamp(0.0, 1.0)))
        }
    }

    style_set! {
        "Sets height to a fraction of the parent's inner height (`0.0..=1.0`)."; "assert_eq!(Style::column().h_pct(0.5).height, guirs::Sizing::Percent(0.5));";
        pub fn h_pct(self, fraction: f32) -> Style {
            self.h(Sizing::Percent(fraction.clamp(0.0, 1.0)))
        }
    }

    style_set! {
        "Fits the width to its content ([`Sizing::Fit`])."; "assert_eq!(Style::row().w_fill().w_fit().width, guirs::Sizing::Fit);";
        pub fn w_fit(self) -> Style {
            self.w(Sizing::Fit)
        }
    }

    style_set! {
        "Takes the remaining height."; "assert_eq!(Style::column().h_fill().height, guirs::Sizing::FILL);";
        pub fn h_fill(self) -> Style {
            self.h(Sizing::FILL)
        }
    }

    style_set! {
        "Fits the height to its content ([`Sizing::Fit`])."; "assert_eq!(Style::column().h_fill().h_fit().height, guirs::Sizing::Fit);";
        pub fn h_fit(self) -> Style {
            self.h(Sizing::Fit)
        }
    }

    style_set! {
        "Takes the remaining width and height."; "let style = Style::column().fill();\nassert_eq!((style.width, style.height), (guirs::Sizing::FILL, guirs::Sizing::FILL));";
        pub fn fill(self) -> Style {
            self.w_fill().h_fill()
        }
    }

    style_set! {
        "Sets the minimum width, which overrides the width rule and content."; "let style = Style::column().w_fill().min_w(200);\nassert_eq!(style.min_width, 200.0);";
        pub fn min_w(mut self, size: impl Length) -> Style {
            self.min_width = size.px();
            self
        }
    }

    style_set! {
        "Sets the maximum width, wrapping text to it. [`min_w`](Style::min_w) wins."; "let bubble = Style::column().max_w(320);\nassert_eq!(bubble.max_width, 320.0);";
        pub fn max_w(mut self, size: impl Length) -> Style {
            self.max_width = size.px();
            self
        }
    }

    style_set! {
        "Sets the minimum height, which overrides the height rule and content."; "assert_eq!(Style::column().min_h(120).min_height, 120.0);";
        pub fn min_h(mut self, size: impl Length) -> Style {
            self.min_height = size.px();
            self
        }
    }

    style_set! {
        "Sets the maximum height. [`min_h`](Style::min_h) wins over it."; "assert_eq!(Style::column().max_h(400).max_height, 400.0);";
        pub fn max_h(mut self, size: impl Length) -> Style {
            self.max_height = size.px();
            self
        }
    }

    style_set! {
        "Sets all padding."; "assert_eq!(Style::column().p(12).padding, guirs::Edges::all(12));";
        pub fn p(mut self, padding: impl Length) -> Style {
            self.padding = Edges::all(padding);
            self
        }
    }

    style_set! {
        "Sets the horizontal padding."; "let style = Style::row().px(16);\nassert_eq!((style.padding.left, style.padding.top), (16.0, 0.0));";
        pub fn px(mut self, padding: impl Length) -> Style {
            (self.padding.left, self.padding.right) = (padding.px(), padding.px());
            self
        }
    }

    style_set! {
        "Sets the vertical padding."; "let style = Style::row().py(8);\nassert_eq!((style.padding.left, style.padding.top), (0.0, 8.0));";
        pub fn py(mut self, padding: impl Length) -> Style {
            (self.padding.top, self.padding.bottom) = (padding.px(), padding.px());
            self
        }
    }

    style_set! {
        "Sets the top padding."; "assert_eq!(Style::column().pt(4).padding.top, 4.0);";
        pub fn pt(mut self, padding: impl Length) -> Style {
            self.padding.top = padding.px();
            self
        }
    }

    style_set! {
        "Sets the right padding."; "assert_eq!(Style::column().pr(4).padding.right, 4.0);";
        pub fn pr(mut self, padding: impl Length) -> Style {
            self.padding.right = padding.px();
            self
        }
    }

    style_set! {
        "Sets the bottom padding."; "assert_eq!(Style::column().pb(4).padding.bottom, 4.0);";
        pub fn pb(mut self, padding: impl Length) -> Style {
            self.padding.bottom = padding.px();
            self
        }
    }

    style_set! {
        "Sets the left padding."; "assert_eq!(Style::column().pl(4).padding.left, 4.0);";
        pub fn pl(mut self, padding: impl Length) -> Style {
            self.padding.left = padding.px();
            self
        }
    }

    fenced! {
        "Sets the four margins separately."; "use guirs::{Edges, Style};\n\nlet style = Style::column().margin(Edges { top: 24.0, ..Edges::xy(16, 8) });\nassert_eq!((style.margin.top, style.margin.bottom), (24.0, 8.0));";
        pub fn margin(mut self, margin: Edges) -> Style {
            self.margin = margin;
            self
        }
    }

    style_set! {
        "Sets all margins."; "assert_eq!(Style::column().m(12).margin, guirs::Edges::all(12));";
        pub fn m(mut self, margin: impl Length) -> Style {
            self.margin = Edges::all(margin);
            self
        }
    }

    style_set! {
        "Sets the left and right margins."; "let style = Style::row().mx(16);\nassert_eq!((style.margin.left, style.margin.top), (16.0, 0.0));";
        pub fn mx(mut self, margin: impl Length) -> Style {
            (self.margin.left, self.margin.right) = (margin.px(), margin.px());
            self
        }
    }

    style_set! {
        "Sets the top and bottom margins."; "let style = Style::row().my(8);\nassert_eq!((style.margin.left, style.margin.top), (0.0, 8.0));";
        pub fn my(mut self, margin: impl Length) -> Style {
            (self.margin.top, self.margin.bottom) = (margin.px(), margin.px());
            self
        }
    }

    style_set! {
        "Sets the top margin."; "assert_eq!(Style::column().mt(4).margin.top, 4.0);";
        pub fn mt(mut self, margin: impl Length) -> Style {
            self.margin.top = margin.px();
            self
        }
    }

    style_set! {
        "Sets the right margin."; "assert_eq!(Style::column().mr(4).margin.right, 4.0);";
        pub fn mr(mut self, margin: impl Length) -> Style {
            self.margin.right = margin.px();
            self
        }
    }

    style_set! {
        "Sets the bottom margin."; "assert_eq!(Style::column().mb(4).margin.bottom, 4.0);";
        pub fn mb(mut self, margin: impl Length) -> Style {
            self.margin.bottom = margin.px();
            self
        }
    }

    style_set! {
        "Sets the left margin."; "assert_eq!(Style::column().ml(4).margin.left, 4.0);";
        pub fn ml(mut self, margin: impl Length) -> Style {
            self.margin.left = margin.px();
            self
        }
    }

    style_set! {
        "Takes the node out of its parent's layout: it takes no space, and is placed in its\nparent's box, padding included, by [`top`](Style::top), [`right`](Style::right),\n[`bottom`](Style::bottom) and [`left`](Style::left). With both sides of an axis set, it\nspans between them; with one, it keeps its size against that side; with neither, it is\naligned by [`justify_self`](Style::justify_self) and [`align_self`](Style::align_self),\nat the start by default. Its margins and [`offset`](Style::offset) still apply, it\nscrolls with its parent's content without extending how far it scrolls, and draws\nover the siblings declared before it."; "// A dot on the top right corner of its parent.\nlet dot = Style::row().size(8, 8).absolute().top(0).right(0);\nassert!(dot.absolute);";
        pub fn absolute(mut self) -> Style {
            self.absolute = true;
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from its parent's top edge."; "assert_eq!(Style::row().absolute().top(8).inset.top, Some(8.0));";
        pub fn top(mut self, distance: impl Length) -> Style {
            self.inset.top = Some(distance.px());
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from its parent's right edge."; "assert_eq!(Style::row().absolute().right(8).inset.right, Some(8.0));";
        pub fn right(mut self, distance: impl Length) -> Style {
            self.inset.right = Some(distance.px());
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from its parent's bottom edge."; "assert_eq!(Style::row().absolute().bottom(8).inset.bottom, Some(8.0));";
        pub fn bottom(mut self, distance: impl Length) -> Style {
            self.inset.bottom = Some(distance.px());
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from its parent's left edge."; "assert_eq!(Style::row().absolute().left(8).inset.left, Some(8.0));";
        pub fn left(mut self, distance: impl Length) -> Style {
            self.inset.left = Some(distance.px());
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from all four of its parent's\nedges: `inset(0)` covers the parent."; "let cover = Style::column().absolute().inset(0);\nassert_eq!((cover.inset.left, cover.inset.bottom), (Some(0.0), Some(0.0)));";
        pub fn inset(mut self, distance: impl Length) -> Style {
            let distance = Some(distance.px());
            self.inset = Inset {
                left: distance,
                right: distance,
                top: distance,
                bottom: distance,
            };
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from its parent's left and right\nedges."; "let bar = Style::row().absolute().inset_x(0).bottom(0);\nassert_eq!((bar.inset.left, bar.inset.right), (Some(0.0), Some(0.0)));";
        pub fn inset_x(mut self, distance: impl Length) -> Style {
            (self.inset.left, self.inset.right) = (Some(distance.px()), Some(distance.px()));
            self
        }
    }

    style_set! {
        "Sets the distance of an [absolute](Style::absolute) node from its parent's top and bottom\nedges."; "let rail = Style::column().absolute().inset_y(0).left(0);\nassert_eq!((rail.inset.top, rail.inset.bottom), (Some(0.0), Some(0.0)));";
        pub fn inset_y(mut self, distance: impl Length) -> Style {
            (self.inset.top, self.inset.bottom) = (Some(distance.px()), Some(distance.px()));
            self
        }
    }

    style_set! {
        "Sets each side's padding."; "use guirs::Edges;\n\nlet style = Style::column().padding(Edges {\n    top: 24.0,\n    ..Edges::xy(16, 8)\n});\nassert_eq!((style.padding.top, style.padding.bottom), (24.0, 8.0));";
        pub fn padding(mut self, padding: Edges) -> Style {
            self.padding = padding;
            self
        }
    }

    style_set! {
        "Sets the spacing between children and between wrapped lines."; "assert_eq!(Style::column().gap(12).gap, 12.0);";
        pub fn gap(mut self, gap: impl Length) -> Style {
            self.gap = gap.px();
            self
        }
    }

    style_set! {
        "Places children at the start (default)."; "assert_eq!(Style::row().justify_start().main, guirs::Align::Start);";
        pub fn justify_start(mut self) -> Style {
            self.main = Align::Start;
            self
        }
    }

    style_set! {
        "Centers children along the layout direction."; "assert_eq!(Style::row().justify_center().main, guirs::Align::Center);";
        pub fn justify_center(mut self) -> Style {
            self.main = Align::Center;
            self
        }
    }

    style_set! {
        "Places children at the end."; "assert_eq!(Style::row().justify_end().main, guirs::Align::End);";
        pub fn justify_end(mut self) -> Style {
            self.main = Align::End;
            self
        }
    }

    style_set! {
        "Spreads free space between children ([`Align::Between`])."; "assert_eq!(Style::row().justify_between().main, guirs::Align::Between);";
        pub fn justify_between(mut self) -> Style {
            self.main = Align::Between;
            self
        }
    }

    style_set! {
        "Spreads free space around children ([`Align::Around`])."; "assert_eq!(Style::row().justify_around().main, guirs::Align::Around);";
        pub fn justify_around(mut self) -> Style {
            self.main = Align::Around;
            self
        }
    }

    style_set! {
        "Spreads free space evenly ([`Align::Evenly`])."; "assert_eq!(Style::row().justify_evenly().main, guirs::Align::Evenly);";
        pub fn justify_evenly(mut self) -> Style {
            self.main = Align::Evenly;
            self
        }
    }

    style_set! {
        "Aligns text baselines in a row ([`Align::Baseline`])."; "assert_eq!(Style::row().items_baseline().cross, guirs::Align::Baseline);";
        pub fn items_baseline(mut self) -> Style {
            self.cross = Align::Baseline;
            self
        }
    }

    fenced! {
        "Aligns itself to the start across the layout (top in a stack)."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().self_start().align_self, Some(Align::Start));";
        pub fn self_start(mut self) -> Style {
            self.align_self = Some(Align::Start);
            self
        }
    }

    fenced! {
        "Centers itself across the layout (vertically in a stack)."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().self_center().align_self, Some(Align::Center));";
        pub fn self_center(mut self) -> Style {
            self.align_self = Some(Align::Center);
            self
        }
    }

    fenced! {
        "Aligns itself to the end across the layout (bottom in a stack)."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().self_end().align_self, Some(Align::End));";
        pub fn self_end(mut self) -> Style {
            self.align_self = Some(Align::End);
            self
        }
    }

    fenced! {
        "Stretches itself across the layout (vertically in a stack) if its size there is not fixed."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().self_stretch().align_self, Some(Align::Stretch));";
        pub fn self_stretch(mut self) -> Style {
            self.align_self = Some(Align::Stretch);
            self
        }
    }

    fenced! {
        "Aligns itself left in a stack. Ignored elsewhere."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().justify_self_start().justify_self, Some(Align::Start));";
        pub fn justify_self_start(mut self) -> Style {
            self.justify_self = Some(Align::Start);
            self
        }
    }

    fenced! {
        "Centers itself horizontally in a stack. Ignored elsewhere."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().justify_self_center().justify_self, Some(Align::Center));";
        pub fn justify_self_center(mut self) -> Style {
            self.justify_self = Some(Align::Center);
            self
        }
    }

    fenced! {
        "Aligns itself right in a stack. Ignored elsewhere."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().justify_self_end().justify_self, Some(Align::End));";
        pub fn justify_self_end(mut self) -> Style {
            self.justify_self = Some(Align::End);
            self
        }
    }

    fenced! {
        "Stretches itself horizontally in a stack. Ignored elsewhere."; "use guirs::{Align, Style};\n\nassert_eq!(Style::row().justify_self_stretch().justify_self, Some(Align::Stretch));";
        pub fn justify_self_stretch(mut self) -> Style {
            self.justify_self = Some(Align::Stretch);
            self
        }
    }

    style_set! {
        "Sets the horizontal gap, overriding `gap`."; "// Tags 6 apart, lines 12 apart.\nlet tags = Style::row().flex_wrap().gap_x(6).gap_y(12);\nassert_eq!((tags.gap_x, tags.gap_y), (Some(6.0), Some(12.0)));";
        pub fn gap_x(mut self, gap: impl Length) -> Style {
            self.gap_x = Some(gap.px());
            self
        }
    }

    style_set! {
        "Sets the vertical gap, overriding `gap`."; "assert_eq!(Style::grid_cols(2).gap(8).gap_y(16).gap_y, Some(16.0));";
        pub fn gap_y(mut self, gap: impl Length) -> Style {
            self.gap_y = Some(gap.px());
            self
        }
    }

    style_set! {
        "Sets the priority for keeping width when a row is too narrow.\n\nOnly wrappable or truncatable content narrows, lowest priority first."; "assert_eq!(Style::row().layout_priority(1.0).layout_priority, 1.0);";
        pub fn layout_priority(mut self, priority: f32) -> Style {
            self.layout_priority = priority;
            self
        }
    }

    style_set! {
        "Spans `columns` columns of its [grid](Style::grid_cols)."; "assert_eq!(Style::column().col_span(2).col_span, 2);";
        pub fn col_span(mut self, columns: u32) -> Style {
            self.col_span = columns.max(1);
            self
        }
    }

    style_set! {
        "Shifts the element right and down, or back with negative values. Nothing else moves."; "assert_eq!(Style::row().offset(4, -4).offset, (4.0, -4.0));";
        pub fn offset(mut self, x: impl Length, y: impl Length) -> Style {
            self.offset = (x.px(), y.px());
            self
        }
    }

    style_set! {
        "Sets the width to height ratio.\n\nApplies to a content-sized side, given a width or a fixed height. A ratio that is not\npositive is ignored."; "// A 16:9 area as wide as its container.\nlet video = Style::column().w_fill().aspect_ratio(16.0 / 9.0);\nassert_eq!(video.aspect_ratio, Some(16.0 / 9.0));";
        pub fn aspect_ratio(mut self, ratio: f32) -> Style {
            self.aspect_ratio = Some(ratio);
            self
        }
    }

    style_set! {
        "Aligns children to the start across the layout (default for columns)."; "assert_eq!(Style::column().items_start().cross, guirs::Align::Start);";
        pub fn items_start(mut self) -> Style {
            self.cross = Align::Start;
            self
        }
    }

    style_set! {
        "Centers children across the layout (default for rows)."; "assert_eq!(Style::column().items_center().cross, guirs::Align::Center);";
        pub fn items_center(mut self) -> Style {
            self.cross = Align::Center;
            self
        }
    }

    style_set! {
        "Aligns children to the end across the layout."; "assert_eq!(Style::column().items_end().cross, guirs::Align::End);";
        pub fn items_end(mut self) -> Style {
            self.cross = Align::End;
            self
        }
    }

    style_set! {
        "Stretches children across the layout unless their size there is fixed."; "assert_eq!(Style::column().items_stretch().cross, guirs::Align::Stretch);";
        pub fn items_stretch(mut self) -> Style {
            self.cross = Align::Stretch;
            self
        }
    }

    style_set! {
        "Centers children both ways."; "let style = Style::column().center();\nassert_eq!((style.main, style.cross), (guirs::Align::Center, guirs::Align::Center));";
        pub fn center(self) -> Style {
            self.justify_center().items_center()
        }
    }

    style_set! {
        "Lays out horizontally."; "assert_eq!(Style::column().flex_row().direction, guirs::Direction::Row);";
        pub fn flex_row(mut self) -> Style {
            self.direction = Direction::Row;
            self
        }
    }

    style_set! {
        "Lays out vertically."; "assert_eq!(Style::row().flex_col().direction, guirs::Direction::Column);";
        pub fn flex_col(mut self) -> Style {
            self.direction = Direction::Column;
            self
        }
    }

    style_set! {
        "Wraps a full row."; "assert!(Style::row().flex_wrap().wrap);";
        pub fn flex_wrap(mut self) -> Style {
            self.wrap = true;
            self
        }
    }

    style_set! {
        "Keeps children on a single line without wrapping."; "assert!(!Style::row().flex_wrap().flex_nowrap().wrap);";
        pub fn flex_nowrap(mut self) -> Style {
            self.wrap = false;
            self
        }
    }

    style_set! {
        "Grows along the container's main axis."; "assert_eq!(Style::row().flex_1().width, guirs::Sizing::FILL);";
        pub fn flex_1(self) -> Style {
            match self.direction {
                Direction::Column => self.h_fill(),
                _ => self.w_fill(),
            }
        }
    }

    style_set! {
        "Prevents growing and fits content on both axes."; "assert_eq!(Style::row().w_fill().flex_none().width, guirs::Sizing::Fit);";
        pub fn flex_none(self) -> Style {
            self.w_fit().h_fit()
        }
    }

    style_set! {
        "Sets the background color."; "use guirs::Color;\n\nlet style = Style::row().bg(Color::hex(0xf4f4f5));\nassert!(style.background.is_some());";
        pub fn bg(mut self, color: Color) -> Style {
            self.background = Some(color);
            self
        }
    }

    fenced! {
        "Paints `gradient` over the background color, inside a solid border and under a dashed or\ndotted one."; "use guirs::{Color, Gradient, Style};\n\nlet blue = Color::hex(0x2563eb);\nlet header = Style::row().bg_gradient(Gradient::linear(90.0, blue, blue.alpha(0.0)));\nassert!(header.gradient.is_some());";
        pub fn bg_gradient(mut self, gradient: Gradient) -> Style {
            self.gradient = Some(gradient);
            self
        }
    }

    fenced! {
        "Sets the radius of every corner. Above half the height, the ends are fully round."; "use guirs::{Corners, Style};\n\nassert_eq!(Style::row().rounded(6).radius, Corners::all(6.0));";
        pub fn rounded(mut self, radius: impl Length) -> Style {
            self.radius = Corners::all(radius.px());
            self
        }
    }

    style_set! {
        "Sets the radius of the top corners."; "assert_eq!(Style::row().rounded(6).rounded_t(0).radius.top_left, 0.0);";
        pub fn rounded_t(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.top_left = r;
            self.radius.top_right = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the right corners."; "assert_eq!(Style::row().rounded(6).rounded_r(0).radius.top_right, 0.0);";
        pub fn rounded_r(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.top_right = r;
            self.radius.bottom_right = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the bottom corners."; "assert_eq!(Style::row().rounded(6).rounded_b(0).radius.bottom_right, 0.0);";
        pub fn rounded_b(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.bottom_right = r;
            self.radius.bottom_left = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the left corners."; "assert_eq!(Style::row().rounded(6).rounded_l(0).radius.top_left, 0.0);";
        pub fn rounded_l(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.top_left = r;
            self.radius.bottom_left = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the top left corner."; "assert_eq!(Style::row().rounded(6).rounded_tl(0).radius.top_left, 0.0);";
        pub fn rounded_tl(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.top_left = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the top right corner."; "assert_eq!(Style::row().rounded(6).rounded_tr(0).radius.top_right, 0.0);";
        pub fn rounded_tr(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.top_right = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the bottom right corner."; "assert_eq!(Style::row().rounded(6).rounded_br(0).radius.bottom_right, 0.0);";
        pub fn rounded_br(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.bottom_right = r;
            self
        }
    }

    style_set! {
        "Sets the radius of the bottom left corner."; "assert_eq!(Style::row().rounded(6).rounded_bl(0).radius.bottom_left, 0.0);";
        pub fn rounded_bl(mut self, radius: impl Length) -> Style {
            let r = radius.px();
            self.radius.bottom_left = r;
            self
        }
    }

    style_set! {
        "Sets a border drawn inside the edges.\n\nIt is drawn whole physical pixels wide, the same on every side: at least one, and else\nthe width at the display scale rounded down, so a 1 px border is one pixel below 200%."; "use guirs::Color;\n\nlet style = Style::column().border(1, Color::hex(0xe4e4e7));\nassert_eq!(style.border.map(|(w, _)| w), Some(1.0));";
        pub fn border(mut self, width: impl Length, color: Color) -> Style {
            self.border = Some((width.px(), color));
            self
        }
    }

    fenced! {
        "Draws the border in dashes, spaced evenly around the edges."; "use guirs::{BorderStyle, Color, Style};\n\n// A drop zone.\nlet zone = Style::column().border(1, Color::hex(0xa1a1aa)).border_dashed();\nassert_eq!(zone.border_style, BorderStyle::Dashed);";
        pub fn border_dashed(mut self) -> Style {
            self.border_style = BorderStyle::Dashed;
            self
        }
    }

    fenced! {
        "Draws the border in round dots, spaced evenly around the edges."; "use guirs::{BorderStyle, Color, Style};\n\nlet style = Style::column().border(2, Color::hex(0xa1a1aa)).border_dotted();\nassert_eq!(style.border_style, BorderStyle::Dotted);";
        pub fn border_dotted(mut self) -> Style {
            self.border_style = BorderStyle::Dotted;
            self
        }
    }

    fenced! {
        "Draws the border as one line, the default."; "use guirs::{BorderStyle, Color, Style};\n\nlet style = Style::column().border(1, Color::hex(0xe4e4e7)).border_dashed().border_solid();\nassert_eq!(style.border_style, BorderStyle::Solid);";
        pub fn border_solid(mut self) -> Style {
            self.border_style = BorderStyle::Solid;
            self
        }
    }

    style_set! {
        "Removes any border previously set."; "use guirs::Color;\n\nassert!(Style::column().border(1, Color::hex(0xe4e4e7)).border_none().border.is_none());";
        pub fn border_none(mut self) -> Style {
            self.border = None;
            self.border_sides = [None; 4];
            self
        }
    }

    style_set! {
        "Draws a border along the top edge."; "use guirs::Color;\n\nlet style = Style::column().border_t(1, Color::hex(0xe4e4e7));\nassert!(style.border_sides[0].is_some());";
        pub fn border_t(mut self, width: impl Length, color: Color) -> Style {
            self.border_sides[0] = Some((width.px(), color));
            self
        }
    }

    style_set! {
        "Draws a border along the right edge."; "use guirs::Color;\n\nlet style = Style::column().border_r(1, Color::hex(0xe4e4e7));\nassert!(style.border_sides[1].is_some());";
        pub fn border_r(mut self, width: impl Length, color: Color) -> Style {
            self.border_sides[1] = Some((width.px(), color));
            self
        }
    }

    style_set! {
        "Draws a border along the bottom edge."; "use guirs::Color;\n\nlet style = Style::column().border_b(1, Color::hex(0xe4e4e7));\nassert!(style.border_sides[2].is_some());";
        pub fn border_b(mut self, width: impl Length, color: Color) -> Style {
            self.border_sides[2] = Some((width.px(), color));
            self
        }
    }

    style_set! {
        "Draws a border along the left edge."; "use guirs::Color;\n\nlet style = Style::column().border_l(1, Color::hex(0xe4e4e7));\nassert!(style.border_sides[3].is_some());";
        pub fn border_l(mut self, width: impl Length, color: Color) -> Style {
            self.border_sides[3] = Some((width.px(), color));
            self
        }
    }

    style_set! {
        "Draws borders along the left and right edges."; "use guirs::Color;\n\nlet style = Style::column().border_x(1, Color::hex(0xe4e4e7));\nassert!(style.border_sides[1].is_some() && style.border_sides[3].is_some());";
        pub fn border_x(mut self, width: impl Length, color: Color) -> Style {
            let line = Some((width.px(), color));
            (self.border_sides[1], self.border_sides[3]) = (line, line);
            self
        }
    }

    style_set! {
        "Draws borders along the top and bottom edges."; "use guirs::Color;\n\nlet style = Style::column().border_y(1, Color::hex(0xe4e4e7));\nassert!(style.border_sides[0].is_some() && style.border_sides[2].is_some());";
        pub fn border_y(mut self, width: impl Length, color: Color) -> Style {
            let line = Some((width.px(), color));
            (self.border_sides[0], self.border_sides[2]) = (line, line);
            self
        }
    }

    style_set! {
        "Clips children beyond the node's bounds, following its corner radius when rounded.\n\nAlong its layout direction the node then no longer grows with its content. Give it a size,\nlet it grow, or set a maximum size, up to which it fits its content. With none of these it\nshrinks to its padding there."; "assert!(Style::row().overflow_hidden().clip);";
        pub fn overflow_hidden(mut self) -> Style {
            self.clip = true;
            self
        }
    }

    style_set! {
        "Allows children to draw beyond the node's bounds (the default)."; "assert!(!Style::row().overflow_hidden().overflow_visible().clip);";
        pub fn overflow_visible(mut self) -> Style {
            self.clip = false;
            self
        }
    }

    style_set! {
        "Sets an outer shadow with a vertical `offset`, no horizontal offset and no spread."; "use guirs::Color;\n\nlet style = Style::column().shadow(12, 2, Color::hex(0x000000).alpha(0.1));\nassert!(style.shadow.is_some());";
        pub fn shadow(self, blur: impl Length, offset: impl Length, color: Color) -> Style {
            self.box_shadow(BoxShadow::new(blur, color).offset(0, offset))
        }
    }

    documented! {
        "Sets a single outer `shadow`, replacing any shadow already set.\nThe shadow does not affect the box's layout or hit area."; ""; "let shadow = BoxShadow::new(8, ui.theme().shadow).offset(4, 2);\nui.container(Style::column().size(160, 80).box_shadow(shadow));";
        pub fn box_shadow(mut self, shadow: BoxShadow) -> Style {
            self.shadow = Some(Shadow {
                blur: shadow.blur,
                offset: shadow.offset.1,
                color: shadow.color,
            });
            self.shadow_offset_x = shadow.offset.0;
            self.shadow_spread = shadow.spread;
            self
        }
    }

    style_set! {
        "Sets the focus ring outside the border."; "use guirs::Color;\n\nlet style = Style::row().ring(3, Color::hex(0x2563eb).alpha(0.3));\nassert!(style.ring.is_some());";
        pub fn ring(mut self, width: impl Length, color: Color) -> Style {
            self.ring = Some((width.px(), color));
            self
        }
    }

    style_set! {
        "Sets the subtree opacity (0–1)."; "assert_eq!(Style::column().opacity(0.5).opacity, 0.5);";
        pub fn opacity(mut self, opacity: f32) -> Style {
            self.opacity = opacity.clamp(0.0, 1.0);
            self
        }
    }

    /// Tailwind `scale-0` (`0.0`).
    pub const SCALE_0: f32 = 0.0;
    /// Tailwind `scale-50` (`0.5`).
    pub const SCALE_50: f32 = 0.5;
    /// Tailwind `scale-75` (`0.75`).
    pub const SCALE_75: f32 = 0.75;
    /// Tailwind `scale-90` (`0.9`).
    pub const SCALE_90: f32 = 0.9;
    /// Tailwind `scale-95` (`0.95`).
    pub const SCALE_95: f32 = 0.95;
    /// Tailwind `scale-100` (`1.0`).
    pub const SCALE_100: f32 = 1.0;
    /// Tailwind `scale-105` (`1.05`).
    pub const SCALE_105: f32 = 1.05;
    /// Tailwind `scale-110` (`1.1`).
    pub const SCALE_110: f32 = 1.1;
    /// Tailwind `scale-125` (`1.25`).
    pub const SCALE_125: f32 = 1.25;
    /// Tailwind `scale-150` (`1.5`).
    pub const SCALE_150: f32 = 1.5;

    /// Tailwind `rotate-0` (`0°`).
    pub const ROTATE_0: f32 = 0.0;
    /// Tailwind `rotate-45` (`45°`).
    pub const ROTATE_45: f32 = 45.0;
    /// Tailwind `rotate-90` (`90°`).
    pub const ROTATE_90: f32 = 90.0;
    /// Tailwind `rotate-180` (`180°`).
    pub const ROTATE_180: f32 = 180.0;
    /// Tailwind `-rotate-45` (`-45°`).
    pub const ROTATE_NEG_45: f32 = -45.0;
    /// Tailwind `-rotate-90` (`-90°`).
    pub const ROTATE_NEG_90: f32 = -90.0;
    /// Tailwind `-rotate-180` (`-180°`).
    pub const ROTATE_NEG_180: f32 = -180.0;

    style_set! {
        "Scales the subtree uniformly around its center (`scale-*`)."; "let s = Style::column().scale(0.95);\nassert_eq!((s.scale_x, s.scale_y), (0.95, 0.95));";
        pub fn scale(mut self, factor: f32) -> Style {
            self.scale_x = factor;
            self.scale_y = factor;
            self
        }
    }

    style_set! {
        "Scales the subtree horizontally around its center (`scale-x-*`)."; "assert_eq!(Style::column().scale_x(1.25).scale_x, 1.25);";
        pub fn scale_x(mut self, factor: f32) -> Style {
            self.scale_x = factor;
            self
        }
    }

    style_set! {
        "Scales the subtree vertically around its center (`scale-y-*`)."; "assert_eq!(Style::column().scale_y(0.5).scale_y, 0.5);";
        pub fn scale_y(mut self, factor: f32) -> Style {
            self.scale_y = factor;
            self
        }
    }

    style_set! {
        "Rotates the subtree clockwise by `degrees` around its center (`rotate-*`)."; "assert_eq!(Style::column().rotate(45.0).rotate, 45.0);";
        pub fn rotate(mut self, degrees: f32) -> Style {
            self.rotate = degrees;
            self
        }
    }

    /// Tailwind `skew-0` (`0°`).
    pub const SKEW_0: f32 = 0.0;
    /// Tailwind `skew-3` (`3°`).
    pub const SKEW_3: f32 = 3.0;
    /// Tailwind `skew-6` (`6°`).
    pub const SKEW_6: f32 = 6.0;
    /// Tailwind `skew-12` (`12°`).
    pub const SKEW_12: f32 = 12.0;

    /// Tailwind `origin-center` (`(0.5, 0.5)`).
    pub const ORIGIN_CENTER: (f32, f32) = (0.5, 0.5);
    /// Tailwind `origin-top` (`(0.5, 0.0)`).
    pub const ORIGIN_TOP: (f32, f32) = (0.5, 0.0);
    /// Tailwind `origin-top-right` (`(1.0, 0.0)`).
    pub const ORIGIN_TOP_RIGHT: (f32, f32) = (1.0, 0.0);
    /// Tailwind `origin-right` (`(1.0, 0.5)`).
    pub const ORIGIN_RIGHT: (f32, f32) = (1.0, 0.5);
    /// Tailwind `origin-bottom-right` (`(1.0, 1.0)`).
    pub const ORIGIN_BOTTOM_RIGHT: (f32, f32) = (1.0, 1.0);
    /// Tailwind `origin-bottom` (`(0.5, 1.0)`).
    pub const ORIGIN_BOTTOM: (f32, f32) = (0.5, 1.0);
    /// Tailwind `origin-bottom-left` (`(0.0, 1.0)`).
    pub const ORIGIN_BOTTOM_LEFT: (f32, f32) = (0.0, 1.0);
    /// Tailwind `origin-left` (`(0.0, 0.5)`).
    pub const ORIGIN_LEFT: (f32, f32) = (0.0, 0.5);
    /// Tailwind `origin-top-left` (`(0.0, 0.0)`).
    pub const ORIGIN_TOP_LEFT: (f32, f32) = (0.0, 0.0);

    style_set! {
        "Translates the subtree by `(x, y)` logical pixels (`translate-x-*`, `translate-y-*`)."; "assert_eq!(Style::column().translate(12.0, -4.0).translate, (12.0, -4.0));";
        pub fn translate(mut self, x: f32, y: f32) -> Style {
            self.translate = (x, y);
            self
        }
    }

    style_set! {
        "Translates the subtree horizontally by `x` logical pixels (`translate-x-*`)."; "assert_eq!(Style::column().translate_x(8.0).translate.0, 8.0);";
        pub fn translate_x(mut self, x: f32) -> Style {
            self.translate.0 = x;
            self
        }
    }

    style_set! {
        "Translates the subtree vertically by `y` logical pixels (`translate-y-*`)."; "assert_eq!(Style::column().translate_y(8.0).translate.1, 8.0);";
        pub fn translate_y(mut self, y: f32) -> Style {
            self.translate.1 = y;
            self
        }
    }

    style_set! {
        "Skews the subtree horizontally by `degrees` (`skew-x-*`)."; "assert_eq!(Style::column().skew_x(6.0).skew.0, 6.0);";
        pub fn skew_x(mut self, degrees: f32) -> Style {
            self.skew.0 = degrees;
            self
        }
    }

    style_set! {
        "Skews the subtree vertically by `degrees` (`skew-y-*`)."; "assert_eq!(Style::column().skew_y(6.0).skew.1, 6.0);";
        pub fn skew_y(mut self, degrees: f32) -> Style {
            self.skew.1 = degrees;
            self
        }
    }

    style_set! {
        "Sets the normalized transform origin `(x, y)` in `0.0..=1.0` (`origin-*`)."; "assert_eq!(Style::column().origin(0.0, 0.0).origin, (0.0, 0.0));";
        pub fn origin(mut self, x: f32, y: f32) -> Style {
            self.origin = (x, y);
            self
        }
    }

    style_set! {
        "Hides the node visually while preserving its layout space (`invisible`)."; "assert!(Style::column().invisible().invisible);";
        pub fn invisible(mut self) -> Style {
            self.invisible = true;
            self
        }
    }

    style_set! {
        "Shows the node visually (`visible`)."; "assert!(!Style::column().invisible().visible().invisible);";
        pub fn visible(mut self) -> Style {
            self.invisible = false;
            self
        }
    }

    style_set! {
        "Clears any outer shadow (`shadow-none`)."; "assert!(Style::column().shadow(8, 2, guirs::Color::hex(0x000000)).shadow_none().shadow.is_none());";
        pub fn shadow_none(mut self) -> Style {
            self.shadow = None;
            self
        }
    }

    style_set! {
        "Blurs the subtree by `px` logical pixels (`blur-*`)."; "assert_eq!(Style::column().blur(4.0).blur, 4.0);";
        pub fn blur(mut self, px: f32) -> Style {
            self.blur = px.max(0.0);
            self
        }
    }

    style_set! {
        "Blurs pixels behind the node by `px` logical pixels (`backdrop-blur-*`)."; "assert_eq!(Style::column().backdrop_blur(8.0).backdrop_blur, 8.0);";
        pub fn backdrop_blur(mut self, px: f32) -> Style {
            self.backdrop_blur = px.max(0.0);
            self
        }
    }

    style_set! {
        "Desaturates the subtree by `amount` (`0.0..=1.0`, `grayscale-*`)."; "assert_eq!(Style::column().grayscale(1.0).grayscale, 1.0);";
        pub fn grayscale(mut self, amount: f32) -> Style {
            self.grayscale = amount.clamp(0.0, 1.0);
            self
        }
    }

    style_set! {
        "Multiplies subtree brightness (`1.0` unchanged, `brightness-*`)."; "assert_eq!(Style::column().brightness(1.25).brightness, 1.25);";
        pub fn brightness(mut self, factor: f32) -> Style {
            self.brightness = factor.max(0.0);
            self
        }
    }

    style_set! {
        "Multiplies subtree contrast around mid-gray (`1.0` unchanged, `contrast-*`)."; "assert_eq!(Style::column().contrast(1.2).contrast, 1.2);";
        pub fn contrast(mut self, factor: f32) -> Style {
            self.contrast = factor.max(0.0);
            self
        }
    }

    style_set! {
        "Multiplies subtree color saturation (`1.0` unchanged, `saturate-*`)."; "assert_eq!(Style::column().saturate(1.5).saturate, 1.5);";
        pub fn saturate(mut self, factor: f32) -> Style {
            self.saturate = factor.max(0.0);
            self
        }
    }

    style_set! {
        "Applies sepia tone (`0.0..=1.0`, `sepia-*`)."; "assert_eq!(Style::column().sepia(1.0).sepia, 1.0);";
        pub fn sepia(mut self, amount: f32) -> Style {
            self.sepia = amount.clamp(0.0, 1.0);
            self
        }
    }

    style_set! {
        "Inverts subtree colors (`0.0..=1.0`, `invert-*`)."; "assert_eq!(Style::column().invert(1.0).invert, 1.0);";
        pub fn invert(mut self, amount: f32) -> Style {
            self.invert = amount.clamp(0.0, 1.0);
            self
        }
    }

    style_set! {
        "Rotates subtree hues by `degrees` (`hue-rotate-*`)."; "assert_eq!(Style::column().hue_rotate(90.0).hue_rotate, 90.0);";
        pub fn hue_rotate(mut self, degrees: f32) -> Style {
            self.hue_rotate = degrees;
            self
        }
    }

    style_set! {
        "Desaturates pixels behind the node (`0.0..=1.0`, `backdrop-grayscale-*`)."; "assert_eq!(Style::column().backdrop_grayscale(1.0).backdrop_grayscale, 1.0);";
        pub fn backdrop_grayscale(mut self, amount: f32) -> Style {
            self.backdrop_grayscale = amount.clamp(0.0, 1.0);
            self
        }
    }

    style_set! {
        "Multiplies brightness behind the node (`backdrop-brightness-*`)."; "assert_eq!(Style::column().backdrop_brightness(1.2).backdrop_brightness, 1.2);";
        pub fn backdrop_brightness(mut self, factor: f32) -> Style {
            self.backdrop_brightness = factor.max(0.0);
            self
        }
    }

    style_set! {
        "Multiplies contrast behind the node (`backdrop-contrast-*`)."; "assert_eq!(Style::column().backdrop_contrast(1.2).backdrop_contrast, 1.2);";
        pub fn backdrop_contrast(mut self, factor: f32) -> Style {
            self.backdrop_contrast = factor.max(0.0);
            self
        }
    }

    style_set! {
        "Multiplies saturation behind the node (`backdrop-saturate-*`)."; "assert_eq!(Style::column().backdrop_saturate(1.5).backdrop_saturate, 1.5);";
        pub fn backdrop_saturate(mut self, factor: f32) -> Style {
            self.backdrop_saturate = factor.max(0.0);
            self
        }
    }

    style_set! {
        "Applies sepia tone behind the node (`backdrop-sepia-*`)."; "assert_eq!(Style::column().backdrop_sepia(1.0).backdrop_sepia, 1.0);";
        pub fn backdrop_sepia(mut self, amount: f32) -> Style {
            self.backdrop_sepia = amount.clamp(0.0, 1.0);
            self
        }
    }

    style_set! {
        "Inverts colors behind the node (`backdrop-invert-*`)."; "assert_eq!(Style::column().backdrop_invert(1.0).backdrop_invert, 1.0);";
        pub fn backdrop_invert(mut self, amount: f32) -> Style {
            self.backdrop_invert = amount.clamp(0.0, 1.0);
            self
        }
    }

    style_set! {
        "Rotates hues behind the node by `degrees` (`backdrop-hue-rotate-*`)."; "assert_eq!(Style::column().backdrop_hue_rotate(90.0).backdrop_hue_rotate, 90.0);";
        pub fn backdrop_hue_rotate(mut self, degrees: f32) -> Style {
            self.backdrop_hue_rotate = degrees;
            self
        }
    }

    style_set! {
        "Sets the stacking order within the same layer (`z-*`)."; "assert_eq!(Style::column().z(10).z_index, 10);";
        pub fn z(mut self, index: i32) -> Style {
            self.z_index = index;
            self
        }
    }

    style_set! {
        "Clips horizontal overflow (`overflow-x-hidden`)."; "assert!(Style::column().overflow_x_hidden().clip_x);";
        pub fn overflow_x_hidden(mut self) -> Style {
            self.clip_x = true;
            self
        }
    }

    style_set! {
        "Clips vertical overflow (`overflow-y-hidden`)."; "assert!(Style::column().overflow_y_hidden().clip_y);";
        pub fn overflow_y_hidden(mut self) -> Style {
            self.clip_y = true;
            self
        }
    }

    style_set! {
        "Disables pointer events for this node and its descendants (`pointer-events-none`)."; "assert!(!Style::column().pointer_events_none().pointer_events);";
        pub fn pointer_events_none(mut self) -> Style {
            self.pointer_events = false;
            self
        }
    }

    style_set! {
        "Re-enables pointer events for this node (`pointer-events-auto`)."; "assert!(Style::column().pointer_events_none().pointer_events_auto().pointer_events);";
        pub fn pointer_events_auto(mut self) -> Style {
            self.pointer_events = true;
            self
        }
    }

    style_set! {
        "Sets the pointer cursor shown when hovering this container (`cursor-*`)."; "use guirs::CursorIcon;\nassert_eq!(Style::column().cursor(CursorIcon::Pointer).cursor, Some(CursorIcon::Pointer));";
        pub fn cursor(mut self, icon: crate::input::CursorIcon) -> Style {
            self.cursor = Some(icon);
            self
        }
    }

    style_set! {
        "Centers children along both axes (`place-items-center`)."; "let s = Style::column().place_items_center();\nassert_eq!((s.main, s.cross), (guirs::Align::Center, guirs::Align::Center));";
        pub fn place_items_center(mut self) -> Style {
            self.main = Align::Center;
            self.cross = Align::Center;
            self
        }
    }

    style_set! {
        "Aligns children to the start along both axes (`place-items-start`)."; "let s = Style::column().place_items_start();\nassert_eq!((s.main, s.cross), (guirs::Align::Start, guirs::Align::Start));";
        pub fn place_items_start(mut self) -> Style {
            self.main = Align::Start;
            self.cross = Align::Start;
            self
        }
    }

    style_set! {
        "Aligns children to the end along both axes (`place-items-end`)."; "let s = Style::column().place_items_end();\nassert_eq!((s.main, s.cross), (guirs::Align::End, guirs::Align::End));";
        pub fn place_items_end(mut self) -> Style {
            self.main = Align::End;
            self.cross = Align::End;
            self
        }
    }

    style_set! {
        "Stretches children across the cross axis (`place-items-stretch`)."; "let s = Style::column().place_items_stretch();\nassert_eq!(s.cross, guirs::Align::Stretch);";
        pub fn place_items_stretch(mut self) -> Style {
            self.main = Align::Start;
            self.cross = Align::Stretch;
            self
        }
    }

    style_set! {
        "Centers this node along both axes (`place-self-center`)."; "let s = Style::column().place_self_center();\nassert_eq!((s.align_self, s.justify_self), (Some(guirs::Align::Center), Some(guirs::Align::Center)));";
        pub fn place_self_center(mut self) -> Style {
            self.align_self = Some(Align::Center);
            self.justify_self = Some(Align::Center);
            self
        }
    }

    style_set! {
        "Aligns this node to the start along both axes (`place-self-start`)."; "let s = Style::column().place_self_start();\nassert_eq!((s.align_self, s.justify_self), (Some(guirs::Align::Start), Some(guirs::Align::Start)));";
        pub fn place_self_start(mut self) -> Style {
            self.align_self = Some(Align::Start);
            self.justify_self = Some(Align::Start);
            self
        }
    }

    style_set! {
        "Aligns this node to the end along both axes (`place-self-end`)."; "let s = Style::column().place_self_end();\nassert_eq!((s.align_self, s.justify_self), (Some(guirs::Align::End), Some(guirs::Align::End)));";
        pub fn place_self_end(mut self) -> Style {
            self.align_self = Some(Align::End);
            self.justify_self = Some(Align::End);
            self
        }
    }

    style_set! {
        "Stretches this node along both axes (`place-self-stretch`)."; "let s = Style::column().place_self_stretch();\nassert_eq!((s.align_self, s.justify_self), (Some(guirs::Align::Stretch), Some(guirs::Align::Stretch)));";
        pub fn place_self_stretch(mut self) -> Style {
            self.align_self = Some(Align::Stretch);
            self.justify_self = Some(Align::Stretch);
            self
        }
    }

    style_set! {
        "Applies `f` when `condition` is true."; "let selected = true;\nlet style = Style::row().when(selected, |s| s.p(4));\nassert_eq!(style.padding.left, 4.0);";
        pub fn when(self, condition: bool, f: impl FnOnce(Style) -> Style) -> Style {
            if condition { f(self) } else { self }
        }
    }

    style_set! {
        "Applies `f` if there is a value."; "let width: Option<f32> = Some(200.0);\nlet style = Style::column().when_some(width, |s, w| s.w(w));\nassert_eq!(style.width, guirs::Sizing::Fixed(200.0));";
        pub fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Style, T) -> Style) -> Style {
            match value {
                Some(v) => f(self, v),
                None => self,
            }
        }
    }

    /// Whether an outer decoration prevents treating this box as a plain fill.
    pub(crate) fn has_outset(&self) -> bool {
        self.ring.is_some_and(|(w, _)| w > 0.0) || self.visible_shadow().is_some()
    }

    /// Returns the shadow only if it can paint outside the box.
    pub(crate) fn visible_shadow(&self) -> Option<BoxShadow> {
        self.outer_shadow().filter(|s| {
            s.color.a > 0.0 && (s.blur > 0.0 || s.offset != (0.0, 0.0) || s.spread > 0.0)
        })
    }

    /// Keeps transparent ends so they can take part in style transitions.
    pub(crate) fn outer_shadow(&self) -> Option<BoxShadow> {
        let s = self.shadow?;
        let offset = (self.shadow_offset_x, s.offset);
        let spread = self.shadow_spread;
        (s.blur >= 0.0 && [s.blur, offset.0, offset.1, spread].into_iter().all(f32::is_finite))
            .then_some(BoxShadow {
                blur: s.blur,
                offset,
                spread,
                color: s.color,
            })
    }
}

/// Appearance fields an interaction state changes from the base style.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Look {
    background: Option<Option<Color>>,
    gradient: Option<Option<Gradient>>,
    border: Option<Option<(f32, Color)>>,
    border_sides: Option<[Option<(f32, Color)>; 4]>,
    border_style: Option<BorderStyle>,
    radius: Option<Corners>,
    shadow: Option<Option<BoxShadow>>,
    ring: Option<Option<(f32, Color)>>,
    opacity: Option<f32>,
    scale_x: Option<f32>,
    scale_y: Option<f32>,
    rotate: Option<f32>,
    translate: Option<(f32, f32)>,
    skew: Option<(f32, f32)>,
    origin: Option<(f32, f32)>,
}

impl Look {
    pub(crate) fn diff(base: &Style, changed: &Style) -> Look {
        let shadow = changed.outer_shadow();
        Look {
            background: (changed.background != base.background).then_some(changed.background),
            gradient: (changed.gradient != base.gradient).then_some(changed.gradient),
            border: (changed.border != base.border).then_some(changed.border),
            border_sides: (changed.border_sides != base.border_sides)
                .then_some(changed.border_sides),
            border_style: (changed.border_style != base.border_style)
                .then_some(changed.border_style),
            radius: (changed.radius != base.radius).then_some(changed.radius),
            shadow: (shadow != base.outer_shadow()).then_some(shadow),
            ring: (changed.ring != base.ring).then_some(changed.ring),
            opacity: (changed.opacity != base.opacity).then_some(changed.opacity),
            scale_x: (changed.scale_x != base.scale_x).then_some(changed.scale_x),
            scale_y: (changed.scale_y != base.scale_y).then_some(changed.scale_y),
            rotate: (changed.rotate != base.rotate).then_some(changed.rotate),
            translate: (changed.translate != base.translate).then_some(changed.translate),
            skew: (changed.skew != base.skew).then_some(changed.skew),
            origin: (changed.origin != base.origin).then_some(changed.origin),
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        *self == Look::default()
    }

    /// Blends from `base` to this look at `t` (0–1).
    pub(crate) fn blend(&self, base: Style, t: f32) -> Style {
        if t <= 0.0 {
            return base;
        }
        let mut style = base;
        if let Some(to) = self.background {
            style.background = blend_color(base.background, to, t);
        }
        if let Some(to) = self.gradient {
            style.gradient = blend_gradient(base.gradient, to, t);
        }
        if let Some(to) = self.border {
            style.border = blend_line(base.border, to, t);
        }
        if let Some(to) = self.border_sides {
            style.border_sides =
                std::array::from_fn(|i| blend_line(base.border_sides[i], to[i], t));
        }
        if let Some(to) = self.border_style.filter(|_| t >= 0.5) {
            style.border_style = to;
        }
        if let Some(to) = self.radius {
            let from = base.radius.to_array();
            let to = to.to_array();
            style.radius = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t).into();
        }
        if let Some(to) = self.shadow {
            if let Some(shadow) = blend_shadow(base.outer_shadow(), to, t) {
                style = style.box_shadow(shadow);
            } else {
                style.shadow = None;
            }
        }
        if let Some(to) = self.ring {
            style.ring = blend_line(base.ring, to, t);
        }
        if let Some(to) = self.opacity {
            style.opacity = base.opacity + (to - base.opacity) * t;
        }
        if let Some(to) = self.scale_x {
            style.scale_x = base.scale_x + (to - base.scale_x) * t;
        }
        if let Some(to) = self.scale_y {
            style.scale_y = base.scale_y + (to - base.scale_y) * t;
        }
        if let Some(to) = self.rotate {
            style.rotate = base.rotate + (to - base.rotate) * t;
        }
        if let Some(to) = self.translate {
            style.translate = (
                base.translate.0 + (to.0 - base.translate.0) * t,
                base.translate.1 + (to.1 - base.translate.1) * t,
            );
        }
        if let Some(to) = self.skew {
            style.skew = (
                base.skew.0 + (to.0 - base.skew.0) * t,
                base.skew.1 + (to.1 - base.skew.1) * t,
            );
        }
        if let Some(to) = self.origin {
            style.origin = (
                base.origin.0 + (to.0 - base.origin.0) * t,
                base.origin.1 + (to.1 - base.origin.1) * t,
            );
        }
        style
    }
}

/// Width of the focus ring, in logical pixels.
pub(crate) const FOCUS_RING: f32 = 3.0;

/// Horizontal padding of a row, in logical pixels.
pub(crate) const ITEM_PADDING: f32 = 8.0;

impl Style {
    fenced! {
        "Adds the theme's focus ring at strength `t` from 0 to 1, as every focusable widget shows\nit. The ring follows the corner radius, and goes inside the box where the window's edge or\na scroll area's would cut it, as around a window button in a corner. Give it the strength\nfrom [`Response::focus_ring`](crate::Response::focus_ring), which fades in."; "use guirs::{Style, Theme};\n\nlet theme = Theme::light();\nlet style = Style::row().rounded(theme.radius).focus_ring(&theme, 1.0);\nassert!(style.ring.is_some());\nassert!(Style::row().focus_ring(&theme, 0.0).ring.is_none());";
        pub fn focus_ring(self, theme: &Theme, t: f32) -> Style {
            if t <= 0.0 {
                return self;
            }
            self.ring(FOCUS_RING, theme.ring.alpha(theme.ring.a * t))
        }
    }

    /// The border and focus ring of a control that takes a value: the border strengthens under
    /// the pointer (`hover`) and turns to the accent with focus (`focus`), the ring shows at
    /// strength `ring`, and both are in the danger color when the value is `invalid`.
    pub(crate) fn field_frame(
        self,
        theme: &Theme,
        (hover, focus, ring): (f32, f32, f32),
        invalid: bool,
    ) -> Style {
        if !invalid {
            let border = theme.border.mix(theme.border_strong, hover).mix(theme.accent, focus);
            return self.border(1, border).focus_ring(theme, ring);
        }
        let style = self.border(1, theme.danger);
        match ring > 0.0 {
            true => style.ring(FOCUS_RING, theme.danger.alpha(theme.ring.a * ring)),
            false => style,
        }
    }

    fenced! {
        "A row as in a menu, list, tree, sidebar or accordion: the theme's row height, which grows\nwith larger text, a small radius, and the muted fill at strength `lit` from 0 to 1, as\nunder the pointer."; "use guirs::{Style, Theme};\n\nlet theme = Theme::light();\nlet hovered = Style::item(&theme, 1.0);\nassert_eq!(hovered.min_height, theme.row_height);";
        pub fn item(theme: &Theme, lit: f32) -> Style {
            Style::row()
                .w_fill()
                .min_h(theme.taller(theme.row_height))
                .gap(8)
                .px(ITEM_PADDING)
                .rounded(theme.radius_sm)
                .bg(theme.muted.alpha(lit))
        }
    }

    fenced! {
        "Fades the subtree when `disabled`, as every disabled widget looks."; "use guirs::{Style, Theme};\n\nlet theme = Theme::light();\nassert_eq!(Style::row().dimmed(&theme, true).opacity, theme.disabled_opacity);";
        pub fn dimmed(self, theme: &Theme, disabled: bool) -> Style {
            match disabled {
                true => self.opacity(theme.disabled_opacity),
                false => self,
            }
        }
    }
}

/// A missing color is the other one, fully transparent.
fn blend_color(from: Option<Color>, to: Option<Color>, t: f32) -> Option<Color> {
    match (from, to) {
        (None, None) => None,
        (Some(a), Some(b)) => Some(a.mix(b, t)),
        (None, Some(b)) => Some(b.alpha(b.a * t)),
        (Some(a), None) => Some(a.alpha(a.a * (1.0 - t))),
    }
}

fn blend_line(
    from: Option<(f32, Color)>,
    to: Option<(f32, Color)>,
    t: f32,
) -> Option<(f32, Color)> {
    let (a, _) = from.or(to)?;
    let b = to.map_or(a, |(w, _)| w);
    let color = blend_color(from.map(|(_, c)| c), to.map(|(_, c)| c), t)?;
    Some((a + (b - a) * t, color))
}

/// A missing end takes the other's layout with transparent colors. Ends of different shapes
/// switch halfway, and the end is reached exactly.
fn blend_gradient(from: Option<Gradient>, to: Option<Gradient>, t: f32) -> Option<Gradient> {
    if t >= 1.0 {
        return to;
    }
    let clear = |mut g: Gradient| {
        g.colors = g.colors.map(|c| c & 0xff_ffff);
        g
    };
    let (a, b) = match (from, to) {
        (None, None) => return None,
        (Some(a), Some(b)) => (a, b),
        (None, Some(b)) => (clear(b), b),
        (Some(a), None) => (a, clear(a)),
    };
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    let shape = match (a.shape, b.shape) {
        (GradientShape::Linear(x), GradientShape::Linear(y)) => GradientShape::Linear(lerp(x, y)),
        (GradientShape::Radial, GradientShape::Radial) => GradientShape::Radial,
        _ => return Some(if t < 0.5 { a } else { b }),
    };
    let (a, b) = (a.with_middle(), b.with_middle());
    let mut blended = a;
    blended.shape = shape;
    for i in 0..3 {
        blended.colors[i] = pack(unpack(a.colors[i]).mix(unpack(b.colors[i]), t));
        blended.at[i] = lerp(a.at[i] as f32, b.at[i] as f32).round() as u16;
    }
    Some(blended)
}

/// A missing end takes the other's geometry with a transparent color.
fn blend_shadow(from: Option<BoxShadow>, to: Option<BoxShadow>, t: f32) -> Option<BoxShadow> {
    if t >= 1.0 {
        return to;
    }
    let (a, b) = match (from, to) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            let mut shadow = from.or(to)?;
            shadow.color.a *= if from.is_some() { 1.0 - t } else { t };
            return Some(shadow);
        }
    };
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    Some(BoxShadow {
        blur: lerp(a.blur, b.blur),
        offset: (lerp(a.offset.0, b.offset.0), lerp(a.offset.1, b.offset.1)),
        spread: lerp(a.spread, b.spread),
        color: a.color.mix(b.color, t),
    })
}
