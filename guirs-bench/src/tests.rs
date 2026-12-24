use super::disturbed_at_startup;

const QUIET: &str = "\
guirs: event loop running at 30.4 ms
guirs: window created at 53.8 ms
guirs: frame drawn=true damaged=480000 repaint=false
guirs: window shown at 71.2 ms
guirs: event Resized
guirs: event ScaleFactorChanged
guirs: event Focused true
guirs: event Occluded false
guirs: frame drawn=true damaged=0 repaint=false
";

#[test]
fn window_system_events_do_not_count_as_disturbance() {
    assert!(!disturbed_at_startup(QUIET));
}

#[test]
fn pointer_and_keyboard_events_count_as_disturbance() {
    for event in ["CursorMoved", "KeyboardInput", "MouseWheel"] {
        let trace = format!("{QUIET}guirs: event {event}\n");
        assert!(disturbed_at_startup(&trace), "{event}");
    }
}
