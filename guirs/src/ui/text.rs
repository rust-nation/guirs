use std::fmt::Display;

use accesskit::Role;
use guirs_render::{Color, Font, FontKind, FontWeight};

use super::{Element, Kind, Response, TextSpec, Ui, Widget};
use crate::id::Id;
use crate::input::CursorIcon;
use crate::style::{Align, Length, Sizing};

/// The font settings a container gives the text inside, which a text sets over.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct InheritedFont {
    pub(crate) weight: Option<FontWeight>,
    pub(crate) italic: Option<bool>,
    pub(crate) kind: Option<FontKind>,
}

impl InheritedFont {
    /// What `self` sets, and what `outer` sets where it does not.
    pub(crate) fn over(self, outer: InheritedFont) -> InheritedFont {
        InheritedFont {
            weight: self.weight.or(outer.weight),
            italic: self.italic.or(outer.italic),
            kind: self.kind.or(outer.kind),
        }
    }
}

/// The lines a text draws over its glyphs: an underline, an overline and a line through.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Decorations {
    pub(crate) underline: bool,
    pub(crate) overline: bool,
    pub(crate) line_through: bool,
    /// `None` takes the text's color.
    pub(crate) color: Option<Color>,
    /// In logical pixels; `None` for the font's own.
    pub(crate) thickness: Option<f32>,
    /// How far the underline sits below the baseline, in logical pixels; `None` for the font's
    /// own.
    pub(crate) underline_offset: Option<f32>,
}

impl Decorations {
    /// Whether any line is set.
    pub(crate) fn any(self) -> bool {
        self.underline || self.overline || self.line_through
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum TextTransform {
    #[default]
    None,
    Uppercase,
    Lowercase,
    Capitalize,
}

documented! {
    "A piece of text, declared with [`Ui::text`], [`Ui::heading`] or [`Ui::title`]."; "let danger = ui.theme().danger;\nui.text(\"Insufficient balance\").font_bold().text_color(danger);\nui.text(\"Order 20261118\").mono().selectable();\nui.text(\"Shortened when it does not fit on one line\").truncate().muted();";
    #[derive(Debug)]
    pub struct Text {
        id: Id,
        spec: TextSpec,
        heading: bool,
        selectable: bool,
        transform: TextTransform,
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A piece of text, wrapping to its container's width in the inherited color and size."; "ui.text(\"Regular text\");\nui.text(\"Secondary note\").muted().text_sm();\nui.text(format_args!(\"{} items\", 12));";
        pub fn text(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
            let line_height = self.line_height;
            self.widget_text(text).with(|t| t.spec.line_height = line_height)
        }
    }

    /// Text in a widget's own style: without the line height of the containers around it.
    pub(crate) fn widget_text(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
        let text = self.push_text(text);
        self.text_from(text)
    }

    pub(crate) fn text_from(&mut self, text: std::ops::Range<u32>) -> Element<'_, 'a, Text> {
        let id = self.next_id(Kind::Text);
        let theme = &self.ctx.theme;
        let mut font = Font::ui(self.text_size.unwrap_or(theme.font_size));
        font.tabular_nums = self.tabular_nums;
        let inherited = self.font;
        font.weight = inherited.weight.unwrap_or(font.weight);
        font.italic = inherited.italic.unwrap_or(false);
        font.kind = inherited.kind.unwrap_or(font.kind);
        let spec = TextSpec {
            text,
            font,
            color: self.text_color.unwrap_or(theme.foreground),
            wrap: !self.single_line,
            line_clamp: None,
            shrink: true,
            line_height: None,
            align: Align::Start,
            width: Sizing::Fit,
            decorations: Decorations::default(),
        };
        let text = Text {
            id,
            spec,
            heading: false,
            selectable: false,
            transform: TextTransform::None,
        };
        Element::new(self, text)
    }

    documented! {
        "A bold heading in the theme's heading size."; "ui.heading(\"Account\");\nui.text(\"Manage sign-in methods and passwords.\");";
        pub fn heading(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
            let text = self.push_text(text);
            self.heading_from(text)
        }
    }

    pub(crate) fn heading_from(&mut self, text: std::ops::Range<u32>) -> Element<'_, 'a, Text> {
        let size = self.ctx.theme.font_size_heading;
        self.bold_heading(text, size)
    }

    fn bold_heading(&mut self, text: std::ops::Range<u32>, size: f32) -> Element<'_, 'a, Text> {
        let color = self.ctx.theme.foreground;
        self.text_from(text)
            .text_px(size)
            .text_color(color)
            .font(FontKind::Ui)
            .not_italic()
            .font_bold()
            .with(|t| t.heading = true)
    }

    documented! {
        "A bold title in the theme's title size."; "ui.title(\"Settings\");";
        pub fn title(&mut self, text: impl Display) -> Element<'_, 'a, Text> {
            let text = self.push_text(text);
            let size = self.ctx.theme.font_size_title;
            self.bold_heading(text, size)
        }
    }
}

impl Element<'_, '_, Text> {
    self_method! { (self); doc "The font size in logical pixels, at a text scale of 1: it grows with the window's text\nsize as the theme's sizes do ([`Theme::text_size`](crate::Theme::text_size))."; ex "ui.text(\"Large text\").text_size(20);";
        text_size(size: impl Length) {
            let size = self.ui.ctx.theme.text_size(size);
            self.text_px(size)
        }
    }

    /// The font size, already at the window's text size, such as a theme's.
    pub(crate) fn text_px(self, size: f32) -> Self {
        self.with(|t| t.spec.font.size = size)
    }

    self_method! { (self); doc "The theme's small font size."; ex "ui.text(\"PNG and JPG only\").text_sm().muted();";
        text_sm() {
            let small = self.ui.ctx.theme.font_size_sm;
            self.text_px(small)
        }
    }

    self_method! { (self); doc "Extra-small text (12 logical pixels)."; ex "ui.text(\"Caption\").text_xs();";
        text_xs() {
            self.text_px(12.0)
        }
    }

    self_method! { (self); doc "The theme's base font size."; ex "ui.text(\"Body\").text_base();";
        text_base() {
            let base = self.ui.ctx.theme.font_size;
            self.text_px(base)
        }
    }

    self_method! { (self); doc "Large text (18 logical pixels)."; ex "ui.text(\"Subheading\").text_lg();";
        text_lg() {
            self.text_px(18.0)
        }
    }

    self_method! { (self); doc "Extra-large text (20 logical pixels)."; ex "ui.text(\"Section\").text_xl();";
        text_xl() {
            self.text_px(20.0)
        }
    }

    self_method! { (self); doc "Double extra-large text (24 logical pixels)."; ex "ui.text(\"Heading\").text_2xl();";
        text_2xl() {
            self.text_px(24.0)
        }
    }

    self_method! { (self); doc "Converts the text to uppercase (`uppercase`)."; ex "ui.text(\"status\").uppercase();";
        uppercase() {
            self.with(|t| t.transform = TextTransform::Uppercase)
        }
    }

    self_method! { (self); doc "Converts the text to lowercase (`lowercase`)."; ex "ui.text(\"STATUS\").lowercase();";
        lowercase() {
            self.with(|t| t.transform = TextTransform::Lowercase)
        }
    }

    self_method! { (self); doc "Capitalizes the first letter of each word (`capitalize`)."; ex "ui.text(\"hello world\").capitalize();";
        capitalize() {
            self.with(|t| t.transform = TextTransform::Capitalize)
        }
    }

    self_method! { (self); doc "The height of each line in logical pixels, with the glyphs centered in it. One line is\nthis tall, and wrapped text this many times its number of lines.\n\nWithout it, a line is as tall as the font and wrapped lines leave room between them."; ex "ui.text(\"A paragraph whose lines are 20 pixels apart.\").line_height(20);";
        line_height(height: impl Length) {
            let height = height.px() * self.ui.ctx.theme.text_scale;
            self.with(|t| t.spec.line_height = Some(height))
        }
    }

    self_method! { (self); doc "Sets extra spacing between text units in logical pixels at a text scale of 1.\nPositive values open up the text. Negative values tighten it, limited to half the narrower\nunit's advance at each gap. Spacing follows the window's text scale. It is not added at\neither end of a line, and connected letters stay joined."; ex "ui.heading(\"PROJECT STATUS\").letter_spacing(1);";
        letter_spacing(spacing: impl Length) {
            let spacing = spacing.px() * self.ui.ctx.theme.text_scale;
            self.with(|text| text.spec.font = text.spec.font.letter_spacing(spacing))
        }
    }

    self_method! { (self); doc "Tight letter spacing (`tracking-tight`)."; ex "ui.heading(\"Title\").tracking_tight();";
        tracking_tight() {
            self.letter_spacing(-0.4)
        }
    }

    self_method! { (self); doc "Normal letter spacing (`tracking-normal`)."; ex "ui.text(\"Body\").tracking_normal();";
        tracking_normal() {
            self.letter_spacing(0.0)
        }
    }

    self_method! { (self); doc "Wide letter spacing (`tracking-wide`)."; ex "ui.text(\"STATUS\").tracking_wide();";
        tracking_wide() {
            self.letter_spacing(0.4)
        }
    }

    self_method! { (self); doc "Wider letter spacing (`tracking-wider`)."; ex "ui.text(\"LABEL\").tracking_wider();";
        tracking_wider() {
            self.letter_spacing(0.8)
        }
    }

    self_method! { (self); doc "Widest letter spacing (`tracking-widest`)."; ex "ui.text(\"CODE\").tracking_widest();";
        tracking_widest() {
            self.letter_spacing(1.6)
        }
    }

    self_method! { (self); doc "Line height equal to the font size (`leading-none`)."; ex "ui.text(\"Compact\").leading_none();";
        leading_none() {
            self.with(|t| t.spec.line_height = Some(t.spec.font.size))
        }
    }

    self_method! { (self); doc "Tight line height (1.25× font size, `leading-tight`)."; ex "ui.text(\"Heading\").leading_tight();";
        leading_tight() {
            self.with(|t| t.spec.line_height = Some(t.spec.font.size * 1.25))
        }
    }

    self_method! { (self); doc "Normal line height (1.5× font size, `leading-normal`)."; ex "ui.text(\"Paragraph\").leading_normal();";
        leading_normal() {
            self.with(|t| t.spec.line_height = Some(t.spec.font.size * 1.5))
        }
    }

    self_method! { (self); doc "Relaxed line height (1.625× font size, `leading-relaxed`)."; ex "ui.text(\"Article\").leading_relaxed();";
        leading_relaxed() {
            self.with(|t| t.spec.line_height = Some(t.spec.font.size * 1.625))
        }
    }

    self_method! { (self); doc "The text color."; ex "let danger = ui.theme().danger;\nui.text(\"Incorrect password\").text_color(danger);";
        text_color(color: Color) {
            self.with(|t| t.spec.color = color)
        }
    }

    self_method! { (self); doc "The secondary text color ([`Theme::muted_foreground`](crate::Theme::muted_foreground))."; ex "ui.text(\"Last synced 5 minutes ago\").muted();";
        muted() {
            let muted = self.ui.ctx.theme.muted_foreground;
            self.text_color(muted)
        }
    }

    self_method! { (self); doc "An underline under the text."; ex "ui.text(\"Deleted forever\").underline();";
        underline() {
            self.with(|t| t.spec.decorations.underline = true)
        }
    }

    self_method! { (self); doc "No underline: undoes [`underline`](Self::underline)."; ex "ui.text(\"Plain\").no_underline();";
        no_underline() {
            self.with(|t| t.spec.decorations.underline = false)
        }
    }

    self_method! { (self); doc "A line over the top of the text."; ex "ui.text(\"Heading\").overline();";
        overline() {
            self.with(|t| t.spec.decorations.overline = true)
        }
    }

    self_method! { (self); doc "A line through the middle of the text."; ex "ui.text(\"Done\").line_through();";
        line_through() {
            self.with(|t| t.spec.decorations.line_through = true)
        }
    }

    self_method! { (self); doc "The color of the underline, the overline and the line through. Without it, they take\nthe text's color."; ex "let danger = ui.theme().danger;\nui.text(\"Out of stock\").line_through().decoration_color(danger);";
        decoration_color(color: Color) {
            self.with(|t| t.spec.decorations.color = Some(color))
        }
    }

    self_method! { (self); doc "The thickness of the text decorations in logical pixels, at a text scale of 1. Without\nit, the font size decides."; ex "ui.text(\"Struck out\").line_through().decoration_thickness(2);";
        decoration_thickness(thickness: impl Length) {
            let thickness = thickness.px() * self.ui.ctx.theme.text_scale;
            self.with(|t| t.spec.decorations.thickness = Some(thickness))
        }
    }

    self_method! { (self); doc "How far the underline sits below the baseline, in logical pixels at a text scale of 1.\nWithout it, the font decides."; ex "ui.text(\"Far under\").underline().underline_offset(4);";
        underline_offset(offset: impl Length) {
            let offset = offset.px() * self.ui.ctx.theme.text_scale;
            self.with(|t| t.spec.decorations.underline_offset = Some(offset))
        }
    }

    self_method! { (self); doc "The weight of the strokes, from the font's own weights; a font without a heavier one gets\nwider strokes.\n\nWeights are distances from the regular weight of the app's fonts, which is\n[`FontWeight::NORMAL`] unless [`Options::fonts`](crate::Options::fonts) sets another."; setup ""; ex "ui.text(\"Total\").font_weight(FontWeight::MEDIUM);\nui.text(\"Total\").font_weight(FontWeight(650));";
        font_weight(weight: FontWeight) {
            self.with(|t| t.spec.font.weight = weight)
        }
    }

    self_method! { (self); doc "Weight 100 ([`FontWeight::THIN`])."; ex "ui.text(\"Hairline\").font_thin();";
        font_thin() {
            self.font_weight(FontWeight::THIN)
        }
    }

    self_method! { (self); doc "Weight 200 ([`FontWeight::EXTRA_LIGHT`])."; ex "ui.text(\"Extra light\").font_extralight();";
        font_extralight() {
            self.font_weight(FontWeight::EXTRA_LIGHT)
        }
    }

    self_method! { (self); doc "Weight 300 ([`FontWeight::LIGHT`])."; ex "ui.text(\"Light\").font_light();";
        font_light() {
            self.font_weight(FontWeight::LIGHT)
        }
    }

    self_method! { (self); doc "Weight 400 ([`FontWeight::NORMAL`]). Text is regular unless told otherwise; this undoes a\nheavier weight."; ex "ui.text(\"Regular\").font_normal();";
        font_normal() {
            self.font_weight(FontWeight::NORMAL)
        }
    }

    self_method! { (self); doc "Weight 500 ([`FontWeight::MEDIUM`])."; ex "ui.text(\"Medium\").font_medium();";
        font_medium() {
            self.font_weight(FontWeight::MEDIUM)
        }
    }

    self_method! { (self); doc "Weight 600 ([`FontWeight::SEMIBOLD`])."; ex "ui.text(\"Semibold\").font_semibold();";
        font_semibold() {
            self.font_weight(FontWeight::SEMIBOLD)
        }
    }

    self_method! { (self); doc "Weight 700 ([`FontWeight::BOLD`])."; ex "ui.text(\"Bold\").font_bold();";
        font_bold() {
            self.font_weight(FontWeight::BOLD)
        }
    }

    self_method! { (self); doc "Weight 800 ([`FontWeight::EXTRA_BOLD`])."; ex "ui.text(\"Extra bold\").font_extrabold();";
        font_extrabold() {
            self.font_weight(FontWeight::EXTRA_BOLD)
        }
    }

    self_method! { (self); doc "Weight 900 ([`FontWeight::BLACK`])."; ex "ui.text(\"Black\").font_black();";
        font_black() {
            self.font_weight(FontWeight::BLACK)
        }
    }

    self_method! { (self); doc "Italic."; ex "ui.text(\"Italic\").italic();";
        italic() {
            self.with(|t| t.spec.font.italic = true)
        }
    }

    self_method! { (self); doc "Upright, in place of the italic a container around gives."; ex "ui.column().italic().children(|ui| {\n    ui.text(\"A quotation\");\n    ui.text(\"Its source\").not_italic();\n});";
        not_italic() {
            self.with(|t| t.spec.font.italic = false)
        }
    }

    self_method! { (self); doc "Monospaced font; short for `.font(FontKind::Mono)`."; ex "ui.text(\"let x = 42;\").mono();";
        mono() {
            self.font(FontKind::Mono)
        }
    }

    self_method! { (self); doc "The font to draw with: a built-in kind, or a stack registered with\n[`Options::fonts`](crate::Options::fonts)."; setup ""; ex "ui.text(\"∑ aᵢ ≤ ∫ f(x) dx\").font(FontKind::Math);";
        font(font: FontKind) {
            self.with(|t| t.spec.font.kind = font)
        }
    }

    self_method! { (self); doc "Whether digits have one width, so that numbers line up in columns and keep their place as\nthey change, as in a timer or a table. Fonts without tabular figures keep their digits.\n`false` keeps the font's own digits, also where a container around it gives them one\nwidth."; setup "# let seconds = 125;"; ex "ui.text(format_args!(\"{}:{:02}\", seconds / 60, seconds % 60)).tabular_nums(true);";
        tabular_nums(tabular: bool) {
            self.with(|t| t.spec.font.tabular_nums = tabular)
        }
    }

    self_method! { (self); doc "The horizontal alignment of each line: start (default), center or end.\n\nIt matters only when the widget is wider than its text."; setup ""; ex "ui.column().w(240).children(|ui| {\n    ui.text(\"A long paragraph, centered line by line\").text_align(Align::Center);\n});";
        text_align(align: Align) {
            self.with(|t| t.spec.align = align)
        }
    }

    self_method! { (self); doc "Aligns each line to the start (left in left-to-right text)."; ex "ui.text(\"Left\").text_left();";
        text_left() {
            self.text_align(Align::Start)
        }
    }

    self_method! { (self); doc "Centers each line horizontally."; ex "ui.text(\"Centered\").text_center();";
        text_center() {
            self.text_align(Align::Center)
        }
    }

    self_method! { (self); doc "Aligns each line to the end (right in left-to-right text)."; ex "ui.text(\"Right\").text_right();";
        text_right() {
            self.text_align(Align::End)
        }
    }

    self_method! { (self); doc "Lets the user select and copy the text.\n\nDragging selects, a double click selects a word and a triple click everything. A right click\nopens a menu with copy and select all, unless the app gives the text a\n[context menu](Ui::context_menu) of its own."; ex "ui.text(\"Order 20261118-0042\").selectable();";
        selectable() {
            self.with(|t| t.selectable = true)
        }
    }

    self_method! { (self); doc "One line, shortened with an ellipsis when it does not fit."; ex "ui.row().w(120).children(|ui| {\n    ui.text(\"Ends with an ellipsis when it does not fit\").truncate();\n});";
        truncate() {
            self.with(|t| t.spec.wrap = false)
        }
    }

    self_method! { (self); doc "Wraps to at most `lines` lines, the last ending with an ellipsis when the text goes on. The\ntext still narrows only to its longest word; for one line that may shrink to its ellipsis,\nuse [`truncate`](Self::truncate)."; ex "ui.column().w(200).children(|ui| {\n    let body = \"The build finished in 4 minutes. Two tests were skipped, and the report \\\n        is ready to download from the artifacts page.\";\n    ui.text(body).line_clamp(2);\n});";
        line_clamp(lines: u32) {
            self.with(|t| (t.spec.wrap, t.spec.line_clamp) = (true, Some(lines.max(1))))
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; ex "ui.text(\"Name\").w(80);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|t| t.spec.width = width)
        }
    }

    self_method! { (self); doc "Takes the remaining width."; ex "ui.row().w_fill().gap(8).children(|ui| {\n    ui.text(\"/Users/me/Documents/Projects\").truncate().w_fill();\n    ui.button(\"Open\");\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }

    pub(super) fn node(self) -> u32 {
        let node = self.ui.ctx.tree.nodes.len() as u32;
        self.response();
        node
    }
}

impl Widget for Text {
    fn show(mut self, ui: &mut Ui<'_>) -> Response {
        let text = match self.transform {
            TextTransform::None => self.spec.text.clone(),
            TextTransform::Uppercase => {
                let src = &ui.ctx.strings[self.spec.text.start as usize..self.spec.text.end as usize];
                let out = src.to_uppercase();
                ui.push_text(out)
            }
            TextTransform::Lowercase => {
                let src = &ui.ctx.strings[self.spec.text.start as usize..self.spec.text.end as usize];
                let out = src.to_lowercase();
                ui.push_text(out)
            }
            TextTransform::Capitalize => {
                let src = &ui.ctx.strings[self.spec.text.start as usize..self.spec.text.end as usize];
                let mut out = String::with_capacity(src.len());
                let mut start_word = true;
                for ch in src.chars() {
                    if ch.is_whitespace() {
                        start_word = true;
                        out.push(ch);
                    } else if start_word {
                        for uc in ch.to_uppercase() {
                            out.push(uc);
                        }
                        start_word = false;
                    } else {
                        out.push(ch);
                    }
                }
                ui.push_text(out)
            }
        };
        self.spec.text = text.clone();
        let response = ui.respond(self.id);
        let node = ui.text_node(self.spec);
        if self.selectable {
            let ctx = &mut *ui.ctx;
            ctx.widgets.push((self.id, node));
            ctx.selectables.push((self.id, node));
            if ctx.secondary == Some(self.id) {
                ctx.text_menu = Some(super::TextMenu::label(self.id, ctx.theme));
            }
            if ctx.hot == Some(self.id) || ctx.active == Some(self.id) {
                ctx.cursor = CursorIcon::Text;
            }
        }
        let role = if self.heading {
            Role::Heading
        } else {
            Role::Label
        };
        let access = ui.describe(self.id, node, role);
        if self.heading {
            access.label = text;
        } else {
            access.value = text;
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use guirs_render::Color;

    use super::Decorations;
    use crate::context::Context;
    use crate::element::Content;
    use crate::offscreen::Offscreen;
    use crate::theme::Theme;
    use crate::ui::Ui;

    struct Scene<F: Fn(&mut Ui<'_>)>(F);

    impl<F: Fn(&mut Ui<'_>) + 'static> crate::app::App for Scene<F> {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            (self.0)(ui);
        }
    }

    /// Draws one frame with `draw`, and returns the decorations and color of its text.
    fn text_of(draw: impl Fn(&mut Ui<'_>) + 'static) -> (Decorations, Color) {
        text_in(Theme::light(), draw)
    }

    fn text_in(theme: Theme, draw: impl Fn(&mut Ui<'_>) + 'static) -> (Decorations, Color) {
        let mut target = Offscreen::new(120.0, 40.0, 1.0).unwrap();
        let mut ctx = Context::new(theme);
        // A window scales its theme by the application's `TextScale`; do the same here, for
        // `Context::new` normalizes the theme's own `text_scale` away.
        if theme.text_scale != 1.0 {
            ctx.set_text_scale(crate::app::TextScale::Fixed(theme.text_scale));
        }
        ctx.frame(&mut target, &mut Scene(draw));
        let content = ctx.elements.iter().find(|e| matches!(e, Content::Text { .. })).unwrap();
        match content {
            Content::Text {
                color, decorations, ..
            } => (*decorations, *color),
            _ => unreachable!(),
        }
    }

    #[test]
    fn plain_text_has_no_decorations() {
        let (d, _) = text_of(|ui| {
            ui.text("Plain");
        });
        assert_eq!(d, Decorations::default());
    }

    #[test]
    fn decorations_set_their_kinds_and_no_underline_clears_the_underline() {
        let (d, _) = text_of(|ui| {
            ui.text("Marked").underline().overline().line_through();
        });
        assert!(d.underline && d.overline && d.line_through);

        let (d, _) = text_of(|ui| {
            ui.text("Marked").underline().no_underline();
        });
        assert!(!d.underline && !d.overline && !d.line_through);
    }

    #[test]
    fn decoration_color_thickness_and_offset_reach_the_content() {
        let red = Color::hex(0xdc2626);
        let (d, _) = text_of(move |ui| {
            ui.text("Marked")
                .underline()
                .decoration_color(red)
                .decoration_thickness(2)
                .underline_offset(4);
        });
        assert_eq!(d.color, Some(red));
        assert_eq!(d.thickness, Some(2.0));
        assert_eq!(d.underline_offset, Some(4.0));
    }

    #[test]
    fn decoration_lengths_follow_the_text_scale() {
        let mut theme = Theme::light();
        theme.text_scale = 2.0;
        let (d, _) = text_in(theme, |ui| {
            ui.text("Marked").underline().decoration_thickness(2).underline_offset(4);
        });
        assert_eq!((d.thickness, d.underline_offset), (Some(4.0), Some(8.0)));
    }
}
