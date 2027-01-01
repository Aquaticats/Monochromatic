//! Declarations of the binary's test modules.
//!
//! What:
//! `main.rs` owns the wiring of the window and the engine,
//! and this file owns the one list of the modules only the test build compiles:
//! the window tests,
//! the scale tests and the helpers they share.
//! Why:
//! the list was long enough to take `main.rs` past the code-line budget that `AGENTS.md` rule `MXL` sets.
//! A `mod` path
//! and a `#[path]` attribute both resolve relative to this file's own folder,
//! which is `src/`,
//! so every module file keeps its name and place.
//! The modules other test files reach by a crate-root path are declared `pub(crate)` here and
//! re-exported from `main.rs`,
//! so `crate::ui_test_support` still answers.
//!
//! Unapproved and non-final:
//! an agent round made this split,
//! and it stands open until the owner or a later round has read it.

/// Shared helpers of the window tests that press real key events.
#[cfg(test)]
#[path = "ui_test_support.rs"]
pub(crate) mod ui_test_support;

/// Whether this test process runs under Wine,
/// for the binary's own tests.
#[cfg(test)]
#[path = "wine_for_tests.rs"]
pub(crate) mod wine_for_tests;

/// Holds the time a test took to a limit where a time means something,
/// for the binary's own tests.
#[cfg(test)]
#[path = "time_limits_for_tests.rs"]
pub(crate) mod time_limits_for_tests;

/// Guards that the binary's tests use a disposable profile.
#[cfg(test)]
#[path = "ui_disposable_profile_tests.rs"]
mod ui_disposable_profile_tests;

/// The keys and chord text the window tests take from the binding table.
#[cfg(test)]
#[path = "ui_test_shortcuts.rs"]
pub(crate) mod ui_test_shortcuts;

/// Window tests of the focus model:
/// Tab order,
/// rings and the lists' focus keys.
#[cfg(test)]
#[path = "ui_keys_focus_tests.rs"]
mod ui_keys_focus_tests;

/// Window tests of every D106 shortcut,
/// pressed as real key events on the testing backend.
#[cfg(test)]
#[path = "ui_keys_window_tests.rs"]
mod ui_keys_window_tests;

/// Window tests of Auto-play on select (D129):
/// the Settings switch row and what a click,
/// Enter and a Search result do.
#[cfg(test)]
#[path = "ui_auto_play_window_tests.rs"]
mod ui_auto_play_window_tests;

/// Window tests of the Volume slider row in Settings (D194).
#[cfg(test)]
#[path = "ui_app_volume_window_tests.rs"]
mod ui_app_volume_window_tests;

/// Window tests of the Text size setting:
/// the steppers,
/// the reset row,
/// the live window,
/// the saves and the layout at the ends of the range.
#[cfg(test)]
#[path = "ui_text_size_window_tests.rs"]
mod ui_text_size_window_tests;

/// A test that every font size in the markup comes from the catalog (D161).
#[cfg(test)]
#[path = "ui_font_size_catalog_tests.rs"]
mod ui_font_size_catalog_tests;

/// What:
///     `ui_memory_window_tests` checks the Memory for track levels row and page (D144).
/// Why:
///     The setting is reached only through the composed window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./ui_memory_window_tests";
/// ```
#[cfg(test)]
#[path = "ui_memory_window_tests.rs"]
mod ui_memory_window_tests;

/// Window tests of the shared NumberStepper component:
/// centring the number and unit for a text size and for six-digit megabytes,
/// and the step and button descriptions the caller sets.
#[cfg(test)]
#[path = "ui_number_stepper_window_tests.rs"]
mod ui_number_stepper_window_tests;

/// Window tests of the Licenses row of Settings and the Licenses page:
/// the row,
/// the AboutSlint widget,
/// the keys and the ring.
#[cfg(test)]
#[path = "ui_licenses_window_tests.rs"]
mod ui_licenses_window_tests;

/// Window tests of the Permissions row of Settings and its page.
#[cfg(test)]
#[path = "ui_permissions_window_tests.rs"]
mod ui_permissions_window_tests;

/// Window tests of the song menu fitting every window and text size.
#[cfg(test)]
#[path = "ui_menu_window_tests.rs"]
mod ui_menu_window_tests;

/// Window tests of the main window layout:
/// headers,
/// panes,
/// deck,
/// fold split,
/// targets,
/// order and speech.
#[cfg(test)]
#[path = "ui_app_window_layout_tests.rs"]
mod ui_app_window_layout_tests;

/// Window tests of the Settings list rows:
/// growth with the text,
/// 48 by 48 targets,
/// fold clearance,
/// keyboard order and the screen reader's words.
#[cfg(test)]
#[path = "ui_settings_rows_window_tests.rs"]
mod ui_settings_rows_window_tests;

/// Window tests of the feedback card and the folder write Settings line:
/// growth with text,
/// 48 by 48 buttons,
/// fold clearance,
/// keyboard order and the screen reader's words.
#[cfg(test)]
#[path = "ui_messages_window_tests.rs"]
mod ui_messages_window_tests;

/// Window tests of the template editor's typeface and its fit at both ends of the text-size range.
#[cfg(test)]
#[path = "ui_template_editor_fit_window_tests.rs"]
mod ui_template_editor_fit_window_tests;

/// Window tests of the template editor placed by layouts,
/// clear of a fold and growing with the text (D214).
#[cfg(test)]
#[path = "ui_template_editor_layout_window_tests.rs"]
mod ui_template_editor_layout_window_tests;

/// Window tests of the empty,
/// reading and failure states.
#[cfg(test)]
#[path = "ui_states_window_tests.rs"]
mod ui_states_window_tests;

/// Window tests of the player without tracks and of the line "No sound output" (D150).
#[cfg(test)]
#[path = "ui_first_run_window_tests.rs"]
mod ui_first_run_window_tests;

/// Window tests of the roles and names of the controls that take keyboard focus (D197).
#[cfg(test)]
#[path = "ui_control_names_window_tests.rs"]
mod ui_control_names_window_tests;

/// Window tests of the time a screen reader hears on the seek bar (D197).
#[cfg(test)]
#[path = "ui_seek_bar_speech_window_tests.rs"]
mod ui_seek_bar_speech_window_tests;

/// Window tests of the seek row placed by layouts (D214).
#[cfg(test)]
#[path = "ui_seek_row_window_tests.rs"]
mod ui_seek_row_window_tests;

/// Window tests of the row the keyboard ring is on being the element a screen reader hears (D197).
#[cfg(test)]
#[path = "ui_screen_reader_rows_window_tests.rs"]
mod ui_screen_reader_rows_window_tests;

/// Window tests of the song menu entry that has the keyboard being the element a screen reader hears (D197).
#[cfg(test)]
#[path = "ui_screen_reader_menu_window_tests.rs"]
mod ui_screen_reader_menu_window_tests;

/// Window tests of the keyboard staying in the template editor while its lists change under it.
#[cfg(test)]
#[path = "ui_template_editor_keyboard_window_tests.rs"]
mod ui_template_editor_keyboard_window_tests;

/// Window tests of the message of a search that finds nothing being said by a screen reader (D197).
#[cfg(test)]
#[path = "ui_screen_reader_search_message_window_tests.rs"]
mod ui_screen_reader_search_message_window_tests;

/// Window tests of the Settings row the keyboard ring is on being the element a screen reader hears (D197).
#[cfg(test)]
#[path = "ui_screen_reader_settings_window_tests.rs"]
mod ui_screen_reader_settings_window_tests;

/// Window tests of the File details window that has the keyboard being the element a screen reader hears (D197).
#[cfg(test)]
#[path = "ui_screen_reader_file_details_window_tests.rs"]
mod ui_screen_reader_file_details_window_tests;

/// Window tests that a screen reader walking every page meets each text once (D197).
#[cfg(test)]
#[path = "ui_screen_reader_each_text_once_window_tests.rs"]
mod ui_screen_reader_each_text_once_window_tests;

/// Window tests of the second polish review's interaction defects:
/// click-through,
/// menu position,
/// rings,
/// headers,
/// fades.
#[cfg(test)]
#[path = "ui_interaction_window_tests.rs"]
mod ui_interaction_window_tests;

/// Window tests of the list defects of the second polish review:
/// long names,
/// picker reveal,
/// breakpoint scroll,
/// scrollbars.
#[cfg(test)]
#[path = "ui_lists_window_tests.rs"]
mod ui_lists_window_tests;

/// Window tests of the folded folder picker:
/// it never opens blank,
/// whatever the library,
/// the saved selection or the size.
#[cfg(test)]
#[path = "ui_picker_window_tests.rs"]
mod ui_picker_window_tests;

/// Window tests of the folder list and its strip of letters:
/// growth with text,
/// 48 by 48 controls,
/// fold clearance,
/// keyboard order and the screen reader's words.
#[cfg(test)]
#[path = "ui_folder_list_window_tests.rs"]
mod ui_folder_list_window_tests;

/// Window tests of the folded folder button:
/// Return and Space open the folder names with the keyboard in them,
/// and close them with the keyboard back on the button.
#[cfg(test)]
#[path = "ui_folder_button_keyboard_tests.rs"]
mod ui_folder_button_keyboard_tests;

/// Rendered tests of the list defects:
/// the ellipsis,
/// the playing-row marker and the scrollbar,
/// read from pixels.
#[cfg(test)]
#[path = "ui_lists_render_tests.rs"]
mod ui_lists_render_tests;

/// Window tests of the song list's two-line names (D207) and rows that measure their own height.
#[cfg(test)]
#[path = "ui_track_list_names_window_tests.rs"]
mod ui_track_list_names_window_tests;

/// Rendered tests of the song list's first frame after every kind of scroll and jump.
#[cfg(test)]
#[path = "ui_lists_scroll_render_tests.rs"]
mod ui_lists_scroll_render_tests;

/// Rendered tests of the desktop seek bar:
/// no loose dot or square rest near the end,
/// and rounded ends beside the handle.
#[cfg(test)]
#[path = "ui_seek_bar_render_tests.rs"]
mod ui_seek_bar_render_tests;

/// Shared helpers of the rendered window tests:
/// the software-rendered window,
/// its pixels and rounded-box geometry.
#[cfg(test)]
#[path = "ui_render_support.rs"]
pub(crate) mod ui_render_support;

/// Tests of the shared render support:
/// its clock step against the animation times written in the markup.
#[cfg(test)]
#[path = "ui_render_support_tests.rs"]
mod ui_render_support_tests;

/// Rendered tests of the focus ring on the player page (D117):
/// its band,
/// its shape and what focus leaves unchanged.
#[cfg(test)]
#[path = "ui_focus_ring_tests.rs"]
pub(crate) mod ui_focus_ring_tests;

/// Rendered tests of the focus ring on the other pages (D117) and of the menu card's color (D119).
#[cfg(test)]
#[path = "ui_focus_ring_pages_tests.rs"]
mod ui_focus_ring_pages_tests;

/// Rendered tests of the Search page restyle (D126):
/// the canvas header,
/// the divider,
/// the rounded rows and the status block.
#[cfg(test)]
#[path = "ui_search_restyle_tests.rs"]
mod ui_search_restyle_tests;

/// Window tests of the Search page placed by layouts (D214),
/// its growth with text,
/// its fold clearances,
/// its scrollbar and its keyboard and screen-reader order.
#[cfg(test)]
#[path = "ui_search_layout_window_tests.rs"]
mod ui_search_layout_window_tests;

/// Rendered window tests of D207:
/// names in Search and the folder picker take two lines at most.
#[cfg(test)]
#[path = "ui_names_two_lines_window_tests.rs"]
mod ui_names_two_lines_window_tests;

/// Window tests of Search marking the track that plays now as the song changes,
/// pauses,
/// leaves the results,
/// is renumbered by a rescan,
/// and returns by Undo.
#[cfg(test)]
#[path = "ui_search_playback_window_tests.rs"]
mod ui_search_playback_window_tests;

/// Rendered tests of the track menu:
/// the ring on a row (D117) and the card's color and outline (D119).
#[cfg(test)]
#[path = "ui_focus_ring_menu_tests.rs"]
mod ui_focus_ring_menu_tests;

/// Rendered tests of the focus ring component alone:
/// its shapes,
/// and a ring above a clipping parent.
#[cfg(test)]
#[path = "ui_focus_ring_fixture_tests.rs"]
mod ui_focus_ring_fixture_tests;

/// Headless layout tests for the composed window at the cover and unfolded widths.
#[cfg(test)]
#[path = "ui_layout_tests.rs"]
mod ui_layout_tests;

/// Window tests of where a feedback message floats:
/// the owner separation above the deck on the folded layout,
/// the separation above the track pane on the unfolded one,
/// and the boxes a message must not move (D29 and D83).
#[cfg(test)]
#[path = "ui_overlay_placement_tests.rs"]
mod ui_overlay_placement_tests;

/// Window tests that every message of the feedback overlay is drawn whole.
#[cfg(test)]
#[path = "ui_message_fit_window_tests.rs"]
mod ui_message_fit_window_tests;

/// Rendered tests of the colours of the Undo and notice pill:
/// its fill,
/// its text and its action,
/// read from the pixels in both schemes (D8,
/// amended 2026-12-04).
#[cfg(test)]
#[path = "ui_overlay_colours_tests.rs"]
mod ui_overlay_colours_tests;

/// Window tests of the deck's mode buttons and the line of states under the track title (D214,
/// D150):
/// their growth with the text,
/// the 48 by 48 targets,
/// the fold clearance,
/// the keyboard order and what a screen reader hears.
#[cfg(test)]
#[path = "ui_deck_mode_and_state_line_window_tests.rs"]
mod ui_deck_mode_and_state_line_window_tests;

/// Window tests of the deck's play buttons and the controls row they share with the mode buttons (D214):
/// their growth with the text,
/// the 48 by 48 targets,
/// no overlap,
/// the fold clearances,
/// a real click,
/// the keyboard order and what a screen reader hears.
#[cfg(test)]
#[path = "ui_deck_play_buttons_window_tests.rs"]
mod ui_deck_play_buttons_window_tests;

/// Rendered tests of the colours of every tip and of selected text in Search and the template editor.
#[cfg(test)]
#[path = "ui_tip_and_selection_colours_tests.rs"]
mod ui_tip_and_selection_colours_tests;

/// Window tests of the transport deck's decided geometry:
/// the mode control's edges,
/// the Shuffle segment's width and the folder name's middle ellipsis (D135,
/// D136,
/// D18).
#[cfg(test)]
#[path = "ui_deck_mode_tests.rs"]
mod ui_deck_mode_tests;

/// Window tests of the transport deck's heading (D150,
/// D207,
/// D214):
/// its growth with text,
/// its 48 by 48 press areas,
/// its fold clearance,
/// its keyboard order and the words a screen reader hears.
#[cfg(test)]
#[path = "ui_deck_heading_window_tests.rs"]
mod ui_deck_heading_window_tests;

/// Tests of the deck as a round button and its motion (D162):
/// geometry,
/// presses,
/// and no layout while it travels.
#[cfg(test)]
#[path = "ui_deck_as_a_button_tests.rs"]
mod ui_deck_as_a_button_tests;

/// The app in a short window (D162):
/// when the button stands for the deck,
/// and what a press,
/// a wheel turn and the keyboard do.
#[cfg(test)]
#[path = "ui_deck_as_a_button_app_tests.rs"]
mod ui_deck_as_a_button_app_tests;

/// The round button as the software renderer draws it.
#[cfg(test)]
#[path = "ui_deck_as_a_button_render_tests.rs"]
mod ui_deck_as_a_button_render_tests;

/// Window test of the template editor's wording for a field with no value (D137).
#[cfg(test)]
#[path = "ui_settings_empty_field_tests.rs"]
mod ui_settings_empty_field_tests;

/// Window tests of the player's header rows:
/// their growth with text,
/// their fold clearance and their controls.
#[cfg(test)]
#[path = "ui_header_rows_window_tests.rs"]
mod ui_header_rows_window_tests;

/// Window tests of the narrow header's Open folder button:
/// its label goes whenever the folder title is cut and gets more room without it
/// (D166).
#[cfg(test)]
#[path = "ui_header_open_pill_tests.rs"]
mod ui_header_open_pill_tests;

/// Synthetic libraries for the scale tests;
/// the library crate compiles the same file.
#[cfg(test)]
#[path = "scale_library_tests.rs"]
pub(crate) mod scale_library_tests;

/// Registers the unit-test scratch root,
/// placed in the build directory instead of `/tmp`.
#[cfg(test)]
#[path = "test_scratch.rs"]
pub(crate) mod test_scratch;

/// Scale tests of the window projection and the Search service at 1k to 1M tracks (`src/scale_tests.rs`).
#[cfg(test)]
#[path = "scale_tests.rs"]
mod scale_tests;

/// Cost tests of the song list's resize and update steps at 1k and 100k songs.
#[cfg(test)]
#[path = "ui_lists_scale_tests.rs"]
mod ui_lists_scale_tests;

/// Search page tests with the testing backend:
/// refresh in place while a slow scan adds tracks (D111).
#[cfg(test)]
#[path = "ui_search_ingest_tests.rs"]
mod ui_search_ingest_tests;

/// Tests that read this package's `BUILD` target definitions:
/// the package environment and the mcp and screenshot task arguments.
#[cfg(test)]
#[path = "task_definition_tests.rs"]
mod task_definition_tests;

/// Tests of the Slint preview windows' sample rows:
/// every row fills the fields its exported struct declares.
#[cfg(test)]
#[path = "ui_preview_tests.rs"]
mod ui_preview_tests;

/// Tests that drive every broken-keystore notice through the shared decider with a movable clock.
#[cfg(test)]
#[path = "keystore_notices_tests.rs"]
mod keystore_notices_tests;

/// Tests of the accepted-license list that the third-party notices script prints.
#[cfg(test)]
#[path = "accepted_licenses_tests.rs"]
mod accepted_licenses_tests;

/// Window tests of the folder write failure notice:
/// its two placements,
/// the 48 px actions,
/// OK and Learn more,
/// and the Settings line.
#[cfg(test)]
#[path = "ui_folder_write_notice_tests.rs"]
mod ui_folder_write_notice_tests;

/// Where the keyboard is when a message that holds it goes.
#[cfg(test)]
#[path = "ui_feedback_focus_tests.rs"]
mod ui_feedback_focus_tests;

/// What Settings and a new list cost the window's thread at more than one library size.
#[cfg(test)]
#[path = "ui_window_thread_cost_tests.rs"]
mod ui_window_thread_cost_tests;

/// What the folder picker costs the window's thread at more than one number of folders.
#[cfg(test)]
#[path = "ui_picker_cost_tests.rs"]
mod ui_picker_cost_tests;

/// What the window does with the rows of a walk that still runs.
#[cfg(test)]
#[path = "ui_rows_of_a_walk_tests.rs"]
mod ui_rows_of_a_walk_tests;

/// What a person meets when only the folder names in view are built.
#[cfg(test)]
#[path = "ui_picker_behaviour_tests.rs"]
mod ui_picker_behaviour_tests;

/// Window tests of Undo after moving the playing song to the trash (D209).
#[cfg(test)]
#[path = "ui_trash_undo_tests.rs"]
mod ui_trash_undo_tests;

/// What a person sees on the folder picker's letter rail while the folder names scroll (D206).
#[cfg(test)]
#[path = "ui_picker_rail_follow_tests.rs"]
mod ui_picker_rail_follow_tests;

/// The Flatpak's change of zbus fits the zbus this app is built with.
#[cfg(all(test, target_os = "linux"))]
#[path = "flatpak_patch_of_zbus_tests.rs"]
mod flatpak_patch_of_zbus_tests;

/// Window tests of a fold the system reports,
/// shown with a made-up fold.
#[cfg(test)]
#[path = "ui_fold_window_tests.rs"]
mod ui_fold_window_tests;

/// Window tests that text fields keep the keyboard,
/// text,
/// caret and selection across layout
/// changes,
/// short windows and folds.
#[cfg(test)]
#[path = "ui_text_field_layout_window_tests.rs"]
mod ui_text_field_layout_window_tests;

/// Window tests of the shared text scale table and the texts that follow it.
#[cfg(test)]
#[path = "ui_text_scale_tests.rs"]
mod ui_text_scale_tests;

/// Window tests that no text is cut or overlaps another at 100,
/// 130 and 200 percent.
#[cfg(test)]
#[path = "ui_text_fit_window_tests.rs"]
mod ui_text_fit_window_tests;

/// Window tests that the song list,
/// the folder picker and Search hold every drawn line at 100,
/// 130 and 200
/// percent text scale.
#[cfg(test)]
#[path = "ui_text_growth_window_tests.rs"]
mod ui_text_growth_window_tests;

/// A walker over the drawn texts that refuses a cut or overlapping one.
#[cfg(test)]
#[path = "ui_text_fit.rs"]
pub(crate) mod ui_text_fit;

/// Window tests that Settings and each of its pages keep their texts whole at 100,
/// 130 and 200 percent.
#[cfg(test)]
#[path = "ui_text_fit_settings_window_tests.rs"]
mod ui_text_fit_settings_window_tests;

/// Window tests of the fallback font families the player remembers between starts.
#[cfg(test)]
#[path = "ui_remembered_fallback_families_window_tests.rs"]
mod ui_remembered_fallback_families_window_tests;
