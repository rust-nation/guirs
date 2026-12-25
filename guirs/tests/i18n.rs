//! Translations in Fluent files: lookup, fallback, checks, and the language switch that the
//! framework's own text follows.

#![cfg(feature = "i18n")]

use guirs::accesskit::Role;
use guirs::i18n::Translations;
use guirs::{App, Context, Offscreen, Theme, Ui, t};

const EN: &str = "\
title = Notes
save = Save
    .tooltip = Save the note
files = { $count ->
    [one] One file
   *[other] { $count } files
}
only-english = Only in English
";

fn install() {
    Translations::new().add("en-US", EN).install();
}

#[test]
fn messages_follow_the_language() {
    install();
    assert!(guirs::i18n::set_language("en-US"));
    assert_eq!(t!("title").to_string(), "Notes");
    assert_eq!(t!("save.tooltip").to_string(), "Save the note");
    assert_eq!(t!("files", count = 1).to_string(), "One file");
    assert_eq!(t!("files", count = 4).to_string(), "4 files");
    // Missing everywhere: the id.
    assert_eq!(t!("only-english").to_string(), "Only in English");
    assert_eq!(t!("no-such-message").to_string(), "no-such-message");
    // No such language: the current one stays.
    assert!(!guirs::i18n::set_language("sv-SE"));
    assert_eq!(guirs::i18n::language().as_deref(), Some("en-US"));
    assert_eq!(guirs::i18n::languages(), ["en-US"]);
}

#[test]
fn check_reports_what_does_not_match() {
    let problems = Translations::new()
        .add("en-US", "save = Save\nopen = Open { $name }\nbroken")
        .check();
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(problems[0].starts_with("en-US: line 3: "), "{problems:#?}");
}

/// An alert dialog, whose buttons are the framework's text, and a translated title.
struct Dialog {
    switch_to: Option<&'static str>,
}

impl App for Dialog {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if let Some(tag) = self.switch_to.take() {
            ui.set_language(tag);
        }
        ui.heading(t!("title"));
        ui.open_dialog("discard");
        let _ = ui.alert_dialog("discard", t!("save")).confirmed();
    }
}

fn labels(ctx: &Context, role: Role) -> Vec<String> {
    let nodes = ctx.accessibility().nodes;
    let mut labels: Vec<String> = nodes
        .iter()
        .filter(|(_, n)| n.role() == role)
        .filter_map(|(_, n)| n.label().map(str::to_owned))
        .collect();
    labels.sort();
    labels
}

#[test]
fn the_framework_text_switches_with_the_language() {
    install();
    let mut r = Offscreen::new(500.0, 300.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let mut app = Dialog {
        switch_to: Some("en-US"),
    };
    ctx.frame(&mut r, &mut app);
    ctx.frame(&mut r, &mut app);
    assert_eq!(labels(&ctx, Role::Button), ["Cancel", "OK"]);
    // Installing again, as at startup, also sets the framework's text.
    Translations::new().add("en-US", EN).install();
    ctx.set_locale(guirs::Locale::en());
}

#[test]
fn the_example_translations_are_complete() {
    let problems = Translations::new()
        .add("en-US", include_str!("../stories/locales/en-US/app.ftl"))
        .check();
    assert_eq!(problems, Vec::<String>::new());
}