//! System dialogs to open files or folders and to save files.

use std::hash::Hash;
use std::path::PathBuf;

use crate::id::Id;
use crate::ui::Ui;

fenced! {
    "The kind of a file dialog."; "use guirs::{FileDialog, FileDialogKind};\n\nassert_eq!(FileDialog::open_folder().kind, FileDialogKind::OpenFolder);\nassert_eq!(FileDialog::save_file().kind, FileDialogKind::SaveFile);";
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum FileDialogKind {
        /// Chooses one file.
        OpenFile,
        /// Chooses one or more files.
        OpenFiles,
        /// Chooses one folder.
        OpenFolder,
        /// Chooses where to save and under which name.
        SaveFile,
    }
}

fenced! {
    "A file type filter: a name and extensions without the dot.\n\nAdd one with [`FileDialog::filter`]."; "use guirs::FileDialog;\n\nlet dialog = FileDialog::open_file().filter(\"Images\", &[\"png\", \"jpg\"]);\nlet filter = &dialog.filters[0];\nassert_eq!(filter.name, \"Images\");\nassert_eq!(filter.extensions, [\"png\", \"jpg\"]);";
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[non_exhaustive]
    pub struct FileFilter {
        /// The name shown, such as “Images”.
        pub name: String,
        /// Extensions without the dot, such as `png`.
        pub extensions: Vec<String>,
    }
}

fenced! {
    "A system file dialog, opened with [`Ui::show_file_dialog`].\n\nOn Linux the desktop portal shows it, else `zenity` or `kdialog`. Where none can, and on iOS,\nAndroid and the web, it closes at once as [`FileDialogOutcome::Unavailable`]."; "use guirs::FileDialog;\n\nlet dialog = FileDialog::open_files()\n    .title(\"Choose images\")\n    .filter(\"Images\", &[\"png\", \"jpg\"])\n    .directory(\"/tmp\");\nassert_eq!(dialog.filters[0].extensions, [\"png\", \"jpg\"]);\n\nlet save = FileDialog::save_file().file_name(\"Untitled.txt\");\nassert_eq!(save.file_name.as_deref(), Some(\"Untitled.txt\"));";
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[non_exhaustive]
    pub struct FileDialog {
        /// The kind.
        pub kind: FileDialogKind,
        /// The title. `None` lets the system decide, or on Linux, which has no titles of its own,
        /// takes the [`Locale`](crate::Locale)'s.
        pub title: Option<String>,
        /// The folder the dialog opens in. `None` lets the system decide.
        pub directory: Option<PathBuf>,
        /// The file name filled in when saving.
        pub file_name: Option<String>,
        /// The file types to choose from. Empty allows any. On macOS all filters are merged into one.
        pub filters: Vec<FileFilter>,
    }
}

impl FileDialog {
    fn new(kind: FileDialogKind) -> FileDialog {
        FileDialog {
            kind,
            title: None,
            directory: None,
            file_name: None,
            filters: Vec::new(),
        }
    }

    documented! {
        "Creates a dialog that chooses one file."; "# let mut document = None;"; "if ui.button(\"Open…\").clicked() {\n    ui.show_file_dialog(\"open\", FileDialog::open_file());\n}\nif let Some([path]) = ui.file_dialog_result(\"open\") {\n    document = Some(path.clone());\n}";
        pub fn open_file() -> FileDialog {
            FileDialog::new(FileDialogKind::OpenFile)
        }
    }

    documented! {
        "Creates a dialog that chooses one or more files."; "# let mut photos = Vec::new();"; "if ui.button(\"Add photos…\").clicked() {\n    let dialog = FileDialog::open_files().filter(\"Photos\", &[\"jpg\", \"heic\"]);\n    ui.show_file_dialog(\"photos\", dialog);\n}\nif let Some(paths) = ui.file_dialog_result(\"photos\") {\n    photos.extend_from_slice(paths);\n}";
        pub fn open_files() -> FileDialog {
            FileDialog::new(FileDialogKind::OpenFiles)
        }
    }

    documented! {
        "Creates a dialog that chooses one folder."; ""; "if ui.button(\"Choose folder…\").clicked() {\n    ui.show_file_dialog(\"folder\", FileDialog::open_folder());\n}";
        pub fn open_folder() -> FileDialog {
            FileDialog::new(FileDialogKind::OpenFolder)
        }
    }

    documented! {
        "Creates a dialog that chooses where to save and under which name.\n\nThe system asks before replacing an existing file."; "# let text = String::from(\"Content\");"; "if ui.button(\"Save as…\").clicked() {\n    ui.show_file_dialog(\"save\", FileDialog::save_file().file_name(\"Untitled.txt\"));\n}\nif let Some([path]) = ui.file_dialog_result(\"save\") {\n    let _ = std::fs::write(path, &text);\n}";
        pub fn save_file() -> FileDialog {
            FileDialog::new(FileDialogKind::SaveFile)
        }
    }

    fenced! {
        "Sets the title."; "use guirs::FileDialog;\n\nlet dialog = FileDialog::open_folder().title(\"Choose a backup location\");\nassert_eq!(dialog.title.as_deref(), Some(\"Choose a backup location\"));";
        #[must_use]
        pub fn title(mut self, title: impl Into<String>) -> FileDialog {
            self.title = Some(title.into());
            self
        }
    }

    fenced! {
        "Sets the folder the dialog opens in."; "use guirs::FileDialog;\n\nlet home = std::env::home_dir().unwrap_or_default();\nlet dialog = FileDialog::open_file().directory(home.join(\"Downloads\"));\nassert!(dialog.directory.is_some());";
        #[must_use]
        pub fn directory(mut self, directory: impl Into<PathBuf>) -> FileDialog {
            self.directory = Some(directory.into());
            self
        }
    }

    fenced! {
        "Sets the file name filled in when saving."; "use guirs::FileDialog;\n\nlet dialog = FileDialog::save_file().file_name(\"Report.pdf\");\nassert_eq!(dialog.file_name.as_deref(), Some(\"Report.pdf\"));";
        #[must_use]
        pub fn file_name(mut self, name: impl Into<String>) -> FileDialog {
            self.file_name = Some(name.into());
            self
        }
    }

    fenced! {
        "Appends a file type: its name and extensions without the dot."; "use guirs::FileDialog;\n\nlet dialog = FileDialog::open_files()\n    .filter(\"Images\", &[\"png\", \"jpg\"])\n    .filter(\"Documents\", &[\"pdf\"]);\nassert_eq!(dialog.filters.len(), 2);";
        #[must_use]
        pub fn filter(mut self, name: impl Into<String>, extensions: &[&str]) -> FileDialog {
            let extensions = extensions
                .iter()
                .map(|e| e.trim_start_matches('.').to_owned())
                .collect();
            let name = name.into();
            self.filters.push(FileFilter { name, extensions });
            self
        }
    }
}

documented! {
    "How a file dialog closed, from [`Ui::file_dialog_outcome`]."; "# let mut status = String::new();"; "if ui.button(\"Export…\").clicked() {\n    ui.show_file_dialog(\"export\", FileDialog::save_file().file_name(\"Report.pdf\"));\n}\nmatch ui.file_dialog_outcome(\"export\") {\n    Some(FileDialogOutcome::Chosen([path])) => status = format!(\"Saving {}\", path.display()),\n    Some(FileDialogOutcome::Unavailable) => status = \"No file dialog on this system\".into(),\n    _ => {}\n}";
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum FileDialogOutcome<'a> {
        /// The chosen paths, one when saving or choosing one.
        Chosen(&'a [PathBuf]),
        /// Closed without choosing.
        Cancelled,
        /// The system could not show it, or it failed.
        Unavailable,
    }
}

fn dialog_id(key: impl Hash) -> Id {
    Id::ROOT.with(("file dialog", key))
}

impl Ui<'_> {
    documented! {
        "Opens the file dialog `dialog` after this frame.\n\n[`Ui::file_dialog_result`] returns its result for the same `key`.\n\nNon-blocking: the result comes in a later frame. Ignored while a dialog is open."; "# let mut opened = Vec::new();"; "if ui.button(\"Open…\").clicked() {\n    ui.show_file_dialog(\"open\", FileDialog::open_files().filter(\"Text\", &[\"txt\", \"md\"]));\n}\nif let Some(paths) = ui.file_dialog_result(\"open\") {\n    opened.extend_from_slice(paths);\n}";
        pub fn show_file_dialog(&mut self, key: impl Hash, mut dialog: FileDialog) {
            if cfg!(all(
                unix,
                not(any(target_vendor = "apple", target_os = "android"))
            )) && dialog.title.is_none()
            {
                let locale = self.ctx.locale();
                dialog.title = Some(
                    match dialog.kind {
                        FileDialogKind::OpenFolder => locale.open_folder,
                        FileDialogKind::SaveFile => locale.save_file,
                        _ => locale.open_file,
                    }
                    .to_owned(),
                );
            }
            self.ctx.file_dialog = Some((dialog_id(key), dialog));
        }
    }

    documented! {
        "Returns the paths chosen in the file dialog opened with `key`, in the frame it closes: one\nwhen saving or choosing one. `None` if nothing was chosen; see\n[`Ui::file_dialog_outcome`] to tell a cancel or a dialog the system could not show."; "# let mut folder = None;"; "if ui.button(\"Choose folder…\").clicked() {\n    ui.show_file_dialog(\"folder\", FileDialog::open_folder());\n}\nif let Some([path]) = ui.file_dialog_result(\"folder\") {\n    folder = Some(path.clone());\n}";
        pub fn file_dialog_result(&self, key: impl Hash) -> Option<&[PathBuf]> {
            match self.file_dialog_outcome(key)? {
                FileDialogOutcome::Chosen(paths) => Some(paths),
                _ => None,
            }
        }
    }

    /// Returns how the file dialog opened with `key` closed, in the frame it closes.
    ///
    /// See [`FileDialogOutcome`] for an example.
    pub fn file_dialog_outcome(&self, key: impl Hash) -> Option<FileDialogOutcome<'_>> {
        let (id, input) = (dialog_id(key), &self.ctx.input);
        if input.file_dialog_unavailable == Some(id) {
            return Some(FileDialogOutcome::Unavailable);
        }
        let (_, paths) = input.file_dialog.as_ref().filter(|(closed, _)| *closed == id)?;
        Some(match paths.as_slice() {
            [] => FileDialogOutcome::Cancelled,
            paths => FileDialogOutcome::Chosen(paths),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::FileDialog;

    #[test]
    fn filter_strips_leading_dots_from_extensions() {
        let dialog = FileDialog::open_files().filter("Images", &[".png", "..jpg", "webp"]);
        assert_eq!(dialog.filters[0].extensions, ["png", "jpg", "webp"]);
    }
}
