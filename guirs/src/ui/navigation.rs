//! Navigation and data components: [`Carousel`], [`BarChart`],
//! [`CommandPalette`], and [`Questionnaire`].
//!
//! Styled directly with `guirs` semantic [`Theme`](crate::Theme) tokens and utility builder
//! methods.

use std::fmt::Display;

use guirs_render::Rect;

use super::{IconName, Kind, Spec, Tone, Ui};
use crate::input::CursorIcon;
use crate::style::{Sizing, Style};

/// A slide carousel with previous/next buttons and clickable dot indicators.
/// Created with [`Ui::carousel`].
pub struct Carousel<'u, 'a> {
    ui: &'u mut Ui<'a>,
    index: &'u mut usize,
    count: usize,
}

impl<'a> Ui<'a> {
    /// Creates a [`Carousel`] showing one slide at a time from `0..count`.
    pub fn carousel<'u>(&'u mut self, index: &'u mut usize, count: usize) -> Carousel<'u, 'a> {
        Carousel {
            ui: self,
            index,
            count,
        }
    }
}

impl<'a> Carousel<'_, 'a> {
    /// Renders the active slide inside a bordered card, with Prev/Next controls and clickable
    /// dot indicators underneath. Returns `true` when `index` changed.
    pub fn show(self, f: impl FnOnce(&mut Ui<'a>, usize)) -> bool {
        if self.count == 0 {
            return false;
        }
        let current = (*self.index).min(self.count - 1);
        let theme = self.ui.theme();
        let mut next_index = None;

        self.ui.column().w_fill().gap(10).children(|ui| {
            ui.column()
                .w_fill()
                .p(16)
                .bg(theme.surface)
                .rounded(theme.radius_lg)
                .border(1.0, theme.border)
                .children(|ui| {
                    f(ui, current);
                });

            ui.row()
                .w_fill()
                .flex_nowrap()
                .items_center()
                .justify_between()
                .gap(8)
                .children(|ui| {
                    if ui
                        .button("Prev")
                        .icon(IconName::ChevronLeft)
                        .outline()
                        .small()
                        .disabled(current == 0)
                        .clicked()
                    {
                        next_index = Some(current.saturating_sub(1));
                    }

                    ui.row()
                        .w_fill()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap(6)
                        .children(|ui| {
                            for i in 0..self.count {
                                let active = i == current;
                                let width = if active { 18.0 } else { 8.0 };
                                let hit_w = if active { 28.0 } else { 24.0 };
                                let fill = if active {
                                    theme.accent
                                } else {
                                    theme.muted_foreground.alpha(0.45)
                                };
                                let hover_fill = if active {
                                    theme.accent
                                } else {
                                    theme.muted_foreground.alpha(0.75)
                                };
                                let activated = ui.key(i, |ui| {
                                    let base = Style::row()
                                        .w(hit_w)
                                        .h(24.0)
                                        .items_center()
                                        .justify_center()
                                        .rounded(theme.radius)
                                        .cursor(CursorIcon::Pointer);
                                    let c = ui.chrome_with(
                                        Spec::default(),
                                        Kind::Button,
                                        accesskit::Role::Button,
                                        base,
                                    );
                                    let id = c.id;
                                    let clicked = c.response.clicked || c.activated;
                                    let dot_fill = if c.response.hovered {
                                        hover_fill
                                    } else {
                                        fill
                                    };
                                    ui.restyle(&c, base.focus_ring(&theme, c.ring));
                                    ui.nested(id, |ui| {
                                        ui.row()
                                            .w(width)
                                            .h(8.0)
                                            .rounded(4.0)
                                            .bg(dot_fill);
                                    });
                                    let label = ui.push_text(format_args!(
                                        "Slide {} of {}",
                                        i + 1,
                                        self.count
                                    ));
                                    ui.end(c, |a| {
                                        a.label = label;
                                        a.selected = Some(active);
                                        a.position_in_set = Some(i);
                                        a.size_of_set = Some(self.count);
                                    });
                                    clicked
                                });
                                if activated && !active {
                                    next_index = Some(i);
                                }
                            }
                        });

                    if ui
                        .button("Next")
                        .icon_end(IconName::ChevronRight)
                        .outline()
                        .small()
                        .disabled(current + 1 >= self.count)
                        .clicked()
                    {
                        next_index = Some(current + 1);
                    }
                });
        });

        if let Some(next) = next_index
            && next != *self.index
        {
            *self.index = next;
            true
        } else {
            false
        }
    }
}

/// A vertical bar chart rendered on a canvas with horizontal gridlines and muted labels.
/// Created with [`Ui::bar_chart`].
pub struct BarChart<'u, 'a> {
    ui: &'u mut Ui<'a>,
    bars: &'u [(&'u str, f32)],
    height: f32,
    tone: Tone,
}

impl<'a> Ui<'a> {
    /// Creates a [`BarChart`] displaying `(label, value)` pairs.
    pub fn bar_chart<'u>(&'u mut self, bars: &'u [(&'u str, f32)]) -> BarChart<'u, 'a> {
        BarChart {
            ui: self,
            bars,
            height: 140.0,
            tone: Tone::Accent,
        }
    }
}

impl BarChart<'_, '_> {
    /// Sets the chart canvas height in logical pixels (default `140.0`).
    #[must_use]
    pub fn height(mut self, px: f32) -> Self {
        self.height = px.max(24.0);
        self
    }

    /// Sets the semantic tone used to color the bars (default [`Tone::Accent`]).
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Renders the bar chart and its muted label row underneath.
    pub fn show(self) {
        let theme = self.ui.theme();
        let bar_color = match self.tone {
            Tone::Neutral => theme.muted_foreground,
            Tone::Accent => theme.accent,
            Tone::Success => theme.success,
            Tone::Warning => theme.warning,
            Tone::Danger => theme.danger,
        };
        let max_val = self
            .bars
            .iter()
            .map(|(_, value)| if value.is_finite() { value.max(0.0) } else { 0.0 })
            .fold(0.0_f32, f32::max);
        let scale = if max_val > 0.0 { max_val } else { 1.0 };

        let summary = if self.bars.is_empty() {
            String::from("No data")
        } else {
            self.bars
                .iter()
                .map(|(label, value)| format!("{label}: {value}"))
                .collect::<Vec<_>>()
                .join(", ")
        };

        self.ui.column().w_fill().gap(6).children(|ui| {
            ui.canvas(Sizing::FILL, self.height)
                .aria_label("Bar chart")
                .aria_description(summary)
                .paint(|p| {
                let (w, h) = p.size();
                let grid_color = p.theme().border;
                let top_pad = 6.0_f32;
                let bottom_pad = 2.0_f32;
                let plot_h = (h - top_pad - bottom_pad).max(1.0);

                for step in 0..=4 {
                    let y = top_pad + plot_h * (step as f32 / 4.0);
                    p.line((0.0, y), (w, y), 1.0, grid_color);
                }

                let count = self.bars.len();
                if count > 0 && w > 0.0 {
                    let slot = w / count as f32;
                    let gap = (slot * 0.25).clamp(2.0, 12.0);
                    let bar_w = (slot - gap).max(2.0);
                    let radius = (bar_w * 0.2).clamp(2.0, 6.0);
                    for (i, &(_, raw)) in self.bars.iter().enumerate() {
                        let value = if raw.is_finite() { raw.max(0.0) } else { 0.0 };
                        let frac = (value / scale).clamp(0.0, 1.0);
                        let bar_h = (frac * plot_h).max(if value > 0.0 { 2.0 } else { 0.0 });
                        if bar_h > 0.0 {
                            let x = i as f32 * slot + (slot - bar_w) * 0.5;
                            let y = top_pad + plot_h - bar_h;
                            p.rounded(
                                Rect::new(x, y, bar_w, bar_h),
                                [radius, radius, 0.0, 0.0],
                                bar_color,
                            );
                        }
                    }
                }
            });

            if !self.bars.is_empty() {
                ui.row()
                    .w_fill()
                    .flex_nowrap()
                    .items_center()
                    .children(|ui| {
                        for &(label, _) in self.bars {
                            ui.row().w_fill().justify_center().children(|ui| {
                                ui.text(label).text_sm().muted().truncate();
                            });
                        }
                    });
            }
        });
    }
}

struct CommandItem {
    label: String,
    shortcut: String,
    icon: Option<IconName>,
}

/// A searchable command palette with filtered items, optional icons, and shortcut badges.
/// Created with [`Ui::command`].
pub struct CommandPalette<'u, 'a> {
    ui: &'u mut Ui<'a>,
    query: &'u mut String,
    items: Vec<CommandItem>,
}

impl<'a> Ui<'a> {
    /// Creates a [`CommandPalette`] bound to `query`.
    pub fn command<'u>(&'u mut self, query: &'u mut String) -> CommandPalette<'u, 'a> {
        CommandPalette {
            ui: self,
            query,
            items: Vec::new(),
        }
    }
}

impl CommandPalette<'_, '_> {
    /// Appends a command item with a `label` and `shortcut` hint.
    #[must_use]
    pub fn item(mut self, label: impl Display, shortcut: impl Display) -> Self {
        self.items.push(CommandItem {
            label: label.to_string(),
            shortcut: shortcut.to_string(),
            icon: None,
        });
        self
    }

    /// Attaches an icon to the most recently added command item.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        if let Some(last) = self.items.last_mut() {
            last.icon = Some(icon);
        }
        self
    }

    /// Renders the command palette and returns `Some(original_index)` when an item is clicked.
    pub fn show(self) -> Option<usize> {
        let theme = self.ui.theme();
        let mut selected = None;

        self.ui
            .column()
            .w_fill()
            .bg(theme.surface)
            .rounded(theme.radius_lg)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.row()
                    .w_fill()
                    .flex_nowrap()
                    .items_center()
                    .gap(8)
                    .px(12)
                    .py(8)
                    .children(|ui| {
                        ui.icon(IconName::Search).text_color(theme.muted_foreground);
                        ui.text_input(&mut *self.query)
                            .placeholder("Type a command or search...")
                            .w_fill()
                            .unframed();
                    });

                ui.separator();

                let needle = self.query.trim().to_ascii_lowercase();
                let matches: Vec<(usize, &CommandItem)> = self
                    .items
                    .iter()
                    .enumerate()
                    .filter(|(_, item)| {
                        needle.is_empty()
                            || item.label.to_ascii_lowercase().contains(&needle)
                            || item.shortcut.to_ascii_lowercase().contains(&needle)
                    })
                    .collect();

                if matches.is_empty() {
                    ui.column().w_fill().p(16).children(|ui| {
                        ui.text("No matching commands.").text_sm().muted();
                    });
                } else {
                    ui.column().w_fill().p(6).gap(2).children(|ui| {
                        let list_c = ui.chrome_with(
                            Spec::idle(),
                            Kind::List,
                            accesskit::Role::ListBox,
                            Style::column().w_fill().gap(2),
                        );
                        let list_id = list_c.id;
                        ui.nested(list_id, |ui| {
                            for (orig_idx, item) in matches {
                                let picked = ui.key(orig_idx, |ui| {
                                    let base = Style::row()
                                        .w_fill()
                                        .flex_nowrap()
                                        .items_center()
                                        .justify_between()
                                        .gap(8)
                                        .px(10)
                                        .py(8)
                                        .rounded(theme.radius)
                                        .cursor(CursorIcon::Pointer);
                                    let c = ui.chrome_with(
                                        Spec::default(),
                                        Kind::Button,
                                        accesskit::Role::ListBoxOption,
                                        base,
                                    );
                                    let id = c.id;
                                    let clicked = c.response.clicked || c.activated;
                                    let active_bg = if c.response.hovered || c.focused {
                                        base.bg(theme.muted)
                                    } else {
                                        base
                                    };
                                    ui.restyle(&c, active_bg.focus_ring(&theme, c.ring));
                                    ui.nested(id, |ui| {
                                        ui.row()
                                            .flex_nowrap()
                                            .items_center()
                                            .gap(8)
                                            .children(|ui| {
                                                if let Some(icon) = item.icon {
                                                    ui.icon(icon)
                                                        .text_color(theme.muted_foreground);
                                                }
                                                ui.text(&item.label).text_sm();
                                            });
                                        if !item.shortcut.is_empty() {
                                            ui.kbd(&item.shortcut);
                                        }
                                    });
                                    let label = ui.push_text(&item.label);
                                    let desc = (!item.shortcut.is_empty())
                                        .then(|| ui.push_text(&item.shortcut));
                                    ui.end(c, |a| {
                                        a.label = label;
                                        if let Some(desc) = desc {
                                            a.description = desc;
                                        }
                                    });
                                    clicked
                                });
                                if picked {
                                    selected = Some(orig_idx);
                                }
                            }
                        });
                        ui.end(list_c, |_| {});
                    });
                }
            });

        selected
    }
}

/// A multi-step questionnaire card with step badge, progress bar, body slot, and navigation.
/// Created with [`Ui::questionnaire`].
pub struct Questionnaire<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: String,
    description: Option<String>,
    step: &'u mut usize,
    total: usize,
}

impl<'a> Ui<'a> {
    /// Creates a [`Questionnaire`] card tracking `step` out of `total` steps.
    pub fn questionnaire<'u>(
        &'u mut self,
        title: impl Display,
        step: &'u mut usize,
        total: usize,
    ) -> Questionnaire<'u, 'a> {
        Questionnaire {
            ui: self,
            title: title.to_string(),
            description: None,
            step,
            total,
        }
    }
}

impl<'a> Questionnaire<'_, 'a> {
    /// Sets a muted description displayed beneath the heading.
    #[must_use]
    pub fn description(mut self, desc: impl Display) -> Self {
        self.description = Some(desc.to_string());
        self
    }

    /// Renders the questionnaire card and returns `true` when `step` changed.
    pub fn show(self, body: impl FnOnce(&mut Ui<'a>)) -> bool {
        let theme = self.ui.theme();
        let total = self.total.max(1);
        let current = (*self.step).min(total - 1);
        let is_first = current == 0;
        let is_last = current + 1 >= total;
        let progress = (current + 1) as f64 / total as f64;
        let mut changed = false;

        self.ui
            .column()
            .w_fill()
            .p(20)
            .gap(14)
            .bg(theme.surface)
            .rounded(theme.radius_lg)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.column().w_fill().gap(8).children(|ui| {
                    ui.row()
                        .w_fill()
                        .flex_nowrap()
                        .items_center()
                        .justify_between()
                        .gap(8)
                        .children(|ui| {
                            ui.badge(format!("Step {} of {}", current + 1, total))
                                .tone(Tone::Accent);
                        });
                    ui.progress(progress);
                    ui.heading(&self.title);
                    if let Some(desc) = &self.description {
                        ui.text(desc).text_sm().muted();
                    }
                });

                ui.column().w_fill().gap(10).children(body);

                ui.separator();

                ui.row()
                    .w_fill()
                    .flex_nowrap()
                    .items_center()
                    .justify_between()
                    .gap(8)
                    .children(|ui| {
                        if ui.button("Back").outline().disabled(is_first).clicked() {
                            *self.step = current.saturating_sub(1);
                            changed = true;
                        }
                        let next_label = if is_last { "Finish" } else { "Next" };
                        if ui.button(next_label).primary().clicked() && !is_last {
                            *self.step = current + 1;
                            changed = true;
                        }
                    });
            });

        changed
    }
}
