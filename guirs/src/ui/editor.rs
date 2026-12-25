//! Structured Markdown/document editor with formatting toolbar and live counts.

use super::{IconName, Response, Ui};

/// A document editor with a formatting toolbar, multiline text area, and live word/character
/// counts. Created with [`Ui::editor`].
pub struct Editor<'u, 'a> {
    ui: &'u mut Ui<'a>,
    value: &'u mut String,
    placeholder: &'u str,
    rows: u32,
    show_toolbar: bool,
    show_counts: bool,
    disabled: bool,
}

impl<'a> Ui<'a> {
    /// Creates an [`Editor`] bound to `value`.
    ///
    /// # Examples
    ///
    /// ```
    /// # let mut doc = String::from("# Hello\n");
    /// # guirs::doctest::show(move |ui| {
    /// ui.editor(&mut doc).placeholder("Write something...").show();
    /// # });
    /// ```
    pub fn editor<'u>(&'u mut self, value: &'u mut String) -> Editor<'u, 'a> {
        Editor {
            ui: self,
            value,
            placeholder: "Write something...",
            rows: 10,
            show_toolbar: true,
            show_counts: true,
            disabled: false,
        }
    }
}

impl<'u, 'a> Editor<'u, 'a> {
    /// Sets the placeholder text shown while the buffer is empty.
    #[must_use]
    pub fn placeholder(mut self, placeholder: &'u str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Sets the visible row height of the text area (minimum 3).
    #[must_use]
    pub fn rows(mut self, rows: u32) -> Self {
        self.rows = rows.max(3);
        self
    }

    /// Shows or hides the top formatting toolbar.
    #[must_use]
    pub fn toolbar(mut self, show: bool) -> Self {
        self.show_toolbar = show;
        self
    }

    /// Shows or hides the bottom word/character/line counter bar.
    #[must_use]
    pub fn counts(mut self, show: bool) -> Self {
        self.show_counts = show;
        self
    }

    /// Disables editing and toolbar buttons.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Renders the editor and returns the text area's [`Response`].
    ///
    /// # Panics
    ///
    /// Does not panic in practice; the internal text area is always rendered.
    pub fn show(self) -> Response {
        let Editor {
            ui,
            value,
            placeholder,
            rows,
            show_toolbar,
            show_counts,
            disabled,
        } = self;

        let theme = ui.theme();
        let border = theme.border;
        let mut inserted = false;
        let mut area_response = None;

        ui.column()
            .w_fill()
            .bg(theme.background)
            .rounded(8)
            .border(1.0, border)
            .children(|ui| {
                if show_toolbar {
                    ui.row()
                        .w_fill()
                        .px(8)
                        .py(6)
                        .gap(4)
                        .items_center()
                        .bg(theme.surface)
                        .border_b(1.0, border)
                        .children(|ui| {
                            let actions = [
                                ("H1", "\n# "),
                                ("H2", "\n## "),
                                ("B", "**bold**"),
                                ("I", "*italic*"),
                                ("S", "~~strike~~"),
                                ("</>", "`code`"),
                                ("Quote", "\n> "),
                                ("List", "\n- "),
                                ("1.", "\n1. "),
                                ("HR", "\n---\n"),
                            ];
                            for (label, snippet) in actions {
                                if ui.button(label).small().ghost().disabled(disabled).clicked() {
                                    value.push_str(snippet);
                                    inserted = true;
                                }
                            }
                            ui.spacer();
                            if ui
                                .button("Clear")
                                .icon(IconName::Trash)
                                .small()
                                .ghost()
                                .disabled(disabled || value.is_empty())
                                .clicked()
                            {
                                value.clear();
                                inserted = true;
                            }
                        });
                }

                ui.column().w_fill().p(8).children(|ui| {
                    let resp = ui
                        .textarea(value)
                        .placeholder(placeholder)
                        .multiline(rows)
                        .disabled(disabled)
                        .w_fill()
                        .response();
                    area_response = Some(resp);
                });

                if show_counts {
                    let words = value.split_whitespace().count();
                    let chars = value.chars().count();
                    let lines = if value.is_empty() {
                        0
                    } else {
                        value.lines().count()
                    };
                    ui.row()
                        .w_fill()
                        .px(12)
                        .py(6)
                        .gap(12)
                        .items_center()
                        .bg(theme.surface)
                        .border_t(1.0, border)
                        .children(|ui| {
                            ui.text(format_args!("{words} words")).mono().muted();
                            ui.text(format_args!("{chars} chars")).mono().muted();
                            ui.text(format_args!("{lines} lines")).mono().muted();
                            ui.spacer();
                            if inserted {
                                ui.badge("Updated").success();
                            } else {
                                ui.badge("Markdown");
                            }
                        });
                }
            });

        area_response.expect("editor textarea always renders")
    }
}
