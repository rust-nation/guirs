//! Story catalog, interactive state, live controls, action log, and docs for the Storybook app.

use guirs::{
    Attention, Bitmap, Color, Date, IconName, Motion, Shortcut, Side, Sort, TableColumn, Time,
    ToastPosition, Tone, Ui,
};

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
    // Added missing widget stories
    MenuStory,
    MenuBarStory,
    SidebarStory,
    ListStory,
    ScrollStory,
    CanvasStory,
    ImageStory,
    FloatingPanelStory,
    DragStory,
    WaveformStory,
    CellsStory,
    ScriptsStory,
    // Additional component stories
    CodeBlockStory,
    TraceStory,
    MarkerAndItemStory,
    ChatStory,
    InputOtpStory,
    InputGroupStory,
    CarouselStory,
    BarChartStory,
    CommandPaletteStory,
    QuestionnaireStory,
    WindowControlsStory,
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
        Story {
            id: StoryId::MenuStory,
            slug: "menu",
            category: "Overlays",
            component: "Menu",
            name: "Dropdown & Context",
            description: "Dropdown and right-click context menus with icons, shortcuts, labels, separators, and submenus.",
            code: "let trigger = ui.button(\"Actions\").outline().response();\nui.dropdown_menu(&trigger).children(|ui| {\n    ui.menu_item(\"Rename\").icon(IconName::Edit);\n    ui.menu_separator();\n    ui.menu_item(\"Delete\").icon(IconName::Trash).danger();\n});",
        },
        Story {
            id: StoryId::MenuBarStory,
            slug: "menu-bar",
            category: "Navigation",
            component: "MenuBar",
            name: "Application Bar",
            description: "Horizontal application menu bar with cascading File, Edit, and View menus.",
            code: "ui.menu_bar().children(|bar| {\n    bar.menu(\"File\").children(|ui| {\n        ui.menu_item(\"New\").shortcut(Shortcut::command('n'));\n    });\n});",
        },
        Story {
            id: StoryId::SidebarStory,
            slug: "sidebar",
            category: "Navigation",
            component: "Sidebar",
            name: "Items & Badges",
            description: "Vertical navigation items with section labels, icons, badges, and disabled states.",
            code: "ui.sidebar_label(\"Workspace\");\nui.sidebar_item(&mut page, 0, \"Inbox\").icon(IconName::Mail).badge(12);",
        },
        Story {
            id: StoryId::ListStory,
            slug: "list",
            category: "Data",
            component: "List",
            name: "Virtualized",
            description: "Virtualized scrolling list that builds only visible rows out of 1,000 items.",
            code: "ui.list(1000).row_height(32.0).h(220).w_fill().show(|ui, i| {\n    ui.text(format_args!(\"Row #{}\", i + 1));\n});",
        },
        Story {
            id: StoryId::ScrollStory,
            slug: "scroll",
            category: "Data",
            component: "Scroll",
            name: "Scroll Area",
            description: "Bounded scrollable container with overflow clipping and wheel/touch inertia.",
            code: "ui.scroll().w_fill().h(180).gap(6).children(|ui| {\n    for i in 1..=20 { ui.text(format_args!(\"Item {i}\")); }\n});",
        },
        Story {
            id: StoryId::CanvasStory,
            slug: "canvas",
            category: "Display",
            component: "Canvas",
            name: "Vector Painter",
            description: "Immediate-mode 2D vector canvas painted with lines, rectangles, and rounded shapes.",
            code: "ui.canvas(280, 120).paint(|p| {\n    // Draw bars or custom vector geometry\n});",
        },
        Story {
            id: StoryId::ImageStory,
            slug: "image",
            category: "Display",
            component: "Image",
            name: "RGBA Bitmap",
            description: "Procedural RGBA bitmap displayed with ui.image().",
            code: "let bitmap = Bitmap::from_rgba(160, 96, rgba).unwrap();\nui.image(&bitmap);",
        },
        Story {
            id: StoryId::FloatingPanelStory,
            slug: "floating-panel",
            category: "Overlays",
            component: "FloatingPanel",
            name: "Draggable Panel",
            description: "Free-floating draggable inspector panel positioned within a bounded container.",
            code: "ui.floating_panel(&mut pos).children(|ui| {\n    ui.text(\"Drag me\");\n});",
        },
        Story {
            id: StoryId::DragStory,
            slug: "drag",
            category: "Actions",
            component: "Drag & Drop",
            name: "Source & Target",
            description: "Pointer-based drag sources and typed drop targets for transferring items.",
            code: "ui.drag_source(&item, \"Design\");\nif let Some(v) = ui.drop_target::<&'static str>(&zone).drop() { ... }",
        },
        Story {
            id: StoryId::WaveformStory,
            slug: "waveform",
            category: "Display",
            component: "Waveform",
            name: "Animated Canvas",
            description: "Live animated audio-style waveform drawn directly into the frame with ui.canvas.",
            code: "ui.canvas(Sizing::FILL, 96).paint(|p| {\n    // Bars two pixels apart driven by time\n});",
        },
        Story {
            id: StoryId::CellsStory,
            slug: "cells",
            category: "Display",
            component: "Cells",
            name: "Animated Grid",
            description: "Procedural cell heatmap grid drawn on ui.canvas with one-click shuffle.",
            code: "ui.canvas(Sizing::FILL, 112).paint(|p| {\n    // Grid of shaded cells\n});",
        },
        Story {
            id: StoryId::ScriptsStory,
            slug: "scripts",
            category: "Display",
            component: "Any Script",
            name: "CJK & RTL",
            description: "Multilingual text shaping across Simplified Chinese, Japanese, Arabic (RTL), and Hebrew (RTL).",
            code: "ui.text(\"只重绘改变的部分。\");\nui.text(\"يُكتب من اليمين إلى اليسار.\");",
        },
        Story {
            id: StoryId::CodeBlockStory,
            slug: "code-block",
            category: "Display",
            component: "Code Block",
            name: "Syntax & Copy",
            description: "Monospace code block with header bar, language badge, line numbers, and copy button.",
            code: "ui.code_block(src).title(\"main.rs\").language(\"rust\").line_numbers(true).show();",
        },
        Story {
            id: StoryId::TraceStory,
            slug: "trace",
            category: "Feedback",
            component: "Trace",
            name: "Execution Timeline",
            description: "Vertical execution trace with status dots, connecting lines, duration badges, and details.",
            code: "ui.trace().title(\"Build\").step(\"Parse\", \"12ms\", Tone::Success).detail(\"48 files\").show();",
        },
        Story {
            id: StoryId::MarkerAndItemStory,
            slug: "marker",
            category: "Display",
            component: "Marker & Item",
            name: "Callouts & Rows",
            description: "Horizontal callout Marker dividers and structured clickable Item rows.",
            code: "ui.marker(\"Checkpoint\").tone(Tone::Accent).show();\nui.item(\"README.md\").description(\"Project overview\").icon(IconName::File).show();",
        },
        Story {
            id: StoryId::ChatStory,
            slug: "chat",
            category: "Display",
            component: "Bubble & Message",
            name: "Conversation",
            description: "Chat Message threads with avatars, timestamps, incoming/outgoing Bubbles, and Attachments.",
            code: "ui.message(\"Ada\", \"Shipped the update!\").timestamp(\"10:42\").show();\nui.attachment(\"report.pdf\", \"2.4 MB\").show();",
        },
        Story {
            id: StoryId::InputOtpStory,
            slug: "input-otp",
            category: "Inputs",
            component: "Input OTP",
            name: "Verification Code",
            description: "Segmented one-time password input boxes synchronized with an alphanumeric input.",
            code: "ui.input_otp(&mut otp, 6).show();",
        },
        Story {
            id: StoryId::InputGroupStory,
            slug: "input-group",
            category: "Inputs",
            component: "Input Group",
            name: "Prefix & Suffix",
            description: "Unified bordered input group joining prefix and suffix addons with a text input.",
            code: "ui.input_group(&mut val).prefix(\"$\").suffix(\".00\").placeholder(\"0\").show();",
        },
        Story {
            id: StoryId::CarouselStory,
            slug: "carousel",
            category: "Navigation",
            component: "Carousel",
            name: "Slide Viewer",
            description: "Horizontal slide viewer with Prev/Next navigation and clickable dot indicators.",
            code: "ui.carousel(&mut slide, 3).show(|ui, i| { ui.heading(format_args!(\"Slide {i}\")); });",
        },
        Story {
            id: StoryId::BarChartStory,
            slug: "chart",
            category: "Display",
            component: "Chart",
            name: "Bar Chart",
            description: "Theme-aware vector bar chart with gridlines and proportional bars on ui.canvas.",
            code: "ui.bar_chart(&[(\"Mon\", 24.0), (\"Tue\", 42.0)]).height(140.0).show();",
        },
        Story {
            id: StoryId::CommandPaletteStory,
            slug: "command",
            category: "Overlays",
            component: "Command",
            name: "Command Palette",
            description: "Searchable command palette with live filtering, icons, shortcuts, and empty state.",
            code: "ui.command(&mut query).item(\"New file\", \"Ctrl+N\").icon(IconName::Plus).show();",
        },
        Story {
            id: StoryId::QuestionnaireStory,
            slug: "questionnaire",
            category: "Feedback",
            component: "Questionnaire",
            name: "Multi-Step Flow",
            description: "Guided multi-step card with step badge, progress bar, body slot, and Back/Next buttons.",
            code: "ui.questionnaire(\"Setup\", &mut step, 3).show(|ui| { ... });",
        },
        Story {
            id: StoryId::WindowControlsStory,
            slug: "window-controls",
            category: "Overlays",
            component: "TitleBar & WindowControls",
            name: "Desktop Chrome",
            description: "Draggable desktop title bar with minimize, maximize/restore (Snap Layouts), close, fullscreen, always-on-top pin, hide-to-tray, system menu, attention, and badge actions.",
            code: "ui.title_bar(\"My App\").menu_button(true).pin_button(true).fullscreen_button(true).show();",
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

const SIDES: [(Side, &str); 4] = [
    (Side::Bottom, "Bottom"),
    (Side::Top, "Top"),
    (Side::Left, "Left"),
    (Side::Right, "Right"),
];

const TOAST_POSITIONS: [(ToastPosition, &str); 6] = [
    (ToastPosition::TopLeft, "Top Left"),
    (ToastPosition::TopCenter, "Top Center"),
    (ToastPosition::TopRight, "Top Right"),
    (ToastPosition::BottomLeft, "Bottom Left"),
    (ToastPosition::BottomCenter, "Bottom Center"),
    (ToastPosition::BottomRight, "Bottom Right"),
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
    pub sidebar_page: usize,
    pub panel_at: (f32, f32),
    pub panel_width: f32,
    pub dropped_items: Vec<&'static str>,
    pub sample_svg: Option<Bitmap>,
    pub image_width: f32,
    pub image_height: f32,
    pub image_radius: f32,
    pub image_pattern: usize,
    pub image_alt: String,
    pub canvas_height: f32,
    pub canvas_bars: usize,
    pub canvas_gap: f32,
    pub canvas_radius: f32,
    pub list_height: f32,
    pub list_row_height: f32,
    pub list_count: usize,
    pub scroll_height: f32,
    pub scroll_count: usize,
    pub custom_text: String,
    pub icon_size: f32,
    pub avatar_size: f32,
    pub marquee_duration: f32,
    pub marquee_gap: f32,
    pub empty_title: String,
    pub empty_desc: String,
    pub wave_playing: bool,
    pub wave_time: f32,
    pub wave_seen: f32,
    pub wave_height: f32,
    pub wave_speed: f32,
    pub cells_seed: u64,
    pub code_line_numbers: bool,
    pub otp_code: String,
    pub group_value: String,
    pub carousel_index: usize,
    pub chart_height: f32,
    pub command_query: String,
    pub quiz_step: usize,
    pub attachment_visible: bool,
    pub drawer_side: Side,
    pub drawer_size: f32,
    pub drawer_title: String,
    pub popover_side: Side,
    pub toast_position: ToastPosition,
    pub tabs_line: bool,
    pub pagination_simple: bool,
    pub pagination_siblings: usize,
    pub pagination_pages: usize,
    pub otp_digits: usize,
    pub group_prefix: String,
    pub group_suffix: String,
    pub code_copyable: bool,
    pub code_lang: String,
    pub dialog_title: String,
    pub alert_title: String,
    pub alert_danger: bool,
    pub collapsible_title: String,
    pub menu_side: Side,
    pub table_height: f32,
    pub chat_outgoing: bool,
    pub window_title: String,
    pub win_minimizable: bool,
    pub win_maximizable: bool,
    pub win_closable: bool,
    pub win_fullscreen_btn: bool,
    pub win_pin_btn: bool,
    pub win_hide_btn: bool,
    pub win_menu_btn: bool,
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
            sidebar_page: 0,
            panel_at: (20.0, 20.0),
            panel_width: 240.0,
            dropped_items: Vec::new(),
            sample_svg: None,
            image_width: 240.0,
            image_height: 140.0,
            image_radius: 10.0,
            image_pattern: 0,
            image_alt: "Sample bitmap".to_owned(),
            canvas_height: 140.0,
            canvas_bars: 12,
            canvas_gap: 8.0,
            canvas_radius: 4.0,
            list_height: 220.0,
            list_row_height: 32.0,
            list_count: 1000,
            scroll_height: 180.0,
            scroll_count: 20,
            custom_text: "Default body text rendered crisply on the CPU with HarfRust shaping.".to_owned(),
            icon_size: 20.0,
            avatar_size: 40.0,
            marquee_duration: 14.0,
            marquee_gap: 12.0,
            empty_title: "No projects yet".to_owned(),
            empty_desc: "Create a project to start adding components and stories.".to_owned(),
            wave_playing: false,
            wave_time: 0.0,
            wave_seen: 0.0,
            wave_height: 96.0,
            wave_speed: 2.0,
            cells_seed: 1,
            code_line_numbers: true,
            otp_code: "482".to_owned(),
            group_value: "129".to_owned(),
            carousel_index: 0,
            chart_height: 140.0,
            command_query: String::new(),
            quiz_step: 0,
            attachment_visible: true,
            drawer_side: Side::Bottom,
            drawer_size: 320.0,
            drawer_title: "Inspector".to_owned(),
            popover_side: Side::Bottom,
            toast_position: ToastPosition::BottomRight,
            tabs_line: false,
            pagination_simple: false,
            pagination_siblings: 1,
            pagination_pages: 24,
            otp_digits: 6,
            group_prefix: "$".to_owned(),
            group_suffix: ".00".to_owned(),
            code_copyable: true,
            code_lang: "rust".to_owned(),
            dialog_title: "Edit component".to_owned(),
            alert_title: "Delete project?".to_owned(),
            alert_danger: true,
            collapsible_title: "Advanced options".to_owned(),
            menu_side: Side::Bottom,
            table_height: 180.0,
            chat_outgoing: true,
            window_title: "GUIRS Desktop Window".to_owned(),
            win_minimizable: true,
            win_maximizable: true,
            win_closable: true,
            win_fullscreen_btn: true,
            win_pin_btn: true,
            win_hide_btn: false,
            win_menu_btn: true,
        }
    }
}

pub fn render_story(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    match id {
        StoryId::ButtonVariants => {
            ui.row().w_fill().flex_wrap().gap(10).items_center().children(|ui| {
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
            ui.row().w_fill().flex_wrap().gap(10).items_center().children(|ui| {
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
            ui.row().w_fill().flex_wrap().gap(10).children(|ui| {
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
            ui.column().w_fill().max_w(340).gap(12).children(|ui| {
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
            ui.column().w_fill().max_w(340).gap(16).children(|ui| {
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
            ui.column().w_fill().max_w(360).children(|ui| {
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
                ui.title(&state.label);
                ui.heading("Section Heading");
                ui.text(&state.custom_text);
                ui.text("Muted secondary caption text.").muted();
                ui.text("Monospace token: 0x2563EB").mono();
            });
        }
        StoryId::RichTextStory => {
            let body = state.custom_text.clone();
            ui.rich_text(|t| {
                t.text(&body);
                t.text(" ");
                t.bold("crisp typography");
                t.text(" · ");
                t.code("code span");
                t.text(" · ");
                t.italic("emphasis");
                t.text(" · ");
                t.link("link", 0usize);
            });
        }
        StoryId::AvatarStory => {
            ui.row().w_fill().flex_wrap().gap(12).items_center().children(|ui| {
                ui.avatar(&state.label).size(state.avatar_size);
                ui.avatar("Ada Lovelace").small();
                ui.avatar("Grace Hopper");
                ui.avatar("Alan Turing").large();
            });
            ui.avatar_group().children(|g| {
                g.avatar("Ada Lovelace");
                g.avatar("Grace Hopper");
                g.avatar("Alan Turing");
                g.avatar("Barbara Liskov");
            });
        }
        StoryId::BadgeTones => {
            ui.row().w_fill().flex_wrap().gap(8).items_center().children(|ui| {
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
            ui.row().w_fill().flex_wrap().gap(8).items_center().children(|ui| {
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
            ui.row().w_fill().flex_wrap().gap(14).items_center().children(|ui| {
                for (icon, name) in icons {
                    ui.column().center().gap(4).children(|ui| {
                        ui.icon(icon).size(state.icon_size);
                        ui.text(name).muted();
                    });
                }
            });
        }
        StoryId::DescriptionListStory => {
            ui.column().w_fill().max_w(420).children(|ui| {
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
            ui.column().w_fill().max_w(340).gap(14).children(|ui| {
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
            ui.empty(&state.empty_title).description(&state.empty_desc);
        }
        StoryId::ToastStory => {
            ui.set_toast_position(state.toast_position);
            ui.row().w_fill().flex_wrap().gap(10).children(|ui| {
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
            ui.column().w_fill().max_w(440).gap(12).children(|ui| {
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
            ui.column().w_fill().max_w(420).gap(14).children(|ui| {
                let mut bar = ui.tabs(&mut state.tab, &tabs);
                if state.tabs_line {
                    bar = bar.line();
                }
                if bar.changed() {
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
                let mut p = ui
                    .pagination(&mut state.page, state.pagination_pages)
                    .siblings(state.pagination_siblings);
                if state.pagination_simple {
                    p = p.simple();
                }
                if p.changed() {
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
            ui.collapsible(&state.collapsible_title)
                .default_open(true)
                .children(|ui| {
                    ui.text("Hidden settings live inside collapsible sections.")
                        .muted();
                });
        }
        StoryId::TooltipAndPopover => {
            ui.row().w_fill().flex_wrap().gap(12).children(|ui| {
                let b = ui.button("Hover for tooltip").outline().response();
                ui.tooltip_with(&b, "Keyboard shortcut: Cmd+K")
                    .side(state.popover_side);
                let trigger = ui.button("Open popover").primary().response();
                ui.popover(&trigger)
                    .side(state.popover_side)
                    .children(|ui| {
                        ui.column().p(12).gap(6).children(|ui| {
                            ui.heading("Popover");
                            ui.text(format_args!(
                                "Opening on {:?} side.",
                                state.popover_side
                            ))
                            .muted();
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
                .title(&state.dialog_title)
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
            let mut alert = ui
                .alert_dialog("storybook-alert-dialog", &state.alert_title)
                .description("This action cannot be undone.")
                .confirm("Delete");
            if state.alert_danger {
                alert = alert.danger();
            }
            let confirmed = alert.confirmed();
            if confirmed {
                state.alert_dialog_open = false;
                log.push("alert_dialog/confirm", "deleted");
            }
        }
        StoryId::DrawerStory => {
            if state.drawer_open {
                ui.open_dialog("storybook-drawer");
            } else {
                ui.close_dialog("storybook-drawer");
            }
            if ui
                .button(format_args!("Open Drawer ({:?})", state.drawer_side))
                .outline()
                .clicked()
            {
                state.drawer_open = true;
                ui.open_dialog("storybook-drawer");
                log.push("drawer/open", format!("{:?}", state.drawer_side));
            }
            if ui.dialog_dismissed("storybook-drawer") {
                state.drawer_open = false;
                log.push("drawer/close", "dismissed");
            }
            ui.sheet("storybook-drawer")
                .title(&state.drawer_title)
                .side(state.drawer_side)
                .size(state.drawer_size)
                .children(|ui| {
                    ui.column().gap(10).children(|ui| {
                        ui.text(format_args!(
                            "Slide-over panel opened from {:?} ({:.0}px).",
                            state.drawer_side, state.drawer_size
                        ))
                        .muted();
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
                .h(state.table_height)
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
                    .duration(state.marquee_duration)
                    .pause_on_hover(true)
                    .gap(state.marquee_gap)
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
                ui.row().w_fill().flex_wrap().gap(12).children(|ui| {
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

                ui.row().w_fill().flex_wrap().gap(14).items_center().children(|ui| {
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

                ui.row().w_fill().gap(12).items_center().children(|ui| {
                    ui.skeleton_box(44.0, 44.0).circle().show();
                    ui.column().gap(8).children(|ui| {
                        ui.skeleton_box(180.0, 14.0).show();
                        ui.skeleton_box(130.0, 12.0).show();
                    });
                });
            });
        }
        StoryId::MenuStory => {
            ui.row().w_fill().flex_wrap().gap(12).items_center().children(|ui| {
                let trigger = ui.button("Actions").outline().icon_end(IconName::ChevronDown).response();
                ui.dropdown_menu(&trigger).children(|ui| {
                    ui.menu_label("File");
                    if ui.menu_item("Rename").icon(IconName::Edit).clicked() {
                        log.push("menu/select", "rename");
                    }
                    if ui.menu_item("Duplicate").icon(IconName::Copy).clicked() {
                        log.push("menu/select", "duplicate");
                    }
                    ui.menu_separator();
                    if ui.menu_item("Delete").icon(IconName::Trash).danger().clicked() {
                        log.push("menu/select", "delete");
                    }
                });

                let border = ui.theme().border;
                let area = ui
                    .row()
                    .px(18)
                    .py(12)
                    .rounded(8)
                    .border(1.0, border)
                    .bg_surface()
                    .children_with_response(|ui| {
                        ui.text("Right-click here").muted();
                    })
                    .1;
                ui.context_menu(&area).children(|ui| {
                    if ui.menu_item("Inspect").icon(IconName::Eye).clicked() {
                        log.push("context_menu/select", "inspect");
                    }
                    if ui.menu_item("Copy").icon(IconName::Copy).clicked() {
                        log.push("context_menu/select", "copy");
                    }
                });
            });
        }
        StoryId::MenuBarStory => {
            ui.column().w_fill().gap(8).children(|ui| {
                ui.menu_bar().children(|bar| {
                    bar.menu("File").children(|ui| {
                        if ui.menu_item("New").shortcut(Shortcut::command('n')).clicked() {
                            log.push("menu_bar/file", "new");
                        }
                        if ui.menu_item("Open").shortcut(Shortcut::command('o')).clicked() {
                            log.push("menu_bar/file", "open");
                        }
                        ui.menu_separator();
                        if ui.menu_item("Close").clicked() {
                            log.push("menu_bar/file", "close");
                        }
                    });
                    bar.menu("Edit").children(|ui| {
                        if ui.menu_item("Undo").shortcut(Shortcut::command('z')).clicked() {
                            log.push("menu_bar/edit", "undo");
                        }
                        if ui.menu_item("Redo").clicked() {
                            log.push("menu_bar/edit", "redo");
                        }
                    });
                    bar.menu("View").children(|ui| {
                        if ui.menu_item("Zoom In").clicked() {
                            log.push("menu_bar/view", "zoom_in");
                        }
                    });
                });
                ui.text("Open File, Edit, or View to test cascading menus.").muted();
            });
        }
        StoryId::SidebarStory => {
            let border = ui.theme().border;
            ui.column().w_fill().max_w(260).p(8).gap(2).bg_surface().rounded(8).border(1.0, border).children(|ui| {
                ui.sidebar_label("Workspace");
                if ui.sidebar_item(&mut state.sidebar_page, 0, "Inbox").icon(IconName::Mail).badge(12).changed() {
                    log.push("sidebar/select", "inbox");
                }
                if ui.sidebar_item(&mut state.sidebar_page, 1, "Notifications").icon(IconName::Bell).badge(3).changed() {
                    log.push("sidebar/select", "notifications");
                }
                if ui.sidebar_item(&mut state.sidebar_page, 2, "Archive").icon(IconName::Folder).changed() {
                    log.push("sidebar/select", "archive");
                }
                ui.sidebar_label("System");
                ui.sidebar_item(&mut state.sidebar_page, 3, "Trash").icon(IconName::Trash).disabled(true);
            });
        }
        StoryId::ListStory => {
            let border = ui.theme().border;
            ui.list(state.list_count.max(1))
                .row_height(state.list_row_height)
                .style(guirs::Style::column().w_fill().h(state.list_height))
                .show(|ui, i| {
                    ui.row()
                        .flex_nowrap()
                        .fill()
                        .px(12)
                        .gap(10)
                        .items_center()
                        .border_b(1.0, border)
                        .children(|ui| {
                            ui.badge(format_args!("#{}", i + 1));
                            ui.text(format_args!("Virtualized row {}", i + 1));
                        });
                });
        }
        StoryId::ScrollStory => {
            let border = ui.theme().border;
            ui.scroll()
                .w_fill()
                .h(state.scroll_height)
                .p(8)
                .gap(6)
                .bg_surface()
                .rounded(8)
                .border(1.0, border)
                .children(|ui| {
                    for i in 1..=state.scroll_count.max(1) {
                        ui.row()
                            .w_fill()
                            .px(10)
                            .py(6)
                            .rounded(6)
                            .border(1.0, border)
                            .children(|ui| {
                                ui.text(format_args!("Scrollable item {i}"));
                            });
                    }
                });
        }
        StoryId::CanvasStory => {
            let bars = state.canvas_bars.clamp(2, 32);
            let gap = state.canvas_gap;
            let radius = state.canvas_radius;
            ui.canvas(guirs::Sizing::FILL, state.canvas_height)
                .paint(|p| {
                    let (w, h) = p.size();
                    let (surface, accent) = {
                        let t = p.theme();
                        (t.surface, t.accent)
                    };
                    p.rounded(guirs::Rect::new(0.0, 0.0, w, h), 8.0, surface);
                    let bar_w = ((w - gap * (bars + 1) as f32) / bars as f32).max(3.0);
                    for i in 0..bars {
                        let frac = 0.25 + ((i * 37) % 70) as f32 / 100.0;
                        let bh = (h - 24.0).max(8.0) * frac;
                        let x = gap + i as f32 * (bar_w + gap);
                        let y = h - 12.0 - bh;
                        p.rounded(guirs::Rect::new(x, y, bar_w, bh), radius, accent);
                    }
                });
        }
        StoryId::ImageStory => {
            if state.sample_svg.is_none() {
                state.sample_svg = make_sample_bitmap(state.image_pattern);
            }
            let radius = state.image_radius;
            let iw = state.image_width;
            let ih = state.image_height;
            ui.column().w_fill().gap(10).children(|ui| {
                if let Some(bmp) = &state.sample_svg {
                    ui.row()
                        .flex_nowrap()
                        .w(iw)
                        .h(ih)
                        .rounded(radius)
                        .overflow_hidden()
                        .children(|ui| {
                            ui.image(bmp).size(iw, ih).alt(&state.image_alt);
                        });
                    ui.text(format_args!(
                        "{}×{} px · pattern #{} · radius {:.0}px (customize below)",
                        iw.round(),
                        ih.round(),
                        state.image_pattern + 1,
                        radius
                    ))
                    .muted();
                } else {
                    ui.text("Image creation unavailable.").muted();
                }
            });
        }
        StoryId::FloatingPanelStory => {
            ui.column().gap(10).children(|ui| {
                if ui.button(if state.dialog_open { "Hide Floating Panel" } else { "Show Floating Panel" }).primary().clicked() {
                    state.dialog_open = !state.dialog_open;
                    log.push("floating_panel/toggle", if state.dialog_open { "open" } else { "closed" });
                }
                ui.text("Click to toggle a movable floating inspector panel over the window.").muted();
                if state.dialog_open {
                    let coords = state.panel_at;
                    let panel = ui
                        .floating_panel(&mut state.panel_at)
                        .title("Inspector")
                        .closable()
                        .w(state.panel_width);
                    let ((), response) = panel.children_with_response(|ui| {
                        ui.text("Drag this panel by its title bar.").muted();
                        ui.badge(format_args!("x={:.0} y={:.0}", coords.0, coords.1));
                    });
                    if response.closed() {
                        state.dialog_open = false;
                        log.push("floating_panel/close", "closed");
                    }
                }
            });
        }
        StoryId::DragStory => {
            let border = ui.theme().border;
            let accent = ui.theme().accent;
            let active_drag = ui.drag_payload::<&'static str>().copied();
            ui.column().w_fill().gap(12).children(|ui| {
                ui.row().w_fill().flex_wrap().gap(8).children(|ui| {
                    for item in ["Design", "Build", "Test"] {
                        let is_picked = active_drag == Some(item);
                        let r = ui
                            .row()
                            .px(12)
                            .py(8)
                            .gap(6)
                            .rounded(6)
                            .bg_surface()
                            .border(1.0, if is_picked { accent } else { border })
                            .opacity(if is_picked { 0.45 } else { 1.0 })
                            .children_with_response(|ui| {
                                ui.icon(IconName::GripVertical);
                                ui.text(item);
                            })
                            .1;
                        ui.drag_source(&r, || item);
                    }
                });
                let is_dragging = active_drag.is_some();
                let zone = ui
                    .column()
                    .w_fill()
                    .p(16)
                    .gap(6)
                    .rounded(8)
                    .border_dashed()
                    .border(if is_dragging { 2.0 } else { 1.0 }, if is_dragging { accent } else { border })
                    .children_with_response(|ui| {
                        if state.dropped_items.is_empty() {
                            ui.text(if is_dragging {
                                "Release to drop here"
                            } else {
                                "Drop a chip here"
                            })
                            .muted();
                        } else {
                            ui.row().w_fill().flex_wrap().gap(6).children(|ui| {
                                for label in &state.dropped_items {
                                    ui.badge(*label).primary();
                                }
                            });
                        }
                    })
                    .1;
                let mut target = ui.drop_target::<&'static str>(&zone);
                if let Some(dropped) = target.drop() {
                    state.dropped_items.push(dropped);
                    log.push("drag/drop", dropped);
                }
                if let Some(item) = active_drag {
                    ui.drag_preview(|ui| {
                        ui.row().gap(6).items_center().children(|ui| {
                            ui.icon(IconName::GripVertical);
                            ui.text(item);
                        });
                    });
                }
            });
        }
        StoryId::WaveformStory => {
            let time = state.wave_time;
            let speed = state.wave_speed;
            let height = state.wave_height;
            ui.column().w_fill().gap(12).children(|ui| {
                ui.canvas(guirs::Sizing::FILL, height).paint(|p| {
                    let (w, h) = p.size();
                    let ink = p.theme().foreground;
                    let bars = (w / 2.0) as usize;
                    for i in 0..bars {
                        let x = i as f32 / bars.max(1) as f32;
                        let moving = (x * 9.0 - time * speed).sin() * (x * 53.0).sin();
                        let level = moving * (1.0 - (2.0 * x - 1.0).abs());
                        let bh = (level.abs() * h).max(1.0);
                        p.rect(guirs::Rect::new(i as f32 * 2.0, (h - bh) / 2.0, 1.0, bh), ink);
                    }
                });
                let now = ui.elapsed().as_secs_f32();
                if state.wave_playing {
                    state.wave_time += now - state.wave_seen;
                    ui.request_repaint();
                }
                state.wave_seen = now;
                ui.row().w_fill().flex_wrap().gap(12).items_center().children(|ui| {
                    let (label, icon) = if state.wave_playing {
                        ("Pause", IconName::Pause)
                    } else {
                        ("Play", IconName::Play)
                    };
                    if ui.button(label).icon(icon).outline().small().clicked() {
                        state.wave_playing = !state.wave_playing;
                        log.push("waveform/toggle", if state.wave_playing { "playing" } else { "paused" });
                    }
                    ui.text("Drawn straight into the frame.").text_sm().muted();
                });
            });
        }
        StoryId::CellsStory => {
            let seed = state.cells_seed;
            ui.column().w_fill().gap(12).children(|ui| {
                ui.canvas(guirs::Sizing::FILL, 112).paint(|p| {
                    let (w, h) = p.size();
                    let (bg, fg) = {
                        let t = p.theme();
                        (t.background, t.foreground)
                    };
                    let step = 14.0;
                    let cols = (w / step).floor().max(1.0) as usize;
                    let rows = (h / step).floor().max(1.0) as usize;
                    for r in 0..rows {
                        for c in 0..cols {
                            let mut x = (r as u64).wrapping_mul(374_761_393)
                                .wrapping_add((c as u64).wrapping_mul(668_265_263))
                                .wrapping_add(seed.wrapping_mul(2_246_822_519));
                            x ^= x >> 13;
                            x = x.wrapping_mul(1_274_126_177);
                            x ^= x >> 16;
                            let shade = (x & 0xff) as f32 / 255.0;
                            let color = bg.mix(fg, 0.08 + shade * 0.65);
                            p.rounded(
                                guirs::Rect::new(c as f32 * step, r as f32 * step, 11.0, 11.0),
                                2.0,
                                color,
                            );
                        }
                    }
                });
                if ui.button("Shuffle").icon(IconName::Refresh).outline().small().clicked() {
                    state.cells_seed = state.cells_seed.wrapping_add(1);
                    log.push("cells/shuffle", format!("seed = {}", state.cells_seed));
                }
            });
        }
        StoryId::ScriptsStory => {
            ui.column().w_fill().gap(10).children(|ui| {
                for (name, sample) in [
                    ("中文", "只重绘改变的部分。"),
                    ("日本語", "変わった部分だけを描き直す。"),
                    ("العربية", "يكتب من اليمين إلى اليسار."),
                    ("עברית", "נכתב מימין לשמאל."),
                ] {
                    ui.row().w_fill().items_baseline().gap(12).children(|ui| {
                        ui.text(name).w(72).muted();
                        ui.text(sample).w_fill();
                    });
                }
            });
        }
        StoryId::CodeBlockStory => {
            let sample = "fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n\nfn main() {\n    println!(\"{}\", greet(\"GUIRS\"));\n}";
            if ui
                .code_block(sample)
                .title("main.rs")
                .language(&state.code_lang)
                .line_numbers(state.code_line_numbers)
                .copyable(state.code_copyable)
                .show()
            {
                log.push("code_block/copy", "main.rs");
            }
        }
        StoryId::TraceStory => {
            ui.trace()
                .title("Build pipeline")
                .step("Parse sources", "14 ms", Tone::Success)
                .detail("48 Rust modules indexed")
                .step("Type check", "38 ms", Tone::Accent)
                .detail("0 errors, 0 warnings")
                .step("Link binary", "62 ms", Tone::Warning)
                .detail("Incremental link completed")
                .show();
        }
        StoryId::MarkerAndItemStory => {
            ui.column().w_fill().gap(12).children(|ui| {
                ui.marker("Today").tone(state.tone).icon(IconName::Clock).show();
                if ui
                    .item("Design System")
                    .description("Semantic tokens, typography, and themes")
                    .icon(IconName::Layers)
                    .badge("v0.1")
                    .show()
                {
                    log.push("item/click", "design-system");
                }
                if ui
                    .item("Accessibility Audit")
                    .description("AccessKit roles and keyboard focus order")
                    .icon(IconName::Check)
                    .trailing("Passed")
                    .show()
                {
                    log.push("item/click", "a11y");
                }
            });
        }
        StoryId::ChatStory => {
            ui.column().w_fill().gap(10).children(|ui| {
                ui.message("Ada", "Did the new responsive Storybook layout pass?")
                    .timestamp("10:41")
                    .show();
                ui.message("You", "Yes — the stories wrap cleanly on mobile and desktop.")
                    .outgoing(state.chat_outgoing)
                    .timestamp("10:42")
                    .show();
                if state.attachment_visible
                    && ui
                        .attachment("storybook-audit.pdf", "1.8 MB")
                        .icon(IconName::File)
                        .removable(true)
                        .show()
                {
                    state.attachment_visible = false;
                    log.push("attachment/remove", "storybook-audit.pdf");
                }
            });
        }
        StoryId::InputOtpStory => {
            if ui
                .input_otp(&mut state.otp_code, state.otp_digits)
                .disabled(state.disabled)
                .show()
            {
                log.push("input_otp/change", state.otp_code.clone());
            }
        }
        StoryId::InputGroupStory => {
            if ui
                .input_group(&mut state.group_value)
                .prefix(&state.group_prefix)
                .suffix(&state.group_suffix)
                .placeholder("0")
                .disabled(state.disabled)
                .show()
            {
                log.push("input_group/change", state.group_value.clone());
            }
        }
        StoryId::CarouselStory => {
            let slides = [
                ("CPU-First", "Consistent crisp rendering without GPU startup stalls."),
                ("Accessible", "Built-in AccessKit tree and full keyboard navigation."),
                ("Responsive", "Breakpoint helpers and wrapping rows."),
            ];
            if ui.carousel(&mut state.carousel_index, slides.len()).show(|ui, i| {
                let (title, body) = slides[i];
                ui.column().gap(6).children(|ui| {
                    ui.heading(title);
                    ui.text(body).muted();
                });
            }) {
                log.push("carousel/change", format!("slide {}", state.carousel_index + 1));
            }
        }
        StoryId::BarChartStory => {
            let data = [
                ("Mon", 28.0),
                ("Tue", 46.0),
                ("Wed", 34.0),
                ("Thu", 62.0),
                ("Fri", 54.0),
                ("Sat", 38.0),
            ];
            ui.bar_chart(&data)
                .height(state.chart_height)
                .tone(state.tone)
                .show();
        }
        StoryId::CommandPaletteStory => {
            if let Some(idx) = ui
                .command(&mut state.command_query)
                .item("New File", "Ctrl+N")
                .icon(IconName::Plus)
                .item("Open Settings", "Ctrl+,")
                .icon(IconName::Settings)
                .item("Toggle Dark Mode", "Ctrl+D")
                .icon(IconName::Moon)
                .item("Run Tests", "Ctrl+T")
                .icon(IconName::Play)
                .show()
            {
                log.push("command/select", format!("item #{idx}"));
            }
        }
        StoryId::QuestionnaireStory => {
            let prompts = [
                ("Project Name", "Choose a name for your application."),
                ("Theme Preset", "Select your default light/dark appearance."),
                ("Review", "Confirm settings and launch your workspace."),
            ];
            let current_step = state.quiz_step;
            let (title, desc) = prompts[current_step.min(prompts.len() - 1)];
            if ui
                .questionnaire(title, &mut state.quiz_step, prompts.len())
                .description(desc)
                .show(|ui| match current_step {
                    0 => {
                        ui.text_input(&mut state.label).w_fill();
                    }
                    1 => {
                        ui.select(&mut state.tone, &TONES).small();
                    }
                    _ => {
                        ui.text(format_args!("Ready to create \"{}\"", state.label)).muted();
                    }
                })
            {
                log.push("questionnaire/step", format!("step {}", state.quiz_step + 1));
            }
        }
        StoryId::WindowControlsStory => {
            let theme = ui.theme();
            ui.column().w_fill().gap(14).children(|ui| {
                ui.column()
                    .w_fill()
                    .bg(theme.background)
                    .rounded(theme.radius_lg)
                    .border(1.0, theme.border)
                    .overflow_hidden()
                    .children(|ui| {
                        ui.title_bar(&state.window_title)
                            .menu_button(state.win_menu_btn)
                            .minimizable(state.win_minimizable)
                            .maximizable(state.win_maximizable)
                            .closable(state.win_closable)
                            .fullscreen_button(state.win_fullscreen_btn)
                            .pin_button(state.win_pin_btn)
                            .hide_button(state.win_hide_btn)
                            .show();
                        ui.column().w_fill().p(16).gap(8).children(|ui| {
                            ui.text("Live desktop title bar preview (controls operate the Storybook window).").muted();
                            ui.row().flex_wrap().gap(8).children(|ui| {
                                ui.badge(if ui.window_maximized() { "Maximized" } else { "Normal" });
                                if ui.window_fullscreen() {
                                    ui.badge("Full screen").tone(Tone::Accent);
                                }
                                if ui.window_always_on_top() {
                                    ui.badge("Always on top").tone(Tone::Success);
                                }
                                if !ui.window_decorations() {
                                    ui.badge("Borderless").tone(Tone::Warning);
                                }
                                if !ui.window_resizable() {
                                    ui.badge("Size locked").tone(Tone::Neutral);
                                }
                            });
                        });
                    });

                ui.row().w_fill().flex_wrap().gap(8).children(|ui| {
                    if ui.button("Minimize").outline().clicked() {
                        ui.minimize_window();
                        log.push("window/minimize", "requested");
                    }
                    if ui
                        .button(if ui.window_maximized() { "Restore" } else { "Maximize" })
                        .outline()
                        .clicked()
                    {
                        ui.toggle_window_maximized();
                        log.push("window/maximize", format!("{}", !ui.window_maximized()));
                    }
                    if ui
                        .button(if ui.window_fullscreen() { "Exit Full Screen" } else { "Full Screen" })
                        .outline()
                        .clicked()
                    {
                        ui.toggle_fullscreen();
                        log.push("window/fullscreen", format!("{}", ui.window_fullscreen()));
                    }
                    if ui
                        .button(if ui.window_always_on_top() { "Unpin" } else { "Always on Top" })
                        .outline()
                        .clicked()
                    {
                        ui.toggle_always_on_top();
                        log.push("window/always_on_top", format!("{}", ui.window_always_on_top()));
                    }
                    if ui
                        .button(if ui.window_decorations() { "Hide Border" } else { "Show Border" })
                        .outline()
                        .clicked()
                    {
                        ui.set_window_decorations(!ui.window_decorations());
                        log.push("window/decorations", format!("{}", ui.window_decorations()));
                    }
                    if ui
                        .button(if ui.window_resizable() { "Lock Size" } else { "Unlock Size" })
                        .outline()
                        .clicked()
                    {
                        ui.set_window_resizable(!ui.window_resizable());
                        log.push("window/resizable", format!("{}", ui.window_resizable()));
                    }
                    if ui.button("Center").outline().clicked() {
                        ui.center_window();
                        log.push("window/center", "requested");
                    }
                    if ui.button("Attention (Info)").ghost().clicked() {
                        ui.request_attention(Attention::Informational);
                        log.push("window/attention", "informational");
                    }
                    if ui.button("Badge: 3").ghost().clicked() {
                        ui.set_badge("3");
                        log.push("window/badge", "3");
                    }
                    if ui.button("Clear Badge").ghost().clicked() {
                        ui.clear_badge();
                        log.push("window/badge", "clear");
                    }
                });
            });
        }
    }
}

const IMAGE_PATTERNS: [(usize, &str); 4] = [
    (0, "Gradient + Circle"),
    (1, "Checkerboard"),
    (2, "Concentric Rings"),
    (3, "Diagonal Stripes"),
];

fn make_sample_bitmap(pattern: usize) -> Option<Bitmap> {
    let (w, h) = (240u32, 140u32);
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let px: [u8; 4] = match pattern {
                1 => {
                    let cell = ((x / 20) + (y / 20)) % 2;
                    if cell == 0 {
                        [37, 99, 235, 255]
                    } else {
                        [219, 234, 254, 255]
                    }
                }
                2 => {
                    let dx = x as f32 - w as f32 * 0.5;
                    let dy = y as f32 - h as f32 * 0.5;
                    let d = (dx * dx + dy * dy).sqrt();
                    if ((d / 16.0) as u32).is_multiple_of(2) {
                        [124, 58, 237, 255]
                    } else {
                        [237, 233, 254, 255]
                    }
                }
                3 => {
                    if ((x + y) / 16).is_multiple_of(2) {
                        [22, 163, 74, 255]
                    } else {
                        [220, 252, 231, 255]
                    }
                }
                _ => {
                    let dx = x as f32 - 72.0;
                    let dy = y as f32 - 70.0;
                    let dist = (dx * dx + dy * dy).sqrt();
                    let cov = (34.5 - dist).clamp(0.0, 1.0);
                    let br = (37 + (x * 80) / w) as f32;
                    let bg = (99 + (y * 70) / h) as f32;
                    let bb = (235 - (y * 40) / h) as f32;
                    let r = (br * (1.0 - cov) + 147.0 * cov).round() as u8;
                    let g = (bg * (1.0 - cov) + 197.0 * cov).round() as u8;
                    let b = (bb * (1.0 - cov) + 253.0 * cov).round() as u8;
                    [r, g, b, 255]
                }
            };
            rgba.extend_from_slice(&px);
        }
    }
    Bitmap::from_rgba(w, h, rgba)
}

pub fn render_controls(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    ui.column().w_fill().max_w(520).gap(10).children(|ui| {
        if matches!(
            id,
            StoryId::ButtonVariants
                | StoryId::ButtonStates
                | StoryId::BadgeTones
                | StoryId::AlertTones
                | StoryId::DialogStory
                | StoryId::ExtrasStory
        ) {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Label").w(112).muted();
                if ui.text_input(&mut state.label).w_fill().changed() {
                    log.push("control/label", state.label.clone());
                }
            });
        }

        if matches!(id, StoryId::TextInputStates | StoryId::ComboboxSearch) {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Placeholder").w(112).muted();
                if ui
                    .text_input(&mut state.placeholder)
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

        if id == StoryId::ImageStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Pattern").w(100).muted();
                if ui.select(&mut state.image_pattern, &IMAGE_PATTERNS).small().changed() {
                    state.sample_svg = make_sample_bitmap(state.image_pattern);
                    log.push("control/image_pattern", format!("{}", state.image_pattern));
                }
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Width").w(100).muted();
                ui.slider(&mut state.image_width, 64.0..=400.0).step(4.0).w_fill();
                ui.text(format_args!("{:.0}", state.image_width)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.image_height, 48.0..=280.0).step(4.0).w_fill();
                ui.text(format_args!("{:.0}", state.image_height)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Radius").w(100).muted();
                ui.slider(&mut state.image_radius, 0.0..=48.0).step(1.0).w_fill();
                ui.text(format_args!("{:.0}", state.image_radius)).mono();
            });
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Alt text").w(112).muted();
                ui.text_input(&mut state.image_alt).w_fill();
            });
        }

        if id == StoryId::CanvasStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.canvas_height, 60.0..=260.0).step(4.0).w_fill();
                ui.text(format_args!("{:.0}", state.canvas_height)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Bars").w(100).muted();
                ui.number_input(&mut state.canvas_bars, 2..=32).small().w(120);
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Gap").w(100).muted();
                ui.slider(&mut state.canvas_gap, 2.0..=16.0).step(1.0).w_fill();
                ui.text(format_args!("{:.0}", state.canvas_gap)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Radius").w(100).muted();
                ui.slider(&mut state.canvas_radius, 0.0..=16.0).step(1.0).w_fill();
                ui.text(format_args!("{:.0}", state.canvas_radius)).mono();
            });
        }

        if id == StoryId::ListStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.list_height, 120.0..=360.0).step(10.0).w_fill();
                ui.text(format_args!("{:.0}", state.list_height)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Row height").w(100).muted();
                ui.slider(&mut state.list_row_height, 24.0..=56.0).step(2.0).w_fill();
                ui.text(format_args!("{:.0}", state.list_row_height)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Items").w(100).muted();
                ui.number_input(&mut state.list_count, 5..=5000).small().w(120);
            });
        }

        if id == StoryId::ScrollStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.scroll_height, 100.0..=320.0).step(10.0).w_fill();
                ui.text(format_args!("{:.0}", state.scroll_height)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Items").w(100).muted();
                ui.number_input(&mut state.scroll_count, 5..=50).small().w(120);
            });
        }

        if id == StoryId::FloatingPanelStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Width").w(100).muted();
                ui.slider(&mut state.panel_width, 180.0..=380.0).step(10.0).w_fill();
                ui.text(format_args!("{:.0}", state.panel_width)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Position").w(100).muted();
                if ui.button("Reset position").small().outline().clicked() {
                    state.panel_at = (20.0, 20.0);
                    log.push("control/panel_reset", "20,20");
                }
            });
        }

        if id == StoryId::DragStory && !state.dropped_items.is_empty() {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Dropped").w(100).muted();
                if ui.button("Clear items").small().outline().clicked() {
                    state.dropped_items.clear();
                    log.push("control/drag_clear", "cleared");
                }
            });
        }

        if matches!(
            id,
            StoryId::TypographyScale | StoryId::RichTextStory | StoryId::AvatarStory | StoryId::FormStory
        ) {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text(if id == StoryId::AvatarStory { "Name" } else { "Title" }).w(112).muted();
                ui.text_input(&mut state.label).w_fill();
            });
        }

        if matches!(id, StoryId::TypographyScale | StoryId::RichTextStory) {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Body text").w(112).muted();
                ui.text_input(&mut state.custom_text).w_fill();
            });
        }

        if id == StoryId::AvatarStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Size").w(100).muted();
                ui.slider(&mut state.avatar_size, 24.0..=80.0).step(2.0).w_fill();
                ui.text(format_args!("{:.0}px", state.avatar_size)).mono();
            });
        }

        if id == StoryId::IconGallery {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Icon size").w(100).muted();
                ui.slider(&mut state.icon_size, 12.0..=40.0).step(1.0).w_fill();
                ui.text(format_args!("{:.0}px", state.icon_size)).mono();
            });
        }

        if id == StoryId::EmptyState {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Title").w(112).muted();
                ui.text_input(&mut state.empty_title).w_fill();
            });
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Description").w(112).muted();
                ui.text_input(&mut state.empty_desc).w_fill();
            });
        }

        if id == StoryId::MarqueeStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Duration").w(100).muted();
                ui.slider(&mut state.marquee_duration, 4.0..=30.0).step(1.0).w_fill();
                ui.text(format_args!("{:.0}s", state.marquee_duration)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Gap").w(100).muted();
                ui.slider(&mut state.marquee_gap, 4.0..=32.0).step(2.0).w_fill();
                ui.text(format_args!("{:.0}px", state.marquee_gap)).mono();
            });
        }

        if id == StoryId::ResizableStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Split width").w(100).muted();
                ui.slider(&mut state.split_width, 100.0..=360.0).step(4.0).w_fill();
                ui.text(format_args!("{:.0}px", state.split_width)).mono();
            });
        }

        if id == StoryId::PaginationStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Page").w(100).muted();
                ui.number_input(&mut state.page, 0..=state.pagination_pages.saturating_sub(1))
                    .small()
                    .w(120);
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Total pages").w(100).muted();
                ui.number_input(&mut state.pagination_pages, 2..=50).small().w(120);
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Siblings").w(100).muted();
                ui.number_input(&mut state.pagination_siblings, 0..=5).small().w(120);
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Simple").w(100).muted();
                ui.switch(&mut state.pagination_simple, "");
            });
        }

        if id == StoryId::TabsStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Active tab").w(100).muted();
                ui.number_input(&mut state.tab, 0..=3).small().w(120);
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Line style").w(100).muted();
                ui.switch(&mut state.tabs_line, "");
            });
        }

        if id == StoryId::ToastStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Position").w(100).muted();
                if ui.select(&mut state.toast_position, &TOAST_POSITIONS).small().changed() {
                    log.push("control/toast_position", format!("{:?}", state.toast_position));
                }
            });
        }

        if id == StoryId::DrawerStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Side").w(100).muted();
                if ui.select(&mut state.drawer_side, &SIDES).small().changed() {
                    log.push("control/drawer_side", format!("{:?}", state.drawer_side));
                }
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Size").w(100).muted();
                ui.slider(&mut state.drawer_size, 180.0..=520.0).step(10.0).w_fill();
                ui.text(format_args!("{:.0}px", state.drawer_size)).mono();
            });
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Title").w(100).muted();
                ui.text_input(&mut state.drawer_title).w_fill();
            });
        }

        if id == StoryId::TooltipAndPopover {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Side").w(100).muted();
                if ui.select(&mut state.popover_side, &SIDES).small().changed() {
                    log.push("control/popover_side", format!("{:?}", state.popover_side));
                }
            });
        }

        if id == StoryId::DialogStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Title").w(100).muted();
                ui.text_input(&mut state.dialog_title).w_fill();
            });
        }

        if id == StoryId::AlertDialogStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Title").w(100).muted();
                ui.text_input(&mut state.alert_title).w_fill();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Danger").w(100).muted();
                ui.switch(&mut state.alert_danger, "");
            });
        }

        if id == StoryId::CollapsibleStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Title").w(100).muted();
                ui.text_input(&mut state.collapsible_title).w_fill();
            });
        }

        if id == StoryId::TableStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.table_height, 120.0..=360.0).step(10.0).w_fill();
                ui.text(format_args!("{:.0}px", state.table_height)).mono();
            });
        }

        if id == StoryId::RadioPlan {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Plan index").w(100).muted();
                ui.number_input(&mut state.plan, 0..=2).small().w(120);
            });
        }

        if id == StoryId::SegmentedSwitch {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("View index").w(100).muted();
                ui.number_input(&mut state.view, 0..=2).small().w(120);
            });
        }

        if id == StoryId::SidebarStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Active page").w(100).muted();
                ui.number_input(&mut state.sidebar_page, 0..=2).small().w(120);
            });
        }

        if id == StoryId::ColorPickerStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Color").w(100).muted();
                if ui.button("Reset blue").small().outline().clicked() {
                    state.color = Color::hex(0x2563eb);
                    log.push("control/color_reset", "#2563eb");
                }
            });
        }

        if id == StoryId::CalendarStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Date").w(100).muted();
                if ui.button("Today").small().outline().clicked() {
                    state.day = Some(Date::today());
                    log.push("control/calendar_today", "today");
                }
            });
        }

        if id == StoryId::ReorderableStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Order").w(100).muted();
                if ui.button("Reset order").small().outline().clicked() {
                    state.tasks = vec![
                        "Design tokens",
                        "Button variants",
                        "Accessibility audit",
                        "Snapshot tests",
                    ];
                    log.push("control/tasks_reset", "reset");
                }
            });
        }

        if id == StoryId::EditorStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Placeholder").w(112).muted();
                ui.text_input(&mut state.placeholder).w_fill();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Document").w(100).muted();
                if ui.button("Clear editor").small().outline().clicked() {
                    state.editor_doc.clear();
                    log.push("control/editor_clear", "cleared");
                }
            });
        }

        if matches!(id, StoryId::AlertDialogStory | StoryId::DrawerStory | StoryId::TooltipAndPopover) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Open").w(100).muted();
                if id == StoryId::AlertDialogStory {
                    ui.switch(&mut state.alert_dialog_open, "");
                } else if id == StoryId::DrawerStory {
                    ui.switch(&mut state.drawer_open, "");
                } else {
                    ui.switch(&mut state.dialog_open, "");
                }
            });
        }

        if id == StoryId::WaveformStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Playing").w(100).muted();
                ui.switch(&mut state.wave_playing, "");
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.wave_height, 48.0..=200.0).step(4.0).w_fill();
                ui.text(format_args!("{:.0}px", state.wave_height)).mono();
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Speed").w(100).muted();
                ui.slider(&mut state.wave_speed, 0.5..=6.0).step(0.5).w_fill();
                ui.text(format_args!("{:.1}x", state.wave_speed)).mono();
            });
        }

        if id == StoryId::CellsStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Pattern").w(100).muted();
                if ui.button("Shuffle").small().outline().clicked() {
                    state.cells_seed = state.cells_seed.wrapping_add(1);
                    log.push("control/cells_shuffle", format!("seed = {}", state.cells_seed));
                }
            });
        }

        if id == StoryId::CodeBlockStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Line numbers").w(100).muted();
                ui.switch(&mut state.code_line_numbers, "");
            });
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Copyable").w(100).muted();
                ui.switch(&mut state.code_copyable, "");
            });
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Language").w(100).muted();
                ui.text_input(&mut state.code_lang).w_fill();
            });
        }

        if matches!(id, StoryId::MarkerAndItemStory | StoryId::BarChartStory) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Tone").w(100).muted();
                ui.select(&mut state.tone, &TONES).small();
            });
        }

        if id == StoryId::BarChartStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Height").w(100).muted();
                ui.slider(&mut state.chart_height, 80.0..=260.0).step(10.0).w_fill();
                ui.text(format_args!("{:.0}px", state.chart_height)).mono();
            });
        }

        if id == StoryId::ChatStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Outgoing").w(100).muted();
                ui.switch(&mut state.chat_outgoing, "");
            });
            if !state.attachment_visible {
                ui.row().w_fill().gap(12).items_center().children(|ui| {
                    ui.text("Attachment").w(100).muted();
                    if ui.button("Restore file").small().outline().clicked() {
                        state.attachment_visible = true;
                    }
                });
            }
        }

        if id == StoryId::InputOtpStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Digits").w(100).muted();
                ui.number_input(&mut state.otp_digits, 4..=8).small().w(120);
            });
        }

        if id == StoryId::InputGroupStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Prefix").w(100).muted();
                ui.text_input(&mut state.group_prefix).w_fill();
            });
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Suffix").w(100).muted();
                ui.text_input(&mut state.group_suffix).w_fill();
            });
        }

        if id == StoryId::CarouselStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Slide").w(100).muted();
                ui.number_input(&mut state.carousel_index, 0..=2).small().w(120);
            });
        }

        if id == StoryId::CommandPaletteStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Filter").w(100).muted();
                ui.text_input(&mut state.command_query).w_fill();
            });
        }

        if id == StoryId::QuestionnaireStory {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Step").w(100).muted();
                ui.number_input(&mut state.quiz_step, 0..=2).small().w(120);
            });
        }

        if id == StoryId::WindowControlsStory {
            ui.row().flex_nowrap().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Title").w(112).muted();
                ui.text_input(&mut state.window_title).w_fill();
            });
            ui.row().w_fill().flex_wrap().gap(14).items_center().children(|ui| {
                ui.switch(&mut state.win_menu_btn, "Menu");
                ui.switch(&mut state.win_pin_btn, "Pin");
                ui.switch(&mut state.win_fullscreen_btn, "Full screen");
                ui.switch(&mut state.win_hide_btn, "Hide");
                ui.switch(&mut state.win_minimizable, "Minimize");
                ui.switch(&mut state.win_maximizable, "Maximize");
                ui.switch(&mut state.win_closable, "Close");
            });
        }

        if matches!(id, StoryId::InputOtpStory | StoryId::InputGroupStory) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Disabled").w(100).muted();
                ui.switch(&mut state.disabled, "");
            });
        }

        if matches!(
            id,
            StoryId::TraceStory
                | StoryId::CarouselStory
                | StoryId::CommandPaletteStory
                | StoryId::QuestionnaireStory
        ) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Actions").w(100).muted();
                if ui.button("Reset story state").small().outline().clicked() {
                    *state = StoryState::default();
                    log.push("control/reset", Story::get(id).slug);
                }
            });
        }

        if matches!(
            id,
            StoryId::ToggleGroupToolbar
                | StoryId::KbdShortcuts
                | StoryId::DescriptionListStory
                | StoryId::ToastStory
                | StoryId::TransitionsStory
                | StoryId::BreadcrumbStory
                | StoryId::AccordionStory
                | StoryId::CollapsibleStory
                | StoryId::TableStory
                | StoryId::TreeStory
                | StoryId::MenuStory
                | StoryId::MenuBarStory
                | StoryId::ScriptsStory
        ) {
            ui.row().w_fill().gap(12).items_center().children(|ui| {
                ui.text("Actions").w(100).muted();
                if ui.button("Reset story state").small().outline().clicked() {
                    *state = StoryState::default();
                    log.push("control/reset", Story::get(id).slug);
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
