//! That a change to what a kind holds is damage, and that no change is not.
//!
//! A kind of content hashes what it holds; damage compares that hash with the last frame's. A
//! kind that draws but does not hash its fields compiles and looks right until it freezes, so
//! these tests ask the question of the kinds that carry text: does a new string repaint, and does
//! the same string stay put?

use guirs::{App, Ui};
use guirs_test::Harness;

struct Words {
    word: String,
}

impl App for Words {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.column().p(8).gap(4).children(|ui| {
            ui.text(self.word.clone());
            ui.text_input(&mut self.word).placeholder("Word");
            ui.rich_text::<()>(|text| {
                text.text("Hello ");
                text.bold(&self.word);
            });
        });
    }
}

impl Default for Words {
    fn default() -> Words {
        Words { word: "one".into() }
    }
}

#[test]
fn an_unchanged_frame_is_not_damaged() {
    let mut harness = Harness::new(Words::default());
    harness.frame();
    let after = harness.frame();
    assert_eq!(after.damaged, 0.0, "nothing changed, so nothing repaints");
}

#[test]
fn a_new_word_is_damage() {
    let mut harness = Harness::new(Words::default());
    harness.frame();
    harness.app.word = "two".into();
    let after = harness.frame();
    assert!(after.damaged > 0.0, "the word changed, so it repaints");
}

#[test]
fn typing_in_a_field_is_damage() {
    let mut harness = Harness::new(Words::default());
    harness.frame();
    let field = harness.only(guirs_test::Role::TextInput).center();
    harness.click_at(field);
    let after = harness.type_text("X");
    assert!(
        after.damaged > 0.0,
        "the field's text changed, so it repaints"
    );
    assert!(
        harness.app.word.contains('X'),
        "the text went into the field"
    );
}

struct Dial {
    level: f32,
}

impl App for Dial {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let level = self.level;
        ui.canvas(120, 8).paint(move |p| {
            let (w, h) = p.size();
            let accent = p.theme().accent;
            p.rounded(guirs::Rect::new(0.0, 0.0, w * level, h), 4.0, accent);
        });
    }
}

#[test]
fn a_canvas_redraws_only_when_its_drawing_changes() {
    let mut harness = Harness::new(Dial { level: 0.25 });
    harness.frame();
    let still = harness.frame();
    assert_eq!(still.damaged, 0.0, "the same commands draw nothing new");
    harness.app.level = 0.75;
    let moved = harness.frame();
    assert!(moved.damaged > 0.0, "the bar grew, so the canvas repaints");
}
