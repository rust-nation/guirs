//! Additional display and layout components: [`Stat`], [`Skeleton`], [`Join`], [`Indicator`],
//! and [`Divider`].
//!
//! Styled directly with `guirs` semantic [`Theme`](crate::Theme) tokens and utility builder
//! methods (`gap`, `px`, `py`, `rounded`, `border`, `opacity`, `Motion`).

use std::fmt::Display;


use super::{IconName, Kind, Tone, Ui};
use crate::element::Content;
use crate::motion::Easing;
use crate::style::Style;

/// A KPI metric card. Created with [`Ui::stat`].
pub struct Stat<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: String,
    value: String,
    desc: Option<String>,
    icon: Option<IconName>,
    tone: Tone,
}

impl<'a> Ui<'a> {
    /// Creates a [`Stat`] metric card.
    pub fn stat(&mut self, title: impl Display, value: impl Display) -> Stat<'_, 'a> {
        Stat {
            ui: self,
            title: title.to_string(),
            value: value.to_string(),
            desc: None,
            icon: None,
            tone: Tone::Neutral,
        }
    }
}

impl Stat<'_, '_> {
    /// Adds a supporting description or delta line beneath the value.
    #[must_use]
    pub fn desc(mut self, desc: impl Display) -> Self {
        self.desc = Some(desc.to_string());
        self
    }

    /// Adds a decorative icon in the top-right corner of the card.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the semantic tone used for the value/badge accent.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Renders the metric card.
    pub fn show(self) {
        let theme = self.ui.theme();
        self.ui
            .column()
            .min_w(180)
            .px(16)
            .py(14)
            .gap(4)
            .bg(theme.surface)
            .rounded(theme.radius_lg)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.row().w_fill().items_center().justify_between().children(|ui| {
                    ui.text(&self.title).muted();
                    if let Some(icon) = self.icon {
                        ui.icon(icon);
                    }
                });
                ui.row().items_center().gap(8).children(|ui| {
                    ui.title(&self.value);
                    if self.tone != Tone::Neutral {
                        ui.badge(match self.tone {
                            Tone::Accent => "Info",
                            Tone::Success => "Up",
                            Tone::Warning => "Warn",
                            Tone::Danger => "Alert",
                            Tone::Neutral => "",
                        })
                        .tone(self.tone);
                    }
                });
                if let Some(desc) = &self.desc {
                    ui.text(desc).muted();
                }
            });
    }
}

/// An animated loading placeholder.
/// Created with [`Ui::skeleton`].
pub struct Skeleton<'u, 'a> {
    ui: &'u mut Ui<'a>,
    width: f32,
    height: f32,
    circle: bool,
    radius: Option<f32>,
}

impl<'a> Ui<'a> {
    /// Creates a pulsing [`Skeleton`] placeholder of `width × height` logical pixels.
    pub fn skeleton_box(&mut self, width: f32, height: f32) -> Skeleton<'_, 'a> {
        Skeleton {
            ui: self,
            width: width.max(4.0),
            height: height.max(4.0),
            circle: false,
            radius: None,
        }
    }
}

impl Skeleton<'_, '_> {
    /// Makes the skeleton fully circular (`rounded-full`).
    #[must_use]
    pub fn circle(mut self) -> Self {
        self.circle = true;
        self
    }

    /// Overrides the corner radius in logical pixels.
    #[must_use]
    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = Some(radius.max(0.0));
        self
    }

    /// Renders the animated skeleton placeholder.
    pub fn show(self) {
        let theme = self.ui.theme();
        let animate = theme.motion > 0.0;
        let alpha = if animate {
            let secs = self.ui.elapsed().as_secs_f32();
            // Smooth 1.6s pulse using Tailwind's ease-in-out curve.
            let cycle = (secs / 1.6).rem_euclid(1.0);
            let tri = if cycle < 0.5 {
                cycle * 2.0
            } else {
                (1.0 - cycle) * 2.0
            };
            let eased = Easing::TAILWIND_EASE_IN_OUT.at(tri);
            0.45 + 0.5 * eased
        } else {
            0.8
        };
        let radius = if self.circle {
            self.width.min(self.height) / 2.0
        } else {
            self.radius.unwrap_or(theme.radius)
        };
        let color = theme.muted.alpha(alpha);
        let node = self.ui.open(
            Style::row()
                .w(self.width)
                .h(self.height)
                .bg(color)
                .rounded(radius),
            Content::Box,
        );
        let id = self.ui.next_id(Kind::Container);
        self.ui.ctx.widgets.push((id, node));
        self.ui.ctx.tree.close();
        if animate {
            self.ui.request_repaint();
        }
    }
}

/// A joined group of buttons or controls.
/// Created with [`Ui::join`] (or [`Ui::button_group`]).
pub struct Join<'u, 'a> {
    ui: &'u mut Ui<'a>,
    vertical: bool,
}

impl<'a> Ui<'a> {
    /// Creates a horizontal [`Join`] group of controls with shared outer border and zero gap.
    pub fn join(&mut self) -> Join<'_, 'a> {
        Join {
            ui: self,
            vertical: false,
        }
    }

    /// Alias for [`Ui::join`] for grouping action buttons.
    pub fn button_group(&mut self) -> Join<'_, 'a> {
        self.join()
    }
}

impl<'a> Join<'_, 'a> {
    /// Stacks joined items vertically (`join-vertical`).
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Declares the joined controls.
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let theme = self.ui.theme();
        let base = if self.vertical {
            Style::column()
        } else {
            Style::row().items_center()
        };
        let node = self.ui.open(
            base.gap(0.0)
                .bg(theme.surface)
                .rounded(theme.radius)
                .border(1.0, theme.border),
            Content::Box,
        );
        let id = self.ui.next_id(Kind::Container);
        self.ui.ctx.widgets.push((id, node));
        let out = f(self.ui);
        self.ui.ctx.tree.close();
        out
    }
}

/// Corner overlay container.
/// Created with [`Ui::indicator`].
pub struct Indicator<'u, 'a> {
    ui: &'u mut Ui<'a>,
    badge: Option<String>,
    tone: Tone,
    top: bool,
    end: bool,
}

impl<'a> Ui<'a> {
    /// Creates an [`Indicator`] wrapper that places a badge/dot at a corner of its content.
    pub fn indicator(&mut self) -> Indicator<'_, 'a> {
        Indicator {
            ui: self,
            badge: None,
            tone: Tone::Accent,
            top: true,
            end: true,
        }
    }
}

impl<'a> Indicator<'_, 'a> {
    /// Sets the overlay badge text (`None` renders a small status dot).
    #[must_use]
    pub fn badge(mut self, text: impl Display) -> Self {
        self.badge = Some(text.to_string());
        self
    }

    /// Sets the indicator badge tone.
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Places the indicator at the bottom edge (`indicator-bottom`).
    #[must_use]
    pub fn bottom(mut self) -> Self {
        self.top = false;
        self
    }

    /// Places the indicator at the start (left) edge (`indicator-start`).
    #[must_use]
    pub fn start(mut self) -> Self {
        self.end = false;
        self
    }

    /// Renders `f` with the indicator anchored at the chosen corner.
    ///
    /// # Panics
    ///
    /// Does not panic in practice; `f` always runs once.
    pub fn children<R>(self, f: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let theme = self.ui.theme();
        let dot_color = match self.tone {
            Tone::Neutral => theme.muted_foreground,
            Tone::Accent => theme.accent,
            Tone::Success => theme.success,
            Tone::Warning => theme.warning,
            Tone::Danger => theme.danger,
        };
        let mut out = None;
        let top = self.top;
        let end = self.end;
        let badge = self.badge;
        let tone = self.tone;
        let bg = theme.background;
        self.ui
            .container(Style::stack())
            .children(|ui| {
                out = Some(ui.row().children(f));
                let mut pos = Style::row().absolute();
                pos = if top {
                    pos.top(if badge.is_some() { -8.0 } else { -1.0 })
                } else {
                    pos.bottom(if badge.is_some() { -8.0 } else { -1.0 })
                };
                pos = if end {
                    pos.right(if badge.is_some() { -10.0 } else { -1.0 })
                } else {
                    pos.left(if badge.is_some() { -10.0 } else { -1.0 })
                };
                ui.container(pos).children(|ui| match badge.as_deref() {
                    Some(text) => {
                        ui.row()
                            .rounded_full()
                            .bg(bg)
                            .border(1.0, bg)
                            .children(|ui| {
                                ui.badge(text).tone(tone);
                            });
                    }
                    None => {
                        let node = ui.open(
                            Style::row()
                                .w(10.0)
                                .h(10.0)
                                .rounded(5.0)
                                .bg(dot_color)
                                .border(2.0, bg),
                            Content::Box,
                        );
                        let id = ui.next_id(Kind::Container);
                        ui.ctx.widgets.push((id, node));
                        ui.ctx.tree.close();
                    }
                });
            });
        out.expect("indicator content always renders")
    }
}

/// Horizontal or vertical divider with an optional label.
/// Created with [`Ui::divider`].
pub struct Divider<'u, 'a> {
    ui: &'u mut Ui<'a>,
    label: Option<String>,
    align_start: bool,
    align_end: bool,
}

impl<'a> Ui<'a> {
    /// Creates a [`Divider`] line with an optional centered/aligned text label.
    pub fn divider(&mut self) -> Divider<'_, 'a> {
        Divider {
            ui: self,
            label: None,
            align_start: false,
            align_end: false,
        }
    }
}

impl Divider<'_, '_> {
    /// Displays `text` inside the divider (e.g. `"OR"`).
    #[must_use]
    pub fn text(mut self, text: impl Display) -> Self {
        self.label = Some(text.to_string());
        self
    }

    /// Places the label near the start (`divider-start`).
    #[must_use]
    pub fn start(mut self) -> Self {
        self.align_start = true;
        self.align_end = false;
        self
    }

    /// Places the label near the end (`divider-end`).
    #[must_use]
    pub fn end(mut self) -> Self {
        self.align_end = true;
        self.align_start = false;
        self
    }

    /// Renders the divider.
    pub fn show(self) {
        let theme = self.ui.theme();
        match self.label {
            None => {
                self.ui.separator();
            }
            Some(label) => {
                self.ui.row().w_fill().items_center().gap(10).children(|ui| {
                    if !self.align_start {
                        ui.row().w_fill().h(1.0).bg(theme.border);
                    }
                    ui.text(&label).muted();
                    if !self.align_end {
                        ui.row().w_fill().h(1.0).bg(theme.border);
                    }
                });
            }
        }
    }
}
