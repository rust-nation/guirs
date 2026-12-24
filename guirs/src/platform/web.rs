//! The browser: the page's canvas, clipboard, file chooser, local date and console.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::time::Duration;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::HtmlCanvasElement;
use winit::platform::web::WindowAttributesExtWebSys;
use winit::window::WindowAttributes;

use super::Done;
use crate::file_dialog::{FileDialog, FileDialogKind};

/// `id` of the canvas to draw into unless the window names one.
const CANVAS: &str = "guirs";

/// Page array that receives `[end, duration, drawn, damaged]` per frame: `Date.now()` when it
/// ended, milliseconds, 0 or 1, and the damaged area.
const FRAMES: &str = "guirsFrames";

/// Draws into the page's canvas with `id`, sized by the page; without one, appends a canvas of
/// the requested size to the body.
pub(crate) fn attach(mut attributes: WindowAttributes, id: Option<&str>) -> WindowAttributes {
    let canvas = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(id.unwrap_or(CANVAS)))
        .and_then(|element| element.dyn_into::<HtmlCanvasElement>().ok());
    match canvas {
        Some(canvas) => {
            attributes.inner_size = None;
            attributes.with_active(id.is_none()).with_canvas(Some(canvas))
        }
        None => attributes.with_append(true),
    }
}

/// Whether the page runs on a Mac, iPhone or iPad, going by the browser's user agent.
pub(crate) fn apple() -> bool {
    thread_local! {
        static APPLE: bool = web_sys::window()
            .and_then(|window| window.navigator().user_agent().ok())
            .is_some_and(|agent| ["Mac", "iPhone", "iPad"].iter().any(|name| agent.contains(name)));
    }
    APPLE.with(|apple| *apple)
}

/// The chooser the page has open now, with its `<input>`, its handler and the callback to report
/// to, kept alive for the page. Only one is open at a time: the app reports each result before
/// it opens the next.
thread_local! {
    static OPEN: RefCell<Option<Open>> = const { RefCell::new(None) };
}

/// What [`show_file_dialog`] keeps while the page's chooser is open.
struct Open {
    /// The detached `<input type=file>` the chooser belongs to, kept so the page keeps its
    /// listeners.
    input: web_sys::Element,
    /// The handler of the chooser's `change` and `cancel` events.
    handler: Closure<dyn FnMut(JsValue)>,
    /// The callback to call once, taken by whichever event closes the chooser.
    done: Cell<Option<Done>>,
}

/// Shows the page's file chooser for `dialog` and calls `done` with the chosen paths, empty if it
/// was cancelled, or `None` if the page could not show it. The page has no chooser of a save
/// location, so a save dialog reports `None` at once, as on iOS.
pub(crate) fn show_file_dialog(dialog: FileDialog, done: Done) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        done(None);
        return;
    };
    if dialog.kind == FileDialogKind::SaveFile {
        done(None);
        return;
    }
    let Ok(input) = document.create_element("input") else {
        error("the page refused to create a file chooser");
        done(None);
        return;
    };
    let (multiple, folder, accept) = chooser_setup(&dialog);
    let set = |name: &str, value: &str| {
        let _ = input.set_attribute(name, value);
    };
    set("type", "file");
    if let Some(accept) = accept {
        set("accept", &accept);
    }
    if multiple {
        set("multiple", "");
    }
    if folder {
        // Not a standard attribute, but Chrome, Edge and Firefox choose a folder for it.
        set("webkitdirectory", "");
    }
    // An `Element` inherits `addEventListener` and `click` rather than having them typed.
    let (Some(listen), Some(click)) =
        (method(&input, "addEventListener"), method(&input, "click"))
    else {
        error("this page cannot open a file chooser");
        done(None);
        return;
    };
    let handler: Closure<dyn FnMut(JsValue)> = Closure::new(|event: JsValue| {
        let done = OPEN.with_borrow_mut(|open| open.as_mut().and_then(|open| open.done.take()));
        let Some(done) = done else {
            return;
        };
        match chosen_files(&event) {
            Some(files) => done(Some(chosen_paths(files))),
            None => done(None),
        }
    });
    let mut watched = true;
    for event in ["change", "cancel"] {
        watched &=
            listen
                .call2(&input, &JsValue::from_str(event), handler.as_js_value())
                .is_ok();
    }
    if watched && click.call0(&input).is_ok() {
        OPEN.with_borrow_mut(|open| {
            *open = Some(Open {
                input,
                handler,
                done: Cell::new(Some(done)),
            });
        });
    } else {
        error("the page refused to open a file chooser");
        done(None);
    }
}

/// What to set on the chooser's `<input>` for `dialog`: whether several files may be chosen,
/// whether it chooses a folder, and the `accept` value. A folder chooser takes the page's
/// directory flag and no filters, as the page filters files, not folders.
fn chooser_setup(dialog: &FileDialog) -> (bool, bool, Option<String>) {
    match dialog.kind {
        FileDialogKind::OpenFile => (false, false, accept_attribute(dialog)),
        FileDialogKind::OpenFiles => (true, false, accept_attribute(dialog)),
        FileDialogKind::OpenFolder => (true, true, None),
        FileDialogKind::SaveFile => (false, false, None),
    }
}

/// The `accept` attribute for the chooser: all filters merged into one list of dotted extensions,
/// as a page chooser has no named filters. `None` leaves any file choosable.
fn accept_attribute(dialog: &FileDialog) -> Option<String> {
    let mut accept: Vec<String> = Vec::new();
    for filter in &dialog.filters {
        for extension in &filter.extensions {
            let extension = extension.trim_start_matches('.');
            let dotted = format!(".{extension}");
            if !extension.is_empty() && !accept.contains(&dotted) {
                accept.push(dotted);
            }
        }
    }
    if accept.is_empty() {
        None
    } else {
        Some(accept.join(","))
    }
}

/// The files the chooser's event returned, each as its name and, when chosen within a folder, its
/// path from that folder on. `None` when the event carries no file list.
fn chosen_files(event: &JsValue) -> Option<Vec<(String, Option<String>)>> {
    let target = js_sys::Reflect::get(event, &JsValue::from_str("target")).ok()?;
    let files = js_sys::Reflect::get(&target, &JsValue::from_str("files")).ok()?;
    let length = js_sys::Reflect::get(&files, &JsValue::from_str("length"))
        .ok()?
        .as_f64()? as u32;
    (0..length)
        .map(|index| {
            let file = js_sys::Reflect::get(&files, &JsValue::from_f64(f64::from(index))).ok()?;
            let name = js_sys::Reflect::get(&file, &JsValue::from_str("name"))
                .ok()?
                .as_string()?;
            let relative = js_sys::Reflect::get(&file, &JsValue::from_str("webkitRelativePath"))
                .ok()
                .and_then(|path| path.as_string())
                .filter(|path| !path.is_empty());
            Some((name, relative))
        })
        .collect()
}

/// The paths to report for the files the chooser returned: a page names files only, so a file
/// chosen outside a folder reports its name and one chosen within a folder its path from that
/// folder on.
fn chosen_paths(files: impl IntoIterator<Item = (String, Option<String>)>) -> Vec<PathBuf> {
    files
        .into_iter()
        .map(|(name, relative)| {
            PathBuf::from(relative.filter(|path| !path.is_empty()).unwrap_or(name))
        })
        .collect()
}

/// The method named `name` of `object`, which the page's elements carry even where web-sys types
/// none.
fn method(object: &JsValue, name: &str) -> Option<js_sys::Function> {
    js_sys::Reflect::get(object, &JsValue::from_str(name))
        .ok()
        .and_then(|method| method.dyn_into::<js_sys::Function>().ok())
}

thread_local! {
    /// Reading the system clipboard is asynchronous, so a paste sees the text last copied here or
    /// last read from the system.
    static COPIED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Also kicks off a read of the system clipboard for the next paste, as reading it is
/// asynchronous: a paste right away sees the text last copied here or read. A page outside a
/// secure context has no clipboard, and one whose permission refuses a read is ignored, both
/// leaving the last text copied here.
pub(crate) fn clipboard_text() -> Option<String> {
    read_system_text();
    COPIED.with_borrow(Clone::clone)
}

/// `navigator.clipboard.readText()`, which the browser may refuse.
fn read_system_text() {
    thread_local! {
        /// Stores a read system text, over what was copied here last.
        static READ: Closure<dyn FnMut(JsValue)> = Closure::new(|text: JsValue| {
            if let Some(text) = text.as_string() {
                COPIED.set(Some(text));
            }
        });
        /// A refused read must not show up as an unhandled rejection.
        static IGNORE: Closure<dyn FnMut(JsValue)> = Closure::new(|_: JsValue| {});
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let clipboard = window.navigator().clipboard();
    if clipboard.is_undefined() {
        return;
    }
    let promise = clipboard.read_text();
    READ.with(|read| {
        IGNORE.with(|ignore| {
            drop(
                promise.then(read).catch(ignore),
            );
        });
    });
}

/// Also writes the system clipboard, which the browser may refuse.
pub(crate) fn set_clipboard_text(text: &str) {
    COPIED.set(Some(text.to_owned()));
    write_system_clipboard(text);
}

/// `navigator.clipboard.writeText(text)`. A page outside a secure context has no clipboard.
fn write_system_clipboard(text: &str) {
    thread_local! {
        /// A refused write must not show up as an unhandled rejection.
        static IGNORE: Closure<dyn FnMut(JsValue)> = Closure::new(|_: JsValue| {});
    }
    let Some(window) = web_sys::window() else {
        return;
    };
    let clipboard = window.navigator().clipboard();
    if !clipboard.is_undefined() {
        IGNORE.with(|ignore| drop(clipboard.write_text(text).catch(ignore)));
    }
}

/// Local (year, month, day).
pub(crate) fn local_date() -> (i32, u8, u8) {
    let now = js_sys::Date::new_0();
    (
        now.get_full_year() as i32,
        now.get_month() as u8 + 1,
        now.get_date() as u8,
    )
}

/// stderr goes nowhere in a browser.
pub(crate) fn error(message: &str) {
    web_sys::console::error_1(&JsValue::from_str(&format!("guirs: {message}")));
}

/// Without a hook a panic is only an `unreachable` trap with no message.
pub(crate) fn log_panics() {
    std::panic::set_hook(Box::new(|info| error(&info.to_string())));
}

/// Reports a frame to the page if it defined the [`FRAMES`] array, for measuring.
pub(crate) fn frame_drawn(duration: Duration, drawn: bool, damaged: f32) {
    let global = js_sys::global();
    let Ok(frames) = js_sys::Reflect::get(&global, &JsValue::from_str(FRAMES)) else {
        return;
    };
    let Ok(frames) = frames.dyn_into::<js_sys::Array>() else {
        return;
    };
    let entry = js_sys::Array::of4(
        &JsValue::from_f64(js_sys::Date::now()),
        &JsValue::from_f64(duration.as_secs_f64() * 1000.0),
        &JsValue::from_f64(f64::from(u8::from(drawn))),
        &JsValue::from_f64(f64::from(damaged)),
    );
    frames.push(&entry);
}

#[cfg(test)]
mod tests {
    use super::{accept_attribute, chooser_setup, chosen_paths};
    use crate::file_dialog::{FileDialog, FileDialogKind, FileFilter};

    fn dialog(kind: FileDialogKind, filters: &[(&str, &[&str])]) -> FileDialog {
        let mut dialog = FileDialog {
            kind,
            title: None,
            directory: None,
            file_name: None,
            filters: Vec::new(),
        };
        for (name, extensions) in filters {
            dialog = dialog.filter(*name, extensions);
        }
        dialog
    }

    #[test]
    fn accept_merges_all_filters_into_dotted_extensions() {
        let dialog = dialog(
            FileDialogKind::OpenFile,
            &[("Images", &["png", "jpg"]), ("Documents", &["pdf"])],
        );
        assert_eq!(accept_attribute(&dialog).as_deref(), Some(".png,.jpg,.pdf"));
    }

    #[test]
    fn accept_dedupes_and_skips_extensions_without_a_name() {
        let mut dialog = dialog(FileDialogKind::OpenFile, &[("All", &["png", "png"])]);
        // A `FileFilter` built by hand may still carry dots.
        dialog.filters.push(FileFilter {
            name: "Hand-made".into(),
            extensions: vec![".png".into(), "".into(), ".".into()],
        });
        assert_eq!(accept_attribute(&dialog).as_deref(), Some(".png"));
    }

    #[test]
    fn accept_allows_any_file_without_filters() {
        let dialog = dialog(FileDialogKind::OpenFile, &[]);
        assert_eq!(accept_attribute(&dialog), None);
    }

    #[test]
    fn a_chooser_for_one_file_takes_neither_multiple_nor_a_folder() {
        let dialog = dialog(FileDialogKind::OpenFile, &[("Images", &["png"])]);
        assert_eq!(
            chooser_setup(&dialog),
            (false, false, Some(".png".to_owned()))
        );
    }

    #[test]
    fn a_chooser_for_several_files_takes_multiple() {
        let dialog = dialog(FileDialogKind::OpenFiles, &[]);
        assert_eq!(chooser_setup(&dialog), (true, false, None));
    }

    #[test]
    fn a_chooser_for_a_folder_takes_a_folder_and_several_files() {
        let dialog = dialog(FileDialogKind::OpenFolder, &[("Folders", &["git"])]);
        assert_eq!(chooser_setup(&dialog), (true, true, None));
    }

    #[test]
    fn a_save_chooser_sets_nothing() {
        let dialog = dialog(FileDialogKind::SaveFile, &[("Text", &["txt"])]);
        assert_eq!(chooser_setup(&dialog), (false, false, None));
    }

    #[test]
    fn chosen_files_outside_a_folder_report_their_names() {
        assert_eq!(
            chosen_paths([("a.png".to_owned(), None)]),
            ["a.png".into()]
        );
    }

    #[test]
    fn chosen_files_within_a_folder_report_their_path_from_it() {
        assert_eq!(
            chosen_paths([("y.png".to_owned(), Some("backup/y.png".to_owned()))]),
            ["backup/y.png".into()]
        );
    }

    #[test]
    fn an_empty_choice_reports_no_paths() {
        assert_eq!(chosen_paths(Vec::new()), Vec::<std::path::PathBuf>::new());
    }
}
