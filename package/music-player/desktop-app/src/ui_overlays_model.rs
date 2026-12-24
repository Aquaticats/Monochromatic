//! Pure models for the first-run pane and the feedback messages.
//!
//! What:
//! `first_run_view` decides whether the first-run pane replaces the track area and what it says;
//! `feedback_items` turns the visible feedback messages into plain rows.
//! Why:
//! the decisions stay testable without a window,
//! and the window only places the values.

/// Imports the feedback kind and queue that the rows come from.
use music_player::feedback::{
    FeedbackKind,
    FeedbackQueue,
};
/// Imports the first-run state,
/// its copy and the analysis explanation.
use music_player::first_run::{
    ANALYSIS_EXPLANATION,
    FirstRunState,
    first_run_copy,
};

/// Imports the screen state that decides whether the first-run pane shows.
use crate::ui_screen_view::ScreenState;

/// What:
/// `FirstRunView` is the copy and actions of the first-run pane.
/// Why:
/// the pane takes plain strings,
/// and the Rust copy module supplies them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstRunView = { title: string; body: string; primaryLabel: string; secondaryLabels: string[]; explanation: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstRunView {
    /// Headline of the pane.
    pub title: String,
    /// Explanation of the open source and what the actions do.
    pub body: String,
    /// Label of the filled action,
    /// or empty.
    pub primary_label: String,
    /// Labels of the outlined actions,
    /// in order.
    pub secondary_labels: Vec<String>,
    /// True-peak explanation,
    /// or empty when the copy has none.
    pub explanation: String,
}

/// What:
/// `secondary_labels` copies the labels of the first-run pane's secondary actions into owned text.
/// Why:
/// the view owns its text,
/// and the copy is the same for every secondary action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondaryLabels = (actions: string[]): string[] => [...actions];
/// ```
fn secondary_labels(actions: &[&str]) -> Vec<String> {
    let mut labels: Vec<String> = Vec::with_capacity(actions.len());
    for label in actions {
        labels.push(label.to_string());
    }
    return labels;
}

/// What:
/// `first_run_view` returns the first-run pane while a folder is being read,
/// once the engine reports no folder open,
/// or once the library has loaded and holds no tracks.
/// Why:
/// a library with no audio,
/// a reading folder and no open folder are the first-run cases on desktop;
/// the pane replaces the track area until the opened folder's audio has loaded,
/// and a folder being read shows the reading copy over whatever list is still loaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstRunView = (s: ScreenState): FirstRunView | null => s.names.length > 0 && !s.reading ? null : copy;
/// ```
pub fn first_run_view(state: &ScreenState) -> Option<FirstRunView> {
    if !state.names.is_empty() && !state.reading {
        return None;
    }
    let kind = first_run_kind(state)?;
    let folder_name = state.source_root_name.as_deref();
    let copy = first_run_copy(kind, folder_name).ok()?;
    return Some(FirstRunView {
        title: copy.title,
        body: copy.body,
        primary_label: copy.primary_action.unwrap_or("").to_string(),
        secondary_labels: secondary_labels(&copy.secondary_actions),
        explanation: if copy.explains_analysis {
            ANALYSIS_EXPLANATION.to_string()
        } else {
            String::new()
        },
    });
}

/// What:
/// `first_run_kind` chooses the first-run state that matches the opened folder.
/// Why:
/// a folder being read gets the reading copy (EM1);
/// no folder open gets the choose-a-folder copy;
/// an opened folder with no tracks names itself;
/// before the engine reports,
/// nothing shows.
fn first_run_kind(state: &ScreenState) -> Option<FirstRunState> {
    if state.reading {
        return Some(FirstRunState::Reading);
    }
    if !state.root_known {
        return None;
    }
    // What:     `if let Some(answering) = state.folder_away` runs when a folder is waited for.
    // Why:      It comes before the other states: that folder is named but not open.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state.folderAway !== undefined) return state.folderAway ? 'FOLDER_AWAY' : 'FOLDER_NOT_ANSWERING';
    // ```
    if let Some(answering) = state.folder_away {
        return Some(if answering {
            FirstRunState::FolderAway
        } else {
            FirstRunState::FolderNotAnswering
        });
    }
    return match (&state.source_root_name, state.loaded) {
        (None, _) => Some(FirstRunState::NoFolderOpen),
        (Some(_), true) => Some(FirstRunState::FolderNoAudio),
        (Some(_), false) => None,
    };
}

/// What:
/// `Hold` is how long a kind of message is meant to stay:
/// a short confirmation,
/// or a message the user acts on or reads in full.
/// Why:
/// a short confirmation leaves too little time to press Undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hold {
    /// A confirmation or a short error:
    /// at least 4 s.
    Brief,
    /// A message with an action or a long detail:
    /// at least 8 s.
    Long,
}

/// What:
/// `visible_time_ms` gives how long a message stays on screen,
/// in milliseconds.
/// Why:
/// the time is the larger of the floor of its `Hold` and a reading allowance of 2 s plus 60 ms per character,
/// so a long message stays long enough to read,
/// and no message stays longer than 15 s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const visibleTimeMs = (text: string, hold: Hold) => Math.min(15_000, Math.max(hold === "long" ? 8_000 : 4_000, 2_000 + 60 * [...text].length));
/// ```
pub fn visible_time_ms(
    text: &str,
    hold: Hold,
) -> i64 {
    let floor: i64 = match hold {
        Hold::Brief => 4_000,
        Hold::Long => 8_000,
    };
    let characters = i64::try_from(text.chars().count()).unwrap_or(i64::MAX / 100);
    let reading = 2_000_i64.saturating_add(characters.saturating_mul(60));
    return reading.max(floor).min(15_000);
}

/// What:
/// `pub struct FeedbackRow { id, text, kind, action_label }` is one feedback message as the window shows it.
/// Why:
/// The window's model holds plain fields,
/// so the queue's own types stay out of the window code and tests compare rows directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FeedbackRow = { id: string; text: string; kind: 0 | 1; actionLabel: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeedbackRow {
    /// Stable key the window reports dismiss and action with.
    pub id: String,
    /// Message text.
    pub text: String,
    /// 0 for an error,
    /// 1 for the Undo and notice pill.
    pub kind: i32,
    /// Action button label,
    /// or empty.
    pub action_label: String,
    /// Whether the window draws the dismiss control for this message.
    pub dismissible: bool,
}

/// What:
/// `feedback_rows` lists the visible messages in display order.
/// Why:
/// the queue keeps its own order,
/// and expired messages are already removed by the queue.
pub fn feedback_rows(queue: &FeedbackQueue) -> Vec<FeedbackRow> {
    let mut rows: Vec<FeedbackRow> = Vec::new();
    for message in queue.visible().iter() {
        rows.push(FeedbackRow {
            id: message.id().to_string(),
            text: message.text().to_string(),
            kind: match message.kind() {
                FeedbackKind::Error => 0,
                FeedbackKind::Undo | FeedbackKind::Notice | FeedbackKind::Unasked => 1,
            },
            action_label: message.action_label().unwrap_or("").to_string(),
            dismissible: true,
        });
    }
    return rows;
}

/// Unit tests of `ui_overlays_model`,
/// in the sidecar file `ui_overlays_model_tests.rs`.
/// Role of the module:
/// pure models for the first-run pane and the feedback messages.
#[cfg(test)]
#[path = "ui_overlays_model_tests.rs"]
mod tests;
