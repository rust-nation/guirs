//! Hot-reloadable UI library for the GUIRS Storybook workshop.
//!
//! When built as a `dylib` (`cargo build -p guirs-storybook --lib`), the Storybook host binary
//! built with `--features reload` reloads these entry points whenever the library is rebuilt,
//! preserving live state without restarting the window.

use guirs::Ui;

#[allow(missing_docs)]
#[path = "../../guirs/stories/storybook/stories.rs"]
pub mod stories;

pub use stories::{ActionLog, Story, StoryId, StoryState};

/// Draws the currently selected story inside the stage card.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub fn render_story(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    stories::render_story(id, ui, state, log);
}

/// Draws the interactive controls for the currently selected story.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub fn render_controls(id: StoryId, ui: &mut Ui<'_>, state: &mut StoryState, log: &mut ActionLog) {
    stories::render_controls(id, ui, state, log);
}

/// Draws the documentation and code snippet panel for the currently selected story.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
pub fn render_docs(id: StoryId, ui: &mut Ui<'_>, log: &mut ActionLog) {
    stories::render_docs(id, ui, log);
}
