//! iOS text input through an invisible system `UITextField`.
//!
//! winit's iOS view implements only `UIKeyInput`, not `UITextInput`, so composing input methods
//! such as Pinyin do not work there. Marked text becomes preedit; finished text is committed and
//! the field cleared. `deleteBackward` reports Backspace on an empty field, and
//! `textFieldShouldReturn:` reports Return.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, Weak};

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
use objc2::{class, msg_send, sel};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId};

use super::{CGRect, rust_string};
use crate::input::Key;
use crate::platform::TextEvent;

const EDITING_CHANGED: usize = 1 << 17;

/// The field, its event target and their window.
struct Bridge {
    field: Retained<AnyObject>,
    _target: Retained<AnyObject>,
    /// Weak, so that the bridge does not keep the window alive: a dead one means the window was
    /// destroyed and the field is to be released.
    window: Weak<Window>,
    focused: bool,
}

thread_local! {
    /// One bridge per window; entries go when their window does.
    static BRIDGES: RefCell<HashMap<WindowId, Bridge>> = const { RefCell::new(HashMap::new()) };
    static EVENTS: RefCell<Vec<TextEvent>> = const { RefCell::new(Vec::new()) };
}

/// Releases the bridges of destroyed windows: dropping the last window handle with the surface
/// is what the weak reference watches. The field then loses its last strong references.
fn sweep() {
    BRIDGES.with_borrow_mut(|bridges| {
        bridges.retain(|_, bridge| bridge.window.strong_count() > 0);
    });
}

/// Queues an event of `field` and requests a redraw; dropped when unfocused (keyboard closing).
fn push(field: *mut AnyObject, event: TextEvent) {
    sweep();
    let window = BRIDGES.with_borrow(|bridges| {
        let bridge = bridges
            .values()
            .find(|bridge| bridge.field.as_ptr() == field.cast_const())?;
        if !bridge.focused {
            return None;
        }
        bridge.window.upgrade()
    });
    if let Some(window) = window {
        EVENTS.with_borrow_mut(|events| events.push(event));
        window.request_redraw();
    }
}

pub(crate) fn take_events() -> Vec<TextEvent> {
    EVENTS.with_borrow_mut(std::mem::take)
}

/// Implements `- (void)guirsChanged:(UITextField *)field`, separating preedit from commits.
extern "C-unwind" fn changed(_this: *mut AnyObject, _cmd: Sel, field: *mut AnyObject) {
    // SAFETY: UIKit calls on the main thread with a valid UITextField; these are its public
    unsafe {
        let text = rust_string(msg_send![field, text]);
        let marked: *mut AnyObject = msg_send![field, markedTextRange];
        if marked.is_null() {
            if !text.is_empty() {
                push(field, TextEvent::Commit(text));
            }
            push(field, TextEvent::Preedit(String::new()));
            let _: () = msg_send![field, setText: std::ptr::null::<AnyObject>()];
        } else {
            let preedit = rust_string(msg_send![field, textInRange: marked]);
            push(field, TextEvent::Preedit(preedit));
        }
    }
}

/// Implements `- (BOOL)textFieldShouldReturn:`, sending Enter instead.
extern "C-unwind" fn should_return(
    _this: *mut AnyObject,
    _cmd: Sel,
    field: *mut AnyObject,
) -> Bool {
    push(field, TextEvent::Key(Key::Enter));
    Bool::NO
}

/// Implements the subclass's `- (void)deleteBackward`, forwarding Backspace when empty.
extern "C-unwind" fn delete_backward(this: *mut AnyObject, _cmd: Sel) {
    // SAFETY: UIKit calls on the main thread with an instance of our `UITextField` subclass; the
    unsafe {
        let text = rust_string(msg_send![this, text]);
        if text.is_empty() {
            push(this, TextEvent::Key(Key::Backspace));
        }
        let this = &*this;
        let _: () = msg_send![super(this, class!(UITextField)), deleteBackward];
    }
}

/// The event target class and the field subclass.
fn classes() -> Option<(&'static AnyClass, &'static AnyClass)> {
    static CLASSES: OnceLock<Option<(&'static AnyClass, &'static AnyClass)>> = OnceLock::new();
    *CLASSES.get_or_init(|| {
        let mut target = ClassBuilder::new(c"GuirsTextTarget", class!(NSObject))?;
        type Changed = extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject);
        type Return = extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> Bool;
        // SAFETY: the signatures match `Changed` and `Return`.
        unsafe {
            target.add_method(sel!(guirsChanged:), changed as Changed);
            target.add_method(sel!(textFieldShouldReturn:), should_return as Return);
        }
        let mut field = ClassBuilder::new(c"GuirsTextField", class!(UITextField))?;
        type Delete = extern "C-unwind" fn(*mut AnyObject, Sel);
        // SAFETY: the signature matches `Delete` (no arguments, void).
        unsafe { field.add_method(sel!(deleteBackward), delete_backward as Delete) };
        Some((target.register(), field.register()))
    })
}

/// Creates the field in the window's view once. `None` if not a `UIKit` window.
fn ensure(window: &Arc<Window>) -> Option<()> {
    if BRIDGES.with_borrow(|bridges| bridges.contains_key(&window.id())) {
        return Some(());
    }
    let handle = window.window_handle().ok()?;
    let RawWindowHandle::UiKit(handle) = handle.as_raw() else {
        return None;
    };
    let (target_class, field_class) = classes()?;
    // SAFETY: public API on the main thread; `ui_view` is a live UIView. Values are UIKit enums
    unsafe {
        let view: &AnyObject = handle.ui_view.cast().as_ref();
        let target: Retained<AnyObject> = msg_send![target_class, new];
        let field: Retained<AnyObject> = msg_send![field_class, new];
        let _: () = msg_send![&*field, setAutocorrectionType: 1isize];
        let _: () = msg_send![&*field, setAutocapitalizationType: 0isize];
        let _: () = msg_send![&*field, setSpellCheckingType: 1isize];
        let _: () = msg_send![&*field, setAlpha: 0.02f64];
        let _: () = msg_send![&*field, setFrame: CGRect { x: 0.0, y: 0.0, w: 1.0, h: 1.0 }];
        let _: () = msg_send![&*field, setDelegate: &*target];
        let _: () = msg_send![
            &*field,
            addTarget: &*target,
            action: sel!(guirsChanged:),
            forControlEvents: EDITING_CHANGED
        ];
        let _: () = msg_send![view, addSubview: &*field];
        BRIDGES.with_borrow_mut(|bridges| {
            bridges.insert(
                window.id(),
                Bridge {
                    field,
                    _target: target,
                    window: Arc::downgrade(window),
                    focused: false,
                },
            );
        });
    }
    Some(())
}

/// Syncs the field with focus and the caret.
///
/// Focused, it becomes first responder (showing the keyboard) at the caret `area` in logical
/// pixels, placing the candidate window. Unfocused, the keyboard hides and the text is cleared, as
/// it is when focus switches inputs.
pub(crate) fn focus(
    window: &Arc<Window>,
    focused: bool,
    area: Option<guirs_render::Rect>,
    switched: bool,
) {
    sweep();
    if focused && ensure(window).is_none() {
        return;
    }
    let state = BRIDGES.with_borrow_mut(|bridges| {
        let bridge = bridges.get_mut(&window.id())?;
        let toggled = focused != bridge.focused;
        bridge.focused = focused;
        Some((bridge.field.clone(), toggled))
    });
    let Some((field, toggled)) = state else {
        return;
    };
    let field = &*field;
    // SAFETY: public UIKit methods on the main thread; `setText:` accepts nil; the superview is the
    unsafe {
        if let Some(a) = area {
            let rect = CGRect {
                x: a.x.into(),
                y: a.y.into(),
                w: a.w.max(1.0).into(),
                h: a.h.into(),
            };
            let _: () = msg_send![field, setFrame: rect];
        }
        if toggled && focused {
            let _: Bool = msg_send![field, becomeFirstResponder];
        } else if switched && focused {
            let _: () = msg_send![field, setText: std::ptr::null::<AnyObject>()];
        } else if toggled {
            let _: () = msg_send![field, setText: std::ptr::null::<AnyObject>()];
            let _: Bool = msg_send![field, resignFirstResponder];
            let view: *mut AnyObject = msg_send![field, superview];
            if !view.is_null() {
                let _: Bool = msg_send![view, resignFirstResponder];
            }
            let _: () = msg_send![field, setText: std::ptr::null::<AnyObject>()];
        }
    }
}
