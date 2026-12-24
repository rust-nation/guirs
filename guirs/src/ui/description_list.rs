//! Description list: read-only values beside their labels, such as the details of an order.

use std::fmt::{self, Debug, Display, Formatter};
use std::hash::Hash;
use std::ops::Range;

use super::{Kind, Ui};
use crate::element::Content;
use crate::layout::PairLayout;
use crate::style::Style;

documented! {
    "A description list, declared with [`Ui::description_list`]."; "ui.description_list().children(|list| {\n    list.item(\"Status\").text(\"Shipped\");\n    list.item(\"Ordered\").text(\"12 May 2026\");\n});";
    #[must_use = "a description list is declared by `children`"]
    pub struct DescriptionList<'u, 'a> {
        ui: &'u mut Ui<'a>,
        vertical: bool,
    }
}

documented! {
    "Declares the items of a [`DescriptionList`], passed to the closure of\n[`DescriptionList::children`]."; "ui.description_list().children(|list| {\n    list.item(\"Processor\").text(\"Apple M4\");\n    list.item(\"Memory\").text(\"16 GB\");\n});";
    pub struct DescriptionListUi<'u, 'a> {
        ui: &'u mut Ui<'a>,
    }
}

documented! {
    "A label waiting for its value; created by [`DescriptionListUi::item`]."; "ui.description_list().children(|list| {\n    list.item(\"Version\").text(\"0.3.0\");\n});";
    #[must_use = "an item is placed by `text` or `children`"]
    pub struct DescriptionItem<'u, 'a> {
        ui: &'u mut Ui<'a>,
        label: Range<u32>,
    }
}

impl Debug for DescriptionList<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("DescriptionList")
            .field("vertical", &self.vertical)
            .finish_non_exhaustive()
    }
}

impl Debug for DescriptionListUi<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("DescriptionListUi").finish_non_exhaustive()
    }
}

impl Debug for DescriptionItem<'_, '_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("DescriptionItem").finish_non_exhaustive()
    }
}

impl<'a> Ui<'a> {
    documented! {
        "Read-only values beside their labels, such as the details of an order or a file. The\nmuted labels share a column sized to the widest label where space allows. The list\ngives values room for their contents, stacking all labels above their values if the two\ncolumns cannot fit. Long labels and text values wrap.\n\nScreen readers read it as a description list, each label as the term its value describes.\nFor values the user edits, use a [`form`](Ui::form); for many records with the same\nvalues, a [`table`](Ui::table)."; "# let mut opened = false;"; "ui.description_list().children(|list| {\n    list.item(\"Status\").children(|ui| {\n        ui.badge(\"Shipped\").success();\n    });\n    list.item(\"Customer\").children(|ui| {\n        opened |= ui.button(\"Ada Lovelace\").link().clicked();\n    });\n    list.item(\"Ordered\").text(\"12 May 2026\");\n});";
        pub fn description_list(&mut self) -> DescriptionList<'_, 'a> {
            DescriptionList {
                ui: self,
                vertical: false,
            }
        }
    }
}

impl<'a> DescriptionList<'_, 'a> {
    mut_method! {
        (mut self); doc "Always puts each label above its value, letting text wrap to the panel's width."; ex "ui.description_list().vertical().children(|list| {\n    list.item(\"Location\").text(\"~/Documents/Invoices\");\n    list.item(\"Size\").text(\"1.2 MB\");\n});";
        vertical() {
            self.vertical = true;
            self
        }
    }

    documented! {
        "Declares the items with `f`, returning what it returns."; "# let details = [(\"Width\", 1920), (\"Height\", 1080)];"; "ui.description_list().children(|list| {\n    for (label, pixels) in details {\n        list.item(label).text(format_args!(\"{pixels} px\"));\n    }\n});";
        pub fn children<R>(self, f: impl FnOnce(&mut DescriptionListUi<'_, 'a>) -> R) -> R {
            let DescriptionList { ui, vertical } = self;
            let gap = ui.ctx.theme.spacing * 1.5;
            let id = ui.next_id(Kind::Container);
            let node = ui.open(Style::column().w_fill().gap(gap), Content::Box);
            let list = &mut ui.ctx.tree.nodes[node as usize];
            list.pairs = PairLayout::List { stacked: vertical };
            list.yields = true;
            let result = ui.nested(id, |ui| f(&mut DescriptionListUi { ui }));
            ui.ctx.tree.close();
            ui.describe(id, node, accesskit::Role::DescriptionList);
            result
        }
    }
}

impl<'a> DescriptionListUi<'_, 'a> {
    documented! {
        "An item named `label`, whose value is given to [`text`](DescriptionItem::text) or\ndeclared by [`children`](DescriptionItem::children)."; "ui.description_list().children(|list| {\n    list.item(\"Kind\").text(\"PNG image\");\n});";
        pub fn item(&mut self, label: impl Display) -> DescriptionItem<'_, 'a> {
            let label = self.ui.push_text(label);
            DescriptionItem { ui: self.ui, label }
        }
    }

    documented! {
        "Identifies the items in `f` by `key`. Use a stable key for each item that can move,\nappear or disappear, so that focus and other widget state stay with its value.\nKeys are unique within the same scope, as with [`Ui::key`]."; "# let files = [(17, \"Report\", \"28 KB\"), (23, \"Notes\", \"5 KB\")];"; "ui.description_list().children(|list| {\n    for (id, name, size) in files {\n        list.key(id, |list| list.item(name).text(size));\n    }\n});";
        pub fn key<R>(
            &mut self,
            key: impl Hash,
            f: impl FnOnce(&mut DescriptionListUi<'_, 'a>) -> R,
        ) -> R {
            self.ui.key(key, |ui| f(&mut DescriptionListUi { ui }))
        }
    }
}

impl<'a> DescriptionItem<'_, 'a> {
    documented! {
        "Places the item with `text` as its value."; "ui.description_list().children(|list| {\n    list.item(\"Items\").text(3);\n});";
        pub fn text(self, text: impl Display) {
            self.place(true, |ui| {
                ui.text(text).w_fill();
            });
        }
    }

    documented! {
        "Places the item with the value declared by `f`, such as a badge, a link or a button to\ncopy it, and returns the result of `f`."; "let copy = ui.description_list().children(|list| {\n    list.item(\"Key\").children(|ui| {\n        ui.row().gap(8).items_center().children(|ui| {\n            ui.text(\"GUIRS-2026\").mono();\n            ui.button(\"Copy\").small().clicked()\n        })\n    })\n});\nif copy {\n    ui.copy_text(\"GUIRS-2026\");\n}";
        pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
            self.place(false, f)
        }
    }

    fn place<R>(self, text_value: bool, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let DescriptionItem { ui, label } = self;
        let t = ui.ctx.theme;
        let id = ui.next_id(Kind::Field);
        let row = ui.open(
            Style::column().w_fill().gap_x(t.spacing * 2.0).gap_y(t.spacing * 0.25),
            Content::Box,
        );
        ui.ctx.tree.nodes[row as usize].pairs = PairLayout::Row;
        let size = ui.text_size.unwrap_or(t.font_size);
        let term = ui.label_text(label.clone(), size, t.muted_foreground, true);
        let node = &mut ui.ctx.tree.nodes[term as usize];
        node.yields = true;
        node.style = node.style.min_w(node.content.0.min(size));
        ui.describe(id.with("label"), term, accesskit::Role::Term).label = label;
        let value = ui.open(Style::column().w_fill(), Content::Box);
        ui.ctx.tree.nodes[value as usize].yields = text_value;
        let result = ui.nested(id, f);
        ui.ctx.tree.close();
        ui.ctx.tree.close();
        ui.describe(id, value, accesskit::Role::Definition);
        result
    }
}
