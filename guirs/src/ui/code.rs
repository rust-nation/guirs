//! Code, trace, marker, and list-item components:
//! [`CodeBlock`], [`Trace`], [`Marker`], and [`Item`].
//!
//! Styled directly with `guirs` semantic [`Theme`](crate::Theme) tokens and utility builder
//! methods.

use std::fmt::Display;

use guirs_render::Color;

use super::{IconName, Kind, Spec, Tone, Ui};
use crate::input::CursorIcon;
use crate::style::Style;
use crate::theme::readable;
use crate::Theme;

/// Maps a semantic [`Tone`] to its foreground/accent color from `theme`.
fn tone_color(theme: &Theme, tone: Tone) -> Color {
    match tone {
        Tone::Neutral => theme.muted_foreground,
        Tone::Accent => theme.accent,
        Tone::Success => theme.success,
        Tone::Warning => theme.warning,
        Tone::Danger => theme.danger,
    }
}

/// A bordered code block with optional header, language badge, line numbers, and copy button.
/// Created with [`Ui::code_block`].
pub struct CodeBlock<'u, 'a> {
    ui: &'u mut Ui<'a>,
    code: String,
    language: Option<String>,
    title: Option<String>,
    line_numbers: bool,
    copyable: bool,
}

impl<'a> Ui<'a> {
    /// Creates a [`CodeBlock`] displaying `code` in a monospace surface.
    pub fn code_block(&mut self, code: impl Display) -> CodeBlock<'_, 'a> {
        CodeBlock {
            ui: self,
            code: code.to_string(),
            language: None,
            title: None,
            line_numbers: true,
            copyable: true,
        }
    }
}

impl CodeBlock<'_, '_> {
    /// Sets the language badge shown in the header bar (e.g. `"rust"`).
    #[must_use]
    pub fn language(mut self, lang: impl Display) -> Self {
        self.language = Some(lang.to_string());
        self
    }

    /// Sets an optional filename or title shown in the header bar.
    #[must_use]
    pub fn title(mut self, title: impl Display) -> Self {
        self.title = Some(title.to_string());
        self
    }

    /// Shows or hides right-aligned muted line numbers. Enabled by default.
    #[must_use]
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.line_numbers = show;
        self
    }

    /// Shows or hides the copy-to-clipboard button in the header. Enabled by default.
    #[must_use]
    pub fn copyable(mut self, show: bool) -> Self {
        self.copyable = show;
        self
    }

    /// Renders the code block and returns `true` when the copy button was clicked.
    pub fn show(self) -> bool {
        let theme = self.ui.theme();
        let show_header = self.title.is_some() || self.language.is_some() || self.copyable;
        let lines: Vec<&str> = if self.code.is_empty() {
            vec![""]
        } else {
            self.code.lines().collect()
        };
        let digits = lines.len().max(1).to_string().len();
        let gutter_width = (digits as f32 * 8.0 + 8.0).max(24.0);
        let mut copied = false;

        self.ui
            .column()
            .w_fill()
            .gap(0)
            .bg(theme.surface)
            .rounded(theme.radius_lg)
            .border(1.0, theme.border)
            .children(|ui| {
                if show_header {
                    ui.row()
                        .w_fill()
                        .flex_nowrap()
                        .items_center()
                        .justify_between()
                        .gap(8)
                        .px(12)
                        .py(8)
                        .bg(theme.muted)
                        .border_b(1.0, theme.border)
                        .children(|ui| {
                            ui.row()
                                .flex_nowrap()
                                .items_center()
                                .gap(8)
                                .children(|ui| {
                                    if let Some(title) = &self.title {
                                        ui.text(title).text_sm().font_medium().mono().truncate();
                                    }
                                    if let Some(lang) = &self.language {
                                        ui.badge(lang).tone(Tone::Neutral);
                                    }
                                });
                            if self.copyable
                                && ui
                                    .button("Copy")
                                    .small()
                                    .ghost()
                                    .icon(IconName::Copy)
                                    .clicked()
                            {
                                ui.copy_text(&self.code);
                                copied = true;
                            }
                        });
                }

                ui.column()
                    .w_fill()
                    .px(12)
                    .py(10)
                    .gap(2)
                    .children(|ui| {
                        for (idx, line) in lines.iter().enumerate() {
                            ui.row()
                                .w_fill()
                                .flex_nowrap()
                                .items_start()
                                .gap(12)
                                .children(|ui| {
                                    if self.line_numbers {
                                        ui.text(idx + 1)
                                            .mono()
                                            .text_sm()
                                            .muted()
                                            .tabular_nums(true)
                                            .text_right()
                                            .w(gutter_width);
                                    }
                                    let display = if line.is_empty() { " " } else { line };
                                    ui.text(display)
                                        .mono()
                                        .text_sm()
                                        .text_color(theme.foreground)
                                        .selectable();
                                });
                        }
                    });
            });

        copied
    }
}

struct TraceStep {
    name: String,
    duration: String,
    tone: Tone,
    detail: Option<String>,
}

/// A vertical execution trace timeline with status dots, connecting lines, and duration badges.
/// Created with [`Ui::trace`].
pub struct Trace<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: Option<String>,
    steps: Vec<TraceStep>,
}

impl<'a> Ui<'a> {
    /// Creates a [`Trace`] vertical timeline component.
    pub fn trace(&mut self) -> Trace<'_, 'a> {
        Trace {
            ui: self,
            title: None,
            steps: Vec::new(),
        }
    }
}

impl Trace<'_, '_> {
    /// Sets an optional header title above the timeline.
    #[must_use]
    pub fn title(mut self, title: impl Display) -> Self {
        self.title = Some(title.to_string());
        self
    }

    /// Appends a step with `name`, `duration` label, and semantic `tone`.
    #[must_use]
    pub fn step(
        mut self,
        name: impl Display,
        duration: impl Display,
        tone: Tone,
    ) -> Self {
        self.steps.push(TraceStep {
            name: name.to_string(),
            duration: duration.to_string(),
            tone,
            detail: None,
        });
        self
    }

    /// Attaches detail text to the most recently added step.
    ///
    /// Has no effect if no step has been added yet.
    #[must_use]
    pub fn detail(mut self, detail: impl Display) -> Self {
        if let Some(last) = self.steps.last_mut() {
            last.detail = Some(detail.to_string());
        }
        self
    }

    /// Renders the vertical trace timeline.
    pub fn show(self) {
        let theme = self.ui.theme();
        let last_index = self.steps.len().saturating_sub(1);

        self.ui
            .column()
            .w_fill()
            .gap(0)
            .px(16)
            .py(12)
            .bg(theme.surface)
            .rounded(theme.radius_lg)
            .border(1.0, theme.border)
            .children(|ui| {
                if let Some(title) = &self.title {
                    ui.row()
                        .w_fill()
                        .flex_nowrap()
                        .items_center()
                        .pb(10)
                        .mb(10)
                        .border_b(1.0, theme.border)
                        .children(|ui| {
                            ui.text(title).font_semibold().text_color(theme.foreground);
                        });
                }

                for (idx, step) in self.steps.iter().enumerate() {
                    let is_last = idx == last_index;
                    let dot_color = tone_color(&theme, step.tone);

                    ui.row()
                        .w_fill()
                        .flex_nowrap()
                        .items_stretch()
                        .gap(10)
                        .children(|ui| {
                            // Timeline rail: status dot + connecting vertical line.
                            ui.column()
                                .w(12.0)
                                .shrink_0()
                                .items_center()
                                .gap(0)
                                .children(|ui| {
                                    ui.row()
                                        .w(10.0)
                                        .h(10.0)
                                        .mt(4.0)
                                        .shrink_0()
                                        .rounded(5.0)
                                        .bg(dot_color);
                                    if !is_last {
                                        ui.row()
                                            .w(2.0)
                                            .h_fill()
                                            .min_h(16.0)
                                            .mt(4.0)
                                            .bg(theme.border);
                                    }
                                });

                            // Step content: name, duration badge, and optional detail.
                            ui.column()
                                .w_fill()
                                .gap(2)
                                .pb(if is_last { 0.0 } else { 12.0 })
                                .children(|ui| {
                                    ui.row()
                                        .w_fill()
                                        .flex_nowrap()
                                        .items_center()
                                        .justify_between()
                                        .gap(8)
                                        .children(|ui| {
                                            ui.text(&step.name)
                                                .font_medium()
                                                .text_color(theme.foreground);
                                            if !step.duration.is_empty() {
                                                ui.badge(&step.duration).tone(step.tone);
                                            }
                                        });
                                    if let Some(detail) = &step.detail {
                                        ui.text(detail).text_sm().muted();
                                    }
                                });
                        });
                }
            });
    }
}

/// A horizontal labeled marker line with a pill containing an optional icon or colored dot.
/// Created with [`Ui::marker`].
pub struct Marker<'u, 'a> {
    ui: &'u mut Ui<'a>,
    label: String,
    tone: Tone,
    icon: Option<IconName>,
}

impl<'a> Ui<'a> {
    /// Creates a [`Marker`] horizontal labeled divider/pill.
    pub fn marker(&mut self, label: impl Display) -> Marker<'_, 'a> {
        Marker {
            ui: self,
            label: label.to_string(),
            tone: Tone::Accent,
            icon: None,
        }
    }
}

impl Marker<'_, '_> {
    /// Sets the semantic tone used for the marker line, dot/icon, and pill.
    /// Defaults to [`Tone::Accent`].
    #[must_use]
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }

    /// Sets an optional icon inside the marker pill (replaces the status dot).
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Renders the horizontal marker line and pill.
    pub fn show(self) {
        let theme = self.ui.theme();
        let color = tone_color(&theme, self.tone);
        let line_color = color.alpha(0.4);
        let pill_bg = color.alpha(0.12);
        let pill_bg_opaque = theme.surface.mix(color, 0.12);
        let pill_text = readable(color, pill_bg_opaque, theme.foreground);
        let pill_border = color.alpha(0.35);

        self.ui
            .row()
            .w_fill()
            .flex_nowrap()
            .items_center()
            .gap(8)
            .children(|ui| {
                ui.row().w_fill().h(1.0).bg(line_color);
                ui.row()
                    .shrink_0()
                    .flex_nowrap()
                    .items_center()
                    .gap(6)
                    .px(10)
                    .py(4)
                    .rounded(9999.0)
                    .bg(pill_bg)
                    .border(1.0, pill_border)
                    .children(|ui| {
                        if let Some(icon) = self.icon {
                            ui.icon(icon).size(12.0).text_color(pill_text);
                        } else {
                            ui.row()
                                .w(6.0)
                                .h(6.0)
                                .shrink_0()
                                .rounded(3.0)
                                .bg(color);
                        }
                        ui.text(&self.label)
                            .text_xs()
                            .font_medium()
                            .text_color(pill_text);
                    });
                ui.row().w_fill().h(1.0).bg(line_color);
            });
    }
}

/// A bordered clickable surface row with optional leading icon, title, description, badge,
/// and trailing muted text. Created with [`Ui::item`].
pub struct Item<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: String,
    description: Option<String>,
    icon: Option<IconName>,
    badge: Option<String>,
    trailing: Option<String>,
}

impl<'a> Ui<'a> {
    /// Creates an [`Item`] bordered surface row.
    pub fn item(&mut self, title: impl Display) -> Item<'_, 'a> {
        Item {
            ui: self,
            title: title.to_string(),
            description: None,
            icon: None,
            badge: None,
            trailing: None,
        }
    }
}

impl Item<'_, '_> {
    /// Adds a muted description line beneath the title.
    #[must_use]
    pub fn description(mut self, desc: impl Display) -> Self {
        self.description = Some(desc.to_string());
        self
    }

    /// Adds a leading icon at the start of the row.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds a badge pill on the trailing side of the row.
    #[must_use]
    pub fn badge(mut self, text: impl Display) -> Self {
        self.badge = Some(text.to_string());
        self
    }

    /// Adds muted trailing text at the end of the row.
    #[must_use]
    pub fn trailing(mut self, text: impl Display) -> Self {
        self.trailing = Some(text.to_string());
        self
    }

    /// Renders the item row and returns `true` when it was clicked or activated via keyboard.
    pub fn show(self) -> bool {
        let ui = self.ui;
        let theme = ui.theme();
        let base = Style::row()
            .w_fill()
            .flex_nowrap()
            .items_center()
            .justify_between()
            .gap(12)
            .px(14)
            .py(10)
            .bg(theme.surface)
            .rounded(theme.radius)
            .border(1.0, theme.border)
            .cursor(CursorIcon::Pointer);
        let c = ui.chrome_with(Spec::default(), Kind::Button, accesskit::Role::Button, base);
        let id = c.id;
        let activated = c.response.clicked || c.activated;
        let styled = if c.response.hovered {
            base.bg(theme.muted).border(1.0, theme.border_strong)
        } else {
            base
        };
        ui.restyle(&c, styled.focus_ring(&theme, c.ring));
        ui.nested(id, |ui| {
            ui.row()
                .w_fill()
                .flex_nowrap()
                .items_center()
                .gap(10)
                .children(|ui| {
                    if let Some(icon) = self.icon {
                        ui.icon(icon).size(16.0).text_color(theme.muted_foreground);
                    }
                    ui.column()
                        .w_fill()
                        .gap(2)
                        .children(|ui| {
                            ui.text(&self.title)
                                .font_medium()
                                .text_color(theme.foreground);
                            if let Some(desc) = &self.description {
                                ui.text(desc).text_sm().muted();
                            }
                        });
                });

            if self.badge.is_some() || self.trailing.is_some() {
                ui.row()
                    .shrink_0()
                    .flex_nowrap()
                    .items_center()
                    .gap(8)
                    .children(|ui| {
                        if let Some(badge) = &self.badge {
                            ui.badge(badge).tone(Tone::Neutral);
                        }
                        if let Some(trailing) = &self.trailing {
                            ui.text(trailing).text_sm().muted();
                        }
                    });
            }
        });
        let label = ui.push_text(&self.title);
        let desc = self.description.as_deref().map(|d| ui.push_text(d));
        ui.end(c, |a| {
            a.label = label;
            if let Some(desc) = desc {
                a.description = desc;
            }
        });

        activated
    }
}
