//! Library root for the `music-player` app.
//!  The binary (`main.rs`) wires these modules to the Slint UI;
//!  keeping the logic in a library lets the pure parts (queue,
//!  session) be unit-tested without any audio or GUI.

/// What:
///      `pub mod command;` declares and re-exports the `command` module
///           (the file `src/command.rs`).
///  `pub` makes it visible to the binary
///           and to tests.
/// Why:
///       Shared command/update message types live there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as command from "./command";
/// ```
pub mod command;

/// What:
///      `pub mod cli;` declares and re-exports the `cli` module
///           (the file `src/cli.rs`).
///  `pub` makes the `Cli` parser visible to the binary (`main.rs` calls `Cli::parse()`) and to its sibling tests.
/// Why:
///       Command-line parsing is pure logic,
///  so it lives in the library where it can be unit-tested without the GUI or an audio backend.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as cli from "./cli";
/// ```
pub mod cli;

/// What:
///     `pub mod waiting_for_a_folder;` declares the module that looks for a folder on a thread of its own.
/// Why:
///     A start must not ask the music's drive on the window's thread or the engine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as waitingForAFolder from "./waiting_for_a_folder";
/// ```
pub mod waiting_for_a_folder;

/// What:
///     `pub use ...::joining_no_longer_than;` offers the bounded wait for a thread under this crate's own path.
///     It lives in the desktop notification crate,
///     whose notifier thread needs it too.
/// Why:
///     Nothing on the way out may wait for a thread that asks a drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as joiningNoLongerThan from "monochromatic-desktop-notification/joining_no_longer_than";
/// ```
pub use monochromatic_desktop_notification::joining_no_longer_than;

/// What:
///      `pub mod licenses;` declares the license-notice module (`src/licenses.rs`).
/// Why:
///       The binary carries the license notices of everything compiled into it and prints them for `--licenses`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as licenses from "./licenses";
/// ```
pub mod licenses;

/// What:
///      `mod app_name;` holds the name a person reads (`src/app_name.rs`),
///      kept private and offered through `identity`.
/// Why:
///       `build.rs` reads the same file for the Windows version resource,
///       so the name has one home beside the identity strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as appName from "./app_name";
/// ```
mod app_name;

/// What:
///      `#[cfg(windows)] pub mod windows_setup_mutex;` holds the named mutex setup and removal check
///      (`src/windows_setup_mutex.rs`).
/// Why:
///       Inno Setup's `AppMutex` asks to close a running player only where such a mutex exists,
///       and Windows is the only system with that call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.platform === "win32") await import("./windows_setup_mutex");
/// ```
#[cfg(windows)]
pub mod windows_setup_mutex;

/// What:
///      `pub mod identity;` the platform identity-string module
///           (`src/identity.rs`).
/// Why:
///       One home for the Wayland app id,
///  the macOS bundle id,
///  and the config- dir reverse-DNS triple,
///  so the three platforms' names never drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as identity from "./identity";
/// ```
pub mod identity;

/// Makes the player known to Windows' notifications before its first one.
mod windows_notification_registration;

/// What:
///      `pub mod queue;` the play-queue model module.
/// Why:
///       Pure traversal/shuffle/repeat logic,
///  unit-tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as queue from "./queue";
/// ```
pub mod queue;

/// What:
/// `mod refusing_folders;` remembers which folders refused a write (`src/refusing_folders.rs`).
/// Why:
/// such a folder's private cache starts awake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as refusingFolders from "./refusing_folders";
/// ```
pub(crate) mod refusing_folders;

/// The queue's display names and their pages,
/// made with the list or by whoever reads them first (`src/queue_names.rs`).
pub mod queue_names;

/// What:
///      `pub mod session;` the save/restore module.
/// Why:
///       Persists the last session to disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as session from "./session";
/// ```
pub mod session;

/// What:
/// `pub mod memory_limit;` the memory limit for track levels (`src/memory_limit.rs`).
/// Why:
/// its whole-MB rules,
/// wording and stored-field reader are pure logic shared by the session file,
/// the Settings page and the cache actor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as memoryLimit from "./memory_limit";
/// ```
pub mod memory_limit;

/// What:
/// `pub mod text_size;` the Text size setting module (`src/text_size.rs`).
/// Why:
/// the four text elements,
/// their limits and defaults,
/// and the stepping rule are pure logic shared by the session file and the Settings page,
/// so they live in the library where they are tested without a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as textSize from "./text_size";
/// ```
pub mod text_size;

/// What:
///      `pub mod error;` the shared error type module.
/// Why:
///       `PlayerError` is the one error all fallible functions return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as error from "./error";
/// ```
pub mod error;

/// What:
///      `pub mod decode;` the decoding module (`src/decode.rs`).
/// Why:
///       Probes files and yields interleaved f32 PCM via the `Source` trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as decode from "./decode";
/// ```
pub mod decode;

/// `mod read_ahead;` the held files:
/// the one that plays and the one that can come next (`src/read_ahead.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as readAhead from "./read_ahead";
/// ```
mod read_ahead;

/// What:
///      `#[cfg(all(target_os = "linux", not(feature = "alsa-fallback")))]` is a CONDITIONAL-COMPILATION attribute:
///           the item right below it is compiled into the program ONLY on a Linux build without the `alsa-fallback` feature,
///  and skipped entirely otherwise.
///           `#[path = "output_pipewire.rs"]` overrides the default filename,
///  so the module named `output` is read from `src/output_pipewire.rs` instead of `src/output.rs`.
///  `pub mod output;` declares and re-exports that module.
/// Why:
///       Linux gets the native PipeWire backend;
///  everything else in the player (engine.rs,
///  controller.rs) only ever names `output::Output`
///           and never learns which backend is behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as output from "./output_pipewire"; // only on Linux builds without the alsa-fallback feature
/// ```
#[cfg(all(target_os = "linux", not(feature = "alsa-fallback")))]
#[path = "output_pipewire.rs"]
pub mod output;

/// What:
///      `#[cfg(all(target_os = "linux", feature = "alsa-fallback"))]` compiles the next item only on Linux builds
///           made with the `alsa-fallback` cargo feature (the Alpine build).
/// `all(...)` is true when every listed predicate is true.
/// `#[path = "output_linux.rs"]` sources the `output` module from the file that tries
///           PipeWire first and falls back to ALSA.
/// Why:
///       Alpine and other minimal Linux installs run no sound server by default,
/// so a PipeWire-only build is silent there.
/// The feature keeps every other Linux build exactly as it was (no new link-time dependency) while
///           exposing the IDENTICAL `output::Output` surface to the engine and the controller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as output from "./output_linux"; // only Linux builds with the alsa-fallback feature
/// ```
#[cfg(all(target_os = "linux", feature = "alsa-fallback"))]
#[path = "output_linux.rs"]
pub mod output;

/// What:
///      The non-Linux counterpart:
///  `#[cfg(not(target_os = "linux"))]` compiles the next item on EVERY target except Linux (macOS and Windows here),
///           and `#[path = "output_cpal.rs"]` sources the `output` module from the cpal file.
///  Same `pub mod output;` name as the Linux branch above;
///           exactly one of the two is ever compiled.
///  `not(...)` inverts a cfg predicate,
///  so this is "compiled when NOT Linux".
/// Why:
///       Neither macOS nor Windows has PipeWire,
///  so both use cpal (CoreAudio on macOS,
///  WASAPI on Windows) while exposing the IDENTICAL `output::Output` surface,
///  keeping the rest of the player platform-agnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as output from "./output_cpal"; // on every non-Linux build
/// ```
#[cfg(not(target_os = "linux"))]
#[path = "output_cpal.rs"]
pub mod output;

/// What:
///      `mod controller_lost_output;` notices a lost output and opens it again.
/// Why:
///       Private:
///      only the controller and the engine call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./controllerLostOutput";
/// ```
mod controller_lost_output;

/// What:
///      `pub mod thread_priority;` the decode thread's nice-level request to rtkit (Linux) (`src/thread_priority.rs`).
/// Why:
///       Keeps the scheduling call in one place,
/// with a no-op body on platforms without nice levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as threadPriority from "./threadPriority";
/// ```
pub mod thread_priority;

/// What:
///      `#[cfg(any(windows, test))] mod sound_output_thread_priority;` holds the Windows MMCSS request for the cpal output callback thread (`src/sound_output_thread_priority.rs`).
/// Why:
///       The callback thread asks Windows once for the scheduling Windows gives sound work,
///  and a refusal leaves one log line and keeps the song playing.
///       Its refusal text is pure logic and unit-tested without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as soundOutputThreadPriority from "./soundOutputThreadPriority";
/// ```
#[cfg(any(windows, test))]
mod sound_output_thread_priority;

/// What:
///      `pub mod playback;` the device-free playback helpers (`src/playback.rs`):
///  folder expansion,
///  and the audio-file test.
///  The per-sample gain/clamp stage and frame->seconds conversion live in
///  `monochromatic_sound_engine` (`package/sound-engine/core-rust`).
/// Why:
///       Pure logic kept apart so it is unit-tested and the files stay small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as playback from "./playback";
/// ```
pub mod playback;

/// What:
///      `pub mod progress;` the progress-surface debounce helper module.
/// Why:
///       The binary uses this pure,
///  unit-tested timing gate for the Slint seek bar and KDE taskbar progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as progress from "./progress";
/// ```
pub mod progress;

/// What:
///      `pub mod truepeak;` the true-peak measurement module (`src/truepeak.rs`).
/// Why:
///       Oversampled inter-sample peak measurement + the normalization gain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as truepeak from "./truepeak";
/// ```
pub mod truepeak;

/// What:
///      `pub mod peakcache;` the persistent peak cache (`src/peakcache.rs`).
/// Why:
///       Memoizes measured peaks on disk,
///  keyed by an opaque fingerprint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as peakcache from "./peakcache";
/// ```
pub mod peakcache;

/// What:
///      `pub mod peakcache_events;` the callback type the encrypted peak-cache actor uses
///           to report keystore facts to the window (`src/peakcache_events.rs`).
/// Why:
///       The actor runs on its own thread;
///  a plain shared callback lets it send notice events without knowing window types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as peakcacheEvents from "./peakcacheEvents";
/// ```
pub mod peakcache_events;

/// What:
///      `pub mod measure;` the measurement orchestration (`src/measure.rs`).
/// Why:
///       Per-track gain resolution + the background queue-measurement sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as measure from "./measure";
/// ```
pub mod measure;

/// What:
///      `pub mod peak_swap;` the current-track true-peak swap strategy
///           (`src/peak_swap.rs`).
/// Why:
///       Cache misses now start with a safe temporary gain,
///  start playback at once,
///           then swap to the measured gain when it lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as peakSwap from "./peak_swap";
/// ```
pub mod peak_swap;

/// What:
///      `pub mod controller;` the playback state machine (`src/controller.rs`),
///           with its loading/audio half in `src/controller_audio.rs`.
/// Why:
///       Owns the queue + decoder + output;
///  turns commands into playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as controller from "./controller";
/// ```
pub mod controller;

/// What:
///      `pub mod controller_audio;` the second `impl Controller` block
///           (`src/controller_audio.rs`):
///  loading and audio pumping.
/// Why:
///       Split out so each controller file stays within the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // more methods of the same `controller` class, in another file
/// ```
pub mod controller_audio;

/// What:
///      `pub mod controller_audio_track_end;` the fourth `impl Controller` block (`src/controller_audio_track_end.rs`).
/// Why:
///       The end of a track and the handoff to the next one,
/// split from `controller_audio` so each file stays within the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // more methods of the same `controller` class, in another file
/// ```
pub mod controller_audio_track_end;

/// What:
///      `pub mod controller_flow;` the third `impl Controller` block (`src/controller_flow.rs`).
/// Why:
///       Play with nothing selected,
/// the stop at the end of a folder and the report of unplayable files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // more methods of the same `controller` class, in another file
/// ```
pub mod controller_flow;

/// What:
///      `pub mod default_library;` the choice of the folder to open when no session names one (`src/default_library.rs`).
/// Why:
///       D95:
/// a library is always open,
/// so the home `Music` folder is the last place to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as defaultLibrary from "./default_library";
/// ```
pub mod default_library;

/// What:
///      `pub mod dialog_backend;` whether a folder chooser can open (`src/dialog_backend.rs`).
/// Why:
///       `Open folder` must say what to do when no chooser exists (the polish review finding PB5).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as dialogBackend from "./dialog_backend";
/// ```
pub mod dialog_backend;

/// What:
///      `pub mod folder_chooser;` running the folder chooser and saying what it did (`src/folder_chooser.rs`).
/// Why:
///       A chooser that exists but cannot open a window must say so,
/// with the program's own explanation,
///  instead of looking like a cancel (issue 1010).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderChooser from "./folder_chooser";
/// ```
pub mod folder_chooser;

/// What:
///      `pub mod shortened_in_the_middle;` cutting a long name or detail that stands in a message of the window
///  (`src/shortened_in_the_middle.rs`).
/// Why:
///      A file name can be any length,
///  and the sentence around it has to stay whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as shortenedInTheMiddle from "./shortened_in_the_middle";
/// ```
pub mod shortened_in_the_middle;

/// What:
/// `pub mod app_volume;` holds the desktop app's own volume setting rules and its session key (D194).
/// Why:
/// the session file,
/// the Settings row and their tests share one whole-percentage rule.
pub mod app_volume;

/// What:
///      `pub mod engine;` the worker-thread front door (`src/engine.rs`).
/// Why:
///       Spawns the worker and drives a `Controller` from the command channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as engine from "./engine";
/// ```
pub mod engine;

/// Registers the one drive wait on the engine thread and ends it for a newer command.
mod drive_wait;

/// A test's opener whose file reads wait until the test lets them go.
#[cfg(test)]
mod hung_file_reads;

/// What:
///      `mod folders_the_watcher_ignores;` which folders the Source Root's watcher leaves out
///           (`src/folders_the_watcher_ignores.rs`).
/// Why:
///       The watcher is a crate of its own and knows neither the cache folder nor the trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./folders_the_watcher_ignores";
/// ```
mod folders_the_watcher_ignores;

/// What:
///      `pub mod pagination;` the queue-pagination module (`src/pagination.rs`).
/// Why:
///       Pure grouping of display paths into folder pages (subfolder tracks) and
///           A-Z + `#` letter pages (root-level tracks,
/// virtual folders named by their letter),
///  unit-tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pagination from "./pagination";
/// ```
pub mod pagination;

/// What:
///      `pub mod natural_order;` the natural name order (`src/natural_order.rs`).
/// Why:
///       The folder walk sorts file and folder names so `Track 2` comes before `Track 10`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as naturalOrder from "./natural_order";
/// ```
pub mod natural_order;

/// What:
///      `pub mod title_prefix;` the shared filename prefix removal of D86 (`src/title_prefix.rs`).
/// Why:
///       Rows and the deck show titles without the text every file of the folder starts with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as titlePrefix from "./title_prefix";
/// ```
pub mod title_prefix;

/// What:
///      `pub mod page_index;` the page index built once per library (`src/page_index.rs`).
/// Why:
///       The window reads the selected page from this index instead of regrouping every name on each projection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pageIndex from "./page_index";
/// ```
pub mod page_index;

/// What:
///      `pub mod relpath;` the relative-path display module (`src/relpath.rs`).
/// Why:
///       Pure stripping of the queue's common directory prefix,
///  so the UI shows each track's path relative to the loaded root;
///  unit-tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as relpath from "./relpath";
/// ```
pub mod relpath;

/// What:
///      `pub mod launcher;` the desktop-shell integration module
///           (`src/launcher.rs`):
///  the Wayland app-id hook and the KDE taskbar progress signal.
/// Why:
///       Stamps the window app id and emits LauncherEntry progress over D-Bus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as launcher from "./launcher";
/// ```
pub mod launcher;

/// What:
///      `pub mod logging;`.
///  The tracing subscriber setup (`src/logging.rs`):
///  a stderr sink with an env-filter the binary installs once at startup.
/// Why:
///       Gives every `tracing` event from this crate and `truepeak-core` a sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as logging from "./logging";
/// ```
pub mod logging;

/// What:
/// `pub mod mutex_poison_recovery;` recovering a locked state after a holder panicked (`src/mutex_poison_recovery.rs`).
/// Why:
/// the controller,
/// sweep and file-memory locks keep plain state that stays usable after a panic,
/// so each lock site recovers it through one logged place instead of dropping it in silence.
pub mod mutex_poison_recovery;

/// What:
///      `pub mod console_attach;` the pure part of the Windows console attachment (`src/console_attach.rs`):
///           which standard handles need repair after attaching to the parent console,
/// and the startup report.
/// Why:
///       The Windows executable is a GUI-subsystem program (no console window on double-click) that still has to print
///           in a terminal;
/// the decisions are pure,
/// so they are tested on every host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as consoleAttach from "./consoleAttach";
/// ```
pub mod console_attach;

/// What:
///      `#[cfg(windows)] pub mod console_attach_win32;` the Win32 calls of the console attachment
///           (`src/console_attach_win32.rs`).
/// Why:
///       `AttachConsole`,
/// `GetStdHandle` and `SetStdHandle` exist on Windows only,
/// so the module is gated out of the Linux and macOS builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.platform === "win32") await import("./consoleAttachWin32");
/// ```
#[cfg(windows)]
pub mod console_attach_win32;

/// What:
///      `pub mod console_color;` whether the Windows build writes ANSI colors on stdout and stderr (`src/console_color.rs`).
/// Why:
///       A Windows console without VT processing shows escape sequences as text and a file keeps them,
/// so the logger and clap write colors only to a console that interprets them;
/// the decisions are pure and tested on every host.
pub mod console_color;

/// What:
///      `pub mod startup_failure;` the text and the decisions of the startup failure report (`src/startup_failure.rs`).
/// Why:
///       A double-click start on Windows has no console,
/// so a failed start shows its text in a message box;
/// the text
///           and the decisions are pure and tested on every host.
pub mod startup_failure;

/// What:
///      `pub mod slint_han_fallback_fonts;` adds the installed Windows Chinese font families to
///           Slint's fallback list for the Han script (`src/slint_han_fallback_fonts.rs`).
/// Why:
///       Slint asks Windows for one fallback family for all Han characters and gets a Japanese one,
/// which lacks simplified Chinese glyphs (slint-ui/slint#14829).
/// The selection is a function of the families there are and the families wanted,
/// so it is tested on every host while only the startup call is Windows-only.
pub mod slint_han_fallback_fonts;

/// What:
///      `#[cfg(windows)] pub mod startup_failure_win32;` the message box and the panic hook of the startup failure report
///           (`src/startup_failure_win32.rs`).
/// Why:
///       `MessageBoxW` exists on Windows only,
/// so the module is gated out of the Linux and macOS builds.
#[cfg(windows)]
pub mod startup_failure_win32;

/// What:
///      `pub mod template_model;` the supporting-text template vocabulary (`src/template_model.rs`):
///  fields,
///  the two templates and their defaults,
///  the function table,
///  track value sources,
///  and results.
/// Why:
///       Every other template module reads these shared definitions,
///  and `TrackFields` is the one track value type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateModel from "./template_model";
/// ```
pub mod template_model;

/// What:
///      `pub mod template_format;` the JavaScript number text,
///  `tf` formatting,
///  and code-point cuts
///  (`src/template_format.rs`).
/// Why:
///       `tf` and `tc` must match the reference's number rules exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateFormat from "./template_format";
/// ```
pub mod template_format;

/// What:
///      `pub mod template_tokens;` splits one formula's text into tokens (`src/template_tokens.rs`).
/// Why:
///       Token offsets are UTF-16 positions in the whole template,
///  as the editor needs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateTokens from "./template_tokens";
/// ```
pub mod template_tokens;

/// What:
///      `pub mod template_parse;` builds formula trees and splits a template into parts
///  (`src/template_parse.rs`).
/// Why:
///       Evaluation and help walk the same trees and parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateParse from "./template_parse";
/// ```
pub mod template_parse;

/// What:
///      `pub mod template_plain;` writes the editor's mistake lines as plain sentences
///  (`src/template_plain.rs`).
/// Why:
///       The engine keeps its short notes,
///  and the editor shows one plain sentence per problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templatePlain from "./template_plain";
/// ```
pub mod template_plain;

/// What:
///      `pub mod template_eval;` shows a template's text for one track,
///  or the mistakes that refuse it
///  (`src/template_eval.rs`).
/// Why:
///       Evaluation is the only place that reads field values and runs functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateEval from "./template_eval";
/// ```
pub mod template_eval;

/// What:
///      `pub mod template_help;` finds the call and argument under the caret (`src/template_help.rs`).
/// Why:
///       The typing help is a pure function of the text and the caret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateHelp from "./template_help";
/// ```
pub mod template_help;

/// What:
///      `pub mod template_editor;` the editor values,
///  constants,
///  and shared helpers (`src/template_editor.rs`).
/// Why:
///       The editor state imports them from one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateEditor from "./template_editor";
/// ```
pub mod template_editor;

/// What:
///      `pub mod template_editor_state;` the editor state and its immutable transitions
///  (`src/template_editor_state.rs`).
/// Why:
///       Its fields stay private so the preview track list is never empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateEditorState from "./template_editor_state";
/// ```
pub mod template_editor_state;

/// What:
///      `#[cfg(test)] mod template_fixtures;` the shared track and editor fixtures (`src/template_fixtures.rs`).
/// Why:
///       The module is compiled only under `cargo test`,
///  so the fixtures never reach the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // templateFixtures.ts, imported only by the test runner
/// ```
#[cfg(test)]
mod template_fixtures;

/// What:
///      `pub mod track_supporting_line;` builds the supporting-line function from a track rows template
///  (`src/track_supporting_line.rs`).
/// Why:
///       `track_list_entries` and `build_player_content` take this function,
///  so the template engine is reached through one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as trackSupportingLine from "./track_supporting_line";
/// ```
pub mod track_supporting_line;

/// What:
///      `pub mod folder_rail;` the folder rail sections and collation keys (`src/folder_rail.rs`).
/// Why:
///       The folder picker and the search page both sort folder names with the same collation rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderRail from "./folder_rail";
/// ```
pub mod folder_rail;

/// What:
///      `pub mod track_entries;` the flat track rows for one folder,
///  with titles and supporting lines
///  (`src/track_entries.rs`).
/// Why:
///       The pane draws rows in folder order,
///  and the supporting line comes from `track_supporting_line`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as trackEntries from "./track_entries";
/// ```
pub mod track_entries;

/// What:
///      `pub mod player_content;` the pure builder for the player's rail,
///  folder rows,
///  and deck text
///  (`src/player_content.rs`).
/// Why:
///       One builder derives every player surface from the same inputs,
///  so the screen updates in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as playerContent from "./player_content";
/// ```
pub mod player_content;

/// What:
///      `pub mod search_service;` the Search worker thread,
/// append path and refresh signal (`src/search_service.rs`).
/// Why:
///       D111 and D112 need queries answered off the window thread while a scan publishes new parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchService from "./search_service";
/// ```
pub mod search_service;

/// What:
///      `mod search_worker;` the query worker and shared state behind the Search service (`src/search_worker.rs`).
/// Why:
///       Keeps the query worker apart from the public handle.
mod search_worker;

/// What:
///      `mod search_stream;` the thread that appends streamed scan batches (`src/search_stream.rs`).
/// Why:
///       The engine thread only hands names over;
/// preparing and pushing them happen here.
mod search_stream;

/// What:
///      `pub mod search_feed;` feeding a whole library into the Search service (`src/search_feed.rs`).
/// Why:
///       A library that arrives as one list must reach the index in batches,
/// off the window thread.
pub mod search_feed;

/// Where a walk gets what each folder holds (`src/folders_read_ahead.rs`).
pub(crate) mod folders_read_ahead;
/// What:
///      `pub(crate) mod scan_stream;` the folder walk that reports tracks while it walks (`src/scan_stream.rs`).
/// Why:
///       D111:
/// Search must work while the library is still being scanned,
/// so the walk hands out batches as it goes.
pub(crate) mod scan_stream;

/// What:
///     `pub(crate) mod trash_folders;` which folders are a drive's trash (`src/trash_folders.rs`).
/// Why:
///     The walk,
///     the look at changed folders,
///     the watcher and the restore must agree that nothing there is a track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as trashFolders from './trash_folders';
/// ```
pub(crate) mod trash_folders;

/// What:
///      `pub(crate) mod folder_listing;` one folder's audio paths and listing metadata (`src/folder_listing.rs`).
/// Why:
///       The live scan and the restore walk share one directory listing so their clusters and locks agree.
pub(crate) mod folder_listing;

/// `pub(crate) mod drive_answer;` what the player makes of a drive's answer (`src/drive_answer.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as driveAnswer from './drive_answer';
/// ```
pub(crate) mod drive_answer;

/// The pictures in the icon file for macOS (`src/mac_icon_file_tests.rs`).
#[cfg(test)]
#[path = "mac_icon_file_tests.rs"]
mod mac_icon_file_tests;

/// Synthetic libraries for the scale tests (`src/scale_library_tests.rs`),
/// compiled for tests only.
#[cfg(test)]
#[path = "scale_library_tests.rs"]
mod scale_library_tests;

/// Search index scale tests (`src/search_scale_tests.rs`):
/// 1,000 to 1,000,000 tracks.
#[cfg(test)]
#[path = "search_scale_tests.rs"]
mod search_scale_tests;

/// Search service scale measurements (`src/search_service_scale_tests.rs`):
/// answers during and after a large generated feed,
/// and a folder change during that feed.
#[cfg(test)]
#[path = "search_service_scale_tests.rs"]
mod search_service_scale_tests;

/// What:
///      `pub mod search_page_model;` the search page's view model (`src/search_page_model.rs`).
/// Why:
///       One pure builder turns the query and results into the rows and states the page draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as searchPageModel from "./search_page_model";
/// ```
pub mod search_page_model;

/// What:
///      `pub mod keymap;` the keyboard shortcut map (`src/keymap.rs`).
/// Why:
///       Shortcuts are data,
///  so the platform-specific bindings stay in one tested module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as keymap from "./keymap";
/// ```
pub mod keymap;

/// What:
///      `pub mod keymap_platform;` the keyboard maps and the error for an unknown map name (`src/keymap_platform.rs`).
/// Why:
///       Split from `keymap` so that file keeps to the classifier;
/// `keymap` re-exports both types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type KeyboardPlatform = "windows-linux" | "mac";
/// ```
pub mod keymap_platform;

/// What:
///      `pub mod keymap_bindings;` the D106 binding table (`src/keymap_bindings.rs`).
/// Why:
///       One table of chords feeds the classifier,
///  the key hint badges,
///  the tooltips and the menu rows,
///  so they cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as keymapBindings from "./keymap_bindings";
/// ```
pub mod keymap_bindings;

/// What:
///      `pub mod double_shift;` the double tap of Shift detector (`src/double_shift.rs`).
/// Why:
///       Search opens on two quick taps of Shift (D106),
///  and the timing rule is pure logic with injected time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as doubleShift from "./double_shift";
/// ```
pub mod double_shift;

/// What:
///      `pub mod key_hints;` the key hint badge state and texts (`src/key_hints.rs`).
/// Why:
///       Badges appear after the modifiers of a shortcut have been held for 300 ms (D106),
///  and the timing and narrowing rules are pure logic with injected time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as keyHints from "./key_hints";
/// ```
pub mod key_hints;

/// What:
///      `pub mod list_focus;` the focus ring position inside the folder and track lists (`src/list_focus.rs`).
/// Why:
///       Arrow keys,
///  Home,
///  End,
///  the page keys and letters move the ring by pure rules that are unit-tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as listFocus from "./list_focus";
/// ```
pub mod list_focus;

/// What:
///      `pub mod first_run;` the first-run walkthrough state (`src/first_run.rs`).
/// Why:
///       The walkthrough's steps and their persistence are pure logic,
///  so they are unit-tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as firstRun from "./first_run";
/// ```
pub mod first_run;

/// What:
///      `pub mod system_trash_name;` what each system calls the trash (`src/system_trash_name.rs`).
/// Why:
///      The menu and the messages take the word from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as systemTrashName from "./system_trash_name";
/// ```
pub mod system_trash_name;

/// What:
///      `pub mod track_menu;` the per-track action menu model (`src/track_menu.rs`).
/// Why:
///       The menu's actions and their enabled states are decided here,
///  not in the UI code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as trackMenu from "./track_menu";
/// ```
pub mod track_menu;

/// What:
///      `pub mod feedback;` the transient feedback message queue (`src/feedback.rs`).
/// Why:
///       Messages expire by time,
///  and the queue's order and expiry rules are pure logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as feedback from "./feedback";
/// ```
pub mod feedback;

/// What:
/// `pub mod values_of_tracks;` one value for each track path in little memory.
/// Why:
/// the controller's facts and the window's measures are kept in it.
pub mod values_of_tracks;

/// What:
/// `pub mod track_measure;` the per-track length and true peak,
/// and their formatting.
/// Why:
/// the rows and the deck read these values through the template fields.
pub mod track_measure;

/// What:
/// `pub(crate) mod track_measure_page;` the in-place measure writer and the page lookup.
/// Why:
/// they live beside `track_measure`,
/// which re-exports them,
/// to keep that file short.
pub(crate) mod track_measure_page;

/// What:
/// `pub mod audio_file_facts;` opens one sound file for the shared facts package.
/// Why:
/// File details reads every tag and header fact through it while the drive stays counted open.
pub mod audio_file_facts;

/// What:
/// `pub mod duration_probe;` reads a file length from its container header.
/// Why:
/// rows show lengths before the slow true-peak measurement finishes.
pub mod duration_probe;

/// What:
/// `pub mod measure_peek;` reads each track's cached decision and header length without decoding.
/// Why:
/// the sweep reports lengths and cached peaks as soon as a queue loads.
pub mod measure_peek;

/// What:
/// `pub(crate) mod walk_order;` the folder walk's order as a comparison,
/// for binary search in the queue.
/// Why:
/// deciding whether a named path is listed must cost a few comparisons at a million tracks.
pub(crate) mod walk_order;

/// What:
///     `pub mod prepared_track_list;` adds the module in `prepared_track_list.rs` to this library.
/// Why:
///     a list is prepared on the thread that read it and taken by the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as preparedTrackList from './prepared_track_list';
/// ```
pub mod prepared_track_list;

/// What:
///     `pub(crate) mod walked;` adds the module in `walked.rs` to this library.
/// Why:
///     the walks over a list report to its counter,
///     which the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as walked from './walked';
/// ```
pub(crate) mod walked;

/// What:
/// `pub(crate) mod disk_view;` the questions the refresh planner asks the disk.
/// Why:
/// the planner is tested at a million tracks without a million files.
pub(crate) mod disk_view;

/// What:
/// `pub(crate) mod change_plan;` from named paths to queue edits.
/// Why:
/// a replaced file must cost lookups for that file only.
pub(crate) mod change_plan;

/// What:
/// `pub(crate) mod refresh_coalescer;` at most one refresh sweep runs,
/// with one merged follow-up.
/// Why:
/// overlapping sweeps would stat the same files twice.
pub(crate) mod refresh_coalescer;

/// What:
/// `pub mod controller_refresh;` the controller side of refreshing the library when the watcher reports changes.
/// Why:
/// the cost of a refresh follows what changed.
pub mod controller_refresh;

/// What:
/// `pub(crate) mod folder_question;` what is asked of the music folder's drive,
/// and the thread that asks.
/// Why:
/// the drive can take minutes to answer.
pub(crate) mod folder_question;

/// What:
/// `pub(crate) mod controller_folder_questions;` the controller's one question out at a time and its answers.
/// Why:
/// nothing that plays waits for the folder.
pub(crate) mod controller_folder_questions;

/// The controller methods for a press on a row while the folder is walked.
pub(crate) mod controller_press_during_the_walk;

/// The controller methods for a press on a shown row,
/// which names its song.
pub(crate) mod controller_press_on_a_shown_row;

/// `pub(crate) mod controller_rows_of_a_walk;` puts the songs a walk has found on the window's list.
pub(crate) mod controller_rows_of_a_walk;
/// The rows a walk that is still running has shown.
pub(crate) mod walked_rows;

/// The controller methods for a folder found under another path.
pub(crate) mod controller_following_the_folder;

/// The controller methods for a folder that has not answered or is not there.
pub(crate) mod controller_waiting_for_the_folder;

/// The controller method that saves a chosen folder at once inside a Flatpak.
pub(crate) mod controller_chosen_folder;

/// The controller methods for a visit:
/// what is opened from outside (D171).
pub(crate) mod controller_visit;

/// The controller methods for songs from different drives opened as one list (D171).
pub(crate) mod controller_opened_songs;

/// The asking threads of a list of opened songs:
/// what the drives answer and when.
pub(crate) mod controller_opened_songs_asking;

/// What the paths named from outside come to:
/// one folder and one song,
/// and whether an opening names a song the document portal lent.
pub mod named_paths;

/// What is remembered about the music folder's drive,
/// and the mark in the hidden folder.
pub(crate) mod drive_of_the_folder;

/// The look at a saved folder whose drive is remembered.
pub(crate) mod looking_for_the_saved_drive;

/// The controller methods for a folder that goes away while the player runs.
pub(crate) mod controller_folder_gone;

/// What the player does when the system refuses to watch the open folder.
pub(crate) mod controller_watch_refused;

/// The thread that looks that the open folder is still there.
pub(crate) mod folder_presence;

/// What:
/// `refresh_test_support`,
/// shared helpers of the refresh tests (test builds only).
/// Why:
/// the planner,
/// coalescer and controller tests share a disposable folder,
/// a random generator and an in-memory disk.
#[cfg(test)]
pub(crate) mod refresh_test_support;

/// What:
/// `refresh_scale_support`,
/// the million-track library of the refresh tests (test builds only).
/// Why:
/// the planner and the controller are measured at normal operation's largest size.
#[cfg(test)]
pub(crate) mod refresh_scale_support;

/// What:
/// `refresh_scale_tests`,
/// one refresh event at a million tracks (test builds only).
/// Why:
/// 1,000,000 tracks is normal operation,
/// so this test belongs to the normal suite.
#[cfg(test)]
#[path = "refresh_scale_tests.rs"]
mod refresh_scale_tests;

/// What:
/// `pub mod controller_reload;` loads the selected track again where it was when its file was replaced.
/// Why:
/// a replaced file that plays keeps its place,
/// peak and gain current without a toast.
pub mod controller_reload;

/// What:
/// `pub mod sweep_report;` the reports a background sweep sends to the engine.
/// Why:
/// the controller needs the generation of each report to drop stale ones.
pub mod sweep_report;

/// What:
/// `pub mod color_scheme;` the environment override of the window color scheme.
/// Why:
/// verification runs need a fixed light or dark window.
pub mod color_scheme;

/// What:
/// `pub mod system_text_scale;` reads the system's text size as one factor and tells of its changes
/// (`src/system_text_scale.rs`).
/// Why:
/// the `Sp` table is filled from this factor,
/// and a change while the player runs rebuilds it.
pub mod system_text_scale;

/// What:
/// `pub mod accent_override;` the environment override of the theme root color.
/// Why:
/// renders and verification runs need a deterministic accent.
pub mod accent_override;

/// What:
/// `pub mod controller_measures;` the controller side of the per-track measures.
/// Why:
/// sweep reports are filtered by queue generation there,
/// before they reach the window.
pub mod controller_measures;

/// What:
/// `pub mod controller_visible_track_lookup;` the controller's visible-row and startable-track cache lookups.
/// Why:
/// the audio thread never waits for the cache actor,
/// and a newer visible-row request replaces one that was not answered yet.
pub mod controller_visible_track_lookup;

/// What:
///      `pub mod scan_indicator;` the library scan progress indicator model (`src/scan_indicator.rs`).
/// Why:
///       The indicator's text and visibility follow the scan state,
///  which is pure logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as scanIndicator from "./scan_indicator";
/// ```
pub mod scan_indicator;

/// What:
/// `pub mod sweep_gate;` the pause gate of the background true-peak sweep (`src/sweep_gate.rs`).
/// Why:
/// the analysis indicator's Pause and Resume stop and restart the sweep workers through it (D107).
pub mod sweep_gate;

/// Lets go of the drive and goes on when it is back.
pub(crate) mod controller_drive_leaving;
/// Listens for the eject of the opened folder's drive.
pub(crate) mod drive_watch;
/// Counts the music files open on the drive and refuses more while it is being ejected.
pub(crate) mod files_on_the_drive;

/// What:
/// `pub mod what_is_heard_goes_first;` the sign that background reading steps aside for.
/// Why:
/// whatever opens,
/// seeks or fills the sound buffer raises it.
pub mod what_is_heard_goes_first;

/// What:
/// `pub mod analysis_notification_logic;` the pure rules of the analysis indicator.
/// Why:
/// what to show,
/// when to send it and when to open,
/// pause or close it need no bus,
/// so they are tested without one.
pub mod analysis_notification_logic;

/// What:
/// `pub(crate) mod analysis_notification_worker;` the notifier thread of the analysis indicator,
/// Linux only.
/// Why:
/// the thread body is the only part that talks to the bus,
/// and it needs a file of its own beside the handle.
pub(crate) mod analysis_notification_worker;

/// What:
/// `pub mod analysis_notification;` the analysis indicator's handle and its D-Bus thread (D107).
/// Why:
/// the system notification replaces the in-app banner;
/// off Linux the handle does nothing.
pub mod analysis_notification;

/// What:
/// `pub use ...::dbus_step_bound;` offers the time bound on every D-Bus step under this crate's own path,
/// Linux only.
/// Why:
/// the keyring,
/// the taskbar progress and the folder chooser bound their calls with the same step as the notifications.
#[cfg(target_os = "linux")]
pub use monochromatic_desktop_notification::linux::dbus_step_bound;

/// What:
/// `pub mod unplayable_notification_logic;` the wording and the told-before rule of the "cannot be played" report.
/// Why:
/// D122 sends that report to the desktop instead of drawing it in the window;
/// what it says and when it repeats need no bus,
/// so they are tested without one.
pub mod unplayable_notification_logic;

/// What:
/// `pub mod unplayable_notification;` the "cannot be played" notification's handle and its D-Bus thread (D122).
/// Why:
/// the report leaves the engine thread without waiting on the bus;
/// off Linux the handle does nothing.
pub mod unplayable_notification;

/// What:
/// `pub mod notification_permission;` watches whether the person lets the player notify them.
/// Why:
/// the Permissions page shows it on macOS and Windows (D152),
/// and the analysis indicator tries again after it changed.
pub mod notification_permission;

/// What:
/// `pub mod state_and_event_notification;` the notifications for what came about by itself (D148).
/// Why:
/// the window says what holds and what happened,
/// and this module alone decides what is shown;
/// off Linux the handle does nothing.
pub mod state_and_event_notification;

/// What:
/// `unplayable_notification_bus_support` is the notification crate's private session bus and recording service (test builds).
/// Why:
/// the notifiers' tests must never touch the user's session bus.
#[cfg(all(test, target_os = "linux"))]
pub(crate) use monochromatic_desktop_notification::linux::recording_server as unplayable_notification_bus_support;

/// What:
///      `pub mod settings_layout;` the Settings page's layout numbers (`src/settings_layout.rs`).
/// Why:
///       The pane widths and row geometry of D109 and D110 live once as pure functions,
///  and the window tests compare the real layout with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as settingsLayout from "./settings_layout";
/// ```
pub mod settings_layout;

/// What:
///      `pub mod row_activation;` the rule for a click,
/// Enter or Search result on a track (`src/row_activation.rs`).
/// Why:
///       Auto-play on select (D129) changes what that activation does,
/// and the window wiring asks one pure function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as rowActivation from "./row_activation";
/// ```
pub mod row_activation;

/// What:
/// `pub mod music_folder_cache;` finds the cache folder in a music library and
/// holds this running copy's writer number (`src/music_folder_cache.rs`).
/// Why:
/// the cache in the music folder needs one answer for where it lives and one
/// for which device number this running copy writes with.
pub mod music_folder_cache;

/// Registers the unit-test scratch root,
/// placed in the build directory instead of `/tmp`.
#[cfg(test)]
mod test_scratch;

/// What:
/// `mod test_fixture;` finds a committed fixture file under the package (`src/test_fixture.rs`).
/// Why:
/// the fixture tones are read from the package folder whatever the working directory of the test process is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testFixture from "./test_fixture";
/// ```
#[cfg(test)]
mod test_fixture;

/// What:
/// `mod folder_rights_and_links_for_tests;` holds what a test does to a real folder so that the system refuses it
/// or gives no answer about it (`src/folder_rights_and_links_for_tests.rs`).
/// Why:
/// the means differ on each system,
/// and tests in several files need them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as folderRightsAndLinksForTests from "./folder_rights_and_links_for_tests";
/// ```
#[cfg(test)]
mod folder_rights_and_links_for_tests;

/// What:
/// `mod pump_sound_for_tests;` feeds the sound loop in a test and waits for the thread that reads the songs
/// (`src/pump_sound_for_tests.rs`).
/// Why:
/// three test files drive the same loop,
/// and each has to wait in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pumpSoundForTests from "./pump_sound_for_tests";
/// ```
#[cfg(test)]
mod pump_sound_for_tests;

/// What:
/// `mod time_limits_for_tests;` holds the time a test took to a limit where a time means something
/// (`src/time_limits_for_tests.rs`).
/// Why:
/// several test files take times,
/// and none of them may fail because the machine was busy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as timeLimitsForTests from "./time_limits_for_tests";
/// ```
#[cfg(test)]
mod time_limits_for_tests;

/// What:
/// `mod wine_for_tests;` asks whether the test process runs under Wine (`src/wine_for_tests.rs`).
/// Why:
/// a few tests need a Windows answer Wine's Z:
/// drive does not give,
/// and they skip only under Wine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as wineForTests from "./wine_for_tests";
/// ```
#[cfg(test)]
mod wine_for_tests;

/// What:
/// `pub mod music_folder_library_service;` the worker thread and real-folder glue over the shared music-folder cache logic
/// (`src/music_folder_library_service.rs`).
/// Why:
/// the controller,
/// engine and window reach the library cache through one handle whose disk work runs on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as musicFolderLibraryService from "./music_folder_library_service";
/// ```
pub mod music_folder_library_service;

/// The controller methods for the music folder cache.
pub(crate) mod controller_music_folder;
/// Queue sweep start method kept beside the controller modules.
pub(crate) mod controller_queue_measurement;

/// The controller methods that write the last track and position.
pub(crate) mod controller_listening_state;
/// The controller methods that keep the place a song is to go on from until it stands there.
pub(crate) mod controller_place_to_reach;

/// Remembers the place of a chosen song that left for the trash,
/// for Undo (D209).
pub(crate) mod controller_undo_move_to_trash;

/// Sealed names of the selected track,
/// asked for early and taken when they come.
pub(crate) mod controller_sealed_selection;

/// What:
/// `pub mod folder_write_failure;` explains why a folder cannot be written (`src/folder_write_failure.rs`).
/// Why:
/// the desktop app needs the situation and the design's text after a real write fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderWriteFailure from "./folder_write_failure";
/// ```
pub mod folder_write_failure;

/// What:
/// `pub mod folder_write_notice;` turns a decided folder write failure into the notice view (`src/folder_write_notice.rs`).
/// Why:
/// the window and Settings share its title,
/// paragraph,
/// prominence and release-pinned help address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderWriteNotice from "./folder_write_notice";
/// ```
pub mod folder_write_notice;

/// What:
/// `pub mod folder_write_notification_logic;` holds the pure rules of the folder write system notification.
/// Why:
/// the title,
/// paragraph,
/// urgency and once-per-folder-and-situation rule need no bus,
/// so they are tested without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderWriteNotificationLogic from "./folder_write_notification_logic";
/// ```
pub mod folder_write_notification_logic;

/// What:
/// `pub mod folder_write_notification;` holds the folder write notification's handle,
/// worker and one posting function (D147).
/// Why:
/// the report leaves the app threads without waiting on the bus;
/// off Linux the handle does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folderWriteNotification from "./folder_write_notification";
/// ```
pub mod folder_write_notification;

/// What:
/// `pub mod windows_version_resource;` holds the numeric Windows file version rule (`src/windows_version_resource.rs`).
/// Why:
/// the build script and its tests share the suffix rule that keeps an alpha below its plain version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as windowsVersionResource from "./windows_version_resource";
/// ```
pub mod windows_version_resource;

/// Tests of how much of a file with moving pictures is held.
#[cfg(test)]
#[path = "picture_room_tests.rs"]
mod picture_room_tests;

/// What:
/// `pub mod text_scale;` holds the system text scale table (`src/text_scale.rs`).
/// Why:
/// the table that turns a base pixel size into the size the system asks for is a pure rule,
/// shared by the window's `Sp` global and the Rust width measurements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as textScale from "./text_scale";
/// ```
pub mod text_scale;

/// Tests of the system text scale table.
#[cfg(test)]
#[path = "text_scale_tests.rs"]
mod text_scale_tests;
