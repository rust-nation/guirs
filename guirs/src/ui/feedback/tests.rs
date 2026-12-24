use super::Tone;
use crate::theme::{Theme, contrast};

#[test]
fn tone_text_reads_on_its_tint() {
    let tones = [Tone::Accent, Tone::Success, Tone::Warning, Tone::Danger];
    for theme in [Theme::light(), Theme::dark()] {
        for tone in tones {
            let (tint, text) = tone.colors(&theme);
            let behind = theme.background.mix(tint.alpha(1.0), tint.a);
            let ratio = contrast(text, behind);
            assert!(ratio >= 4.5, "{tone:?} {ratio}");
        }
    }
}

#[test]
fn spinner_has_default_loading_label() {
    let mut target = crate::offscreen::Offscreen::new(200.0, 100.0, 1.0).unwrap();
    let mut ctx = crate::context::Context::new(Theme::light());
    struct Harness;
    impl crate::app::App for Harness {
        fn ui(&mut self, ui: &mut crate::ui::Ui<'_>) {
            ui.spinner();
        }
    }
    ctx.frame(&mut target, &mut Harness);
    let node = ctx
        .access
        .iter()
        .find(|a| a.role == accesskit::Role::ProgressIndicator)
        .expect("spinner access node");
    let label = &ctx.strings[node.label.start as usize..node.label.end as usize];
    assert_eq!(label, "Loading");
}
