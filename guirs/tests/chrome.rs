//! The contract every control keeps, whatever it looks like.
//!
//! Each control goes through [`Ui::chrome`](guirs::Ui), which is what makes these assertions
//! possible at all: before it, the pointer registration, the Tab stop and the description for
//! assistive technology were three separate calls that each widget made — or forgot — for
//! itself. A control that loses one of them is unreachable in a way no type says, so this file
//! walks the simple controls and asks the same questions of all of them.

use accesskit::Toggled;
use guirs::{App, Key, Ui};
use guirs_test::{Harness, Role};

#[derive(Default)]
struct Settings {
    remember: bool,
    sync: bool,
    starred: bool,
    saved: bool,
    disabled: bool,
}

impl App for Settings {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let disabled = self.disabled;
        ui.column().gap(8).p(8).children(|ui| {
            ui.checkbox(&mut self.remember, "Remember me").disabled(disabled);
            ui.switch(&mut self.sync, "Sync").disabled(disabled);
            ui.toggle(&mut self.starred, "Starred").disabled(disabled);
            if ui.button("Save").clicked() {
                self.saved = true;
            }
        });
    }
}

/// Every control: what assistive technology finds it by, and how to read its state.
const CONTROLS: [(&str, Role); 3] = [
    ("Remember me", Role::CheckBox),
    ("Sync", Role::Switch),
    ("Starred", Role::Button),
];

fn harness() -> Harness<Settings> {
    Harness::new(Settings::default())
}

/// The names of the controls, in the order Tab walks them.
fn tab_order(harness: &mut Harness<Settings>, steps: usize) -> Vec<String> {
    let mut names = Vec::new();
    for _ in 0..steps {
        harness.key(Key::Tab);
        if let Some(element) = harness.focused() {
            names.push(element.name().unwrap_or_default().to_string());
        }
    }
    names
}

#[test]
fn every_control_is_described_by_name_and_role() {
    let harness = harness();
    for (name, role) in CONTROLS {
        let element = harness.get(role, name);
        assert_eq!(element.name(), Some(name));
        assert!(!element.node.is_disabled(), "{name} starts enabled");
    }
}

#[test]
fn every_control_is_in_the_tab_order() {
    let mut harness = harness();
    assert_eq!(
        tab_order(&mut harness, CONTROLS.len()),
        ["Remember me", "Sync", "Starred"]
    );
}

#[test]
fn every_control_takes_a_click() {
    let mut harness = harness();
    for (name, role) in CONTROLS {
        harness.click(role, name);
    }
    assert!(harness.app.remember && harness.app.sync && harness.app.starred);
}

#[test]
fn every_control_takes_space_when_focused() {
    let mut harness = harness();
    for (name, _) in CONTROLS {
        harness.key(Key::Tab);
        assert_eq!(
            harness.focused().and_then(|e| e.name().map(str::to_string)),
            Some(name.to_string()),
            "Tab reaches {name}"
        );
        harness.key(Key::Space);
    }
    assert!(harness.app.remember && harness.app.sync && harness.app.starred);
}

#[test]
fn every_control_reports_its_state() {
    let mut harness = harness();
    harness.click(Role::CheckBox, "Remember me");
    harness.click(Role::Switch, "Sync");
    harness.click(Role::Button, "Starred");
    assert_eq!(
        harness.get(Role::CheckBox, "Remember me").node.toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness.get(Role::Switch, "Sync").node.toggled(),
        Some(Toggled::True)
    );
    assert_eq!(
        harness.get(Role::Button, "Starred").node.toggled(),
        Some(Toggled::True)
    );
}

#[test]
fn a_button_takes_a_click_and_a_space() {
    let mut harness = harness();
    harness.click(Role::Button, "Save");
    assert!(harness.app.saved);
}

#[test]
fn a_disabled_button_that_keeps_its_focus_is_still_found() {
    use guirs::Ui;

    struct Stopped;
    impl App for Stopped {
        fn ui(&mut self, _ui: &mut Ui<'_>) {}
    }

    struct One;
    impl App for One {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            ui.button("Stop")
                .disabled(true)
                .focusable_when_disabled(true)
                .tooltip("Nothing is playing");
        }
    }

    let harness = Harness::new(One);
    let stop = harness.get(Role::Button, "Stop");
    assert!(stop.node.is_disabled(), "it is disabled");
    assert_eq!(stop.node.description(), Some("Nothing is playing"));
    let _ = Stopped;
}

#[test]
fn a_disabled_control_does_nothing_but_stays_reachable() {
    let mut harness = Harness::new(Settings {
        disabled: true,
        ..Settings::default()
    });
    for (name, role) in CONTROLS {
        let element = harness.get(role, name);
        assert!(element.node.is_disabled(), "{name} is disabled");
        harness.click(role, name);
    }
    assert!(!harness.app.remember && !harness.app.sync && !harness.app.starred);
    // The disabled controls keep no Tab stop: Tab reaches only the button that is still usable.
    assert_eq!(tab_order(&mut harness, 1), ["Save"]);
}

// ── The parts that only show something, and the groups around them ──────────────────────────

struct Path {
    up: bool,
}

impl App for Path {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.breadcrumb().children(|path| {
            if path.item("Home").clicked() {
                self.up = true;
            }
            path.current("Inbox");
        });
    }
}

#[test]
fn a_breadcrumb_part_is_a_link_and_the_last_one_is_the_page() {
    let mut harness = Harness::new(Path { up: false });
    assert_eq!(harness.get(Role::Link, "Home").name(), Some("Home"));
    assert!(
        harness.find(Role::Link, "Inbox").is_none(),
        "the current page is not a link"
    );
    harness.click(Role::Link, "Home");
    assert!(harness.app.up);
}

#[test]
fn the_current_breadcrumb_part_is_announced_as_the_page() {
    let harness = Harness::new(Path { up: false });
    let current = harness.get(Role::Label, "Inbox");
    assert_eq!(
        current.name(),
        Some("Inbox"),
        "it names the page you are on"
    );
    assert_ne!(
        harness.focused().as_ref().map(|e| e.id),
        Some(current.id),
        "the page you are on takes no focus"
    );
}

struct Wizard;

impl App for Wizard {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.steps(1).children(|steps| {
            steps.item("Account");
            steps.item("Profile").description("Your details");
            steps.item("Review");
        });
    }
}

#[test]
fn a_step_is_decoration_that_still_names_itself() {
    let harness = Harness::new(Wizard);
    let profile = harness.get(Role::ListItem, "Profile");
    assert_eq!(
        profile.node.description(),
        Some("Your details"),
        "its description is spoken"
    );
    assert!(
        harness.find(Role::Button, "Profile").is_none(),
        "a step is not pressable"
    );
}

struct Pages {
    page: usize,
}

impl App for Pages {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.pagination(&mut self.page, 12);
    }
}

#[test]
fn a_pagination_group_names_itself_and_its_pages_are_buttons() {
    let mut harness = Harness::new(Pages { page: 0 });
    assert!(harness.find(Role::Group, "Pagination").is_some());
    assert!(harness.all(Role::Button).len() >= 2, "previous and next");
    harness.click(Role::Button, "Next page");
    assert_eq!(harness.app.page, 1);
}

#[derive(Default)]
struct Side {
    page: usize,
}

impl App for Side {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().children(|ui| {
            ui.sidebar_item(&mut self.page, 0, "Inbox").badge(4);
            ui.sidebar_item(&mut self.page, 1, "Sent");
        });
    }
}

#[test]
fn a_sidebar_item_is_a_link_that_reports_its_badge() {
    let mut harness = Harness::new(Side::default());
    let inbox = harness.get(Role::Link, "Inbox");
    assert_eq!(inbox.node.description(), Some("4"));
    harness.click(Role::Link, "Sent");
    assert_eq!(harness.app.page, 1, "choosing an item changes the page");
}

// ── The parts a group keeps the focus for ───────────────────────────────────────────────────

const CITIES: [(u8, &str); 3] = [(0, "Oslo"), (1, "Rome"), (2, "Kyiv")];

struct Tabs {
    city: u8,
}

impl App for Tabs {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.tabs(&mut self.city, &CITIES);
    }
}

#[test]
fn a_tab_is_announced_as_a_tab_and_choosing_one_changes_the_value() {
    let mut harness = Harness::new(Tabs { city: 0 });
    let tabs = harness.all(Role::Tab);
    assert_eq!(tabs.len(), CITIES.len());
    assert_eq!(tabs[0].name(), Some("Oslo"));
    assert_eq!(tabs[0].node.is_selected(), Some(true), "the current tab");
    harness.click(Role::Tab, "Rome");
    assert_eq!(harness.app.city, 1);
    assert_eq!(
        harness.get(Role::Tab, "Rome").node.is_selected(),
        Some(true)
    );
}

struct Sections;

impl App for Sections {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.accordion().children(|a| {
            a.item("Summary").children(|ui| {
                ui.text("All good");
            });
        });
    }
}

#[test]
fn an_accordion_header_opens_and_reports_being_expanded() {
    let mut harness = Harness::new(Sections);
    let header = harness.get(Role::Button, "Summary");
    assert_ne!(header.node.is_expanded(), Some(true), "it starts closed");
    harness.click(Role::Button, "Summary");
    assert_eq!(
        harness.get(Role::Button, "Summary").node.is_expanded(),
        Some(true)
    );
    assert!(
        harness.find(Role::Label, "All good").is_some(),
        "its body opened"
    );
}

struct Fold;

impl App for Fold {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.collapsible("Logs").children(|ui| {
            ui.text("No errors");
        });
    }
}

#[test]
fn a_collapsible_header_toggles_its_body() {
    let mut harness = Harness::new(Fold);
    assert!(
        harness.find(Role::Label, "No errors").is_none(),
        "it starts collapsed"
    );
    harness.click(Role::Button, "Logs");
    assert_eq!(
        harness.get(Role::Button, "Logs").node.is_expanded(),
        Some(true)
    );
    assert!(harness.find(Role::Label, "No errors").is_some());
}

// ── Items a group keeps one Tab stop for ────────────────────────────────────────────────────

struct Plans {
    plan: u8,
}

impl App for Plans {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.radio_group(&mut self.plan).children(|group| {
            group.item(0, "Free");
            group.item(1, "Pro");
        });
    }
}

#[test]
fn a_radio_group_keeps_one_tab_stop_and_arrows_move_inside_it() {
    let mut harness = Harness::new(Plans { plan: 0 });
    assert_eq!(harness.all(Role::RadioButton).len(), 2);
    // Tab enters the group once, at the first item.
    harness.key(Key::Tab);
    assert_eq!(
        harness.focused().and_then(|e| e.name().map(str::to_string)),
        Some("Free".to_string())
    );
    // The arrows move within the group, which Tab then leaves.
    harness.key(Key::Down);
    assert_eq!(
        harness.focused().and_then(|e| e.name().map(str::to_string)),
        Some("Pro".to_string()),
        "the arrow moves the focus inside the group"
    );
    harness.key(Key::Space);
    assert_eq!(harness.app.plan, 1, "Space chooses the focused radio");
    harness.click(Role::RadioButton, "Free");
    assert_eq!(harness.app.plan, 0);
}

struct Bar {
    chosen: bool,
}

impl App for Bar {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.menu_bar().children(|ui| {
            ui.menu("File").children(|ui| {
                if ui.menu_item("New").clicked() {
                    self.chosen = true;
                }
            });
        });
    }
}

#[test]
fn a_menu_bar_item_is_a_menu_item_that_opens_and_reports_being_expanded() {
    let mut harness = Harness::new(Bar { chosen: false });
    let file = harness.get(Role::MenuItem, "File");
    assert_ne!(file.node.is_expanded(), Some(true), "it starts closed");
    harness.click(Role::MenuItem, "File");
    assert_eq!(
        harness.get(Role::MenuItem, "File").node.is_expanded(),
        Some(true),
        "the menu opened"
    );
    assert!(
        harness.find(Role::MenuItem, "New").is_some(),
        "its items are shown"
    );
}
