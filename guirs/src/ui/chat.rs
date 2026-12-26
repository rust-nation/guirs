//! Chat and grouped input components: [`Bubble`], [`Message`], [`Attachment`], [`InputOtp`],
//! and [`InputGroup`].
//!
//! Styled directly with `guirs` semantic [`Theme`](crate::Theme) tokens and utility builder
//! methods.

use std::fmt::Display;

use super::{IconName, Ui};

const DEFAULT_BUBBLE_MAX_WIDTH: f32 = 360.0;

/// A chat message bubble. Created with [`Ui::bubble`].
pub struct Bubble<'u, 'a> {
    ui: &'u mut Ui<'a>,
    text: String,
    outgoing: bool,
    timestamp: Option<String>,
    max_width: f32,
}

impl<'a> Ui<'a> {
    /// Creates a [`Bubble`] displaying `text`.
    pub fn bubble(&mut self, text: impl Display) -> Bubble<'_, 'a> {
        Bubble {
            ui: self,
            text: text.to_string(),
            outgoing: false,
            timestamp: None,
            max_width: DEFAULT_BUBBLE_MAX_WIDTH,
        }
    }
}

impl Bubble<'_, '_> {
    /// Aligns the bubble to the right with accent styling when `true`, or to the left with
    /// surface and border styling when `false`.
    #[must_use]
    pub fn outgoing(mut self, outgoing: bool) -> Self {
        self.outgoing = outgoing;
        self
    }

    /// Shows a muted timestamp beneath the bubble.
    #[must_use]
    pub fn timestamp(mut self, ts: impl Display) -> Self {
        self.timestamp = Some(ts.to_string());
        self
    }

    /// Sets the maximum bubble width in logical pixels. Defaults to `360.0`.
    #[must_use]
    pub fn max_width(mut self, px: f32) -> Self {
        self.max_width = px.max(40.0);
        self
    }

    /// Renders the chat bubble.
    pub fn show(self) {
        let theme = self.ui.theme();
        let align = if self.outgoing {
            self.ui.column().w_fill().gap(4).items_end()
        } else {
            self.ui.column().w_fill().gap(4).items_start()
        };
        align.children(|ui| {
            let box_row = if self.outgoing {
                ui.row()
                    .max_w(self.max_width)
                    .px(12)
                    .py(8)
                    .bg(theme.accent)
                    .rounded(theme.radius_lg)
            } else {
                ui.row()
                    .max_w(self.max_width)
                    .px(12)
                    .py(8)
                    .bg(theme.surface)
                    .rounded(theme.radius_lg)
                    .border(1.0, theme.border)
            };
            let text_color = if self.outgoing {
                theme.accent_foreground
            } else {
                theme.foreground
            };
            box_row.children(|ui| {
                ui.text(&self.text).text_color(text_color);
            });
            if let Some(ts) = &self.timestamp {
                ui.text(ts).text_xs().muted();
            }
        });
    }
}

/// A chat message combining an avatar, author label, optional timestamp, and bubble content.
/// Created with [`Ui::message`].
pub struct Message<'u, 'a> {
    ui: &'u mut Ui<'a>,
    author: String,
    text: String,
    outgoing: bool,
    timestamp: Option<String>,
}

impl<'a> Ui<'a> {
    /// Creates a [`Message`] from `author` with body `text`.
    pub fn message(&mut self, author: impl Display, text: impl Display) -> Message<'_, 'a> {
        Message {
            ui: self,
            author: author.to_string(),
            text: text.to_string(),
            outgoing: false,
            timestamp: None,
        }
    }
}

impl Message<'_, '_> {
    /// Aligns the message to the right with outgoing bubble styling when `true`.
    #[must_use]
    pub fn outgoing(mut self, outgoing: bool) -> Self {
        self.outgoing = outgoing;
        self
    }

    /// Shows a muted timestamp alongside the author name.
    #[must_use]
    pub fn timestamp(mut self, ts: impl Display) -> Self {
        self.timestamp = Some(ts.to_string());
        self
    }

    /// Renders the chat message.
    pub fn show(self) {
        let theme = self.ui.theme();
        let outer = if self.outgoing {
            self.ui
                .row()
                .w_fill()
                .flex_nowrap()
                .items_start()
                .justify_end()
                .gap(8)
        } else {
            self.ui
                .row()
                .w_fill()
                .flex_nowrap()
                .items_start()
                .gap(8)
        };
        outer.children(|ui| {
            if !self.outgoing {
                ui.avatar(&self.author).small();
            }
            let content = if self.outgoing {
                ui.column().gap(4).min_w_0().items_end()
            } else {
                ui.column().gap(4).min_w_0().items_start()
            };
            content.children(|ui| {
                ui.row().flex_nowrap().items_center().gap(6).children(|ui| {
                    if self.outgoing {
                        if let Some(ts) = &self.timestamp {
                            ui.text(ts).text_xs().muted();
                        }
                        ui.text(&self.author).text_sm().font_semibold();
                    } else {
                        ui.text(&self.author).text_sm().font_semibold();
                        if let Some(ts) = &self.timestamp {
                            ui.text(ts).text_xs().muted();
                        }
                    }
                });
                let bubble = if self.outgoing {
                    ui.row()
                        .max_w(DEFAULT_BUBBLE_MAX_WIDTH)
                        .px(12)
                        .py(8)
                        .bg(theme.accent)
                        .rounded(theme.radius_lg)
                } else {
                    ui.row()
                        .max_w(DEFAULT_BUBBLE_MAX_WIDTH)
                        .px(12)
                        .py(8)
                        .bg(theme.surface)
                        .rounded(theme.radius_lg)
                        .border(1.0, theme.border)
                };
                let text_color = if self.outgoing {
                    theme.accent_foreground
                } else {
                    theme.foreground
                };
                bubble.children(|ui| {
                    ui.text(&self.text).text_color(text_color);
                });
            });
            if self.outgoing {
                ui.avatar(&self.author).small();
            }
        });
    }
}

/// A compact file attachment chip with an icon, filename, size, and optional remove button.
/// Created with [`Ui::attachment`].
pub struct Attachment<'u, 'a> {
    ui: &'u mut Ui<'a>,
    filename: String,
    size: String,
    icon: IconName,
    removable: bool,
}

impl<'a> Ui<'a> {
    /// Creates an [`Attachment`] chip for `filename` with human-readable `size`.
    pub fn attachment(&mut self, filename: impl Display, size: impl Display) -> Attachment<'_, 'a> {
        Attachment {
            ui: self,
            filename: filename.to_string(),
            size: size.to_string(),
            icon: IconName::File,
            removable: true,
        }
    }
}

impl Attachment<'_, '_> {
    /// Overrides the leading icon. Defaults to [`IconName::File`].
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = icon;
        self
    }

    /// Shows or hides the trailing remove button. Defaults to `true`.
    #[must_use]
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Renders the attachment chip and returns `true` when the remove button is clicked.
    pub fn show(self) -> bool {
        let theme = self.ui.theme();
        let mut removed = false;
        self.ui
            .row()
            .flex_nowrap()
            .items_center()
            .gap(8)
            .px(10)
            .py(6)
            .bg(theme.surface)
            .rounded(theme.radius)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.icon(self.icon).size(16).text_color(theme.muted_foreground);
                ui.column().gap(1).min_w_0().children(|ui| {
                    ui.text(&self.filename).text_sm().font_medium().truncate();
                    ui.text(&self.size).text_xs().muted();
                });
                if self.removable
                    && ui
                        .button("Remove attachment")
                        .icon(IconName::Close)
                        .icon_only()
                        .tooltip("Remove attachment")
                        .ghost()
                        .small()
                        .clicked()
                {
                    removed = true;
                }
            });
        removed
    }
}

/// A one-time password input displaying single-character slots synced to a text input.
/// Created with [`Ui::input_otp`].
pub struct InputOtp<'u, 'a> {
    ui: &'u mut Ui<'a>,
    value: &'u mut String,
    digits: usize,
    disabled: bool,
}

impl<'a> Ui<'a> {
    /// Creates an [`InputOtp`] editing `value` with `digits` slots (clamped to `4..=8`).
    pub fn input_otp<'u>(&'u mut self, value: &'u mut String, digits: usize) -> InputOtp<'u, 'a> {
        InputOtp {
            ui: self,
            value,
            digits,
            disabled: false,
        }
    }
}

impl InputOtp<'_, '_> {
    /// Disables editing and dims the OTP slots when `true`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders the OTP slot boxes and synced input, returning `true` when `value` changed.
    pub fn show(self) -> bool {
        let theme = self.ui.theme();
        let digits = self.digits.clamp(4, 8);
        let chars: Vec<char> = self.value.chars().take(digits).collect();
        let active_index = chars.len().min(digits.saturating_sub(1));
        let slot_width = 40.0;
        let slot_height = 44.0;
        let gap = 8.0;
        let total_width = (digits as f32) * slot_width + (digits.saturating_sub(1) as f32) * gap;
        let mut changed = false;

        self.ui.column().gap(8).children(|ui| {
            ui.row()
                .flex_nowrap()
                .items_center()
                .gap(gap)
                .children(|ui| {
                    for idx in 0..digits {
                        let ch = chars.get(idx).copied();
                        let is_active = !self.disabled && idx == active_index;
                        let border_width = if is_active { 1.5 } else { 1.0 };
                        let border_color = if is_active {
                            theme.accent
                        } else {
                            theme.border
                        };
                        let bg = if self.disabled {
                            theme.muted
                        } else {
                            theme.surface
                        };
                        let text_color = if self.disabled {
                            theme.muted_foreground
                        } else {
                            theme.foreground
                        };
                        ui.row()
                            .flex_nowrap()
                            .w(slot_width)
                            .h(slot_height)
                            .items_center()
                            .justify_center()
                            .bg(bg)
                            .rounded(theme.radius)
                            .border(border_width, border_color)
                            .children(|ui| {
                                if let Some(c) = ch {
                                    let mut buf = [0u8; 4];
                                    let s = c.encode_utf8(&mut buf);
                                    ui.text(s).font_semibold().mono().text_color(text_color);
                                }
                            });
                    }
                });

            let input_changed = ui
                .text_input(self.value)
                .w(total_width)
                .max_length(digits)
                .mono()
                .placeholder("Enter code")
                .disabled(self.disabled)
                .changed();

            let filtered: String = self
                .value
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .take(digits)
                .collect();
            if filtered != *self.value {
                *self.value = filtered;
                changed = true;
            } else if input_changed {
                changed = true;
            }
        });

        changed
    }
}

/// A unified bordered text input with optional prefix and suffix addons.
/// Created with [`Ui::input_group`].
pub struct InputGroup<'u, 'a> {
    ui: &'u mut Ui<'a>,
    value: &'u mut String,
    prefix: Option<String>,
    suffix: Option<String>,
    placeholder: Option<String>,
    disabled: bool,
}

impl<'a> Ui<'a> {
    /// Creates an [`InputGroup`] editing `value`.
    pub fn input_group<'u>(&'u mut self, value: &'u mut String) -> InputGroup<'u, 'a> {
        InputGroup {
            ui: self,
            value,
            prefix: None,
            suffix: None,
            placeholder: None,
            disabled: false,
        }
    }
}

impl InputGroup<'_, '_> {
    /// Adds a muted prefix addon before the text input.
    #[must_use]
    pub fn prefix(mut self, text: impl Display) -> Self {
        self.prefix = Some(text.to_string());
        self
    }

    /// Adds a muted suffix addon after the text input.
    #[must_use]
    pub fn suffix(mut self, text: impl Display) -> Self {
        self.suffix = Some(text.to_string());
        self
    }

    /// Sets the placeholder text shown when `value` is empty.
    #[must_use]
    pub fn placeholder(mut self, text: impl Display) -> Self {
        self.placeholder = Some(text.to_string());
        self
    }

    /// Disables the input when `true`.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders the input group and returns `true` when `value` changed.
    pub fn show(self) -> bool {
        let theme = self.ui.theme();
        let mut changed = false;
        let bg = if self.disabled {
            theme.muted
        } else {
            theme.surface
        };
        self.ui
            .row()
            .w_fill()
            .flex_nowrap()
            .items_center()
            .gap(0)
            .bg(bg)
            .rounded(theme.radius)
            .border(1.0, theme.border)
            .overflow_hidden()
            .children(|ui| {
                if let Some(prefix) = &self.prefix {
                    ui.row()
                        .flex_nowrap()
                        .h(theme.control_height)
                        .px(12)
                        .items_center()
                        .justify_center()
                        .shrink_0()
                        .bg(theme.muted)
                        .border_r(1.0, theme.border)
                        .children(|ui| {
                            ui.text(prefix).text_sm().muted();
                        });
                }
                ui.row()
                    .flex_nowrap()
                    .flex_1()
                    .min_w_0()
                    .h(theme.control_height)
                    .px(12)
                    .items_center()
                    .children(|ui| {
                        let mut input = ui
                            .text_input(self.value)
                            .w_fill()
                            .unframed()
                            .disabled(self.disabled);
                        if let Some(placeholder) = &self.placeholder {
                            input = input.placeholder(placeholder);
                        }
                        if input.changed() {
                            changed = true;
                        }
                    });
                if let Some(suffix) = &self.suffix {
                    ui.row()
                        .flex_nowrap()
                        .h(theme.control_height)
                        .px(12)
                        .items_center()
                        .justify_center()
                        .shrink_0()
                        .bg(theme.muted)
                        .border_l(1.0, theme.border)
                        .children(|ui| {
                            ui.text(suffix).text_sm().muted();
                        });
                }
            });
        changed
    }
}
