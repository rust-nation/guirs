//! What a frame changed, and how to bring an older buffer up to it.
//!
//! A frame declares the areas it redraws and the pixels it moves. The renderer keeps the last few
//! frames' worth, because a buffer it presents may be a few frames old: this module plans how to
//! catch such a buffer up — which pixels to slide first, and which areas to redraw after.

use crate::draw::canvas::IRect;
use crate::region::Region;

#[cfg(test)]
mod tests;

/// Frames whose damage is kept, so a buffer that comes back around can catch up.
pub(crate) const HISTORY: usize = 4;

/// What the renderer knows about what changed: the damage a frame declared, the pixels it wants
/// moved, the last few frames, and whether the next frame must be whole.
///
/// `None` damage means the whole frame.
#[derive(Debug)]
pub(crate) struct Damage {
    region: Option<Region>,
    moved: Option<Move>,
    history: [Option<Change>; HISTORY],
    /// The next frame must be redrawn whole.
    stale: bool,
}

impl Damage {
    pub(crate) const fn new() -> Damage {
        Damage {
            region: None,
            moved: None,
            history: [None; HISTORY],
            stale: true,
        }
    }

    /// The next frame is drawn whole, and every buffer after it too.
    pub(crate) fn invalidate(&mut self) {
        self.stale = true;
    }

    pub(crate) fn invalidate_if(&mut self, condition: bool) {
        self.stale |= condition;
    }

    pub(crate) fn is_stale(&self) -> bool {
        self.stale
    }

    /// Declares `area` redrawn in this frame.
    pub(crate) fn add(&mut self, area: IRect) {
        self.region.get_or_insert(Region::EMPTY).add(area);
    }

    pub(crate) fn region_mut(&mut self) -> &mut Region {
        self.region.get_or_insert(Region::EMPTY)
    }

    /// Whether this frame already declared pixels to move: one area per frame is copied.
    pub(crate) fn already_moving(&self) -> bool {
        self.moved.is_some()
    }

    /// Declares that this frame moves the pixels of `inner` by `by`.
    pub(crate) fn moved(&mut self, inner: IRect, by: (i32, i32)) {
        self.moved = Some((inner, by));
    }

    /// Whether this frame has nothing to draw: no damage declared and nothing stale.
    pub(crate) fn unchanged(&self) -> bool {
        !self.stale && self.region.as_ref().is_some_and(|r| r.area() == 0)
    }

    /// Forgets what this frame asked for, after presenting it as it was.
    pub(crate) fn clear(&mut self) {
        self.region = None;
        self.moved = None;
    }

    /// Takes what this frame asked for: the damage it declared and the pixels it moves, both
    /// dropped when the frame must be whole.
    pub(crate) fn take(&mut self) -> (Option<Region>, Option<Move>) {
        let declared = self.region.take().filter(|_| !self.stale);
        let moved = self.moved.take().filter(|_| !self.stale);
        (declared, moved)
    }

    /// Keeps what a drawn frame changed, for the buffers that come back to it. A frame that
    /// reached no buffer makes the next one whole.
    pub(crate) fn keep(
        &mut self,
        requested: Option<(Region, Option<Move>)>,
        drawn: bool,
        ran: bool,
    ) {
        if drawn && ran {
            self.history.rotate_right(1);
            self.history[0] = requested.map(|(damage, moved)| Change { damage, moved });
            self.stale = false;
        } else if drawn {
            self.stale = true;
        }
    }

    /// How to bring a buffer `age` frames old up to this frame; see [`plan`].
    pub(crate) fn plan(
        &self,
        damage: Region,
        moved: Option<Move>,
        age: Option<u32>,
        wall: bool,
        all: IRect,
    ) -> Option<(Region, Option<Move>)> {
        plan(damage, moved, age, wall, all, &self.history)
    }
}

/// The pixels of a rectangle moved by `(dx, dy)`, in physical pixels.
pub(crate) type Move = (IRect, (i32, i32));

/// What a drawn frame changed: the pixels it moved, then the areas it redrew.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Change {
    damage: Region,
    moved: Option<Move>,
}

/// Plans how to bring a buffer `age` frames old up to a frame that moves `moved` and redraws
/// `damage`: the areas to redraw, and the pixels to move first. `None` redraws everything.
///
/// When every frame that moves pixels moves the same rectangle, their moves add up to one, and
/// what an earlier frame redrew inside it moves along with the later frames. Otherwise, and with
/// a wallpaper, which stays in place behind the content, the moved rectangles are redrawn.
fn plan(
    damage: Region,
    moved: Option<Move>,
    age: Option<u32>,
    wall: bool,
    all: IRect,
    history: &[Option<Change>; HISTORY],
) -> Option<(Region, Option<Move>)> {
    let missed = history.get(..age?.checked_sub(1)? as usize)?;
    if missed.iter().any(Option::is_none) {
        return None;
    }
    let changes = || missed.iter().flatten();
    let mut region = damage;
    let mut moves = moved.iter().chain(changes().filter_map(|c| c.moved.as_ref()));
    let shared = match moves.next() {
        Some(&(first, _)) if !wall && moves.all(|&(rect, _)| rect == first) => {
            Some(first.intersect(all))
        }
        Some(_) => {
            let moved = moved.iter().chain(changes().filter_map(|c| c.moved.as_ref()));
            moved.for_each(|&(rect, _)| region.add(rect));
            None
        }
        None => None,
    };
    let Some(rect) = shared.filter(|rect| !rect.is_empty()) else {
        changes().for_each(|c| region.merge(&c.damage));
        return Some((region, None));
    };
    let mut by = moved.map_or((0, 0), |(_, by)| by);
    for change in changes() {
        for &area in change.damage.iter() {
            let inside = area.intersect(rect);
            if inside != area {
                region.add(area);
            }
            region.add(inside.translate(by).intersect(rect));
        }
        if let Some((_, (dx, dy))) = change.moved {
            by = (by.0 + dx, by.1 + dy);
        }
    }
    if by.0.unsigned_abs() >= rect.width() as u32 || by.1.unsigned_abs() >= rect.height() as u32 {
        region.add(rect);
        return Some((region, None));
    }
    Some((region, (by != (0, 0)).then_some((rect, by))))
}

/// The parts of `rect` that moving its pixels by `(dx, dy)` leaves behind.
pub(crate) fn left_behind(rect: IRect, (dx, dy): (i32, i32)) -> [IRect; 2] {
    let rows = if dy > 0 {
        IRect {
            y1: rect.y0 + dy,
            ..rect
        }
    } else {
        IRect {
            y0: rect.y1 + dy,
            ..rect
        }
    };
    let columns = if dx > 0 {
        IRect {
            x1: rect.x0 + dx,
            ..rect
        }
    } else {
        IRect {
            x0: rect.x1 + dx,
            ..rect
        }
    };
    [rows, columns]
}
