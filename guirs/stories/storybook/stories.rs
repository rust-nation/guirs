//! Story catalog, interactive state, live controls, action log, and docs for the Storybook app.

use guirs::{Color, Date, IconName, Motion, Shortcut, Sort, TableColumn, Time, Tone, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryId {
    // Actions
    ButtonVariants,
    ButtonStates,
    ToggleDefault,
    ToggleGroupToolbar,
    SegmentedSwitch,
    // Inputs
    TextInputStates,
    CheckboxGroup,
    SwitchRows,
    RadioPlan,
    SliderControls,
    NumberStepper,
    SelectDropdown,
    ComboboxSearch,
    ColorPickerStory,
    CalendarStory,
    TimeInputStory,
    FormStory,
    // Display
    TypographyScale,
    RichTextStory,
    AvatarStory,
    BadgeTones,
    KbdShortcuts,
    IconGallery,
    DescriptionListStory,
    // Feedback
    AlertTones,
    ProgressAndSpinner,
    EmptyState,
    ToastStory,
    TransitionsStory,
    // Navigation
    TabsStory,
    BreadcrumbStory,
    PaginationStory,
    StepsStory,
    AccordionStory,
    CollapsibleStory,
    // Overlays
    TooltipAndPopover,
    DialogStory,
    AlertDialogStory,
    DrawerStory,
    // Layout & Data
    ResizableStory,
    TableStory,
    TreeStory,
    ReorderableStory,
    MarqueeStory,
    EditorStory,
    ExtrasStory,
}

pub struct Story {
    pub id: StoryId,
    pub slug: &'static str,
    pub category: &'static str,
    pub component: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub code: &'static str,
}

impl Story {
    pub const ALL: &'static [Story] = &[
        // Actions
        Story {
            id: StoryId::ButtonVariants,
            slug: "button",
            category: "Actions",
            component: "Button",
            name: "Variants",
            description: "Primary, default, outline, ghost, and danger button styles with live label control.",
            code: "if ui.button(\"Save changes\").primary().clicked() {\n    // handle click\n}",
        },
        Story {
            id: StoryId::ButtonStates,
            slug: "button-states",
            category: "Actions",
            component: "Button",
            name: "Icons & Disabled",
            description: "Buttons paired with icons, sizes, and disabled interaction states.",
            code: "ui.button(\"Download\").icon(IconName::Download).disabled(disabled);",
        },
        Story {
            id: StoryId::ToggleDefault,
            slug: "toggle",
            category: "Actions",
            component: "Toggle",
            name: "Pressed States",
            description: "Two-state toggle buttons for formatting and toolbar flags.",
            code: "ui.toggle(&mut bold, \"Bold\").outline();",
        },
        Story {
            id: StoryId::ToggleGroupToolbar,
            slug: "toggle-group",
            category: "Actions",
            component: "ToggleGroup",
            name: "Alignment",
            description: "Grouped toggle buttons for selecting mutually exclusive options.",
            code: "ui.toggle_group(&mut align).children(|g| {\n    g.item(0, \"Left\");\n    g.item(1, \"Center\");\n    g.item(2, \"Right\");\n});",
        },
        Story {
            id: StoryId::SegmentedSwitch,
            slug: "segmented",
            category: "Actions",
            component: "Segmented",
            name: "View Switcher",
            description: "Compact segmented control for switching between view modes.",
            code: "ui.segmented(&mut view).children(|g| {\n    g.item(0, \"List\");\n    g.item(1, \"Grid\");\n    g.item(2, \"Board\");\n});",
        },
        // Inputs
        Story {
            id: StoryId::TextInputStates,
            slug: "text-input",
            category: "Inputs",
            component: "TextInput",
            name: "Default & States",
            description: "Single-line text input with editable placeholder, password masking, and disabled state.",
            code: "ui.text_input(&mut value).placeholder(\"Type here...\").disabled(disabled);",
        },
        Story {
            id: StoryId::CheckboxGroup,
            slug: "checkbox",
            category: "Inputs",
            component: "Checkbox",
            name: "Group",
            description: "Checkboxes for independent boolean preferences.",
            code: "ui.checkbox(&mut agree, \"Accept terms\").disabled(disabled);",
        },
        Story {
            id: StoryId::SwitchRows,
            slug: "switch",
            category: "Inputs",
            component: "Switch",
            name: "Settings",
            description: "On/off toggle switches suitable for settings panels.",
            code: "ui.switch(&mut notify, \"Notifications\").disabled(disabled);",
        },
        Story {
            id: StoryId::RadioPlan,
            slug: "radio-group",
            category: "Inputs",
            component: "RadioGroup",
            name: "Plan Selector",
            description: "Radio button group for single-option selection.",
            code: "ui.radio_group(&mut plan).children(|g| {\n    g.item(0, \"Free\");\n    g.item(1, \"Pro\");\n    g.item(2, \"Team\");\n});",
        },
        Story {
            id: StoryId::SliderControls,
            slug: "slider",
            category: "Inputs",
            component: "Slider",
            name: "Single & Range",
            description: "Continuous slider, stepped slider, and dual-thumb range slider.",
            code: "ui.slider(&mut volume, 0.0..=100.0).step(1.0);\nui.range_slider(&mut min, &mut max, 0..=1000).step(50);",
        },
        Story {
            id: StoryId::NumberStepper,
            slug: "number-input",
            category: "Inputs",
            component: "NumberInput",
            name: "Stepper",
            description: "Numeric input with stepper buttons and bounds.",
            code: "ui.number_input(&mut count, 1..=99).w(140);",
        },
        Story {
            id: StoryId::SelectDropdown,
            slug: "select",
            category: "Inputs",
            component: "Select",
            name: "Dropdown",
            description: "Dropdown menu bound to an index or enum value.",
            code: "ui.select(&mut fruit, &[(0, \"Apple\"), (1, \"Pear\")]).w(200);",
        },
        Story {
            id: StoryId::ComboboxSearch,
            slug: "combobox",
            category: "Inputs",
            component: "Combobox",
            name: "Searchable",
            description: "Filterable autocomplete input for choosing from larger option lists.",
            code: "ui.combobox(&mut city, &cities).placeholder(\"Select a city\").w(240);",
        },
        Story {
            id: StoryId::ColorPickerStory,
            slug: "color-picker",
            category: "Inputs",
            component: "ColorPicker",
            name: "Swatches & Alpha",
            description: "Color picker with optional alpha channel and preset swatches.",
            code: "ui.color_picker(&mut color).alpha();",
        },
        Story {
            id: StoryId::CalendarStory,
            slug: "calendar",
            category: "Inputs",
            component: "Calendar",
            name: "Date Picker",
            description: "Interactive month calendar bound to an Option<Date>.",
            code: "ui.calendar(&mut day);",
        },
        Story {
            id: StoryId::TimeInputStory,
            slug: "time-input",
            category: "Inputs",
            component: "TimeInput",
            name: "Selector",
            description: "Keyboard and pointer time picker bound to Time.",
            code: "ui.time_input(&mut alarm);",
        },
        Story {
            id: StoryId::FormStory,
            slug: "form",
            category: "Inputs",
            component: "Form",
            name: "Fields",
            description: "Structured form layout using ui.form() and ui.field().",
            code: "ui.form().children(|ui| {\n    ui.field(\"Email\").children(|ui| { ui.text_input(&mut email); });\n});",
        },
        // Display
        Story {
            id: StoryId::TypographyScale,
            slug: "text",
            category: "Display",
            component: "Text",
            name: "Type Scale",
            description: "Title, heading, body, muted, and monospace text styles.",
            code: "ui.title(\"Title\");\nui.heading(\"Heading\");\nui.text(\"Body copy\").muted();",
        },
        Story {
            id: StoryId::RichTextStory,
            slug: "rich-text",
            category: "Display",
            component: "RichText",
            name: "Inline Runs",
            description: "Mixed inline styles rendered inside a single paragraph.",
            code: "ui.rich_text(|t| {\n    t.text(\"Normal \");\n    t.strong(\"bold \");\n    t.code(\"code\");\n});",
        },
        Story {
            id: StoryId::AvatarStory,
            slug: "avatar",
            category: "Display",
            component: "Avatar",
            name: "Sizes & Group",
            description: "Initials avatars in small, default, large, and overlapping group layouts.",
            code: "ui.avatar(\"Ada Lovelace\").large();",
        },
        Story {
            id: StoryId::BadgeTones,
            slug: "badge",
            category: "Display",
            component: "Badge",
            name: "Tones & Icons",
            description: "Semantic status badges with optional icons and live tone control.",
            code: "ui.badge(\"Passed\").success().icon(IconName::Check);",
        },
        Story {
            id: StoryId::KbdShortcuts,
            slug: "kbd",
            category: "Display",
            component: "Kbd",
            name: "Shortcuts",
            description: "Keyboard shortcut keycaps formatted for the current platform.",
            code: "ui.kbd(Shortcut::command('k'));",
        },
        Story {
            id: StoryId::IconGallery,
            slug: "icon",
            category: "Display",
            component: "Icon",
            name: "Common Icons",
            description: "Vector icons rendered crisply on the CPU from guirs-icons.",
            code: "ui.icon(IconName::Search);",
        },
        Story {
            id: StoryId::DescriptionListStory,
            slug: "description-list",
            category: "Display",
            component: "DescriptionList",
            name: "Key-Value",
            description: "Read-only metadata pairs for inspection and detail panes.",
            code: "ui.description_list().children(|list| {\n    list.item(\"Status\").text(\"Active\");\n});",
        },
        // Feedback
        Story {
            id: StoryId::AlertTones,
            slug: "alert",
            category: "Feedback",
            component: "Alert",
            name: "Tones",
            description: "Inline status alerts with live tone and closable controls.",
            code: "ui.alert(\"All changes are saved.\").success();",
        },
        Story {
            id: StoryId::ProgressAndSpinner,
            slug: "progress",
            category: "Feedback",
            component: "Progress",
            name: "Bar & Spinner",
            description: "Determinate progress bar paired with animated spinners.",
            code: "ui.progress(fraction);\nui.spinner();",
        },
        Story {
            id: StoryId::EmptyState,
            slug: "empty",
            category: "Feedback",
            component: "Empty",
            name: "With Action",
            description: "Empty state placeholder for lists and search results.",
            code: "ui.empty(\"No projects yet\").description(\"Create your first project.\");",
        },
        Story {
            id: StoryId::ToastStory,
            slug: "toast",
            category: "Feedback",
            component: "Toast",
            name: "Notifications",
            description: "Transient toast notifications triggered from buttons.",
            code: "ui.toast(\"Saved changes\").success();",
        },
        Story {
            id: StoryId::TransitionsStory,
            slug: "transitions",
            category: "Feedback",
            component: "Motion",
            name: "Transitions",
            description: "Tailwind-style duration, delay, and cubic-bezier easing presets via ui.animate_with.",
            code: "let motion = Motion::duration_ms(300.0).delay_ms(100.0).tailwind_ease_in_out();\nlet t = ui.animate_with(\"bar\", target, motion);",
        },
        // Navigation
        Story {
            id: StoryId::TabsStory,
            slug: "tabs",
            category: "Navigation",
            component: "Tabs",
            name: "Pill & Line",
            description: "Tab bars in pill and underline variants.",
            code: "ui.tabs(&mut active, &[(0, \"Overview\"), (1, \"API\")]).line();",
        },
        Story {
            id: StoryId::BreadcrumbStory,
            slug: "breadcrumb",
            category: "Navigation",
            component: "Breadcrumb",
            name: "Path Trail",
            description: "Hierarchical breadcrumb trail showing current location.",
            code: "ui.breadcrumb().children(|b| {\n    b.item(\"Workspace\");\n    b.item(\"Components\");\n    b.item(\"Button\");\n});",
        },
        Story {
            id: StoryId::PaginationStory,
            slug: "pagination",
            category: "Navigation",
            component: "Pagination",
            name: "Standard & Simple",
            description: "Page navigation controls for multi-page datasets.",
            code: "ui.pagination(&mut page, 24);",
        },
        Story {
            id: StoryId::StepsStory,
            slug: "steps",
            category: "Navigation",
            component: "Steps",
            name: "Wizard",
            description: "Multi-step progress indicator with live step control.",
            code: "ui.steps(current).children(|s| {\n    s.item(\"Account\");\n    s.item(\"Profile\");\n    s.item(\"Review\");\n});",
        },
        Story {
            id: StoryId::AccordionStory,
            slug: "accordion",
            category: "Navigation",
            component: "Accordion",
            name: "FAQ",
            description: "Vertically stacked expandable sections.",
            code: "ui.accordion().default_open(0).children(|a| {\n    a.item(\"Section\").children(|ui| { ui.text(\"Body\"); });\n});",
        },
        Story {
            id: StoryId::CollapsibleStory,
            slug: "collapsible",
            category: "Navigation",
            component: "Collapsible",
            name: "Disclosure",
            description: "Single expandable disclosure region.",
            code: "ui.collapsible(\"Advanced options\").children(|ui| { ... });",
        },
        // Overlays
        Story {
            id: StoryId::TooltipAndPopover,
            slug: "popover",
            category: "Overlays",
            component: "Popover",
            name: "Tooltip & Popover",
            description: "Hover tooltip and click-triggered anchored popover.",
            code: "let trigger = ui.button(\"Inspect\").response();\nui.popover(&trigger).children(|ui| { ... });",
        },
        Story {
            id: StoryId::DialogStory,
            slug: "dialog",
            category: "Overlays",
            component: "Dialog",
            name: "Modal",
            description: "Centered modal dialog with title and actions.",
            code: "if ui.button(\"Open Dialog\").clicked() {\n    ui.open_dialog(\"edit\");\n}\nui.dialog(\"edit\").title(\"Edit item\").children(|ui| { ... });",
        },
        Story {
            id: StoryId::AlertDialogStory,
            slug: "alert-dialog",
            category: "Overlays",
            component: "AlertDialog",
            name: "Confirmation",
            description: "Destructive confirmation dialog with cancel and confirm actions.",
            code: "ui.alert_dialog(\"delete\", \"Delete project?\").confirm(\"Delete\");",
        },
        Story {
            id: StoryId::DrawerStory,
            slug: "drawer",
            category: "Overlays",
            component: "Drawer",
            name: "Slide-Over",
            description: "Slide-over drawer panel anchored to the viewport edge.",
            code: "ui.drawer(\"details\").title(\"Details\").children(|ui| { ... });",
        },
        // Layout & Data
        Story {
            id: StoryId::ResizableStory,
            slug: "resizable",
            category: "Data",
            component: "Resizable",
            name: "Split Pane",
            description: "Draggable divider between two resizable panes.",
            code: "ui.resizable(&mut split).min(80).max(320).first(|ui| { ... }).second(|ui| { ... });",
        },
        Story {
            id: StoryId::TableStory,
            slug: "table",
            category: "Data",
            component: "Table",
            name: "Sortable Table",
            description: "Data table with sortable columns and row selection.",
            code: "ui.table(&columns, rows.len()).selected(&mut row).show(|r, i| {\n    r.text(rows[i].0);\n});",
        },
        Story {
            id: StoryId::TreeStory,
            slug: "tree",
            category: "Data",
            component: "Tree",
            name: "File Explorer",
            description: "Expandable hierarchical tree with keyboard navigation.",
            code: "ui.tree(&mut selected).children(|t| {\n    t.item(1, \"src\").icon(IconName::Folder).children(|t| { ... });\n});",
        },
        Story {
            id: StoryId::ReorderableStory,
            slug: "reorderable",
            category: "Data",
            component: "Reorderable",
            name: "Drag List",
            description: "Drag-and-drop reorderable list of items.",
            code: "ui.reorderable(&mut tasks, |t| *t).show(|ui, t, _| {\n    ui.text(*t);\n});",
        },
        Story {
            id: StoryId::MarqueeStory,
            slug: "marquee",
            category: "Display",
            component: "Marquee",
            name: "Infinite Loop",
            description: "Infinite scrolling marquee with reverse, pause on hover, and vertical modes.",
            code: "ui.marquee().duration(18.0).pause_on_hover(true).children(|ui| {\n    ui.badge(\"Fast\");\n    ui.badge(\"Light\");\n});",
        },
        Story {
            id: StoryId::EditorStory,
            slug: "editor",
            category: "Inputs",
            component: "Editor",
            name: "Markdown Editor",
            description: "Document editor with formatting toolbar and live word/character counts.",
            code: "ui.editor(&mut doc).placeholder(\"Write something...\").rows(10).show();",
        },
        Story {
            id: StoryId::ExtrasStory,
            slug: "stats",
            category: "Display",
            component: "Stat & Join",
            name: "Indicators & Skeleton",
            description: "Stat cards, animated Skeleton placeholders, Join (ButtonGroup), Indicator overlays, and labeled Dividers.",
            code: "ui.stat(\"Revenue\", \"$42.8k\").desc(\"+18% this month\").tone(Tone::Success).show();\nui.skeleton(220.0, 18.0).show();\nui.divider().text(\"OR\").show();",
        },
    ];

    pub fn get(id: StoryId) -> &'static Story {
        Self::ALL
            .iter()
            .find(|s| s.id == id)
            .unwrap_or(&Self::ALL[0])
    }

    pub fn find_by_slug(slug: &str) -> Option<&'static Story> {
        let needle = slug.trim().to_ascii_lowercase();
        Self::ALL.iter().find(|s| s.slug == needle)
    }
}

pub struct ActionEntry {
    pub seq: u64,
    pub name: &'static str,
    pub detail: String,
}

#[derive(Default)]
pub struct ActionLog {
    next_seq: u64,
    entries: Vec<ActionEntry>,
}

impl ActionLog {
    pub fn push(&mut self, name: &'static str, detail: impl Into<String>) {
        self.next_seq += 1;
        self.entries.push(ActionEntry {
            seq: self.next_seq,
            name,
            detail: detail.into(),
        });
        if self.entries.len() > 100 {
            self.entries.remove(0);
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn iter_recent(&self) -> impl Iterator<Item = &ActionEntry> {
        self.entries.iter().rev()
    }
}

const TONES: [(Tone, &str); 5] = [
    (Tone::Neutral, "Neutral"),
    (Tone::Accent, "Accent"),
    (Tone::Success, "Success"),
    (Tone::Warning, "Warning"),
    (Tone::Danger, "Danger"),
];

pub struct StoryState {
    pub label: String,
    pub placeholder: String,
    pub disabled: bool,
    pub closable: bool,
    pub tone: Tone,
    pub clicks: u32,
    pub bold: bool,
    pub italic: bool,
    pub align: Option<usize>,
    pub view: usize,
    pub text: String,
    pub password: String,
    pub email: String,
    pub editor_doc: String,
    pub agree: bool,
    pub updates: bool,
    pub notify: bool,
    pub dark_sync: bool,
    pub plan: usize,
    pub volume: f64,
    pub price: (u32, u32),
    pub count: i32,
    pub fruit: usize,
    pub city: &'static str,
    pub color: Color,
    pub day: Option<Date>,
    pub alarm: Option<Time>,
    pub progress: f64,
    pub tab: usize,
    pub page: usize,
    pub step_index: usize,
    pub toast_count: u32,
    pub dialog_open: bool,
    pub alert_dialog_open: bool,
    pub drawer_open: bool,
    pub split_width: f32,
    pub table_row: Option<usize>,
    pub table_sort: Option<Sort>,
    pub tree_node: Option<u32>,
    pub tasks: Vec<&'static str>,
}

impl Default for StoryState {
    fn default() -> Self {
        Self {
            label: "Save changes".to_owned(),
            placeholder: "Type here...".to_owned(),
            disabled: false,
            closable: false,
            tone: Tone::Accent,
            clicks: 0,
            bold: true,
            italic: false,
            align: Some(0),
            view: 0,
            text: String::new(),
            password: "secret".to_owned(),
            email: "ada@example.com".to_owned(),
            editor_doc: "# GUIRS Editor\n\nWrite **Markdown** with live counts and a formatting toolbar.\n".to_owned(),
            agree: true,
            updates: false,
            notify: true,
            dark_sync: false,
            plan: 1,
            volume: 62.0,
            price: (150, 700),
            count: 4,
            fruit: 0,
            city: "Tokyo",
            color: Color::hex(0x2563eb),
            day: Some(Date::today()),
            alarm: Time::new(9, 30),
            progress: 0.65,
            tab: 0,
            page: 3,
            step_index: 1,
            toast_count: 0,
            dialog_open: false,
            alert_dialog_open: false,
            drawer_open: false,
            split_width: 180.0,
            table_row: Some(0),
            table_sort: None,
            tree_node: Some(2),
            tasks: vec![
                "Design tokens",
                "Button variants",
                "Accessibility audit",
                "Snapshot tests",
            ],
        }
    }
}

pub fn render_story(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    match id {
        StoryId::ButtonVariants => {
            ui.row().gap(10).items_center().children(|ui| {
                if ui
                    .button(&state.label)
                    .primary()
                    .disabled(state.disabled)
                    .clicked()
                {
                    state.clicks += 1;
                    log.push("button/click", format!("primary ({})", state.label));
                }
                if ui.button("Default").disabled(state.disabled).clicked() {
                    state.clicks += 1;
                    log.push("button/click", "default");
                }
                if ui
                    .button("Outline")
                    .outline()
                    .disabled(state.disabled)
                    .clicked()
                {
                    state.clicks += 1;
                    log.push("button/click", "outline");
                }
                if ui
                    .button("Ghost")
                    .ghost()
                    .disabled(state.disabled)
                    .clicked()
                {
                    state.clicks += 1;
                    log.push("button/click", "ghost");
                }
                if ui
                    .button("Danger")
                    .danger()
                    .disabled(state.disabled)
                    .clicked()
                {
                    state.clicks += 1;
                    log.push("button/click", "danger");
                }
            });
            ui.text(format_args!("Total clicks: {}", state.clicks))
                .muted();
        }
        StoryId::ButtonStates => {
            ui.row().gap(10).items_center().children(|ui| {
                if ui
                    .button("Download")
                    .icon(IconName::Download)
                    .small()
                    .disabled(state.disabled)
                    .clicked()
                {
                    log.push("button/click", "download small");
                }
                if ui
                    .button(&state.label)
                    .primary()
                    .icon(IconName::Check)
                    .disabled(state.disabled)
                    .clicked()
                {
                    log.push("button/click", "save default");
                }
                if ui
                    .button("Search")
                    .outline()
                    .icon(IconName::Search)
                    .large()
                    .disabled(state.disabled)
                    .clicked()
                {
                    log.push("button/click", "search large");
                }
            });
        }
        StoryId::ToggleDefault => {
            ui.row().gap(10).children(|ui| {
                if ui
                    .toggle(&mut state.bold, "Bold")
                    .disabled(state.disabled)
                    .changed()
                {
                    log.push("toggle/change", format!("bold = {}", state.bold));
                }
                if ui
                    .toggle(&mut state.italic, "Italic")
                    .outline()
                    .disabled(state.disabled)
                    .changed()
                {
                    log.push("toggle/change", format!("italic = {}", state.italic));
                }
            });
        }
        StoryId::ToggleGroupToolbar => {
            if ui.toggle_group(&mut state.align).outline().children(|g| {
                g.item(0, "Left");
                g.item(1, "Center");
                g.item(2, "Right");
            }) {
                log.push("toggle_group/change", format!("align = {:?}", state.align));
            }
        }
        StoryId::SegmentedSwitch => {
            if ui
                .segmented(&mut state.view)
                .aria_label("View")
                .children(|g| {
                    g.item(0, "List");
                    g.item(1, "Grid");
                    g.item(2, "Board");
                })
            {
                log.push("segmented/change", format!("view = {}", state.view));
            }
        }
        StoryId::TextInputStates => {
            ui.column().w(340).gap(12).children(|ui| {
                let r = ui
                    .text_input(&mut state.text)
                    .placeholder(&state.placeholder)
                    .disabled(state.disabled)
                    .w_fill()
                    .response();
                if r.submitted() {
                    log.push("text_input/submit", state.text.clone());
                } else if r.changed() {
                    log.push("text_input/change", state.text.clone());
                }
                ui.text_input(&mut state.password)
                    .password()
                    .disabled(state.disabled)
                    .w_fill();
            });
        }
        StoryId::CheckboxGroup => {
            ui.column().gap(8).children(|ui| {
                if ui
                    .checkbox(&mut state.agree, "Accept terms of service")
                    .disabled(state.disabled)
                    .changed()
                {
                    log.push("checkbox/change", format!("agree = {}", state.agree));
                }
                if ui
                    .checkbox(&mut state.updates, "Email product updates")
                    .disabled(state.disabled)
                    .changed()
                {
                    log.push("checkbox/change", format!("updates = {}", state.updates));
                }
            });
        }
        StoryId::SwitchRows => {
            ui.column().w(280).gap(10).children(|ui| {
                if ui
                    .switch(&mut state.notify, "Notifications")
                    .disabled(state.disabled)
                    .changed()
                {
                    log.push("switch/change", format!("notify = {}", state.notify));
                }
                if ui
                    .switch(&mut state.dark_sync, "Sync with system theme")
                    .disabled(state.disabled)
                    .changed()
                {
                    log.push("switch/change", format!("dark_sync = {}", state.dark_sync));
                }
            });
        }
        StoryId::RadioPlan => {
            if ui
                .radio_group(&mut state.plan)
                .aria_label("Plan")
                .children(|g| {
                    g.item(0, "Free");
                    g.item(1, "Pro");
                    g.item(2, "Team");
                })
            {
                log.push("radio_group/change", format!("plan = {}", state.plan));
            }
        }
        StoryId::SliderControls => {
            ui.column().w(340).gap(16).children(|ui| {
                ui.row().w_fill().gap(10).items_center().children(|ui| {
                    if ui
                        .slider(&mut state.volume, 0.0..=100.0)
                        .step(1.0)
                        .disabled(state.disabled)
                        .w_fill()
                        .changed()
                    {
                        log.push("slider/change", format!("volume = {:.0}", state.volume));
                    }
                    ui.text(format_args!("{:.0}%", state.volume)).mono();
                });
                ui.row().w_fill().gap(10).items_center().children(|ui| {
                    if ui
                        .range_slider(&mut state.price.0, &mut state.price.1, 0..=1000)
                        .step(50)
                        .disabled(state.disabled)
                        .w_fill()
                        .changed()
                    {
                        log.push(
                            "range_slider/change",
                            format!("{}..={}", state.price.0, state.price.1),
                        );
                    }
                    ui.text(format_args!("${}–${}", state.price.0, state.price.1))
                        .mono();
                });
            });
        }
        StoryId::NumberStepper => {
            if ui
                .number_input(&mut state.count, 0..=99)
                .disabled(state.disabled)
                .w(140)
                .changed()
            {
                log.push("number_input/change", format!("count = {}", state.count));
            }
        }
        StoryId::SelectDropdown => {
            let fruits = [(0, "Apple"), (1, "Orange"), (2, "Pear"), (3, "Mango")];
            if ui
                .select(&mut state.fruit, &fruits)
                .disabled(state.disabled)
                .w(200)
                .changed()
            {
                log.push("select/change", format!("index = {}", state.fruit));
            }
        }
        StoryId::ComboboxSearch => {
            let cities = [
                ("London", "London"),
                ("New York", "New York"),
                ("Paris", "Paris"),
                ("San Francisco", "San Francisco"),
                ("Tokyo", "Tokyo"),
                ("Zurich", "Zurich"),
            ];
            if ui
                .combobox(&mut state.city, &cities)
                .placeholder(&state.placeholder)
                .disabled(state.disabled)
                .w(240)
                .changed()
            {
                log.push("combobox/change", state.city);
            }
        }
        StoryId::ColorPickerStory => {
            ui.row().gap(12).items_center().children(|ui| {
                if ui.color_picker(&mut state.color).alpha().changed() {
                    log.push("color_picker/change", format!("{:?}", state.color));
                }
                ui.text(format_args!("{:?}", state.color)).mono().muted();
            });
        }
        StoryId::CalendarStory => {
            if ui.calendar(&mut state.day).changed() {
                log.push("calendar/change", format!("{:?}", state.day));
            }
        }
        StoryId::TimeInputStory => {
            if ui
                .time_input(&mut state.alarm)
                .disabled(state.disabled)
                .changed()
            {
                log.push("time_input/change", format!("{:?}", state.alarm));
            }
        }
        StoryId::FormStory => {
            ui.column().w(360).children(|ui| {
                ui.form().children(|ui| {
                    ui.field("Email").children(|ui| {
                        ui.text_input(&mut state.email).w_fill();
                    });
                    ui.field("Label").children(|ui| {
                        ui.text_input(&mut state.label).w_fill();
                    });
                    ui.field("Notifications").children(|ui| {
                        ui.switch(&mut state.notify, "Enabled");
                    });
                    if ui.button("Submit").primary().clicked() {
                        log.push("form/submit", format!("email = {}", state.email));
                    }
                });
            });
        }
        StoryId::TypographyScale => {
            ui.column().gap(8).children(|ui| {
                ui.title("Display Title");
                ui.heading("Section Heading");
                ui.text("Default body text rendered crisply on the CPU with HarfRust shaping.");
                ui.text("Muted secondary caption text.").muted();
                ui.text("Monospace token: 0x2563EB").mono();
            });
        }
        StoryId::RichTextStory => {
            ui.rich_text(|t| {
                t.text("GUIRS renders ");
                t.bold("crisp typography");
                t.text(" with inline ");
                t.code("code spans");
                t.text(" and ");
                t.italic("emphasis");
                t.text(", plus a ");
                t.link("link", 0usize);
                t.text(" in one flow.");
            });
        }
        StoryId::AvatarStory => {
            ui.row().gap(12).items_center().children(|ui| {
                ui.avatar("Ada Lovelace").small();
                ui.avatar("Grace Hopper");
                ui.avatar("Alan Turing").large();
                ui.avatar("Linus Torvalds").size(52);
            });
            ui.avatar_group().children(|g| {
                g.avatar("Ada Lovelace");
                g.avatar("Grace Hopper");
                g.avatar("Alan Turing");
                g.avatar("Barbara Liskov");
            });
        }
        StoryId::BadgeTones => {
            ui.row().gap(8).items_center().children(|ui| {
                let mut live = ui.badge(&state.label).tone(state.tone);
                if state.closable {
                    live = live.closable();
                }
                if live.closed() {
                    log.push("badge/close", state.label.clone());
                }
                ui.badge("Default");
                ui.badge("Primary").primary();
                ui.badge("Success").success().icon(IconName::Check);
                ui.badge("Warning").warning();
                ui.badge("Danger").danger().icon(IconName::Warning);
            });
        }
        StoryId::KbdShortcuts => {
            ui.row().gap(8).items_center().children(|ui| {
                ui.kbd(Shortcut::command('k'));
                ui.kbd(Shortcut::command('s'));
                ui.kbd(Shortcut::command('z').shift());
                ui.kbd("Esc");
                ui.kbd("Tab");
            });
        }
        StoryId::IconGallery => {
            let icons = [
                (IconName::Search, "Search"),
                (IconName::Check, "Check"),
                (IconName::Close, "Close"),
                (IconName::Plus, "Plus"),
                (IconName::Download, "Download"),
                (IconName::Folder, "Folder"),
                (IconName::Star, "Star"),
                (IconName::Settings, "Settings"),
                (IconName::Sun, "Sun"),
                (IconName::Moon, "Moon"),
                (IconName::Warning, "Warning"),
                (IconName::Lock, "Lock"),
            ];
            ui.row().gap(14).items_center().children(|ui| {
                for (icon, name) in icons {
                    ui.column().center().gap(4).children(|ui| {
                        ui.icon(icon);
                        ui.text(name).muted();
                    });
                }
            });
        }
        StoryId::DescriptionListStory => {
            ui.column().w(420).children(|ui| {
                ui.description_list().children(|list| {
                    list.item("Status").children(|ui| {
                        ui.badge("Active").success();
                    });
                    list.item("Framework").text("GUIRS (MIT)");
                    list.item("Presenter").text("softbuffer / wgpu");
                });
            });
        }
        StoryId::AlertTones => {
            ui.column().w_fill().gap(8).children(|ui| {
                let mut live = ui.alert(&state.label).tone(state.tone);
                if state.closable {
                    live = live.closable();
                }
                if live.closed() {
                    log.push("alert/close", state.label.clone());
                }
                ui.alert("All changes are saved.").success();
                ui.alert("The disk is almost full.").warning();
                ui.alert("Could not reach the remote server.")
                    .title("Connection failed")
                    .danger();
            });
        }
        StoryId::ProgressAndSpinner => {
            ui.column().w(340).gap(14).children(|ui| {
                ui.progress(state.progress).w_fill();
                ui.row().gap(16).items_center().children(|ui| {
                    ui.spinner().size(14);
                    ui.spinner();
                    ui.spinner().size(24);
                    ui.text(format_args!("{:.0}% complete", state.progress * 100.0))
                        .muted();
                });
            });
        }
        StoryId::EmptyState => {
            ui.empty("No projects yet")
                .description("Create a project to start adding components and stories.");
        }
        StoryId::ToastStory => {
            ui.row().gap(10).children(|ui| {
                if ui.button("Show Info Toast").outline().clicked() {
                    state.toast_count += 1;
                    ui.toast(format_args!("Notification #{}", state.toast_count));
                    log.push("toast/show", "info");
                }
                if ui.button("Show Success Toast").primary().clicked() {
                    state.toast_count += 1;
                    ui.toast("Saved changes").success();
                    log.push("toast/show", "success");
                }
                if ui.button("Show Error Toast").danger().clicked() {
                    state.toast_count += 1;
                    ui.toast("Upload failed").danger();
                    log.push("toast/show", "danger");
                }
            });
        }
        StoryId::TransitionsStory => {
            let target = if state.bold { 1.0 } else { 0.0 };
            let presets = [
                (
                    "ease-linear · 150ms",
                    Motion::new(Motion::DURATION_150).linear(),
                ),
                (
                    "ease-in · 300ms",
                    Motion::new(Motion::DURATION_300).tailwind_ease_in(),
                ),
                (
                    "ease-out · 300ms",
                    Motion::new(Motion::DURATION_300).tailwind_ease_out(),
                ),
                (
                    "ease-in-out · 500ms",
                    Motion::new(Motion::DURATION_500).tailwind_ease_in_out(),
                ),
                (
                    "delay-150 · 300ms",
                    Motion::new(Motion::DURATION_300)
                        .delay_ms(150.0)
                        .tailwind_ease_out(),
                ),
                ("transition-none", Motion::NONE),
            ];
            ui.column().w(440).gap(12).children(|ui| {
                if ui
                    .button(if state.bold { "Reset to 0%" } else { "Animate to 100%" })
                    .primary()
                    .clicked()
                {
                    state.bold = !state.bold;
                    log.push("motion/toggle", format!("target = {target}"));
                }
                for (name, motion) in presets {
                    let t = ui.animate_with(name, target, motion);
                    ui.column().w_fill().gap(4).children(|ui| {
                        ui.text(name).mono().muted();
                        ui.progress(t as f64).w_fill();
                    });
                }
            });
        }
        StoryId::TabsStory => {
            let tabs = [
                (0usize, "Overview"),
                (1usize, "Controls"),
                (2usize, "Accessibility"),
                (3usize, "Docs"),
            ];
            ui.column().w(420).gap(14).children(|ui| {
                if ui.tabs(&mut state.tab, &tabs).changed() {
                    log.push("tabs/change", tabs[state.tab].1);
                }
                if ui.tabs(&mut state.tab, &tabs).line().changed() {
                    log.push("tabs/change", tabs[state.tab].1);
                }
            });
        }
        StoryId::BreadcrumbStory => {
            ui.breadcrumb().children(|b| {
                b.item("Workspace");
                b.item("Design System");
                b.item("Actions");
                b.item("Button");
            });
        }
        StoryId::PaginationStory => {
            ui.column().gap(12).children(|ui| {
                if ui.pagination(&mut state.page, 24).changed() {
                    log.push("pagination/change", format!("page = {}", state.page + 1));
                }
                if ui.pagination(&mut state.page, 24).simple().changed() {
                    log.push("pagination/change", format!("page = {}", state.page + 1));
                }
            });
        }
        StoryId::StepsStory => {
            ui.steps(state.step_index).children(|steps| {
                steps.item("Account");
                steps.item("Profile").description("Name and avatar");
                steps.item("Review");
            });
        }
        StoryId::AccordionStory => {
            ui.accordion().default_open(0).children(|a| {
                a.item("What is GUIRS?").children(|ui| {
                    ui.text("An immediate-mode UI framework with crisp CPU rendering and optional wgpu presentation.");
                });
                a.item("How does Storybook work?").children(|ui| {
                    ui.text("Select any story on the left, adjust live controls below, and watch events in Actions.");
                });
            });
        }
        StoryId::CollapsibleStory => {
            ui.collapsible("Advanced options")
                .default_open(true)
                .children(|ui| {
                    ui.text("Hidden settings live inside collapsible sections.")
                        .muted();
                });
        }
        StoryId::TooltipAndPopover => {
            ui.row().gap(12).children(|ui| {
                let b = ui.button("Hover for tooltip").outline();
                b.tooltip("Keyboard shortcut: Cmd+K");
                let trigger = ui.button("Open popover").primary().response();
                ui.popover(&trigger).children(|ui| {
                    ui.column().p(12).gap(6).children(|ui| {
                        ui.heading("Popover");
                        ui.text("Anchored cleanly to the trigger button.").muted();
                    });
                });
            });
        }
        StoryId::DialogStory => {
            if ui.button("Open Dialog").primary().clicked() {
                state.dialog_open = true;
                ui.open_dialog("storybook-dialog");
                log.push("dialog/open", "true");
            }
            ui.dialog("storybook-dialog")
                .title("Edit component")
                .children(|ui| {
                    ui.column().gap(10).children(|ui| {
                        ui.text("Adjust the label directly inside this modal.")
                            .muted();
                        ui.text_input(&mut state.label).w_fill();
                        ui.row().gap(8).children(|ui| {
                            if ui.button("Done").primary().clicked() {
                                state.dialog_open = false;
                                ui.close_dialog("storybook-dialog");
                                log.push("dialog/close", "done");
                            }
                            if ui.button("Cancel").ghost().clicked() {
                                state.dialog_open = false;
                                ui.close_dialog("storybook-dialog");
                                log.push("dialog/close", "cancel");
                            }
                        });
                    });
                });
        }
        StoryId::AlertDialogStory => {
            if ui.button("Delete Project").danger().clicked() {
                state.alert_dialog_open = true;
                ui.open_dialog("storybook-alert-dialog");
                log.push("alert_dialog/open", "true");
            }
            let confirmed = ui
                .alert_dialog("storybook-alert-dialog", "Delete project?")
                .description("This action cannot be undone.")
                .confirm("Delete")
                .confirmed();
            if confirmed {
                state.alert_dialog_open = false;
                log.push("alert_dialog/confirm", "deleted");
            }
        }
        StoryId::DrawerStory => {
            if ui.button("Open Drawer").outline().clicked() {
                state.drawer_open = true;
                ui.open_dialog("storybook-drawer");
                log.push("drawer/open", "true");
            }
            ui.drawer("storybook-drawer")
                .title("Inspector")
                .children(|ui| {
                    ui.column().gap(10).children(|ui| {
                        ui.text("Slide-over panel content goes here.").muted();
                        if ui.button("Close").primary().clicked() {
                            state.drawer_open = false;
                            ui.close_dialog("storybook-drawer");
                            log.push("drawer/close", "button");
                        }
                    });
                });
        }
        StoryId::ResizableStory => {
            let width_label = format!("{:.0} px", state.split_width);
            ui.column().w_fill().h(140).children(|ui| {
                ui.resizable(&mut state.split_width)
                    .min(100)
                    .max(420)
                    .first(|ui| {
                        ui.column().p(12).children(|ui| {
                            ui.heading("Left pane");
                            ui.text(&width_label).mono().muted();
                        });
                    })
                    .second(|ui| {
                        ui.column().p(12).children(|ui| {
                            ui.heading("Right pane");
                            ui.text("Drag the divider to resize.").muted();
                        });
                    });
            });
        }
        StoryId::TableStory => {
            let rows = [
                ("Button", "Actions", "Stable"),
                ("TextInput", "Inputs", "Stable"),
                ("Table", "Data", "Stable"),
                ("Tree", "Data", "Stable"),
                ("Drawer", "Overlays", "Stable"),
            ];
            let columns = [
                TableColumn::new("Component").sortable(),
                TableColumn::new("Category").w(120).sortable(),
                TableColumn::new("Status").w(100),
            ];
            let res = ui
                .table(&columns, rows.len())
                .h(180)
                .sort(&mut state.table_sort)
                .selected(&mut state.table_row)
                .show(|row, i| {
                    row.text(rows[i].0);
                    row.text(rows[i].1).muted();
                    row.text(rows[i].2);
                });
            if res.sort_changed() {
                log.push("table/sort", format!("{:?}", state.table_sort));
            }
        }
        StoryId::TreeStory => {
            ui.tree(&mut state.tree_node).children(|tree| {
                tree.item(1, "src")
                    .icon(IconName::Folder)
                    .default_open(true)
                    .children(|tree| {
                        tree.item(2, "lib.rs").icon(IconName::File).show();
                        tree.item(3, "ui").icon(IconName::Folder).children(|tree| {
                            tree.item(4, "button.rs").icon(IconName::File).show();
                            tree.item(5, "table.rs").icon(IconName::File).show();
                        });
                    });
                tree.item(6, "Cargo.toml").icon(IconName::File).show();
            });
        }
        StoryId::ReorderableStory => {
            if ui
                .reorderable(&mut state.tasks, |task| *task)
                .show(|ui, task, _hit| {
                    ui.row()
                        .w_fill()
                        .px(10)
                        .py(6)
                        .gap(8)
                        .items_center()
                        .children(|ui| {
                            ui.icon(IconName::Folder);
                            ui.text(*task);
                        });
                })
                .is_some()
            {
                log.push("reorderable/change", format!("{:?}", state.tasks));
            }
        }
        StoryId::MarqueeStory => {
            let items = [
                ("HarfRust", "Text shaping"),
                ("Skrifa", "Font outlines"),
                ("Zeno", "Vector paths"),
                ("wgpu", "Optional GPU"),
                ("AccessKit", "Accessibility"),
                ("hot-reload", "Live UI"),
            ];
            ui.column().w_fill().gap(14).children(|ui| {
                ui.marquee()
                    .duration(14.0)
                    .pause_on_hover(true)
                    .gap(12.0)
                    .children(|ui| {
                        for (title, sub) in items {
                            ui.card().px(14).py(10).children(|ui| {
                                ui.column().gap(2).children(|ui| {
                                    ui.text(title).mono();
                                    ui.text(sub).muted();
                                });
                            });
                        }
                    });
                ui.marquee()
                    .reverse(true)
                    .duration(18.0)
                    .pause_on_hover(true)
                    .gap(10.0)
                    .children(|ui| {
                        for (title, _) in items {
                            ui.badge(title).primary();
                        }
                    });
            });
        }
        StoryId::EditorStory => {
            if ui
                .editor(&mut state.editor_doc)
                .placeholder(&state.placeholder)
                .rows(10)
                .disabled(state.disabled)
                .show()
                .changed()
            {
                log.push(
                    "editor/change",
                    format!("{} chars", state.editor_doc.chars().count()),
                );
            }
        }
        StoryId::ExtrasStory => {
            ui.column().w_fill().gap(16).children(|ui| {
                ui.row().gap(12).children(|ui| {
                    ui.stat("Revenue", "$42.8k")
                        .desc("+18% this month")
                        .icon(IconName::Star)
                        .tone(Tone::Success)
                        .show();
                    ui.stat("Latency", "1.2 ms")
                        .desc("CPU presenter")
                        .icon(IconName::Settings)
                        .tone(Tone::Accent)
                        .show();
                });

                ui.divider().text("JOIN / INDICATOR").show();

                ui.row().gap(18).items_center().children(|ui| {
                    ui.join().children(|ui| {
                        if ui.button("Day").ghost().small().clicked() {
                            log.push("join/click", "day");
                        }
                        if ui.button("Week").primary().small().clicked() {
                            log.push("join/click", "week");
                        }
                        if ui.button("Month").ghost().small().clicked() {
                            log.push("join/click", "month");
                        }
                    });

                    ui.indicator().badge("9+").tone(Tone::Danger).children(|ui| {
                        ui.button("Inbox").outline();
                    });

                    ui.indicator().tone(Tone::Success).children(|ui| {
                        ui.avatar("Ada Lovelace");
                    });
                });

                ui.divider().text("SKELETON").show();

                ui.row().gap(12).items_center().children(|ui| {
                    ui.skeleton_box(44.0, 44.0).circle().show();
                    ui.column().gap(8).children(|ui| {
                        ui.skeleton_box(220.0, 14.0).show();
                        ui.skeleton_box(160.0, 12.0).show();
                    });
                });
            });
        }
    }
}

pub fn render_controls(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    ui.column().w(500).gap(10).children(|ui| {
        if matches!(
            id,
            StoryId::ButtonVariants
                | StoryId::ButtonStates
                | StoryId::BadgeTones
                | StoryId::AlertTones
                | StoryId::DialogStory
        ) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Label").w(100).muted();
                if ui.text_input(&mut state.label).small().w_fill().changed() {
                    log.push("control/label", state.label.clone());
                }
            });
        }

        if matches!(id, StoryId::TextInputStates | StoryId::ComboboxSearch) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Placeholder").w(100).muted();
                if ui
                    .text_input(&mut state.placeholder)
                    .small()
                    .w_fill()
                    .changed()
                {
                    log.push("control/placeholder", state.placeholder.clone());
                }
            });
        }

        if matches!(id, StoryId::BadgeTones | StoryId::AlertTones) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Tone").w(100).muted();
                if ui.select(&mut state.tone, &TONES).small().changed() {
                    log.push("control/tone", format!("{:?}", state.tone));
                }
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Closable").w(100).muted();
                if ui.switch(&mut state.closable, "").changed() {
                    log.push("control/closable", format!("{}", state.closable));
                }
            });
        }

        if matches!(id, StoryId::StepsStory) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Current step").w(100).muted();
                if ui
                    .number_input(&mut state.step_index, 0..=2)
                    .small()
                    .w(120)
                    .changed()
                {
                    log.push("control/step", format!("{}", state.step_index));
                }
            });
        }

        if matches!(
            id,
            StoryId::ButtonVariants
                | StoryId::ButtonStates
                | StoryId::ToggleDefault
                | StoryId::TextInputStates
                | StoryId::CheckboxGroup
                | StoryId::SwitchRows
                | StoryId::SliderControls
                | StoryId::NumberStepper
                | StoryId::SelectDropdown
                | StoryId::ComboboxSearch
                | StoryId::TimeInputStory
        ) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Disabled").w(100).muted();
                if ui.switch(&mut state.disabled, "").changed() {
                    log.push("control/disabled", format!("{}", state.disabled));
                }
            });
        }

        if matches!(id, StoryId::ProgressAndSpinner) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Progress").w(100).muted();
                if ui
                    .slider(&mut state.progress, 0.0..=1.0)
                    .step(0.05)
                    .w_fill()
                    .changed()
                {
                    log.push("control/progress", format!("{:.2}", state.progress));
                }
                ui.text(format_args!("{:.0}%", state.progress * 100.0)).mono();
            });
        }

        if matches!(id, StoryId::SliderControls) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Volume").w(100).muted();
                if ui
                    .slider(&mut state.volume, 0.0..=100.0)
                    .step(1.0)
                    .w_fill()
                    .changed()
                {
                    log.push("control/volume", format!("{:.0}", state.volume));
                }
            });
        }

        ui.text("Tip: pass --story <slug> on launch, or use the toolbar for viewport, background, base color, accent, and density.")
            .muted();
    });
}

pub fn render_docs(id: StoryId, ui: &mut Ui<'_>, _log: &mut ActionLog) {
    let story = Story::get(id);
    let theme = ui.theme();
    ui.column().w_fill().gap(10).children(|ui| {
        ui.row().gap(8).items_center().children(|ui| {
            ui.heading(story.component);
            ui.badge(story.category);
            ui.badge(format_args!("--story {}", story.slug));
        });
        ui.text(story.description).muted();
        ui.column()
            .w_fill()
            .p(12)
            .bg(theme.background)
            .rounded(6)
            .border(1.0, theme.border)
            .children(|ui| {
                ui.text(story.code).mono();
            });
    });
}
