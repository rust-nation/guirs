//! Storybook workshop host with optional live hot-reloading via `hot-lib-reloader`.
//!
//! Run normally:
//! `cargo run -p guirs-storybook`
//!
//! Run with live hot-reloading (edit `guirs/stories/storybook/stories.rs` and rebuild `--lib`):
//! `cargo run -p guirs-storybook --features reload`
//! `cargo build -p guirs-storybook --lib` (or `cargo watch -w guirs/stories/storybook -x "build -p guirs-storybook --lib"`)
//!
//! Optional `wgpu` presenter:
//! `cargo run -p guirs-storybook --features "reload,gpu"`

use guirs::{App, Appearance, BaseColor, Color, IconName, Options, Theme, Ui};
use storybook_lib::{ActionLog, Story, StoryId, StoryState};

#[cfg(feature = "reload")]
#[allow(unsafe_code)]
#[hot_lib_reloader::hot_module(
    dylib = "storybook_lib",
    lib_dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../target/debug")
)]
mod hot_lib {
    use guirs::Ui;
    pub use storybook_lib::{ActionLog, StoryId, StoryState};
    hot_functions_from_file!("storybook/src/lib.rs");

    #[lib_change_subscription]
    pub fn subscribe() -> hot_lib_reloader::LibReloadObserver {}
}

#[cfg(feature = "reload")]
fn call_render_story(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    hot_lib::render_story(id, ui, state, log);
}

#[cfg(not(feature = "reload"))]
fn call_render_story(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    storybook_lib::render_story(id, ui, state, log);
}

#[cfg(feature = "reload")]
fn call_render_controls(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    hot_lib::render_controls(id, ui, state, log);
}

#[cfg(not(feature = "reload"))]
fn call_render_controls(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    storybook_lib::render_controls(id, ui, state, log);
}

#[cfg(feature = "reload")]
fn call_render_docs(id: StoryId, ui: &mut Ui<'_>, log: &mut ActionLog) {
    hot_lib::render_docs(id, ui, log);
}

#[cfg(not(feature = "reload"))]
fn call_render_docs(id: StoryId, ui: &mut Ui<'_>, log: &mut ActionLog) {
    storybook_lib::render_docs(id, ui, log);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ThemePreset {
    Default,
    Cupcake,
    Emerald,
    Nord,
    Winter,
    Cyberpunk,
    Dracula,
    Synthwave,
    Coffee,
}

impl ThemePreset {
    const ALL: [(ThemePreset, &str); 9] = [
        (ThemePreset::Default, "Default"),
        (ThemePreset::Cupcake, "Cupcake"),
        (ThemePreset::Emerald, "Emerald"),
        (ThemePreset::Nord, "Nord"),
        (ThemePreset::Winter, "Winter"),
        (ThemePreset::Cyberpunk, "Cyberpunk"),
        (ThemePreset::Dracula, "Dracula"),
        (ThemePreset::Synthwave, "Synthwave"),
        (ThemePreset::Coffee, "Coffee"),
    ];

    fn pair(self) -> (Theme, Theme) {
        match self {
            ThemePreset::Default => (Theme::light(), Theme::dark()),
            ThemePreset::Cupcake => (Theme::cupcake(), Theme::dark()),
            ThemePreset::Emerald => (Theme::emerald(), Theme::dark()),
            ThemePreset::Nord => (Theme::nord(), Theme::dark()),
            ThemePreset::Winter => (Theme::winter(), Theme::dark()),
            ThemePreset::Cyberpunk => (Theme::cyberpunk(), Theme::dark()),
            ThemePreset::Dracula => (Theme::light(), Theme::dracula()),
            ThemePreset::Synthwave => (Theme::light(), Theme::synthwave()),
            ThemePreset::Coffee => (Theme::light(), Theme::coffee()),
        }
    }

    fn is_dark_preset(self) -> Option<bool> {
        match self {
            ThemePreset::Dracula | ThemePreset::Synthwave | ThemePreset::Coffee => Some(true),
            ThemePreset::Cupcake
            | ThemePreset::Emerald
            | ThemePreset::Nord
            | ThemePreset::Winter
            | ThemePreset::Cyberpunk => Some(false),
            ThemePreset::Default => None,
        }
    }
}

const ACCENTS: [(Color, &str); 5] = [
    (Color::hex(0x2563eb), "Blue"),
    (Color::hex(0x16a34a), "Green"),
    (Color::hex(0x7c3aed), "Violet"),
    (Color::hex(0xea580c), "Orange"),
    (Color::hex(0xdb2777), "Pink"),
];

const BASES: [(BaseColor, &str); 4] = [
    (BaseColor::Zinc, "Zinc"),
    (BaseColor::Slate, "Slate"),
    (BaseColor::Neutral, "Neutral"),
    (BaseColor::Stone, "Stone"),
];

fn category_icon(category: &str) -> IconName {
    match category {
        "Actions" => IconName::Star,
        "Inputs" => IconName::Edit,
        "Display" => IconName::Eye,
        "Feedback" => IconName::Bell,
        "Navigation" => IconName::List,
        "Overlays" => IconName::Layers,
        "Data" => IconName::Folder,
        _ => IconName::File,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Viewport {
    Full,
    Desktop,
    Tablet,
    Mobile,
}

impl Viewport {
    const ALL: [(Viewport, &str); 4] = [
        (Viewport::Full, "Full"),
        (Viewport::Desktop, "1024px"),
        (Viewport::Tablet, "768px"),
        (Viewport::Mobile, "390px"),
    ];

    fn max_width(self) -> Option<f32> {
        match self {
            Viewport::Full => None,
            Viewport::Desktop => Some(1024.0),
            Viewport::Tablet => Some(768.0),
            Viewport::Mobile => Some(390.0),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Viewport::Full => "Full width",
            Viewport::Desktop => "Desktop · 1024px",
            Viewport::Tablet => "Tablet · 768px",
            Viewport::Mobile => "Mobile · 390px",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StageBackground {
    Theme,
    Light,
    Dark,
    Subtle,
}

impl StageBackground {
    const ALL: [(StageBackground, &str); 4] = [
        (StageBackground::Theme, "Surface"),
        (StageBackground::Light, "Light"),
        (StageBackground::Dark, "Dark"),
        (StageBackground::Subtle, "Muted"),
    ];

    fn color(self, theme: &Theme) -> Color {
        match self {
            StageBackground::Theme => theme.background,
            StageBackground::Light => Color::hex(0xfafafa),
            StageBackground::Dark => Color::hex(0x111216),
            StageBackground::Subtle => theme.surface,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PanelTab {
    Controls,
    Actions,
    Docs,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ResponsiveLayout {
    window_w: f32,
    window_h: f32,
    /// True when the sidebar collapses into a toggleable panel instead of sitting inline.
    compact_nav: bool,
    /// True when the toolbar wraps controls cleanly onto multiple rows.
    compact_toolbar: bool,
    /// Width of the inline sidebar when shown.
    sidebar_w: f32,
    /// Available horizontal width for the main content pane.
    content_w: f32,
    /// Height budget for the collapsible navigation panel on narrow windows.
    nav_drawer_h: f32,
    /// Padding around the stage scroll area.
    stage_pad: f32,
    /// Padding inside the story card.
    card_pad: f32,
    /// Horizontal padding inside the addon panel.
    panel_pad_x: f32,
    /// Minimum, maximum, and clamped height for the resizable stage split.
    stage_min_h: f32,
    stage_max_h: f32,
    stage_height: f32,
    /// Maximum allowed width for the story card, clamped to the visible stage.
    stage_card_max_w: Option<f32>,
}

impl ResponsiveLayout {
    fn compute(
        window_w: f32,
        window_h: f32,
        sidebar_open: bool,
        desired_stage_h: f32,
        viewport: Viewport,
    ) -> Self {
        let window_w = window_w.max(320.0);
        let window_h = window_h.max(360.0);
        let compact_nav = window_w < 860.0;
        let compact_toolbar = window_w < 1080.0;
        let sidebar_w = if compact_nav {
            window_w
        } else if window_w < 1100.0 {
            216.0
        } else {
            248.0
        };
        let inline_sidebar_w = if !compact_nav && sidebar_open {
            sidebar_w
        } else {
            0.0
        };
        let content_w = (window_w - inline_sidebar_w).max(240.0);

        let (stage_pad, card_pad, panel_pad_x) = if content_w < 520.0 {
            (12.0, 14.0, 10.0)
        } else if content_w < 760.0 {
            (18.0, 20.0, 14.0)
        } else {
            (28.0, 28.0, 16.0)
        };

        let toolbar_est_h = if compact_toolbar { 92.0 } else { 48.0 };
        let body_h = (window_h - toolbar_est_h).max(200.0);
        let nav_drawer_h = (body_h * 0.55).clamp(180.0, 360.0);
        let stage_min_h = (body_h * 0.28).clamp(110.0, 180.0);
        let panel_min_h = (body_h * 0.22).clamp(110.0, 180.0);
        let stage_max_h = (body_h - panel_min_h).max(stage_min_h + 1.0);
        let stage_height = desired_stage_h.clamp(stage_min_h, stage_max_h);

        let inner_stage_w = (content_w - stage_pad * 2.0).max(160.0);
        let stage_card_max_w = viewport.max_width().map(|w| w.min(inner_stage_w));

        Self {
            window_w,
            window_h,
            compact_nav,
            compact_toolbar,
            sidebar_w,
            content_w,
            nav_drawer_h,
            stage_pad,
            card_pad,
            panel_pad_x,
            stage_min_h,
            stage_max_h,
            stage_height,
            stage_card_max_w,
        }
    }
}

struct Storybook {
    selected: StoryId,
    search: String,
    viewport: Viewport,
    stage_bg: StageBackground,
    centered: bool,
    dark: bool,
    preset: ThemePreset,
    base_color: BaseColor,
    accent: Color,
    compact: bool,
    sidebar_open: bool,
    nav_drawer_open: bool,
    panel_open: bool,
    panel_tab: PanelTab,
    stage_height: f32,
    copied_notice: bool,
    #[cfg(feature = "reload")]
    reload_count: u32,
    #[cfg(feature = "reload")]
    reload_counter: std::sync::Arc<std::sync::atomic::AtomicU32>,
    #[cfg(feature = "reload")]
    pending_reload: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(feature = "reload")]
    cleared_tx: std::sync::mpsc::Sender<()>,
    #[cfg(feature = "reload")]
    waker_slot: std::sync::Arc<std::sync::OnceLock<guirs::Waker>>,
    state: StoryState,
    actions: ActionLog,
    theme_dirty: bool,
}

impl Storybook {
    fn new(initial: StoryId) -> Self {
        Self {
            selected: initial,
            search: String::new(),
            viewport: Viewport::Full,
            stage_bg: StageBackground::Subtle,
            centered: true,
            dark: false,
            preset: ThemePreset::Default,
            base_color: BaseColor::Zinc,
            accent: ACCENTS[0].0,
            compact: false,
            sidebar_open: true,
            nav_drawer_open: false,
            panel_open: true,
            panel_tab: PanelTab::Controls,
            stage_height: 460.0,
            copied_notice: false,
            #[cfg(feature = "reload")]
            reload_count: 0,
            #[cfg(feature = "reload")]
            reload_counter: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0)),
            #[cfg(feature = "reload")]
            pending_reload: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            #[cfg(feature = "reload")]
            cleared_tx: {
                let (tx, _rx) = std::sync::mpsc::channel();
                tx
            },
            #[cfg(feature = "reload")]
            waker_slot: std::sync::Arc::new(std::sync::OnceLock::new()),
            state: StoryState::default(),
            actions: ActionLog::default(),
            theme_dirty: false,
        }
    }

    fn start_watcher(&mut self) {
        #[cfg(feature = "reload")]
        {
            let (tx, rx) = std::sync::mpsc::channel();
            self.cleared_tx = tx;
            let counter = self.reload_counter.clone();
            let pending = self.pending_reload.clone();
            let waker_slot = self.waker_slot.clone();
            std::thread::spawn(move || {
                let observer = hot_lib::subscribe();
                loop {
                    let block = observer.wait_for_about_to_reload();
                    // Signal and wake the UI thread to drop any Box<dyn Any> / drag payload
                    // created by the outgoing dylib before unloading it.
                    pending.store(true, std::sync::atomic::Ordering::Release);
                    if let Some(waker) = waker_slot.get() {
                        waker.wake();
                    }
                    let _ = rx.recv_timeout(std::time::Duration::from_secs(2));
                    pending.store(false, std::sync::atomic::Ordering::Release);
                    drop(block);
                    observer.wait_for_reload();
                    counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if let Some(waker) = waker_slot.get() {
                        waker.wake();
                    }
                }
            });
        }
    }

    fn poll_reload(&mut self, ui: &mut Ui<'_>) {
        #[cfg(feature = "reload")]
        {
            let _ = self.waker_slot.get_or_init(|| ui.waker());
            if self
                .pending_reload
                .load(std::sync::atomic::Ordering::Acquire)
            {
                ui.clear_dynamic_state();
                let _ = self.cleared_tx.send(());
            }
            let seen = self
                .reload_counter
                .load(std::sync::atomic::Ordering::Relaxed);
            if seen > self.reload_count {
                self.reload_count = seen;
                self.actions
                    .push("hot-reload", format!("reloaded #{}", self.reload_count));
            }
        }
        #[cfg(not(feature = "reload"))]
        let _ = ui;
    }

    fn apply_theme(&mut self, ui: &mut Ui<'_>) {
        if self.theme_dirty {
            let appearance = if self.dark {
                Appearance::Dark
            } else {
                Appearance::Light
            };
            let (light, dark) = self.preset.pair();
            let tune = |base: Theme| {
                let theme = if self.preset == ThemePreset::Default {
                    base.with_base_color(self.base_color)
                        .with_accent(self.accent)
                } else {
                    base
                };
                if self.compact {
                    theme.compact()
                } else {
                    theme
                }
            };
            ui.set_appearance(appearance);
            ui.set_themes(tune(light), tune(dark));
            self.theme_dirty = false;
        }
    }

    fn sidebar_contents(&mut self, ui: &mut Ui<'_>, close_on_select: bool) {
        let query = self.search.trim().to_ascii_lowercase();
        let all = Story::ALL;

        ui.column()
            .w_fill()
            .px(14)
            .pt(14)
            .pb(10)
            .gap(10)
            .children(|ui| {
                ui.row().w_fill().items_center().gap(8).children(|ui| {
                    ui.badge("SB").primary();
                    ui.heading("Storybook");
                    ui.spacer();
                    ui.badge(format_args!("{}", all.len()));
                });
                ui.text_input(&mut self.search)
                    .placeholder("Filter stories...")
                    .w_fill()
                    .small();
            });

        ui.separator();

        ui.scroll().fill().px(8).py(6).gap(1).children(|ui| {
            let mut shown_any = false;
            let mut last_category = "";
            for story in all {
                if !query.is_empty() {
                    let hay = format!(
                        "{} {} {} {}",
                        story.category, story.component, story.name, story.slug
                    )
                    .to_ascii_lowercase();
                    if !hay.contains(&query) {
                        continue;
                    }
                }
                shown_any = true;
                if story.category != last_category {
                    last_category = story.category;
                    ui.sidebar_label(story.category);
                }
                let label = if story.name == "Variants" || story.name == "Default" {
                    story.component.to_owned()
                } else {
                    format!("{} · {}", story.component, story.name)
                };
                if ui
                    .sidebar_item(&mut self.selected, story.id, &label)
                    .icon(category_icon(story.category))
                    .changed()
                {
                    self.copied_notice = false;
                    if close_on_select {
                        self.nav_drawer_open = false;
                    }
                    self.actions.push(
                        "story/select",
                        format!("{} / {}", story.component, story.name),
                    );
                }
            }
            if !shown_any {
                ui.column().w_fill().py(24).children(|ui| {
                    ui.empty("No matching stories");
                });
            }
        });
    }

    fn sidebar(&mut self, ui: &mut Ui<'_>, layout: ResponsiveLayout) {
        let theme = ui.theme();
        let divider = theme.border;

        ui.column()
            .w(layout.sidebar_w)
            .h_fill()
            .bg(theme.surface)
            .border_r(1.0, divider)
            .children(|ui| {
                self.sidebar_contents(ui, false);
            });
    }

    fn nav_drawer(&mut self, ui: &mut Ui<'_>, layout: ResponsiveLayout) {
        let theme = ui.theme();
        let divider = theme.border;

        ui.column()
            .w_fill()
            .h(layout.nav_drawer_h)
            .bg(theme.surface)
            .border_b(1.0, divider)
            .children(|ui| {
                self.sidebar_contents(ui, true);
            });
    }

    fn toolbar(&mut self, ui: &mut Ui<'_>, story: &Story, layout: ResponsiveLayout) {
        let theme = ui.theme();
        let divider = theme.border;
        let pad_x = if layout.content_w < 520.0 { 10 } else { 16 };

        ui.row()
            .w_fill()
            .flex_wrap()
            .px(pad_x)
            .py(8)
            .gap(8)
            .items_center()
            .bg(theme.surface)
            .border_b(1.0, divider)
            .children(|ui| {
                if layout.compact_nav {
                    if ui
                        .button("Stories")
                        .icon(IconName::Menu)
                        .small()
                        .outline()
                        .clicked()
                    {
                        self.nav_drawer_open = !self.nav_drawer_open;
                    }
                } else {
                    let nav_icon = if self.sidebar_open {
                        IconName::Sidebar
                    } else {
                        IconName::SidebarCollapsed
                    };
                    if ui
                        .button("Toggle sidebar")
                        .icon(nav_icon)
                        .icon_only()
                        .small()
                        .ghost()
                        .tooltip("Toggle sidebar")
                        .clicked()
                    {
                        self.sidebar_open = !self.sidebar_open;
                    }
                }

                ui.breadcrumb().children(|b| {
                    if !layout.compact_toolbar {
                        b.item(story.category);
                    }
                    b.item(story.component);
                    if layout.content_w >= 520.0 {
                        b.item(story.name);
                    }
                });

                #[cfg(feature = "reload")]
                {
                    if self.reload_count > 0 {
                        ui.badge(format_args!("Hot #{}", self.reload_count))
                            .success();
                    } else {
                        ui.badge("Hot").primary();
                    }
                }

                if !layout.compact_toolbar {
                    ui.spacer();
                }

                ui.select(&mut self.viewport, &Viewport::ALL).small();
                ui.select(&mut self.stage_bg, &StageBackground::ALL).small();

                let theme_trigger = ui
                    .button("Theme")
                    .icon(IconName::Settings)
                    .small()
                    .outline()
                    .response();
                ui.popover(&theme_trigger).children(|ui| {
                    ui.column().w(220).p(12).gap(10).children(|ui| {
                        ui.text("Appearance").muted();
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text("Preset");
                                if ui.select(&mut self.preset, &ThemePreset::ALL).small().changed()
                                {
                                    if let Some(d) = self.preset.is_dark_preset() {
                                        self.dark = d;
                                    }
                                    self.theme_dirty = true;
                                    self.actions
                                        .push("theme/preset", format!("{:?}", self.preset));
                                }
                            });
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text("Base");
                                if ui.select(&mut self.base_color, &BASES).small().changed() {
                                    self.theme_dirty = true;
                                    self.actions
                                        .push("theme/base", format!("{:?}", self.base_color));
                                }
                            });
                        ui.row()
                            .w_fill()
                            .items_center()
                            .justify_between()
                            .children(|ui| {
                                ui.text("Accent");
                                if ui.select(&mut self.accent, &ACCENTS).small().changed() {
                                    self.theme_dirty = true;
                                    self.actions.push("theme/accent", "updated");
                                }
                            });
                        ui.separator();
                        if ui.switch(&mut self.compact, "Compact density").changed() {
                            self.theme_dirty = true;
                            self.actions.push(
                                "theme/density",
                                if self.compact { "compact" } else { "default" },
                            );
                        }
                        if ui.switch(&mut self.centered, "Center stage").changed() {
                            self.actions.push(
                                "stage/layout",
                                if self.centered {
                                    "centered"
                                } else {
                                    "full-width"
                                },
                            );
                        }
                    });
                });

                let theme_icon = if self.dark {
                    IconName::Sun
                } else {
                    IconName::Moon
                };
                if ui
                    .button(if self.dark { "Light" } else { "Dark" })
                    .icon(theme_icon)
                    .small()
                    .outline()
                    .clicked()
                {
                    self.dark = !self.dark;
                    self.theme_dirty = true;
                    self.actions
                        .push("theme/toggle", if self.dark { "dark" } else { "light" });
                }

                if ui.button("Reset").small().ghost().clicked() {
                    self.state = StoryState::default();
                    self.actions.push("story/reset", "state restored to defaults");
                }

                let panel_label = if self.panel_open { "Hide Panel" } else { "Panel" };
                if ui.button(panel_label).small().ghost().clicked() {
                    self.panel_open = !self.panel_open;
                }
            });
    }

    fn stage(&mut self, ui: &mut Ui<'_>, story: &Story, layout: ResponsiveLayout) {
        let theme = ui.theme();
        let bg = self.stage_bg.color(&theme);
        let stage_pad = layout.stage_pad;
        let card_pad = layout.card_pad;
        let max_w = layout.stage_card_max_w;

        ui.scroll().fill().bg(bg).p(stage_pad).children(|ui| {
            let draw_card = |ui: &mut Ui<'_>, state: &mut StoryState, actions: &mut ActionLog| {
                ui.column().w_fill().gap(10).children(|ui| {
                    ui.row()
                        .w_fill()
                        .flex_wrap()
                        .items_center()
                        .gap(8)
                        .children(|ui| {
                            ui.badge(story.component);
                            ui.text(story.name).muted();
                            ui.spacer();
                            if max_w.is_some() {
                                ui.badge(self.viewport.label()).primary();
                            }
                        });
                    ui.card().w_fill().p(card_pad).children(|ui| {
                        call_render_story(story.id, ui, state, actions);
                    });
                });
            };

            if let Some(w) = max_w {
                ui.row().w_fill().center().children(|ui| {
                    ui.column().w_fill().max_w(w).children(|ui| {
                        draw_card(ui, &mut self.state, &mut self.actions);
                    });
                });
            } else if self.centered {
                ui.row().w_fill().center().py(12).children(|ui| {
                    ui.column().w_fill().max_w(820).children(|ui| {
                        draw_card(ui, &mut self.state, &mut self.actions);
                    });
                });
            } else {
                draw_card(ui, &mut self.state, &mut self.actions);
            }
        });
    }

    fn addon_panel(&mut self, ui: &mut Ui<'_>, story: &Story, layout: ResponsiveLayout) {
        let theme = ui.theme();
        let divider = theme.border;
        let pad_x = layout.panel_pad_x;
        let mut tab_idx = match self.panel_tab {
            PanelTab::Controls => 0,
            PanelTab::Actions => 1,
            PanelTab::Docs => 2,
        };
        let action_label = format!("Actions ({})", self.actions.len());
        let tabs = [
            (0usize, "Controls"),
            (1usize, action_label.as_str()),
            (2usize, "Docs"),
        ];

        ui.column()
            .fill()
            .bg(theme.surface)
            .border_t(1.0, divider)
            .children(|ui| {
                ui.row()
                    .w_fill()
                    .flex_wrap()
                    .px(pad_x)
                    .py(6)
                    .gap(8)
                    .items_center()
                    .border_b(1.0, divider)
                    .children(|ui| {
                        if ui.tabs(&mut tab_idx, &tabs).line().changed() {
                            self.panel_tab = match tab_idx {
                                0 => PanelTab::Controls,
                                1 => PanelTab::Actions,
                                _ => PanelTab::Docs,
                            };
                        }
                        ui.spacer();
                        if self.panel_tab == PanelTab::Actions
                            && !self.actions.is_empty()
                            && ui.button("Clear").small().ghost().clicked()
                        {
                            self.actions.clear();
                        }
                        if self.panel_tab == PanelTab::Docs {
                            let label = if self.copied_notice {
                                "Copied"
                            } else {
                                "Copy code"
                            };
                            if ui
                                .button(label)
                                .icon(IconName::Check)
                                .small()
                                .outline()
                                .clicked()
                            {
                                ui.copy_text(story.code);
                                self.copied_notice = true;
                                self.actions.push("docs/copy", story.slug);
                            }
                        }
                    });

                ui.scroll().fill().px(pad_x).py(12).gap(8).children(|ui| {
                    match self.panel_tab {
                        PanelTab::Controls => {
                            call_render_controls(
                                story.id,
                                ui,
                                &mut self.state,
                                &mut self.actions,
                            );
                        }
                        PanelTab::Actions => {
                            if self.actions.is_empty() {
                                ui.empty("No actions logged yet").description(
                                    "Interact with the component above to inspect events.",
                                );
                            } else {
                                for entry in self.actions.iter_recent() {
                                    ui.row()
                                        .w_fill()
                                        .px(10)
                                        .py(6)
                                        .gap(10)
                                        .items_center()
                                        .bg(theme.background)
                                        .rounded(6)
                                        .border(1.0, divider)
                                        .children(|ui| {
                                            ui.badge(format_args!("#{}", entry.seq));
                                            ui.text(entry.name).mono();
                                            ui.text(&entry.detail).mono().muted();
                                        });
                                }
                            }
                        }
                        PanelTab::Docs => {
                            call_render_docs(story.id, ui, &mut self.actions);
                        }
                    }
                });
            });
    }
}

impl App for Storybook {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.poll_reload(ui);
        self.apply_theme(ui);
        let story = Story::get(self.selected);
        let (window_w, window_h) = ui.window_size();
        // Top-level responsive layout calculation shared by every region.
        let layout = ResponsiveLayout::compute(
            window_w,
            window_h,
            self.sidebar_open,
            self.stage_height,
            self.viewport,
        );

        ui.row().flex_nowrap().fill().children(|ui| {
            if !layout.compact_nav && self.sidebar_open {
                self.sidebar(ui, layout);
            }
            ui.column().fill().children(|ui| {
                self.toolbar(ui, story, layout);
                if layout.compact_nav && self.nav_drawer_open {
                    self.nav_drawer(ui, layout);
                }
                if self.panel_open {
                    let mut stage_height = layout.stage_height;
                    ui.resizable(&mut stage_height)
                        .vertical()
                        .min(layout.stage_min_h)
                        .max(layout.stage_max_h)
                        .first(|ui| self.stage(ui, story, layout))
                        .second(|ui| self.addon_panel(ui, story, layout));
                    if (stage_height - layout.stage_height).abs() > 0.5 {
                        self.stage_height = stage_height;
                    }
                } else {
                    self.stage(ui, story, layout);
                }
            });
        });
    }
}

fn parse_args() -> (StoryId, guirs::RenderBackend) {
    let mut initial = StoryId::ButtonVariants;
    let mut backend = guirs::RenderBackend::Auto;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--story" => {
                if let Some(slug) = args.next()
                    && let Some(story) = Story::find_by_slug(&slug)
                {
                    initial = story.id;
                }
            }
            "--cpu" => backend = guirs::RenderBackend::Cpu,
            "--gpu" => backend = guirs::RenderBackend::Gpu,
            _ => {}
        }
    }
    (initial, backend)
}

fn main() -> Result<(), guirs::Error> {
    let (initial, backend) = parse_args();
    let options = Options::new("GUIRS Storybook")
        .size(1280, 840)
        .min_size(360, 420)
        .backend(backend);
    let mut app = Storybook::new(initial);
    app.start_watcher();
    guirs::run(options, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_1280x840_uses_inline_sidebar_and_full_toolbar() {
        let l = ResponsiveLayout::compute(1280.0, 840.0, true, 460.0, Viewport::Full);
        assert!(!l.compact_nav);
        assert!(!l.compact_toolbar);
        assert_eq!(l.sidebar_w, 248.0);
        assert_eq!(l.content_w, 1032.0);
        assert_eq!(l.stage_pad, 28.0);
        assert_eq!(l.card_pad, 28.0);
        assert_eq!(l.stage_height, 460.0);
        assert_eq!(l.stage_card_max_w, None);
    }

    #[test]
    fn laptop_1024x700_shrinks_sidebar_and_wraps_toolbar() {
        let l = ResponsiveLayout::compute(1024.0, 700.0, true, 460.0, Viewport::Full);
        assert!(!l.compact_nav);
        assert!(l.compact_toolbar);
        assert_eq!(l.sidebar_w, 216.0);
        assert_eq!(l.content_w, 808.0);
        assert!(l.stage_height >= l.stage_min_h && l.stage_height <= l.stage_max_h);
    }

    #[test]
    fn tablet_768x900_collapses_nav_and_clamps_desktop_viewport() {
        let l = ResponsiveLayout::compute(768.0, 900.0, true, 460.0, Viewport::Desktop);
        assert!(l.compact_nav);
        assert!(l.compact_toolbar);
        assert_eq!(l.content_w, 768.0);
        assert!(l.stage_card_max_w.unwrap() <= 768.0 - l.stage_pad * 2.0);
    }

    #[test]
    fn mobile_390x844_uses_compact_padding_and_clamps_stage_card() {
        let l = ResponsiveLayout::compute(390.0, 844.0, true, 460.0, Viewport::Tablet);
        assert!(l.compact_nav);
        assert_eq!(l.stage_pad, 12.0);
        assert_eq!(l.card_pad, 14.0);
        assert_eq!(l.stage_card_max_w, Some(366.0));
    }

    #[test]
    fn short_window_clamps_stage_height_preserving_addon_panel() {
        let l = ResponsiveLayout::compute(820.0, 560.0, true, 500.0, Viewport::Full);
        let body_h = 560.0 - 92.0;
        assert!(l.stage_height < body_h);
        assert!(body_h - l.stage_height >= 100.0);
    }

    #[test]
    fn image_story_renders_visible_pixels() {
        use guirs::{Context, Offscreen};
        struct ImgApp(StoryState, ActionLog);
        impl App for ImgApp {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                storybook_lib::render_story(StoryId::ImageStory, ui, &mut self.0, &mut self.1);
            }
        }
        let mut renderer = Offscreen::new(400.0, 260.0, 2.0).unwrap();
        let mut ctx = Context::new(Theme::dark());
        let mut app = ImgApp(StoryState::default(), ActionLog::default());
        ctx.frame(&mut renderer, &mut app);
        let img = renderer.snapshot();
        // Verify distinct blue image pixels are painted inside the bitmap region.
        let blue_pixels = img
            .pixels
            .iter()
            .filter(|&&p| {
                let r = (p >> 16) & 0xff;
                let g = (p >> 8) & 0xff;
                let b = p & 0xff;
                b > 180 && b > r + 50 && g > 80
            })
            .count();
        assert!(
            blue_pixels > 5000,
            "expected ImageStory to draw visible blue bitmap pixels, found {blue_pixels}"
        );
    }

    #[test]
    fn all_stories_render_without_panic() {
        use guirs::{Context, Offscreen};
        struct AnyStory(StoryId, StoryState, ActionLog);
        impl App for AnyStory {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                storybook_lib::render_story(self.0, ui, &mut self.1, &mut self.2);
                storybook_lib::render_controls(self.0, ui, &mut self.1, &mut self.2);
                storybook_lib::render_docs(self.0, ui, &mut self.2);
            }
        }
        let mut renderer = Offscreen::new(640.0, 480.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::dark());
        for story in Story::ALL {
            let mut app = AnyStory(story.id, StoryState::default(), ActionLog::default());
            ctx.frame(&mut renderer, &mut app);
        }
    }

    #[test]
    fn audit_stories_fit_inside_390px_mobile_width() {
        use guirs::{Context, Offscreen};
        struct MobileStory(StoryId, StoryState, ActionLog);
        impl App for MobileStory {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w(362).p(14).children(|ui| {
                    storybook_lib::render_story(self.0, ui, &mut self.1, &mut self.2);
                });
            }
        }
        let mut renderer = Offscreen::new(390.0, 900.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::dark());
        let mut overflows = Vec::new();
        for story in Story::ALL {
            if story.id == StoryId::MarqueeStory {
                // Marquee intentionally clips an overflowing scrolling track.
                continue;
            }
            let mut app = MobileStory(story.id, StoryState::default(), ActionLog::default());
            ctx.frame(&mut renderer, &mut app);
            let max_x = ctx
                .accessibility()
                .nodes
                .iter()
                .filter_map(|(_, n)| n.bounds().map(|b| b.x1))
                .fold(0.0_f64, f64::max);
            if max_x > 363.0 {
                overflows.push(format!("{}: max_x={max_x:.1}px (limit 362px)", story.slug));
            }
        }
        assert!(
            overflows.is_empty(),
            "Mobile 390px overflows:\n  {}",
            overflows.join("\n  ")
        );
    }

    #[test]
    fn input_group_and_otp_vertically_center_text() {
        use guirs::{Context, Offscreen};
        struct StoryApp(StoryId, StoryState, ActionLog);
        impl App for StoryApp {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                storybook_lib::render_story(self.0, ui, &mut self.1, &mut self.2);
            }
        }
        let mut renderer = Offscreen::new(480.0, 200.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::dark());

        // InputGroup: "$" and ".00" must sit centered around y = control_height / 2 (16px).
        let mut group = StoryApp(StoryId::InputGroupStory, StoryState::default(), ActionLog::default());
        ctx.frame(&mut renderer, &mut group);
        let nodes = ctx.accessibility().nodes;
        let dollar = nodes
            .iter()
            .find_map(|(_, n)| (n.value() == Some("$")).then_some(n.bounds()).flatten())
            .expect("prefix '$' node");
        let cy = (dollar.y0 + dollar.y1) / 2.0;
        assert!(
            (cy - 17.0).abs() < 3.0,
            "InputGroup '$' not vertically centered: bounds={dollar:?}, cy={cy}"
        );

        // InputOtp: digit "4" must sit centered inside the 44px-tall slot (cy ~ 22px).
        let mut otp = StoryApp(StoryId::InputOtpStory, StoryState::default(), ActionLog::default());
        ctx.frame(&mut renderer, &mut otp);
        let nodes = ctx.accessibility().nodes;
        let digit = nodes
            .iter()
            .find_map(|(_, n)| (n.value() == Some("4")).then_some(n.bounds()).flatten())
            .expect("OTP digit '4' node");
        let cy = (digit.y0 + digit.y1) / 2.0;
        assert!(
            (cy - 22.0).abs() < 3.0,
            "InputOtp '4' not vertically centered: bounds={digit:?}, cy={cy}"
        );
    }

    #[test]
    fn audit_all_stories_draw_visible_content() {
        use guirs::{Context, Offscreen};
        struct StoryApp(StoryId, StoryState, ActionLog);
        impl App for StoryApp {
            fn ui(&mut self, ui: &mut Ui<'_>) {
                ui.column().w_fill().p(16).children(|ui| {
                    storybook_lib::render_story(self.0, ui, &mut self.1, &mut self.2);
                });
            }
        }
        let mut renderer = Offscreen::new(560.0, 320.0, 1.0).unwrap();
        let mut ctx = Context::new(Theme::dark());
        let bg = Theme::dark().background;
        let bg_u32 = ((bg.r as u32) << 16) | ((bg.g as u32) << 8) | (bg.b as u32);
        let mut suspicious = Vec::new();
        for story in Story::ALL {
            let mut app = StoryApp(story.id, StoryState::default(), ActionLog::default());
            ctx.frame(&mut renderer, &mut app);
            let img = renderer.snapshot();
            let non_bg = img.pixels.iter().filter(|&&p| (p & 0x00ff_ffff) != bg_u32).count();
            if non_bg < 100 {
                suspicious.push(format!("{}: only {non_bg} non-bg pixels", story.slug));
            }
        }
        assert!(
            suspicious.is_empty(),
            "Blank or nearly empty stories:\n  {}",
            suspicious.join("\n  ")
        );
    }
}
