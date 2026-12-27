//! Tests of transitions: both directions start fast and settle slowly, and a reversal carries on
//! from where the value is shown.

use super::Transition;

/// Values shown at each step of `dt` seconds towards `target`, `motion` 0.2 seconds.
fn run(t: &mut Transition, target: f32, steps: usize) -> Vec<f32> {
    (0..steps).map(|_| t.step(target, 0.02, 0.2)).collect()
}

/// How far each step moved.
fn moves(values: &[f32], start: f32) -> Vec<f32> {
    let mut last = start;
    values
        .iter()
        .map(|&v| std::mem::replace(&mut last, v) - v)
        .map(f32::abs)
        .collect()
}

#[test]
fn both_directions_start_fast_and_settle() {
    for (from, to) in [(0.0, 1.0), (1.0, 0.0)] {
        let mut t = Transition::at(from);
        let shown = run(&mut t, to, 10);
        let steps = moves(&shown, from);
        assert!(
            steps.windows(2).all(|w| w[0] >= w[1]),
            "{from} to {to}: {steps:?}"
        );
        assert_eq!(*shown.last().unwrap(), to);
    }
}

#[test]
fn a_reversal_carries_on_from_where_the_value_is() {
    let mut t = Transition::at(0.0);
    let halfway = *run(&mut t, 1.0, 3).last().unwrap();
    let back = run(&mut t, 0.0, 1)[0];
    assert!(
        back < halfway && halfway - back < 0.2,
        "{halfway} then {back}"
    );
    let rest = run(&mut t, 0.0, 10);
    assert_eq!(
        rest.iter().position(|&v| v == 0.0).map(|i| i < 9),
        Some(true),
        "{rest:?}"
    );
}

#[test]
fn without_motion_the_target_is_shown_at_once() {
    let mut t = Transition::at(0.0);
    assert_eq!(t.step(1.0, 0.016, 0.0), 1.0);
    assert_eq!(t.step(0.0, 0.016, 0.0), 0.0);
}

#[test]
fn delay_waits_before_moving() {
    use crate::Easing;
    let mut t = Transition::at(0.0);
    assert_eq!(t.step_motion(1.0, 0.05, 0.2, 0.1, Easing::Linear), 0.0);
    assert_eq!(t.step_motion(1.0, 0.05, 0.2, 0.1, Easing::Linear), 0.0);
    // Once delay finishes, remaining dt advances progress smoothly.
    let v = t.step_motion(1.0, 0.1, 0.2, 0.1, Easing::Linear);
    assert!((v - 0.5).abs() < 1e-5, "expected ~0.5, got {v}");
    assert_eq!(t.step_motion(1.0, 0.15, 0.2, 0.1, Easing::Linear), 1.0);
}

#[test]
fn clear_dynamic_state_drops_locals_drag_pending_drag_and_requests_repaint() {
    use super::Context;
    use crate::id::Id;
    use crate::theme::Theme;
    use crate::ui::drag::{ActiveDrag, PendingDrag};

    let mut ctx = Context::new(Theme::light());
    let id = Id::ROOT.with("hot-widget");
    ctx.locals.insert(id, (Box::new(42u32), 1));
    ctx.drag = Some(ActiveDrag {
        source: id,
        payload: Box::new("payload"),
        dropped: false,
        outside: false,
        scrolls: false,
    });
    ctx.pending_drag = Some(PendingDrag {
        source: id,
        origin: (10.0, 20.0),
    });
    ctx.repaint = false;

    ctx.clear_dynamic_state();

    assert!(ctx.locals.is_empty());
    assert!(ctx.drag.is_none());
    assert!(ctx.pending_drag.is_none());
    assert!(ctx.repaint);
}

#[test]
fn ui_clear_dynamic_state_drops_pending_drag_and_requests_repaint() {
    use super::Context;
    use crate::app::App;
    use crate::id::Id;
    use crate::offscreen::Offscreen;
    use crate::theme::Theme;
    use crate::ui::Ui;
    use crate::ui::drag::{ActiveDrag, PendingDrag};

    struct ClearOnce {
        clear: bool,
    }
    impl App for ClearOnce {
        fn ui(&mut self, ui: &mut Ui<'_>) {
            if self.clear {
                ui.clear_dynamic_state();
                self.clear = false;
            }
        }
    }

    let mut target = Offscreen::new(100.0, 100.0, 1.0).unwrap();
    let mut ctx = Context::new(Theme::light());
    let id = Id::ROOT.with("w");
    ctx.locals.insert(id, (Box::new(String::from("old")), 1));
    ctx.drag = Some(ActiveDrag {
        source: id,
        payload: Box::new(99i32),
        dropped: false,
        outside: false,
        scrolls: false,
    });
    ctx.pending_drag = Some(PendingDrag {
        source: id,
        origin: (4.0, 4.0),
    });

    let mut app = ClearOnce { clear: true };
    let out = ctx.frame(&mut target, &mut app);

    assert!(ctx.locals.is_empty());
    assert!(ctx.drag.is_none());
    assert!(ctx.pending_drag.is_none());
    assert!(out.repaint);
}

#[test]
fn clear_dynamic_state_is_idempotent_on_empty_context() {
    use super::Context;
    use crate::theme::Theme;

    let mut ctx = Context::new(Theme::light());
    ctx.clear_dynamic_state();
    ctx.clear_dynamic_state();
    assert!(ctx.locals.is_empty());
    assert!(ctx.drag.is_none());
    assert!(ctx.pending_drag.is_none());
    assert!(ctx.repaint);
}
