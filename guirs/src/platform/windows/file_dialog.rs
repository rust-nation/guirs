//! Windows file dialogs: `IFileOpenDialog` and `IFileSaveDialog`, run on a separate thread.
//!
//! A dialog owner on another thread would attach the two input queues and make the UI event loop
//! spin. So the owner is a hidden window over the main one, created on the dialog thread
//! ([`DialogOwner`]), with the main window disabled meanwhile. The shell dialogs have no path or
//! selection length limits, unlike the common dialogs they replace.

use std::ffi::{OsStr, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

use windows::Win32::Foundation::HWND as ComWindow;
use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance, IBindCtx};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FILEOPENDIALOGOPTIONS, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM,
    FOS_NOCHANGEDIR, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog,
    FileSaveDialog, IFileDialog, IFileOpenDialog, IFileSaveDialog, IShellItem,
    SHCreateItemFromParsingName, SIGDN_FILESYSPATH,
};
use windows::core::HRESULT;
use windows::core::{Interface, PCWSTR};
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, EnumThreadWindows, GetPropW, GetWindowRect, IsWindowVisible,
    RemovePropW, SetForegroundWindow, SetPropW, WS_EX_TOOLWINDOW, WS_POPUP,
};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

use crate::file_dialog::{FileDialog, FileDialogKind};
use crate::platform::Done;

/// `HRESULT_FROM_WIN32(ERROR_CANCELLED)`, which the dialog returns when it is closed.
const CANCELLED: HRESULT = HRESULT(0x8007_04C7u32 as i32);

/// NUL-terminated UTF-16.
fn wide(text: impl AsRef<OsStr>) -> Vec<u16> {
    text.as_ref().encode_wide().chain([0]).collect()
}

pub(crate) fn show(window: &Window, dialog: FileDialog, done: Done) {
    let owner = match window.window_handle().map(|h| h.as_raw()) {
        Ok(RawWindowHandle::Win32(handle)) => handle.hwnd.get(),
        _ => 0,
    };
    let spawned = std::thread::Builder::new().name("guirs-file-dialog".into()).spawn(move || {
        let owner = DialogOwner::new(owner);
        let hwnd = owner.as_ref().map_or(std::ptr::null_mut(), |o| o.owner);
        let paths = pick(hwnd, &dialog);
        drop(owner);
        done(paths);
    });
    if spawned.is_err() {
        // Cannot invoke `done` after it moved into the closure; thread spawn failure is rare.
    }
}

/// NUL-terminated name of the main window property holding the dialog thread id.
const DIALOG_THREAD: &str = "GuirsFileDialogThread";

/// Hidden owner window on this thread; the main window is disabled while it exists. Must be dropped
/// on the creating thread, which re-enables and activates the main window.
struct DialogOwner {
    /// Main window handle, used only in thread-safe calls.
    main: isize,
    owner: HWND,
}

impl DialogOwner {
    /// Creates the owner and disables the main window. `None` without a main window or on failure.
    fn new(main: isize) -> Option<DialogOwner> {
        if main == 0 {
            return None;
        }
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        let class = wide("STATIC");
        // SAFETY: `rect` is a writable local; `class` is NUL-terminated and valid for the call. If
        let owner = unsafe {
            GetWindowRect(main as HWND, &mut rect);
            CreateWindowExW(
                WS_EX_TOOLWINDOW,
                class.as_ptr(),
                std::ptr::null(),
                WS_POPUP,
                rect.left,
                rect.top,
                rect.right - rect.left,
                rect.bottom - rect.top,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        if owner.is_null() {
            return None;
        }
        let name = wide(DIALOG_THREAD);
        // SAFETY: `name` is NUL-terminated; the value is a thread id, not a pointer.
        unsafe {
            SetPropW(
                main as HWND,
                name.as_ptr(),
                GetCurrentThreadId() as usize as _,
            );
            EnableWindow(main as HWND, 0);
        }
        Some(DialogOwner { main, owner })
    }
}

impl Drop for DialogOwner {
    fn drop(&mut self) {
        let name = wide(DIALOG_THREAD);
        // SAFETY: `owner` was created on this thread and is destroyed once; `name` is
        unsafe {
            RemovePropW(self.main as HWND, name.as_ptr());
            EnableWindow(self.main as HWND, 1);
            SetForegroundWindow(self.main as HWND);
            DestroyWindow(self.owner);
        }
    }
}

/// Raises the window's open dialog, for when the window is activated meanwhile (taskbar, Alt+Tab).
pub(crate) fn raise(window: &Window) {
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else {
        return;
    };
    let name = wide(DIALOG_THREAD);
    // SAFETY: `name` is NUL-terminated and valid; the property value is a thread id.
    let thread = unsafe { GetPropW(handle.hwnd.get() as HWND, name.as_ptr()) } as usize as u32;
    if thread == 0 {
        return;
    }
    // SAFETY: the callback only reads window handles and keeps none.
    unsafe { EnumThreadWindows(thread, Some(raise_visible), 0) };
}

/// Raises the first visible window (the dialog) and stops.
unsafe extern "system" fn raise_visible(hwnd: HWND, _: LPARAM) -> i32 {
    // SAFETY: the system passes a `hwnd` valid during enumeration.
    unsafe {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        SetForegroundWindow(hwnd);
    }
    0
}

/// The filters as display name and pattern pairs, as the dialogs show them.
fn filters(dialog: &FileDialog) -> Vec<(String, String)> {
    dialog
        .filters
        .iter()
        .map(|f| {
            let patterns: Vec<String> =
                f.extensions.iter().map(|e| format!("*.{}", e.replace('\0', ""))).collect();
            let patterns = patterns.join(";");
            (
                format!("{} ({})", f.name.replace('\0', ""), patterns),
                patterns,
            )
        })
        .collect()
}

/// The dialog options for the kind: the same requirements the common-dialog flags asked for.
fn options(dialog: &FileDialog) -> FILEOPENDIALOGOPTIONS {
    let mut options = FOS_NOCHANGEDIR | FOS_PATHMUSTEXIST;
    match dialog.kind {
        FileDialogKind::OpenFile => options |= FOS_FILEMUSTEXIST,
        FileDialogKind::OpenFiles => options |= FOS_FILEMUSTEXIST | FOS_ALLOWMULTISELECT,
        FileDialogKind::OpenFolder => options |= FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM,
        FileDialogKind::SaveFile => options |= FOS_OVERWRITEPROMPT,
    }
    options
}

/// Shows the dialog on this thread and returns the chosen paths: empty for a cancel, `None` when
/// the dialog could not be shown.
fn pick(owner: HWND, dialog: &FileDialog) -> Option<Vec<PathBuf>> {
    // SAFETY: shell APIs after initializing COM on this thread; `owner` is valid on it.
    unsafe {
        let com = CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let picked = shown(ComWindow(owner), dialog);
        if com {
            CoUninitialize();
        }
        picked
    }
}

/// Creates the dialog object for the kind, shows it and collects the chosen paths.
fn shown(owner: ComWindow, dialog: &FileDialog) -> Option<Vec<PathBuf>> {
    let save = dialog.kind == FileDialogKind::SaveFile;
    // SAFETY: the dialog object is created and used on this COM-initialized thread, the strings
    // passed to it live through each call, and it is shown once.
    let chosen = unsafe {
        if save {
            let window: IFileSaveDialog =
                CoCreateInstance(&FileSaveDialog, None, CLSCTX_ALL).ok()?;
            choose(&window, dialog, owner)
        } else {
            let window: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_ALL).ok()?;
            choose(&window, dialog, owner)
        }
    };
    match chosen {
        Ok(paths) => Some(paths),
        Err(error) if error.code() == CANCELLED => Some(Vec::new()),
        Err(_) => None,
    }
}

/// Configures and shows `window`, then collects the chosen paths.
///
/// The settings are best effort: like the common dialogs before, a rejected title, filter, name or
/// initial folder still opens the dialog.
///
/// # Safety
///
/// `window` must be a dialog object of this thread, shown once, and `owner` valid on it.
unsafe fn choose(
    window: &IFileDialog,
    dialog: &FileDialog,
    owner: ComWindow,
) -> windows::core::Result<Vec<PathBuf>> {
    // SAFETY: every call is on the live shell dialog owned by `window`; `owner` is a valid
    // window handle, and the shell item comes from parsing a path the caller passed in.
    unsafe {
        let title = dialog.title.as_ref().map(wide);
        if let Some(title) = &title {
            let _ = window.SetTitle(PCWSTR::from_raw(title.as_ptr()));
        }
        let directory = dialog.directory.as_ref().map(wide);
        if let Some(directory) = &directory {
            // The path may name nothing; the old dialogs ignored it and opened anyway.
            let item: Result<IShellItem, _> = SHCreateItemFromParsingName(
                PCWSTR::from_raw(directory.as_ptr()),
                None::<&IBindCtx>,
            );
            if let Ok(item) = item {
                let _ = window.SetFolder(&item);
            }
        }
        if let Some(name) = &dialog.file_name {
            let name = wide(name);
            let _ = window.SetFileName(PCWSTR::from_raw(name.as_ptr()));
        }
        let filters = filters(dialog);
        if !filters.is_empty() {
            let names: Vec<Vec<u16>> = filters.iter().map(|(name, _)| wide(name)).collect();
            let patterns: Vec<Vec<u16>> =
                filters.iter().map(|(_, pattern)| wide(pattern)).collect();
            let spec: Vec<COMDLG_FILTERSPEC> = names
                .iter()
                .zip(&patterns)
                .map(|(name, pattern)| COMDLG_FILTERSPEC {
                    pszName: PCWSTR::from_raw(name.as_ptr()),
                    pszSpec: PCWSTR::from_raw(pattern.as_ptr()),
                })
                .collect();
            let _ = window.SetFileTypes(&spec);
            let _ = window.SetFileTypeIndex(1);
        }
        let _ = window.SetOptions(options(dialog));
        window.Show(Some(owner))?;
        let mut paths = Vec::new();
        if dialog.kind == FileDialogKind::OpenFiles {
            let results = window.cast::<IFileOpenDialog>()?.GetResults()?;
            for index in 0..results.GetCount()? {
                paths.push(path(&results.GetItemAt(index)?)?);
            }
        } else {
            paths.push(path(&window.GetResult()?)?);
        }
        Ok(paths)
    }
}

/// The file system path of a chosen item.
///
/// # Safety
///
/// `item` must be a valid shell item; its display name is freed here.
unsafe fn path(item: &IShellItem) -> windows::core::Result<PathBuf> {
    // SAFETY: `item` is a live shell item handed over by the dialog, and its display name
    // buffer is freed exactly once below.
    unsafe {
        let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = PathBuf::from(OsString::from_wide(name.as_wide()));
        // SAFETY: `name` was allocated by the shell and is freed once here.
        CoTaskMemFree(name.as_ptr().cast());
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::{filters, options};
    use crate::file_dialog::FileDialog;

    #[test]
    fn options_chooses_flags_per_kind() {
        use super::{
            FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
            FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS,
        };
        let base = FOS_NOCHANGEDIR | FOS_PATHMUSTEXIST;
        assert_eq!(options(&FileDialog::open_file()), base | FOS_FILEMUSTEXIST);
        assert_eq!(
            options(&FileDialog::open_files()),
            base | FOS_FILEMUSTEXIST | FOS_ALLOWMULTISELECT
        );
        assert_eq!(
            options(&FileDialog::open_folder()),
            base | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM
        );
        assert_eq!(
            options(&FileDialog::save_file()),
            base | FOS_OVERWRITEPROMPT
        );
    }

    #[test]
    fn filters_map_names_and_patterns() {
        let dialog = FileDialog::open_files().filter("Images", &["png", "jpg"]).filter("All", &[]);
        assert_eq!(
            filters(&dialog),
            [
                ("Images (*.png;*.jpg)".to_owned(), "*.png;*.jpg".to_owned()),
                ("All ()".to_owned(), String::new()),
            ]
        );
    }

    #[test]
    fn filters_drop_nul_bytes() {
        let dialog = FileDialog::open_file().filter("Im\0ages", &["p\0ng"]);
        assert_eq!(
            filters(&dialog),
            [("Images (*.png)".to_owned(), "*.png".to_owned())]
        );
    }

    #[test]
    fn filters_without_filters_are_empty() {
        assert!(filters(&FileDialog::open_file()).is_empty());
    }
}
