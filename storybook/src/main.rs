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
            panel_open: true,
            panel_tab: PanelTab::Controls,
            stage_height: 500.0,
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
            std::thread::spawn(move || {
                let observer = hot_lib::subscribe();
                loop {
                    let block = observer.wait_for_about_to_reload();
                    // Signal the UI thread to drop any Box<dyn Any> / drag payload created by the
                    // outgoing dylib before unloading it.
                    pending.store(true, std::sync::atomic::Ordering::Release);
                    let _ = rx.recv_timeout(std::time::Duration::from_millis(250));
                    pending.store(false, std::sync::atomic::Ordering::Release);
                    drop(block);
                    observer.wait_for_reload();
                    counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            });
        }
    }

    fn poll_reload(&mut self, ui: &mut Ui<'_>) {
        #[cfg(feature = "reload")]
        {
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

    fn sidebar(&mut self, ui: &mut Ui<'_>) {
        let query = self.search.trim().to_ascii_lowercase();
        let all = Story::ALL;
        let theme = ui.theme();
        let divider = theme.border;

        ui.column()
            .w(248)
            .h_fill()
            .bg(theme.surface)
            .border_r(1.0, divider)
            .children(|ui| {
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
            });
    }

    fn toolbar(&mut self, ui: &mut Ui<'_>, story: &Story) {
        let theme = ui.theme();
        let divider = theme.border;

        ui.row()
            .w_fill()
            .px(16)
            .py(8)
            .gap(8)
            .items_center()
            .bg(theme.surface)
            .border_b(1.0, divider)
            .children(|ui| {
                ui.breadcrumb().children(|b| {
                    b.item(story.category);
                    b.item(story.component);
                    b.item(story.name);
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

                ui.spacer();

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

    fn stage(&mut self, ui: &mut Ui<'_>, story: &Story) {
        let theme = ui.theme();
        let bg = self.stage_bg.color(&theme);
        let max_w = self.viewport.max_width();

        ui.scroll().fill().bg(bg).p(28).children(|ui| {
            let draw_card = |ui: &mut Ui<'_>, state: &mut StoryState, actions: &mut ActionLog| {
                ui.column().w_fill().gap(10).children(|ui| {
                    ui.row().w_fill().items_center().gap(8).children(|ui| {
                        ui.badge(story.component);
                        ui.text(story.name).muted();
                        ui.spacer();
                        if max_w.is_some() {
                            ui.badge(self.viewport.label()).primary();
                        }
                    });
                    ui.card().w_fill().p(28).children(|ui| {
                        call_render_story(story.id, ui, state, actions);
                    });
                });
            };

            if let Some(w) = max_w {
                ui.row().w_fill().center().children(|ui| {
                    ui.column().w(w).children(|ui| {
                        draw_card(ui, &mut self.state, &mut self.actions);
                    });
                });
            } else if self.centered {
                ui.row().w_fill().center().py(16).children(|ui| {
                    ui.column().w_fill().max_w(820).children(|ui| {
                        draw_card(ui, &mut self.state, &mut self.actions);
                    });
                });
            } else {
                draw_card(ui, &mut self.state, &mut self.actions);
            }
        });
    }

    fn addon_panel(&mut self, ui: &mut Ui<'_>, story: &Story) {
        let theme = ui.theme();
        let divider = theme.border;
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
                    .px(16)
                    .py(6)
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

                ui.scroll().fill().px(16).py(12).gap(8).children(|ui| {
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

        ui.row().fill().children(|ui| {
            self.sidebar(ui);
            ui.column().fill().children(|ui| {
                self.toolbar(ui, story);
                if self.panel_open {
                    let mut stage_height = self.stage_height;
                    ui.resizable(&mut stage_height)
                        .vertical()
                        .min(180)
                        .max(720)
                        .first(|ui| self.stage(ui, story))
                        .second(|ui| self.addon_panel(ui, story));
                    self.stage_height = stage_height;
                } else {
                    self.stage(ui, story);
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
        .min_size(820, 560)
        .backend(backend);
    let mut app = Storybook::new(initial);
    app.start_watcher();
    guirs::run(options, app)
}
