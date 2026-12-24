//! Breadcrumb: the path to the current page, whose parts lead back up it.

use std::fmt::{self, Debug, Display, Formatter};
use std::ops::Range;

use guirs_render::Color;

use super::{
    Element, Focus, IconName, IconSource, Kind, Register, Response, Size, Spec, Ui, Widget,
};
use crate::element::Content;
use crate::style::Style;
use crate::theme::Theme;

/// The space either side of a part's text, as a link button has.
const PAD: f32 = 2.0;

documented! {
    "A breadcrumb, declared with [`Ui::breadcrumb`]."; "ui.breadcrumb().children(|path| {\n    path.item(\"Home\");\n    path.item(\"Settings\");\n    path.current(\"Appearance\");\n});";
    #[must_use = "a breadcrumb is declared by `children`"]
    pub struct Breadcrumb<'u, 'a> {
        ui: &'u mut Ui<'a>,
    }
}

/// Declares the parts of a [`Breadcrumb`], passed to the closure of [`Breadcrumb::children`].
pub struct BreadcrumbUi<'u, 'a> {
    ui: &'u mut Ui<'a>,
    started: bool,
}

/// One part of a breadcrumb, declared with [`BreadcrumbUi::item`] or [`BreadcrumbUi::current`]
/// and set up through [`Element`].
#[derive(Debug)]
pub struct BreadcrumbItem {
    text: Range<u32>,
    icon: Option<IconSource>,
    current: bool,
    /// Whether a part comes before it, which a divider then separates.
    divided: bool,
}

impl Debug for Breadcrumb<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("Breadcrumb").finish_non_exhaustive()
    }
}

impl Debug for BreadcrumbUi<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("BreadcrumbUi").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    documented! {
        "The path to the page shown, as a row of parts divided by chevrons: each [`item`] is a\nlink back up the path and the [`current`] one, last, is the page itself. Screen readers\nread it as a navigation landmark named \"Breadcrumb\" (translated by the\n[locale](crate::Locale)), and the current part as the current page.\n\nA path too long for its place wraps onto another line.\n\n[`item`]: BreadcrumbUi::item\n[`current`]: BreadcrumbUi::current"; "# let mut folder = vec![\"Home\", \"Projects\", \"GUIRS\"];"; "ui.breadcrumb().children(|path| {\n    let last = folder.len() - 1;\n    let mut up = None;\n    for (i, name) in folder.iter().enumerate() {\n        if i == last {\n            path.current(name);\n        } else if path.item(name).clicked() {\n            up = Some(i);\n        }\n    }\n    if let Some(i) = up {\n        folder.truncate(i + 1);\n    }\n});";
        pub fn breadcrumb(&mut self) -> Breadcrumb<'_, 'a> {
            Breadcrumb { ui: self }
        }
    }
}

impl<'a> Breadcrumb<'_, 'a> {
    documented! {
        "Declares the parts with `f`, returning what it returns."; "let home = ui.breadcrumb().children(|path| {\n    let home = path.item(\"Home\").clicked();\n    path.current(\"Inbox\");\n    home\n});\nif home {\n    // Go to the home page.\n}";
        pub fn children<R>(self, f: impl FnOnce(&mut BreadcrumbUi<'_, 'a>) -> R) -> R {
            let ui = self.ui;
            let t = ui.ctx.theme;
            let name = ui.ctx.locale.breadcrumb;
            let label = ui.push_text(name);
            let id = ui.next_id(Kind::Container);
            let style = Style::row().flex_wrap().items_center().gap(t.spacing * 0.5);
            let node = ui.open(style, Content::Box);
            let result = ui.nested(id, |ui| f(&mut BreadcrumbUi { ui, started: false }));
            ui.ctx.tree.close();
            ui.describe(id, node, accesskit::Role::Navigation).label = label;
            result
        }
    }
}

impl<'a> BreadcrumbUi<'_, 'a> {
    documented! {
        "A part that leads back up the path: a link, muted until the pointer is over it, that\nreports [`clicked`](Element::clicked) for a click, or Space or Enter while focused."; "ui.breadcrumb().children(|path| {\n    if path.item(\"Home\").clicked() {\n        // Go to the home page.\n    }\n    path.current(\"Inbox\");\n});";
        pub fn item(&mut self, text: impl Display) -> Element<'_, 'a, BreadcrumbItem> {
            self.part(text, false)
        }
    }

    documented! {
        "The page the path leads to: plain text, not a link, that screen readers read as the\ncurrent page. It comes last."; "ui.breadcrumb().children(|path| {\n    path.item(\"Home\");\n    path.current(\"Inbox\");\n});";
        pub fn current(&mut self, text: impl Display) -> Element<'_, 'a, BreadcrumbItem> {
            self.part(text, true)
        }
    }

    fn part(&mut self, text: impl Display, current: bool) -> Element<'_, 'a, BreadcrumbItem> {
        let text = self.ui.push_text(text);
        let divided = std::mem::replace(&mut self.started, true);
        let part = BreadcrumbItem {
            text,
            icon: None,
            current,
            divided,
        };
        Element::new(&mut *self.ui, part)
    }
}

impl Element<'_, '_, BreadcrumbItem> {
    self_method! { (self); doc "An icon before the text, such as a house for the first part."; setup ""; ex "ui.breadcrumb().children(|path| {\n    path.item(\"Home\").icon(IconName::Home);\n    path.current(\"Inbox\");\n});";
        icon(icon: impl Into<IconSource>) {
            self.with(|i| i.icon = Some(icon.into()))
        }
    }
}

impl Widget for BreadcrumbItem {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let BreadcrumbItem {
            text,
            icon,
            current,
            divided,
        } = self;
        let t = ui.ctx.theme;
        let height = Size::Small.height(&t);
        if divided {
            ui.icon_leaf(IconName::ChevronRight, t.font_size_sm, t.muted_foreground);
        }
        let base = part(&t, height).rounded(t.radius_sm).dimmed(&t, ui.disabled);
        if current {
            // The page you are on: named, not pressed, and no Tab stop of its own.
            let spec = Spec::default().focus(Focus::None).register(Register::None);
            let c = ui.chrome_with(spec, Kind::Button, accesskit::Role::Label, base);
            ui.icon_and_text(icon.as_ref(), text.clone(), t.foreground);
            return ui.end(c, |a| {
                a.label = text;
                a.current = Some(accesskit::AriaCurrent::Page);
            });
        }
        let mut c = ui.chrome(Kind::Button, accesskit::Role::Link, base);
        if c.activated {
            c.response.activate();
        }
        let hovered = c.response.hovered;
        let hover = ui.anim(&mut c, f32::from(hovered));
        let color = t.muted_foreground.mix(t.foreground, hover);
        ui.restyle(&c, base.focus_ring(&t, c.ring));
        ui.icon_and_text(icon.as_ref(), text.clone(), color);
        ui.end(c, |a| a.label = text)
    }
}

/// The box of a part: a row as tall as a small control, with the icon and the text apart.
fn part(t: &Theme, height: f32) -> Style {
    Style::row().h(height).px(PAD).gap(t.spacing * 0.75)
}

impl Ui<'_> {
    /// The icon, if any, and the text of a part, in `color`.
    fn icon_and_text(&mut self, icon: Option<&IconSource>, text: Range<u32>, color: Color) {
        let size = self.ctx.theme.font_size_sm;
        if let Some(icon) = icon {
            self.icon_slot(icon, size + 2.0, color);
        }
        self.text_leaf_range(text, size, color, false);
    }
}
