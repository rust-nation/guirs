use std::fmt::Display;
use std::ops::Range;

use super::{Element, IconSource, Kind, Response, Ui, Widget};
use crate::element::Content;
use crate::style::Style;

documented! {
    "A sidebar item, declared with [`Ui::sidebar_item`]."; "# let mut page = \"inbox\";"; "ui.sidebar_item(&mut page, \"inbox\", \"Inbox\").icon(IconName::Mail).badge(12);";
    #[derive(Debug)]
    pub struct SidebarItem<'v, V> {
        current: &'v mut V,
        value: V,
        text: Range<u32>,
        icon: Option<IconSource>,
        badge: Range<u32>,
    }
}

impl<'a> Ui<'a> {
    /// A navigation sidebar item, a row as wide as its container.
    ///
    /// A click, or Space or Enter while focused, sets `current` to `value`, highlighting the item.
    /// Assistive technology reads the items as links, the highlighted one as the current page.
    ///
    /// # Examples
    ///
    /// ```
    /// # use guirs::IconName;
    /// #[derive(PartialEq, Clone, Copy)]
    /// enum Page {
    ///     Inbox,
    ///     Archive,
    ///     Settings,
    /// }
    /// # let mut page = Page::Inbox;
    /// # guirs::doctest::show(move |ui| {
    /// ui.row().fill().children(|ui| {
    ///     ui.column().w(200).h_fill().p(8).gap(2).children(|ui| {
    ///         ui.sidebar_label("Mail");
    ///         ui.sidebar_item(&mut page, Page::Inbox, "Inbox").icon(IconName::Mail).badge(3);
    ///         ui.sidebar_item(&mut page, Page::Archive, "Archive").icon(IconName::Folder);
    ///         ui.spacer();
    ///         ui.sidebar_item(&mut page, Page::Settings, "Settings").icon(IconName::Settings);
    ///     });
    ///     match page {
    ///         Page::Inbox => ui.text("Inbox"),
    ///         Page::Archive => ui.text("Archive"),
    ///         Page::Settings => ui.text("Settings"),
    ///     };
    /// });
    /// # });
    /// ```
    pub fn sidebar_item<'u, V: PartialEq>(
        &'u mut self,
        current: &'u mut V,
        value: V,
        text: impl Display,
    ) -> Element<'u, 'a, SidebarItem<'u, V>> {
        let text = self.push_text(text);
        let item = SidebarItem {
            current,
            value,
            text,
            icon: None,
            badge: 0..0,
        };
        Element::new(self, item)
    }

    documented! {
        "A small muted heading above a group of items."; "# let mut page = 0;"; "ui.column().w(200).gap(2).children(|ui| {\n    ui.sidebar_label(\"Library\");\n    ui.sidebar_item(&mut page, 0, \"Albums\");\n    ui.sidebar_item(&mut page, 1, \"Artists\");\n});";
        pub fn sidebar_label(&mut self, text: impl Display) {
            self.open(Style::row().w_fill().px(8).pt(8).pb(4), Content::Box);
            self.widget_text(text).text_sm().muted().font_bold().truncate();
            self.ctx.tree.close();
        }
    }
}

impl<V: PartialEq> Element<'_, '_, SidebarItem<'_, V>> {
    self_method! { (self); doc "An icon before the text."; setup "# let mut page = 0;"; ex "ui.sidebar_item(&mut page, 0, \"Home\").icon(IconName::Home);";
        icon(icon: impl Into<IconSource>) {
            self.with(|i| i.icon = Some(icon.into()))
        }
    }

    mut_method! {
        (mut self); doc "Text at the end of the row, such as an unread count."; setup "# let (mut page, unread) = (0, 24);"; ex "ui.sidebar_item(&mut page, 0, \"Inbox\").badge(unread);";
        badge(text: impl Display) {
            let range = self.ui.push_text(text);
            self.spec().badge = range;
            self
        }
    }
}

impl<V: PartialEq> Widget for SidebarItem<'_, V> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let SidebarItem {
            current,
            value,
            text,
            icon,
            badge,
        } = self;
        let t = ui.ctx.theme;
        let base = Style::item(&t, 0.0).dimmed(&t, ui.disabled);
        let mut c = ui.chrome(Kind::Button, accesskit::Role::Link, base);
        let mut selected = *current == value;
        if (c.response.clicked || c.activated) && !selected {
            *current = value;
            (selected, c.response.changed) = (true, true);
        }
        let on = ui.anim(&mut c, if selected { 1.0 } else { 0.0 });
        let hovered = c.response.hovered;
        let hover = ui.anim(&mut c, if hovered { 1.0 } else { 0.0 });
        let lit = on.max(hover * 0.5);
        let ring = c.ring;
        ui.restyle(&c, Style::item(&t, lit).focus_ring(&t, ring));
        let id = c.id;
        ui.nested(id, |ui| {
            if let Some(icon) = icon {
                let color = t.muted_foreground.mix(t.foreground, on);
                ui.icon_slot(&icon, t.font_size + 2.0, color);
            }
            let label = ui.text_from(text.clone()).text_color(t.foreground);
            label.truncate();
            ui.spacer();
            if !badge.is_empty() {
                let muted = t.muted_foreground;
                ui.text_leaf_range(badge.clone(), t.font_size_sm, muted, false);
            }
        });
        ui.end(c, |a| {
            a.label = text;
            a.current = selected.then_some(accesskit::AriaCurrent::Page);
            a.description = badge;
        })
    }
}
