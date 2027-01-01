//! What:
//!     Everything Monochromatic System Monitor does.
//! Why:
//!     A library can be tested,
//!     and the program in `main.rs` only starts it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `licenses.rs`:
//!   the license notices the program carries
//! - `command_line.rs`:
//!   the options the program accepts
//! - `history.rs`:
//!   the last readings of every line
//! - `what_was_read.rs`:
//!   the readings of a second,
//!   and all that are kept
//! - `thinning.rs`:
//!   the moments worth a point
//! - `scale.rs`:
//!   the number at the top of a graph,
//!   and where a value stands
//! - `amounts.rs`:
//!   numbers as text
//! - `path_text.rs`:
//!   outlines as text
//! - `time_span.rs`:
//!   seconds as text
//! - `known_lines.rs`:
//!   every line that was ever read
//! - `graph.rs`:
//!   one graph of the page
//! - `what_was_changed.rs`:
//!   what a person changed about graphs
//! - `names_of_graphs.rs`:
//!   the names of copies and of merged graphs
//! - `known_graphs.rs`:
//!   the graphs of the first start
//! - `graphs_from_changes.rs`:
//!   the page made from what was changed
//! - `changes_in_graphs.rs`:
//!   what is different from the first start
//! - `arrangement.rs`:
//!   the graphs of the page
//! - `taking_over_names.rs`:
//!   copies that take over the name of their original
//! - `drawn_lines.rs`:
//!   the lines a graph draws,
//!   added up or not
//! - `graph_names.rs`:
//!   titles and names of lines
//! - `what_fits_together.rs`:
//!   why graphs cannot be merged and lines cannot be added up
//! - `shown_line.rs`:
//!   how a graph shows its lines
//! - `values_of_a_graph.rs`:
//!   what a graph shows at a moment,
//!   and the end of its scale
//! - `dashed_outline.rs`:
//!   lines with dashes
//! - `drawing.rs`:
//!   the outlines of a graph
//! - `limit_line.rs`:
//!   how close a graph is to a limit
//! - `merging.rs`:
//!   merging graphs and taking them apart
//! - `arranging.rs`:
//!   moving,
//!   resizing,
//!   stacking and hiding graphs
//! - `duplicating.rs`:
//!   copies of graphs
//! - `selection.rs`:
//!   which graphs are selected
//! - `placing.rs`:
//!   where graphs stand
//! - `doing.rs`:
//!   what the pointer is in the middle of
//! - `page.rs`:
//!   the graphs,
//!   the selection and the way back
//! - `under_the_pointer.rs`:
//!   what lies at a place of the page
//! - `what_the_pointer_does.rs`:
//!   clicks,
//!   drags and boxes
//! - `what_a_drag_shows.rs`:
//!   the box,
//!   the bar and the outline of a drag
//! - `words_for_hidden_graphs.rs`:
//!   the sentence about graphs that were hidden
//! - `what_the_menu_does.rs`:
//!   the commands for selected graphs
//! - `what_a_key_does.rs`:
//!   the keyboard
//! - `keys_of_the_settings_file.rs`:
//!   the names of the settings
//! - `reading_jsonc_values.rs`:
//!   single values with their lines
//! - `checking_names_in_settings.rs`:
//!   names that contradict each other
//! - `settings.rs`:
//!   what is kept between two starts
//! - `settings_text.rs`:
//!   the text of the settings file
//! - `settings_file.rs`:
//!   the file it is kept in
//! - `window_place.rs`:
//!   the size of the window and where it was
//! - `monitor.rs`:
//!   the state of the program
//! - `what_a_graph_says.rs`:
//!   the texts of a graph
//! - `what_a_scale_says.rs`:
//!   the numbers beside it
//! - `generated.rs`:
//!   the window's own code
//! - `window_state.rs`:
//!   the state with the rows the window follows
//! - `window_answers.rs`:
//!   what the window asks for each second
//! - `own_fonts.rs`:
//!   the fonts the program brings along
//! - `letters_of_other_scripts.rs`:
//!   letters these fonts lack
//! - `window_page.rs`:
//!   what the window has to know about the page
//! - `window_arranging.rs`:
//!   what a person does in the window
//! - `window_settings.rs`:
//!   the settings in the window
//! - `window.rs`:
//!   the window
//! - `gpu_device.rs`:
//!   the graphics card the window is drawn on
//! - `launcher.rs`:
//!   how the window is drawn and what the desktop calls it
//! - `reading_thread.rs`:
//!   reading beside the window
//! - `program.rs`:
//!   all of it together
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { run } from './program.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

// `mod name;` pulls the file `name.rs` into the crate; without it the file is not compiled.
/// Pages that are changed at random and have to come back.
#[cfg(test)]
mod a_changed_page_comes_back_tests;
/// Numbers as text.
mod amounts;
/// The graphs of the page.
mod arrangement;
/// Moving,
/// resizing,
/// stacking and hiding graphs.
mod arranging;
/// What is different from the first start.
mod changes_in_graphs;
/// Names in the settings file that contradict each other.
mod checking_names_in_settings;
/// The options the program accepts.
mod command_line;
/// Lines with dashes.
mod dashed_outline;
/// What the pointer is in the middle of.
mod doing;
/// The outlines of a graph.
mod drawing;
/// The lines a graph draws.
mod drawn_lines;
/// Copies of graphs,
/// and what becomes of them.
mod duplicating;
/// The window's own code.
/// `allow` turns rules of this repository off for code that Slint writes.
#[allow(
    clippy::implicit_return,
    clippy::shadow_reuse,
    clippy::shadow_same,
    clippy::shadow_unrelated
)]
mod generated;
/// The graphics card.
mod gpu_device;
/// One graph of the page.
mod graph;
/// Titles and names of lines.
mod graph_names;
/// The page made from what was changed.
mod graphs_from_changes;
/// The past readings.
mod history;
/// The names of the settings.
mod keys_of_the_settings_file;
/// The graphs of the first start.
mod known_graphs;
/// Every line that was ever read.
mod known_lines;
/// How the window is drawn.
mod launcher;
/// Letters the program's own fonts lack.
mod letters_of_other_scripts;
/// The license notices the program carries.
mod licenses;
/// How close a graph is to a limit.
mod limit_line;
/// Lines and readings for tests.
#[cfg(test)]
mod lines_for_tests;
/// Merging graphs and taking them apart.
mod merging;
/// The state of the program.
mod monitor;
/// The names of copies and of merged graphs.
mod names_of_graphs;
/// The fonts the program brings along.
mod own_fonts;
/// The graphs,
/// the selection and the way back.
mod page;
/// Outlines as text.
mod path_text;
/// Where graphs stand.
mod placing;
/// All of it together.
mod program;
/// Single values of the settings file with their lines.
mod reading_jsonc_values;
/// Reading beside the window.
mod reading_thread;
/// The end of a scale.
mod scale;
/// Which graphs are selected.
mod selection;
/// What is kept between two starts.
mod settings;
/// The file it is kept in.
mod settings_file;
/// The text of that file.
mod settings_text;
/// How a graph shows its lines.
mod shown_line;
/// Copies that take over the name of their original.
mod taking_over_names;
/// The moments worth a point.
mod thinning;
/// Seconds as text.
mod time_span;
/// What lies at a place of the page.
mod under_the_pointer;
/// The values of a graph and the end of its scale.
mod values_of_a_graph;
/// The box,
/// the bar and the outline of a drag.
mod what_a_drag_shows;
/// The texts of a graph.
mod what_a_graph_says;
/// The keyboard.
mod what_a_key_does;
/// The numbers beside a graph.
mod what_a_scale_says;
/// What can be merged and stacked.
mod what_fits_together;
/// The commands for selected graphs.
mod what_the_menu_does;
/// Clicks,
/// drags and boxes.
mod what_the_pointer_does;
/// What a person changed about graphs.
mod what_was_changed;
/// The readings that are kept.
mod what_was_read;
/// The window.
mod window;
/// What the window asks for each second.
mod window_answers;
/// What a person does in the window.
mod window_arranging;
/// What the window has to know about the page.
mod window_page;
/// The size of the window and where it was.
mod window_place;
/// The settings in the window.
mod window_settings;
/// The state with the rows the window follows.
mod window_state;
/// The sentence about graphs that were hidden.
mod words_for_hidden_graphs;

// `pub use` hands an item on under this crate's own name, like `export { ... } from`.
/// What the command line can ask for.
pub use crate::command_line::{
    HELP_TEXT,
    Request,
    VERSION_LINE,
    parse_arguments,
};
/// The license notices and the printer.
pub use crate::licenses::{
    NOTICES,
    write_notices,
};
/// Opens the window and runs until it is closed.
pub use crate::program::run;
