//! Select: a button that lists its options under it to choose one.

use std::fmt::{self, Display, Write as _};
use std::hash::Hasher;

use super::menu::MenuRow;
use super::{Element, Response, Size, Ui, Widget};
use crate::id::{FxHasher, Id};
use crate::input::{Key, KeySet};
use crate::layout::Place;
use crate::style::{Sizing, Style};

/// Size of the arrow at the end of the field.
pub(super) const CHEVRON: (f32, f32) = (10.0, 6.0);

documented! {
    "A select, declared with [`Ui::select`]."; "# let mut size = 2;"; "let sizes = [(1, \"Small\"), (2, \"Medium\"), (3, \"Large\")];\nui.select(&mut size, &sizes).w(160);";
    #[derive(Debug)]
    pub struct Select<'v, V, T> {
        value: &'v mut V,
        options: &'v [(V, T)],
        placeholder: Option<&'v str>,
        width: Option<Sizing>,
        size: Size,
        off: (u32, u32),
    }
}

impl<'a> Ui<'a> {
    documented! {
        "A select showing the option whose value equals `value`.\n\nOptions are value and text pairs; pressing the select lists them to choose from, and\nletting go on one, with the button held down since the press, chooses it, while a click\nleaves the list open. While focused, up and down change the choice. The default width fits\nthe longest option."; "# let mut appearance = Appearance::System;"; "let options = [\n    (Appearance::System, \"System\"),\n    (Appearance::Light, \"Light\"),\n    (Appearance::Dark, \"Dark\"),\n];\nif ui.select(&mut appearance, &options).changed() {\n    ui.set_appearance(appearance);\n}";
        pub fn select<'u, V: PartialEq + Clone, T: Display>(
            &'u mut self,
            value: &'u mut V,
            options: &'u [(V, T)],
        ) -> Element<'u, 'a, Select<'u, V, T>> {
            let select = Select {
                value,
                options,
                placeholder: None,
                width: None,
                size: Size::Medium,
                off: (0, 0),
            };
            Element::new(self, select)
        }
    }
}

impl<'v, V: PartialEq + Clone, T: Display> Element<'_, '_, Select<'v, V, T>> {
    mut_method! {
        (mut self); doc "Disables the options of these values: they are dimmed, cannot be chosen, and the arrow\nkeys pass over them. The app may still choose one of them."; setup "# let mut format = \"png\";"; ex "let formats = [(\"png\", \"PNG\"), (\"webp\", \"WebP\")];\nui.select(&mut format, &formats).disabled_options(&[\"webp\"]);";
        disabled_options(values: &[V]) {
            let mut options: &[(V, T)] = &[];
            self = self.with(|s| options = s.options);
            let off = self.ui.note_off(options, values);
            self.with(|s| s.off = off)
        }
    }

    self_method! { (self); doc "Text shown in muted color when no option matches `value`."; setup "# let mut unit = \"\";"; ex "ui.select(&mut unit, &[(\"cm\", \"Centimeters\"), (\"in\", \"Inches\")]).placeholder(\"Choose unit\");";
        placeholder(text: &'v str) {
            self.with(|s| s.placeholder = Some(text))
        }
    }

    self_method! { (self); doc "The width; a plain length is a fixed width."; setup "# let mut unit = \"cm\";"; ex "ui.select(&mut unit, &[(\"cm\", \"Centimeters\"), (\"in\", \"Inches\")]).w(200);";
        w(width: impl Into<Sizing>) {
            let width = width.into();
            self.with(|s| s.width = Some(width))
        }
    }

    self_method! { (self); doc "The theme's small control height and note font size."; setup "# let mut unit = \"cm\";"; ex "ui.select(&mut unit, &[(\"cm\", \"cm\"), (\"in\", \"in\")]).small();";
        small() {
            self.with(|s| s.size = Size::Small)
        }
    }

    self_method! { (self); doc "The theme's large control height."; setup "# let mut unit = \"cm\";"; ex "ui.select(&mut unit, &[(\"cm\", \"Centimeters\"), (\"in\", \"Inches\")]).large();";
        large() {
            self.with(|s| s.size = Size::Large)
        }
    }

    self_method! { (self); doc "Takes the remaining width."; setup "# let mut unit = \"cm\";"; ex "ui.column().w(240).children(|ui| {\n    ui.select(&mut unit, &[(\"cm\", \"Centimeters\"), (\"in\", \"Inches\")]).w_fill();\n});";
        w_fill() {
            self.w(Sizing::FILL)
        }
    }
}

impl<V: PartialEq + Clone, T: Display> Widget for Select<'_, V, T> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        ui.ctx.composite = true;
        let Select {
            value,
            options,
            placeholder,
            width,
            size,
            off,
        } = self;
        let arrows = KeySet::of(&[Key::Up, Key::Down]);
        let mut button = ui.popup_button(KeySet::ACTIVATE.union(arrows), true);
        let t = ui.ctx.theme;
        let mut current = options.iter().position(|(v, _)| v == value);
        if button.focused && !button.open && !options.is_empty() {
            let mut changed;
            let keys = (Key::Up, Key::Down);
            (current, changed) = ui.arrow_choice(keys, None, current, options.len(), off);
            if !changed
                && !ui.ctx.input.command
                && let Some(query) = ui
                    .ctx
                    .input
                    .text
                    .chars()
                    .find(|c| !c.is_control())
                    .map(|c| c.to_lowercase().to_string())
            {
                let start = current.map_or(0, |i| i + 1);
                let len = options.len();
                let found = (0..len)
                    .map(|step| (start + step) % len)
                    .find(|&i| {
                        !ui.is_off(off, i)
                            && options[i].1.to_string().to_lowercase().starts_with(&query)
                    });
                if let Some(i) = found
                    && current != Some(i)
                {
                    current = Some(i);
                    changed = true;
                }
            }
            button.response.changed |= changed;
            if let Some(i) = current
                && changed
            {
                *value = options[i].0.clone();
            }
        }

        let (px, gap, font) = (size.padding(&t) * 12.0 / 14.0, 8.0, size.font(&t));
        let width = width.unwrap_or_else(|| {
            let option_width = widest(ui, button.response.id, options.iter().map(|(_, l)| l), font);
            let widest = match placeholder {
                Some(text) => {
                    let range = ui.push_text(text);
                    option_width.max(ui.measure(range, font))
                }
                None => option_width,
            };
            Sizing::Fixed(widest + 2.0 * px + 2.0 * gap + CHEVRON.0 + 2.0)
        });
        let (node, shown) = ui.popup_button_box(&button, (width, size.height(&t), px, gap), |ui| {
            let shown = match current {
                Some(i) => {
                    let text = ui.widget_text(&options[i].1).text_px(font).text_color(t.foreground);
                    text.truncate().node()
                }
                None => {
                    let text = placeholder.unwrap_or("");
                    ui.widget_text(text)
                        .text_px(font)
                        .text_color(t.muted_foreground)
                        .truncate()
                        .node()
                }
            };
            ui.spacer();
            chevron(ui);
            shown
        });
        let shown = ui.text_of(shown);

        if button.open {
            ui.ctx.claim_keys(arrows);
        }
        ui.popup_dismiss(&mut button, true);
        let list = button.response.id.with("options");
        let open = button.open;
        let shown_by = ui.float_shown(list, open);
        if shown_by > 0.0 {
            let anchor = button.response.last_rect;
            let mut chosen = None;
            let place = Place::Below(anchor).following(button.response.id);
            let style = |s: Style| s.w(anchor.w).opacity(shown_by);
            let near = ui.local((list, "focused"), || None::<usize>);
            let mut focused = None;
            let height = t.row_height.max(ui.glyph_height(t.font_size));
            ui.inert_unless(open, |ui| {
                ui.menu_panel(place, style, accesskit::Role::ListBox, |ui| {
                    let mut rows = ui.begin_culled(list, height);
                    let on = |&i: &usize| !ui.is_off(off, i);
                    let len = options.len();
                    let kept = [
                        (0..len).find(on),
                        (0..len).rfind(on),
                        near,
                        near.and_then(|f| (0..f).rfind(on)),
                        near.and_then(|f| (f + 1..len).find(on)),
                    ];
                    for (i, (_, label)) in options.iter().enumerate() {
                        let needed = kept.contains(&Some(i)) || Some(i) == current;
                        if !ui.culled_row(&mut rows, needed) {
                            continue;
                        }
                        let text = ui.push_text(label);
                        let row = MenuRow {
                            text,
                            checked: Some(Some(i) == current),
                            ..MenuRow::default()
                        };
                        let outer = ui.disabled;
                        ui.disabled |= ui.is_off(off, i);
                        let row = ui.key(i, |ui| ui.menu_row(row));
                        ui.disabled = outer;
                        ui.set_position(i);
                        if row.clicked {
                            chosen = Some(i);
                        }
                        if row.focused {
                            focused = Some(i);
                        }
                    }
                    ui.end_culled(rows);
                })
            });
            if open {
                ui.set_size(options.len());
                ui.local_mut((list, "focused"), || None, |kept| *kept = focused);
            }
            if let Some(i) = chosen.filter(|_| open) {
                button.response.changed = Some(i) != current;
                *value = options[i].0.clone();
                ui.popup_close(&button);
            }
        }
        ui.popup_describe(&button, node, shown, None);
        button.response
    }
}

/// The width of the widest of `labels` at `font`, kept under `id` until a label or the fonts
/// change: measuring many labels every frame would shape them again once they outnumber the
/// line cache.
pub(super) fn widest<'l, T: Display + 'l>(
    ui: &mut Ui<'_>,
    id: Id,
    labels: impl Iterator<Item = &'l T> + Clone,
    font: f32,
) -> f32 {
    struct Hashing<'h>(&'h mut FxHasher);
    impl fmt::Write for Hashing<'_> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            self.0.write(s.as_bytes());
            Ok(())
        }
    }
    let mut hash = FxHasher::default();
    hash.write_u32(font.to_bits());
    for label in labels.clone() {
        let _ = write!(Hashing(&mut hash), "{label}");
        hash.write_u8(0xff);
    }
    hash.write_u64(ui.renderer.font_system().revision());
    let key = hash.finish();
    match ui.local((id, "widest"), || None::<(u64, f32)>) {
        Some((kept, width)) if kept == key => width,
        _ => {
            let width = labels.fold(0.0f32, |w, label| {
                let range = ui.push_text(label);
                w.max(ui.measure(range, font))
            });
            ui.local_mut((id, "widest"), || None, |kept| *kept = Some((key, width)));
            width
        }
    }
}

/// The arrow at the end of a select or combobox field, a part of the field.
pub(super) fn chevron(ui: &mut Ui<'_>) {
    let (w, h) = CHEVRON;
    ui.canvas(w, h).paint(|p| {
        let c = p.theme().muted_foreground;
        p.line((1.0, 1.0), (w / 2.0, h - 1.0), 1.5, c);
        p.line((w / 2.0, h - 1.0), (w - 1.0, 1.0), 1.5, c);
    });
    ui.part_of_parent();
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::context::Context;
    use crate::offscreen::Offscreen;
    use crate::theme::Theme;
    use crate::ui::Ui;

    #[test]
    fn placeholder_shows_when_no_option_matches_and_hides_when_matched() {
        let mut target = Offscreen::new(400.0, 200.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::light());
        struct Harness(&'static str);
        impl App for Harness {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let options = [("cm", "Centimeters"), ("in", "Inches")];
                ui.select(&mut self.0, &options).placeholder("Choose unit");
            }
        }
        let mut app = Harness("");
        ctx.frame(&mut target, &mut app);
        let texts: Vec<&str> = ctx
            .access
            .iter()
            .map(|a| &ctx.strings[a.value.start as usize..a.value.end as usize])
            .collect();
        assert!(texts.contains(&"Choose unit"), "got {texts:?}");

        app.0 = "cm";
        ctx.frame(&mut target, &mut app);
        let texts: Vec<&str> = ctx
            .access
            .iter()
            .map(|a| &ctx.strings[a.value.start as usize..a.value.end as usize])
            .collect();
        assert!(texts.contains(&"Centimeters"), "got {texts:?}");
        assert!(!texts.contains(&"Choose unit"), "got {texts:?}");
    }

    #[test]
    fn typeahead_jumps_to_matching_enabled_option() {
        let mut target = Offscreen::new(400.0, 200.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::light());
        struct Harness(&'static str);
        impl App for Harness {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                let options = [("a", "Alpha"), ("b", "Beta"), ("g", "Gamma")];
                ui.select(&mut self.0, &options).disabled_options(&["b"]);
            }
        }
        let mut app = Harness("a");
        ctx.frame(&mut target, &mut app);
        let id = ctx
            .access
            .iter()
            .find(|a| a.role == accesskit::Role::ComboBox)
            .expect("select access node")
            .id;
        ctx.focus = Some(id);
        ctx.input.text = "g".to_owned();
        ctx.frame(&mut target, &mut app);
        assert_eq!(app.0, "g");

        // Disabled option "Beta" is skipped.
        ctx.input.text = "b".to_owned();
        ctx.frame(&mut target, &mut app);
        assert_eq!(app.0, "g");
    }
}
