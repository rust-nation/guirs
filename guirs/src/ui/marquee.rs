//! Infinite scrolling marquee container.

use super::{Kind, Response, Ui};
use crate::element::Content;
use crate::style::Style;

/// State stored across frames so `pause_on_hover` freezes and resumes without jumping.
#[derive(Debug, Clone, Copy, Default)]
struct MarqueeState {
    phase: f32,
    last_secs: f32,
    initialized: bool,
    cycle: f32,
}

/// An infinite scrolling strip that repeats its content seamlessly.
///
/// Created with [`Ui::marquee`]. Supports horizontal and vertical directions, reversal,
/// `pause_on_hover`, custom cycle `duration`, `gap`, and `repeat` count.
pub struct Marquee<'u, 'a> {
    ui: &'u mut Ui<'a>,
    reverse: bool,
    pause_on_hover: bool,
    vertical: bool,
    repeat: usize,
    duration: f32,
    gap: f32,
}

impl<'a> Ui<'a> {
    /// Creates an infinite scrolling [`Marquee`] container.
    ///
    /// # Examples
    ///
    /// ```
    /// # guirs::doctest::show(|ui| {
    /// ui.marquee().duration(18.0).pause_on_hover(true).children(|ui| {
    ///     ui.badge("Fast");
    ///     ui.badge("Light");
    ///     ui.badge("CPU-rendered");
    /// });
    /// # });
    /// ```
    pub fn marquee(&mut self) -> Marquee<'_, 'a> {
        Marquee {
            ui: self,
            reverse: false,
            pause_on_hover: false,
            vertical: false,
            repeat: 4,
            duration: 20.0,
            gap: 16.0,
        }
    }
}

impl<'u, 'a> Marquee<'u, 'a> {
    /// Reverses the scroll direction.
    #[must_use]
    pub fn reverse(mut self, reverse: bool) -> Self {
        self.reverse = reverse;
        self
    }

    /// Pauses scrolling while the pointer hovers over the marquee.
    #[must_use]
    pub fn pause_on_hover(mut self, pause: bool) -> Self {
        self.pause_on_hover = pause;
        self
    }

    /// Scrolls vertically instead of horizontally.
    #[must_use]
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Number of times to repeat the content inside the scrolling track (minimum 2).
    #[must_use]
    pub fn repeat(mut self, repeat: usize) -> Self {
        self.repeat = repeat.max(2);
        self
    }

    /// Duration in seconds for one full loop cycle.
    #[must_use]
    pub fn duration(mut self, seconds: f32) -> Self {
        self.duration = seconds.max(0.1);
        self
    }

    /// Spacing in logical pixels between repeated groups and items.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap.max(0.0);
        self
    }

    /// Declares the repeating content inside the marquee and returns the viewport's [`Response`].
    pub fn children(self, mut f: impl FnMut(&mut Ui<'a>)) -> Response {
        let Marquee {
            ui,
            reverse,
            pause_on_hover,
            vertical,
            repeat,
            duration,
            gap,
        } = self;

        let id = ui.next_id(Kind::Container);
        let now = ui.elapsed().as_secs_f32();
        let frame = ui.ctx.frames;
        let state_key = id.with("marquee_state");

        let mut st = ui
            .ctx
            .locals
            .get(&state_key)
            .and_then(|(any, _)| any.downcast_ref::<MarqueeState>().copied())
            .unwrap_or_default();

        let outer_hit = ui.respond(id);
        let paused = (pause_on_hover && outer_hit.hovered) || ui.theme().motion <= 0.0;

        if st.initialized {
            let dt = (now - st.last_secs).clamp(0.0, 0.25);
            if !paused {
                st.phase = (st.phase + dt / duration).rem_euclid(1.0);
            }
        } else {
            st.initialized = true;
        }
        st.last_secs = now;

        let shift = if st.cycle > 0.0 {
            if reverse {
                -(1.0 - st.phase) * st.cycle
            } else {
                -st.phase * st.cycle
            }
        } else {
            0.0
        };

        let outer_style = if vertical {
            Style::column().h_fill().overflow_hidden()
        } else {
            Style::row().w_fill().overflow_hidden()
        };
        let outer_node = ui.open(outer_style, Content::Box);
        ui.ctx.widgets.push((id, outer_node));

        let track_style = if vertical {
            Style::column().gap(gap).offset(0.0, shift)
        } else {
            Style::row().gap(gap).offset(shift, 0.0)
        };
        let track_id = id.with("marquee_track");
        let track_node = ui.open(track_style, Content::Box);
        ui.ctx.widgets.push((track_id, track_node));

        let mut first_extent = 0.0;
        for i in 0..repeat {
            let copy_id = id.with(("marquee_copy", i));
            let copy_style = if vertical {
                Style::column().gap(gap)
            } else {
                Style::row().gap(gap).items_center()
            };
            let copy_node = ui.open(copy_style, Content::Box);
            ui.ctx.widgets.push((copy_id, copy_node));
            f(ui);
            ui.ctx.tree.close();
            if i == 0 {
                let r = ui.respond(copy_id).rect();
                first_extent = if vertical { r.h } else { r.w };
            }
        }

        ui.ctx.tree.close(); // track
        ui.ctx.tree.close(); // outer

        if first_extent > 0.0 {
            st.cycle = first_extent + gap;
        }
        ui.ctx.locals.insert(state_key, (Box::new(st), frame));

        if !paused {
            ui.request_repaint();
        }
        outer_hit
    }
}
