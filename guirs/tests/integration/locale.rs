//! Built-in text: English by default, replaceable by preset or entry.

use guirs::{App, Locale, Ui};
use guirs_test::{Harness, Role};

use crate::common::sized;

struct Confirm {
    locale: Option<Locale>,
}

impl App for Confirm {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        if let Some(locale) = self.locale.take() {
            ui.set_locale(locale);
        }
        ui.open_dialog("discard");
        let _ = ui.alert_dialog("discard", "Discard?").confirmed();
    }
}

fn buttons<A: App>(harness: &Harness<A>) -> Vec<String> {
    let buttons = harness.all(Role::Button);
    let mut labels: Vec<_> = buttons.iter().filter_map(|b| b.name().map(str::to_owned)).collect();
    labels.sort();
    labels
}

#[test]
fn alert_dialog_buttons_follow_the_locale() {
    let mut harness = sized(Confirm { locale: None }, 500.0, 300.0);
    harness.frame();
    assert_eq!(buttons(&harness), ["Cancel", "OK"]);
    // Test custom locale text replacement
    let mut locale = Locale::en();
    locale.cancel = "Adios";
    harness.ctx.set_locale(locale);
    harness.frame();
    assert_eq!(buttons(&harness), ["Adios", "OK"]);
}

#[test]
fn single_texts_can_be_replaced() {
    let mut locale = Locale::en();
    locale.ok = "Accept";
    let mut harness = sized(Confirm { locale: None }, 500.0, 300.0);
    harness.ctx.set_locale(locale);
    harness.frame();
    assert_eq!(buttons(&harness), ["Accept", "Cancel"]);
}

struct Saved;

impl App for Saved {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.toast("Saved").persistent();
    }
}

#[test]
fn the_toast_close_button_is_named_by_the_locale() {
    let mut harness = sized(Saved, 500.0, 300.0);
    assert_eq!(buttons(&harness), ["Close"]);
    let mut locale = Locale::en();
    locale.close = "Dismiss";
    harness.ctx.set_locale(locale);
    harness.frame();
    assert_eq!(buttons(&harness), ["Dismiss"]);
}

#[test]
fn language_tags_choose_a_built_in_locale() {
    let cases = [
        ("en", Some(Locale::en())),
        ("en-GB", Some(Locale::en())),
        ("ja-JP", Some(Locale::ja())),
        ("KO-kr", Some(Locale::ko())),
        ("fr-FR", Some(Locale::fr())),
        ("de-DE", Some(Locale::de())),
        ("ar-EG", Some(Locale::ar())),
        ("he", Some(Locale::he())),
        ("", None),
        ("xx-YY", None),
    ];
    for (tag, locale) in cases {
        assert_eq!(Locale::for_language(tag), locale, "{tag}");
    }
}

#[test]
fn every_built_in_locale_keeps_the_placeholders_of_its_patterns() {
    for locale in [
        Locale::en(),
        Locale::ja(),
        Locale::ko(),
        Locale::ar(),
        Locale::he(),
        Locale::fr(),
        Locale::de(),
        Locale::es(),
        Locale::it(),
        Locale::pt(),
        Locale::nl(),
        Locale::pl(),
        Locale::ru(),
    ] {
        assert!(
            locale.month_heading.contains("{month}") && locale.month_heading.contains("{year}")
        );
        assert!(locale.create.contains("{text}"), "{locale:?}");
    }
}