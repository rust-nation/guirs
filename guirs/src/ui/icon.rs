//! Icons from the `guirs-icons` set, drawn as strokes.

use std::cell::RefCell;

use guirs_icons::Placement;
use guirs_render::{Color, Rect, Stroke};

use super::{Bitmap, Element, Kind, Response, Ui, Widget};
use crate::element::{Cmd, Content};
use crate::id::IdMap;
use crate::style::{Length, Style};

documented! {
    "The name of an icon, from the [`guirs_icons`] crate."; ""; "ui.row().gap(8).children(|ui| {\n    ui.icon(IconName::Folder);\n    ui.text(\"Documents\");\n});";
    pub use guirs_icons::IconName;
}

documented! {
    "A group of related icons, from the [`guirs_icons`] crate, where it is named `Category`."; ""; "for &icon in IconName::ALL.iter().filter(|i| i.category() == IconCategory::Arrows) {\n    ui.icon(icon);\n}";
    pub use guirs_icons::Category as IconCategory;
}

documented! {
    "What the icon of a button, menu item, input or other widget shows: one of the built-in icons,\ndrawn in the widget's text color, or a bitmap, as an icon loaded while the app runs, drawn as\nit is. Setters take either, an [`IconName`] or a `&Bitmap`.\n\nA bitmap keeps its aspect ratio within the icon's square, and dims with a disabled widget;\ngive it at least as many pixels as the square has physical pixels, so that it stays sharp."; "# let logo = Bitmap::from_rgba(32, 32, vec![0x80_u8; 32 * 32 * 4]).unwrap();"; "ui.button(\"Open\").icon(IconName::Folder);\nui.button(\"Service\").icon(&logo);";
    #[derive(Debug, Clone, PartialEq)]
    #[non_exhaustive]
    pub enum IconSource {
        /// A built-in icon.
        Named(IconName),
        /// A bitmap.
        Bitmap(Bitmap),
    }
}

impl From<IconName> for IconSource {
    fn from(name: IconName) -> IconSource {
        IconSource::Named(name)
    }
}

impl From<&Bitmap> for IconSource {
    fn from(bitmap: &Bitmap) -> IconSource {
        IconSource::Bitmap(bitmap.clone())
    }
}

documented! {
    "An icon, declared with [`Ui::icon`] and set up through [`Element`]."; ""; "let danger = ui.theme().danger;\nui.icon(IconName::Warning).size(20).text_color(danger);";
    #[derive(Debug, Clone, Copy)]
    pub struct Icon {
        name: IconName,
        size: f32,
        color: Color,
    }
}

impl Element<'_, '_, Icon> {
    self_method! { (self); doc "The side length in logical pixels."; setup ""; ex "ui.icon(IconName::Folder).size(32);";
        size(size: impl Length) {
            self.with(|i| i.size = size.px())
        }
    }

    self_method! { (self); doc "The color."; setup ""; ex "let muted = ui.theme().muted_foreground;\nui.icon(IconName::Info).text_color(muted);";
        text_color(color: Color) {
            self.with(|i| i.color = color)
        }
    }
}

impl Widget for Icon {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let id = ui.next_id(Kind::Icon);
        let response = ui.respond(id);
        let node = ui.icon_leaf(self.name, self.size, self.color);
        ui.decoration(id, node);
        response
    }
}

impl<'a> Ui<'a> {
    documented! {
        "An icon in the text color, 2 logical pixels larger than the font size. Color and size\nfollow the settings of its containers.\n\nFor its straight lines to be sharp, it may be drawn up to half a physical pixel off its\nplace and up to 2% larger or smaller, a pixel at most, its shape unchanged."; ""; "ui.icon(IconName::Info).tooltip(\"Takes effect once saved\");";
        pub fn icon(&mut self, name: IconName) -> Element<'_, 'a, Icon> {
            let theme = &self.ctx.theme;
            let icon = Icon {
                name,
                size: self.text_size.unwrap_or(theme.font_size) + 2.0,
                color: self.text_color.unwrap_or(theme.foreground),
            };
            Element::new(self, icon)
        }
    }

    /// The node of an icon slot, `size` square, which ignores the pointer: a built-in icon in
    /// `color`, or a bitmap fitted inside.
    pub(super) fn icon_slot(&mut self, icon: &IconSource, size: f32, color: Color) -> u32 {
        let bitmap = match icon {
            IconSource::Named(name) => return self.icon_leaf(*name, size, color),
            IconSource::Bitmap(bitmap) => bitmap,
        };
        let (w, h) = bitmap.size();
        let fit = size / (w.max(h).max(1) as f32);
        let (w, h) = (w as f32 * fit, h as f32 * fit);
        let style = Style::default().w(w).h(h).mx((size - w) / 2.0).my((size - h) / 2.0);
        self.leaf(style, (0.0, 0.0), Content::Image(bitmap.clone()))
    }

    /// An icon node that ignores the pointer.
    pub(super) fn icon_leaf(&mut self, name: IconName, size: f32, color: Color) -> u32 {
        let start = self.ctx.cmds.len() as u32;
        let rect = Rect::new(0.0, 0.0, size, size);
        self.ctx.cmds.push(Cmd::Icon { name, rect, color });
        let cmds = start..self.ctx.cmds.len() as u32;
        let style = Style::default().w(size).h(size);
        let element = Content::Drawing {
            cmds,
            size: (size, size),
        };
        self.leaf(style, (0.0, 0.0), element)
    }
}

/// An icon's strokes in logical pixels, for the painter.
pub(crate) struct Shapes {
    items: [Stroke; MOST],
    len: usize,
    width: f32,
}

/// The most shapes an icon is made of.
const MOST: usize = 40;

impl Shapes {
    /// The strokes of `name` in `rect`, whose corner is on a physical pixel at `scale`, placed as
    /// [`IconName::placement`] says.
    pub(crate) fn of(name: IconName, rect: Rect, scale: f32) -> Shapes {
        let source = name.shapes();
        debug_assert!(
            source.len() <= MOST,
            "an icon of more shapes than are drawn"
        );
        let place = placement(name, rect.w * scale);
        let unit = place.side / scale / guirs_icons::GRID;
        let origin = (
            rect.x + place.offset.0 / scale,
            rect.y + place.offset.1 / scale,
        );
        let at = |(x, y): (f32, f32)| (origin.0 + x * unit, origin.1 + y * unit);
        let mut shapes = Shapes {
            items: [Stroke::Line(0.0, 0.0, 0.0, 0.0); MOST],
            len: 0,
            width: guirs_icons::STROKE_WIDTH * rect.w / guirs_icons::GRID,
        };
        for (slot, shape) in shapes.items.iter_mut().zip(&source) {
            *slot = match *shape {
                guirs_icons::Shape::Line { from, to } => {
                    let ((x0, y0), (x1, y1)) = (at(from), at(to));
                    Stroke::Line(x0, y0, x1, y1)
                }
                guirs_icons::Shape::Circle { center, radius } => {
                    let (x, y) = at(center);
                    Stroke::Circle(x, y, radius * unit)
                }
                guirs_icons::Shape::Arc {
                    center,
                    radius,
                    start,
                    end,
                } => {
                    let (x, y) = at(center);
                    Stroke::Arc(x, y, radius * unit, start.to_radians(), end.to_radians())
                }
            };
            shapes.len += 1;
        }
        shapes
    }

    pub(crate) fn as_slice(&self) -> &[Stroke] {
        &self.items[..self.len]
    }

    /// The stroke width in logical pixels.
    pub(crate) fn width(&self) -> f32 {
        self.width
    }
}

/// [`IconName::placement`] of `name` at `side` physical pixels, kept from the frame before: it is
/// the same in every frame, and takes several times as long to find as the strokes take to place.
fn placement(name: IconName, side: f32) -> Placement {
    /// How many placements are kept before all are forgotten.
    const REMEMBERED: usize = 512;
    thread_local! {
        static KNOWN: RefCell<IdMap<(IconName, u32), Placement>> = RefCell::new(IdMap::default());
    }
    let key = (name, side.to_bits());
    if let Some(known) = KNOWN.with_borrow(|known| known.get(&key).copied()) {
        return known;
    }
    let place = name.placement(side, guirs_icons::STROKE_WIDTH * side / guirs_icons::GRID);
    KNOWN.with_borrow_mut(|known| {
        if known.len() >= REMEMBERED {
            known.clear();
        }
        known.insert(key, place);
    });
    place
}
