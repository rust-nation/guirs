//! Desktop window chrome components: [`TitleBar`] and [`WindowControls`].

use std::fmt::Display;

use super::{IconName, Ui};

/// A cluster of desktop window caption buttons (minimize, maximize/restore, close, plus optional
/// fullscreen, always-on-top pin, and hide-to-tray buttons). Created with [`Ui::window_controls`].
pub struct WindowControls<'u, 'a> {
    ui: &'u mut Ui<'a>,
    minimizable: bool,
    maximizable: bool,
    closable: bool,
    fullscreen_button: bool,
    pin_button: bool,
    hide_button: bool,
    tab_stops: bool,
}

impl<'a> Ui<'a> {
    /// Creates a [`WindowControls`] button cluster for a custom desktop title bar.
    pub fn window_controls(&mut self) -> WindowControls<'_, 'a> {
        WindowControls {
            ui: self,
            minimizable: true,
            maximizable: true,
            closable: true,
            fullscreen_button: false,
            pin_button: false,
            hide_button: false,
            tab_stops: false,
        }
    }

    /// Creates a draggable [`TitleBar`] with safe insets, optional system menu button, title,
    /// and desktop window controls.
    pub fn title_bar(&mut self, title: impl Display) -> TitleBar<'_, 'a> {
        TitleBar {
            ui: self,
            title: title.to_string(),
            menu_button: false,
            controls: true,
            minimizable: true,
            maximizable: true,
            closable: true,
            fullscreen_button: false,
            pin_button: false,
            hide_button: false,
            tab_stops: false,
        }
    }
}

impl WindowControls<'_, '_> {
    /// Shows or hides the minimize button. Defaults to `true`.
    #[must_use]
    pub fn minimizable(mut self, show: bool) -> Self {
        self.minimizable = show;
        self
    }

    /// Shows or hides the maximize/restore button (with Windows 11 Snap Layouts). Defaults to
    /// `true`.
    #[must_use]
    pub fn maximizable(mut self, show: bool) -> Self {
        self.maximizable = show;
        self
    }

    /// Shows or hides the close button. Defaults to `true`.
    #[must_use]
    pub fn closable(mut self, show: bool) -> Self {
        self.closable = show;
        self
    }

    /// Shows or hides the optional fullscreen toggle button. Defaults to `false`.
    #[must_use]
    pub fn fullscreen_button(mut self, show: bool) -> Self {
        self.fullscreen_button = show;
        self
    }

    /// Shows or hides the optional always-on-top pin toggle button. Defaults to `false`.
    #[must_use]
    pub fn pin_button(mut self, show: bool) -> Self {
        self.pin_button = show;
        self
    }

    /// Shows or hides the optional hide-to-tray button. Defaults to `false`.
    #[must_use]
    pub fn hide_button(mut self, show: bool) -> Self {
        self.hide_button = show;
        self
    }

    /// Sets whether caption buttons participate in Tab traversal. Defaults to `false`.
    #[must_use]
    pub fn tab_stops(mut self, on: bool) -> Self {
        self.tab_stops = on;
        self
    }

    /// Renders the window control buttons.
    pub fn show(self) {
        let ui = self.ui;
        let maximized = ui.window_maximized();
        let fullscreen = ui.window_fullscreen();
        let pinned = ui.window_always_on_top();
        let tab_stops = self.tab_stops;

        ui.row()
            .flex_nowrap()
            .items_center()
            .gap(2)
            .shrink_0()
            .children(|ui| {
                if self.pin_button {
                    let label = if pinned { "Unpin window" } else { "Pin on top" };
                    let btn = ui
                        .button(label)
                        .icon(IconName::Pin)
                        .icon_only()
                        .small()
                        .when(pinned, |b| b.primary())
                        .when(!pinned, |b| b.ghost())
                        .tooltip(label)
                        .tab_stop(tab_stops);
                    if btn.clicked() {
                        ui.toggle_always_on_top();
                    }
                }

                if self.fullscreen_button {
                    let (label, icon) = if fullscreen {
                        ("Exit full screen", IconName::Shrink)
                    } else {
                        ("Full screen", IconName::Expand)
                    };
                    let btn = ui
                        .button(label)
                        .icon(icon)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip(label)
                        .tab_stop(tab_stops);
                    if btn.clicked() {
                        ui.toggle_fullscreen();
                    }
                }

                if self.hide_button {
                    let btn = ui
                        .button("Hide to tray")
                        .icon(IconName::EyeOff)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip("Hide to tray")
                        .tab_stop(tab_stops);
                    if btn.clicked() {
                        ui.hide_window();
                    }
                }

                if self.minimizable {
                    let btn = ui
                        .button("Minimize")
                        .icon(IconName::Minus)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip("Minimize")
                        .tab_stop(tab_stops);
                    if btn.clicked() {
                        ui.minimize_window();
                    }
                }

                if self.maximizable {
                    let (label, icon) = if maximized {
                        ("Restore", IconName::WindowRestore)
                    } else {
                        ("Maximize", IconName::WindowMaximize)
                    };
                    let btn = ui
                        .button(label)
                        .icon(icon)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip(label)
                        .tab_stop(tab_stops)
                        .maximize_button();
                    if btn.clicked() {
                        ui.toggle_window_maximized();
                    }
                }

                if self.closable {
                    let btn = ui
                        .button("Close")
                        .icon(IconName::Close)
                        .icon_only()
                        .ghost()
                        .small()
                        .tooltip("Close")
                        .tab_stop(tab_stops);
                    if btn.clicked() {
                        ui.request_close();
                    }
                }
            });
    }
}

/// A draggable desktop title bar with safe insets, optional menu button, title, custom content
/// slot, and window control buttons. Created with [`Ui::title_bar`].
pub struct TitleBar<'u, 'a> {
    ui: &'u mut Ui<'a>,
    title: String,
    menu_button: bool,
    controls: bool,
    minimizable: bool,
    maximizable: bool,
    closable: bool,
    fullscreen_button: bool,
    pin_button: bool,
    hide_button: bool,
    tab_stops: bool,
}

impl<'a> TitleBar<'_, 'a> {
    /// Shows or hides a leading system menu button (calls [`Ui::show_window_menu`]). Defaults to
    /// `false`.
    #[must_use]
    pub fn menu_button(mut self, show: bool) -> Self {
        self.menu_button = show;
        self
    }

    /// Shows or hides the window control button cluster. Defaults to `true`.
    #[must_use]
    pub fn controls(mut self, show: bool) -> Self {
        self.controls = show;
        self
    }

    /// Shows or hides the minimize button. Defaults to `true`.
    #[must_use]
    pub fn minimizable(mut self, show: bool) -> Self {
        self.minimizable = show;
        self
    }

    /// Shows or hides the maximize/restore button. Defaults to `true`.
    #[must_use]
    pub fn maximizable(mut self, show: bool) -> Self {
        self.maximizable = show;
        self
    }

    /// Shows or hides the close button. Defaults to `true`.
    #[must_use]
    pub fn closable(mut self, show: bool) -> Self {
        self.closable = show;
        self
    }

    /// Shows or hides the optional fullscreen toggle button. Defaults to `false`.
    #[must_use]
    pub fn fullscreen_button(mut self, show: bool) -> Self {
        self.fullscreen_button = show;
        self
    }

    /// Shows or hides the optional always-on-top pin toggle button. Defaults to `false`.
    #[must_use]
    pub fn pin_button(mut self, show: bool) -> Self {
        self.pin_button = show;
        self
    }

    /// Shows or hides the optional hide-to-tray button. Defaults to `false`.
    #[must_use]
    pub fn hide_button(mut self, show: bool) -> Self {
        self.hide_button = show;
        self
    }

    /// Sets whether caption buttons participate in Tab traversal. Defaults to `false`.
    #[must_use]
    pub fn tab_stops(mut self, on: bool) -> Self {
        self.tab_stops = on;
        self
    }

    /// Renders the title bar without extra custom content.
    pub fn show(self) {
        self.children(|_| {});
    }

    /// Renders the title bar with custom content (such as tabs or search) placed between the
    /// title and the window controls.
    ///
    /// # Panics
    ///
    /// Does not panic in practice; `content` always runs once.
    pub fn children<R>(self, content: impl FnOnce(&mut Ui<'a>) -> R) -> R {
        let theme = self.ui.theme();
        let insets = self.ui.title_bar_insets();
        let focused = self.ui.window_focused();
        let height = insets.height.max(theme.control_height + 4.0);
        let pl = insets.left.max(theme.spacing * 1.25);
        let pr = insets.right.max(theme.spacing * 0.75);
        let mut out = None;

        self.ui
            .row()
            .w_fill()
            .min_h(height)
            .flex_nowrap()
            .items_center()
            .justify_between()
            .gap(theme.spacing)
            .pl(pl)
            .pr(pr)
            .bg(theme.surface)
            .border_b(1.0, theme.border)
            .drag_window()
            .children(|ui| {
                ui.row()
                    .flex_nowrap()
                    .items_center()
                    .gap(theme.spacing * 0.75)
                    .min_w_0()
                    .children(|ui| {
                        if self.menu_button {
                            let btn = ui
                                .button("Window menu")
                                .icon(IconName::Menu)
                                .icon_only()
                                .ghost()
                                .small()
                                .tooltip("Window menu")
                                .tab_stop(self.tab_stops)
                                .response();
                            if btn.clicked() {
                                let at = btn.rect();
                                ui.show_window_menu(at.x, at.bottom());
                            }
                        }
                        ui.text(&self.title)
                            .text_sm()
                            .font_medium()
                            .truncate()
                            .when(!focused, |t| t.muted());
                    });

                ui.row()
                    .flex_1()
                    .flex_nowrap()
                    .items_center()
                    .justify_center()
                    .min_w_0()
                    .children(|ui| {
                        out = Some(content(ui));
                    });

                if self.controls {
                    ui.window_controls()
                        .minimizable(self.minimizable)
                        .maximizable(self.maximizable)
                        .closable(self.closable)
                        .fullscreen_button(self.fullscreen_button)
                        .pin_button(self.pin_button)
                        .hide_button(self.hide_button)
                        .tab_stops(self.tab_stops)
                        .show();
                }
            });

        out.expect("title bar content always runs")
    }
}
