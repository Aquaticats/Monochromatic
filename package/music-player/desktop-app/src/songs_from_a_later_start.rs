//! Every later start of the player goes to the player that already runs (D171,
//! D175).
//!
//! The first start that finds the application's name free takes it and serves later starts.
//! A later start with songs or a folder sends them to that holder and ends before it opens a window,
//! a cache or a sound output;
//! a later start without songs asks that holder to come forward and ends.
//! The running player receives the files or the empty activation as `Command::OpenNamedWithSavedSettings`,
//! whose engine reads the player's own saved auto-play setting and playback mode,
//! and brings its window forward or asks for attention.
//! It gives the name up as the first step of its quit.

/// Import the owned path type of a start's named songs.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     The start's named songs are read as an owned list before the window exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;
/// Import the shared owner of one value across threads.
/// What:
///     `Arc` counts the owners of one value across threads,
///     the sibling of the single-thread `Rc`.
/// Why:
///     The holder is kept by the main function and by the closure the engine quit calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// Import the crate that talks to the session bus and the Windows pipe.
/// What:
///     `monochromatic_opened_files` is the in-repo crate for the single-instance hand-over;
///     `HandedOver`,
/// `Holding` and `Alone` are what a start became,
///     `STEP_BOUND` bounds one step,
///     `hand_over_or_serve` is the one entry point.
/// Why:
///     The player has no bus or pipe code of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Started, STEP_BOUND, hand_over_or_serve } from 'monochromatic-opened-files';
/// ```
use monochromatic_opened_files::{
    Holder,
    Opened,
    STEP_BOUND,
    Started,
    hand_over_or_serve,
};

/// Import the clap parser trait on systems without the Windows color parser.
/// What:
///     `clap::Parser` is the trait whose `parse()` method reads the process arguments into `Cli`.
/// Why:
///     The non-Windows start calls `Cli::parse()` through this trait;
///     the Windows parser is a library function instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'some-cli-parser';
/// ```
#[cfg(not(windows))]
use clap::Parser;
/// Import the command-line arguments structure.
/// What:
///     `Cli` holds `--start-playing`,
///     `--licenses` and the named paths;
///     `Cli::parse()` reads the process arguments.
/// Why:
///     The start helper returns the parsed command line to `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cli } from 'music-player/cli';
/// ```
use music_player::cli::Cli;

/// Import the Windows COM drop-start helpers.
/// What:
///     `EmbeddingStart` is what a `-Embedding` start became;
///     `run_embedding_start` serves the drop class and waits for its first drop.
/// Why:
///     Windows starts a COM local server with `-Embedding`;
///     the player must hand its one dropped list on or become the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type EmbeddingStart, runEmbeddingStart } from 'monochromatic-opened-files';
/// ```
#[cfg(windows)]
use monochromatic_opened_files::{
    EmbeddingStart,
    run_embedding_start,
};
/// Import the Windows console color support record.
/// What:
///     `ConsoleColors` holds what stdout and stderr do with ANSI color sequences.
/// Why:
///     The Windows command-line parser uses it when the program is not an `-Embedding` server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConsoleColors } from 'music-player/console-color';
/// ```
#[cfg(windows)]
use music_player::console_color::ConsoleColors;

/// Import the engine command a visit becomes.
/// What:
///     `Command` is everything the engine can be asked;
///     its `OpenNamedWithSavedSettings` variant carries named songs and the start-playing flag.
/// Why:
///     A delivered open becomes `Command::OpenNamedWithSavedSettings` on the running player's engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'music-player/command';
/// ```
use music_player::command::Command;
/// Import the engine's off-thread sender type.
/// What:
///     `CommandSender` is the cloneable handle to the engine's command queue and worker thread.
/// Why:
///     The delivered opens go to the engine from the helper thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandSender } from 'music-player/engine';
/// ```
use music_player::engine::CommandSender;

/// Import the desktop window type.
/// What:
///     `AppWindow` is Slint's generated window handle;
///     the sibling `Window` is its platform window wrapper.
/// Why:
///     A weak handle to it lets the helper thread queue the bring-to-front on the UI thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from './app.slint';
/// ```
use crate::AppWindow;
/// Import Slint's weak window handle.
/// What:
///     `slint::Weak<AppWindow>` is a reference to the window that does not keep it alive.
/// Why:
///     The helper thread and the delegate method must bring the window forward on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Weak } from 'slint';
/// ```
use slint::Weak;

/// Import the application's name.
/// What:
///     `identity::app_id()` answers the application id of this run,
///     the desktop entry's name without `.desktop`.
/// Why:
///     The same name is requested on Linux's bus or Windows's pipe and called by a later start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appId } from 'music-player/identity';
/// ```
use music_player::identity;

/// What became of this start's ask at startup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AtStart =
///   | { kind: 'handedOver' }
///   | { kind: 'holding'; holder: Holder }
///   | { kind: 'alone' };
/// ```
pub(crate) enum AtStart {
    /// Another start holds the name and took the files or the request to come forward;
    /// this start ends with success before building anything.
    HandedOver,
    /// This start took the name and serves later starts;
    /// it goes on as the player.
    Holding(
        /// The name on the bus or pipe,
        /// shared with the quit,
        /// which gives it up first.
        Arc<Holder>,
    ),
    /// There is no bus or pipe,
    /// or the holder refused or did not answer;
    /// this start goes on as its own player and serves nobody.
    Alone,
}

/// What became of the whole startup before any window is built.
/// Why:
///     `main` ends at once when another player took this start or an `-Embedding` server waited in vain,
///     and otherwise receives the parsed command line and its holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Start =
///   | { kind: 'ended' }
///   | { kind: 'player'; cli: Cli; holder?: Holder; ownPathsAreGathered: boolean };
/// ```
pub(crate) enum Start {
    /// This start ends without a window.
    Ended,
    /// This start builds the player window.
    Player {
        /// The command line or the dropped list as this start's visit.
        cli: Cli,
        /// The holder this player serves later starts through,
        /// or `None` when it opens alone.
        holder: Option<Arc<Holder>>,
        /// Whether the holder already carries this start's paths in its delivery.
        own_paths_are_gathered: bool,
    },
}

/// What:
///     `ParsedStart` is the parsed command line and whether this start is a Windows `-Embedding` COM start.
/// Why:
///     `main` reads `--licenses` before any holder work as before;
///     a later call then finishes the holder or embedding decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedStart = { cli: Cli; embedding: boolean };
/// ```
pub(crate) struct ParsedStart {
    /// The parsed command line,
    /// with empty flags for an `-Embedding` start.
    pub(crate) cli: Cli,
    /// Whether Windows launched this process as a COM local server with `-Embedding`.
    embedding: bool,
}

/// What:
///     `parse_without_console_colors` parses the command line on non-Windows systems.
/// Why:
///     Linux and macOS have no Windows `-Embedding` start and no console color record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWithoutConsoleColors(): ParsedStart { return { cli: parseCli(), embedding: false }; }
/// ```
#[cfg(not(windows))]
pub(crate) fn parse_without_console_colors() -> ParsedStart {
    // What:     `cli` is the parsed command line.
    // Why:      Its paths and start-playing flag decide what this start opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cli = Cli.parse();
    // ```
    let cli: Cli = Cli::parse();
    // What:     Returns the parsed command line as an ordinary start.
    // Why:      Other systems never started as a COM embedding server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { cli, embedding: false };
    // ```
    return ParsedStart {
        cli,
        embedding: false,
    };
}

/// What:
///     `parse_with_console_colors` detects a Windows `-Embedding` COM start,
///     or parses the command line with the measured console colors.
///     `colors` is what stdout and stderr support.
/// Why:
///     Windows starts a local COM server with `-Embedding`;
///     every other Windows start reads the command line as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWithConsoleColors(colors: ConsoleColors): ParsedStart {
///   if (embeddingStartRequested()) return { cli: emptyCli(), embedding: true };
///   return { cli: parseWithColor(colors), embedding: false };
/// }
/// ```
#[cfg(windows)]
pub(crate) fn parse_with_console_colors(colors: ConsoleColors) -> ParsedStart {
    if embedding_start_requested() {
        // What:     `cli` is an empty command line for the COM start.
        // Why:      No license flag or path was on this command line;
        //           the drop supplies its paths later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cli = { startPlaying: false, licenses: false, paths: [] };
        // ```
        let cli: Cli = Cli {
            start_playing: false,
            licenses: false,
            paths: Vec::new(),
        };
        // What:     Returns the embedding marker.
        // Why:      `finish_start` then runs the COM drop server wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { cli, embedding: true };
        // ```
        return ParsedStart {
            cli,
            embedding: true,
        };
    }
    // What:     Collect this start's arguments once, without the program name.
    // Why:      A toast click address is a constant and nothing in it is used, so such a start opens no songs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(1);
    // ```
    let arguments: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    if let Some(cli) = toast_click_cli(&arguments) {
        return ParsedStart {
            cli,
            embedding: false,
        };
    }
    // What:     `cli` is the parsed command line with clap's color choice.
    // Why:      Command-line starts leave everything about them unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cli = parseWithColor(colors);
    // ```
    let cli: Cli =
        music_player::cli::parse_with_color(music_player::console_color::cli_color(colors));
    // What:     Returns the parsed command line as an ordinary start.
    // Why:      Only `-Embedding` takes the COM server path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { cli, embedding: false };
    // ```
    return ParsedStart {
        cli,
        embedding: false,
    };
}

/// What:
///     `finish_start` runs the `-Embedding` COM server wait or the holder decision for `parsed`.
///     `parsed` is the parsed command line and its embedding marker.
/// Why:
///     `main` finishes the start after checking `--licenses` as it did before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishStart(parsed: ParsedStart): Start {
///   return parsed.embedding ? startFromEmbedding() : startWithCli(parsed.cli);
/// }
/// ```
pub(crate) fn finish_start(parsed: ParsedStart) -> Start {
    if parsed.embedding {
        // What:     Runs the Windows `-Embedding` COM drop server.
        // Why:      The drop list decides whether this process ends or becomes the player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return startFromEmbedding();
        // ```
        #[cfg(windows)]
        {
            return start_from_embedding();
        }
        #[cfg(not(windows))]
        {
            return Start::Ended;
        }
    }
    // What:     Runs the shared holder decision for the command line.
    // Why:      A handed-over start ends; a holding or alone start builds its window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return startWithCli(parsed.cli);
    // ```
    return start_with_cli(parsed.cli);
}

/// What:
///     `toast_click_cli` answers an empty command line when any argument names the toast body click scheme,
///     whatever words follow it,
///     and `None` for every other start.
/// Why:
///     Any page or program can call a scheme:
///     the address is a constant and nothing in it is used,
///     so a start that names the scheme may do no more than bring the player to the front,
///     opening no songs and playing nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toastClickCli = (args: string[]): Cli | undefined =>
///   args.some(n => n.split(':')[0].toLowerCase() === 'monochromatic-music-player')
///     ? { startPlaying: false, licenses: false, paths: [] }
///     : undefined;
/// ```
#[cfg(windows)]
pub(crate) fn toast_click_cli(arguments: &[std::ffi::OsString]) -> Option<Cli> {
    let clicked = arguments.iter().any(|argument| {
        argument
            .to_str()
            .is_some_and(monochromatic_desktop_notification::windows::names_toast_body_scheme)
    });
    return clicked.then(|| Cli {
        start_playing: false,
        licenses: false,
        paths: Vec::new(),
    });
}

/// What:
///     `embedding_start_requested` reports whether the process arguments carry `-Embedding` or `/Embedding`.
/// Why:
///     COM local-server activation passes that switch;
///     it is detected before clap can reject it as an unknown flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function embeddingStartRequested(): boolean { return process.argv.slice(1).some(a => /^[-\/]embedding$/i.test(a)); }
/// ```
#[cfg(windows)]
fn embedding_start_requested() -> bool {
    // What:     `arguments` iterates the arguments after the program name.
    // Why:      The program path itself is never the switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(1);
    // ```
    let mut arguments = std::env::args_os().skip(1);
    // What:     `any` checks each argument for the COM switch, ignoring ASCII case.
    // Why:      Old COM servers accept both slash and dash forms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return args.some((arg) => isEmbeddingFlag(arg));
    // ```
    return arguments.any(|arg| {
        return match arg.to_str() {
            Some(text) => {
                text.eq_ignore_ascii_case("-Embedding") || text.eq_ignore_ascii_case("/Embedding")
            }
            None => false,
        };
    });
}

/// What:
///     `start_from_embedding` runs the `-Embedding` COM server wait and maps its outcome to a start.
/// Why:
///     The dropped list either hands over to a running player or becomes this player's visit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFromEmbedding(): Start { ... }
/// ```
#[cfg(windows)]
fn start_from_embedding() -> Start {
    // What:     `started` is the server wait's outcome.
    // Why:      It says whether anyone called, a holder took the list, or this process becomes the player.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = runEmbeddingStart(appId(), STEP_BOUND);
    // ```
    let started: EmbeddingStart = run_embedding_start(identity::app_id(), STEP_BOUND);
    return match started {
        EmbeddingStart::NobodyCame | EmbeddingStart::HandedOver => Start::Ended,
        EmbeddingStart::Player {
            holder,
            paths,
        } => {
            // What:     `queued` records whether the dropped list already waits in the holder's delivery.
            // Why:      When true `main` skips its own direct visit and lets delivery hand the list on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const queued = holder !== undefined;
            // ```
            let queued: bool = holder.is_some();
            // What:     `cli` carries the dropped paths as this start's visit.
            // Why:      `main` uses the same field to choose the visit instead of restoring a saved folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cli = { startPlaying: false, licenses: false, paths };
            // ```
            let cli: Cli = Cli {
                start_playing: false,
                licenses: false,
                paths,
            };
            // What:     Returns the player start with its holder when one was created.
            // Why:      `main` builds one window and delivers the dropped list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'player', cli, holder: maybe(holder), ownPathsAreGathered: queued };
            // ```
            Start::Player {
                cli,
                holder: holder.map(Arc::new),
                own_paths_are_gathered: queued,
            }
        }
    };
}

/// What:
///     `start_with_cli` asks for the application's name and maps the outcome to a start.
///     `cli` is this start's parsed command line or dropped visit.
/// Why:
///     Both a command-line start and a -Embedding start that became the player use the same holder decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWithCli(cli: Cli): Start { ... }
/// ```
fn start_with_cli(cli: Cli) -> Start {
    // What:     `holder` is the holder this start got or none when it opens alone.
    // Why:      A handed-over start ends before any window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let holder: Holder | undefined;
    // ```
    let holder: Option<Arc<Holder>> = match hand_over_at_start(&cli.paths, cli.start_playing) {
        AtStart::HandedOver => return Start::Ended,
        AtStart::Holding(holder) => {
            // What:     Registers the running player as its COM drop target class server.
            // Why:      Explorer's drop verb reaches the running player and hands it all selected files in one call.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holder.serveDropTarget();
            // ```
            #[cfg(windows)]
            holder.serve_drop_target();
            Some(holder)
        }
        AtStart::Alone => None,
    };
    // What:     `own_paths_are_gathered` is true when the Windows holder already queues this start's paths.
    // Why:      The first visited list combines them with later starts instead of visiting twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownPathsAreGathered = isWindows && holder !== undefined && cli.paths.length > 0;
    // ```
    let own_paths_are_gathered: bool = cfg!(windows) && holder.is_some() && !cli.paths.is_empty();
    // What:     Returns this start as the player.
    // Why:      `main` builds the window and wires the holder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'player', cli, holder, ownPathsAreGathered };
    // ```
    return Start::Player {
        cli,
        holder,
        own_paths_are_gathered,
    };
}

/// What:
///     `hand_over_at_start` asks for the application's name,
///     hands `paths` and `start_playing` to a running holder,
///     asks it to come forward when `paths` is empty,
///     or takes the name itself.
///     `&[PathBuf]` is a borrowed list of paths;
///     `bool` is whether `--start-playing` was given.
/// Why:
///     It is called once in `main` before any window,
///     cache or sound output exists;
///     `HandedOver` then ends the later start at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOverAtStart = (paths: string[], startPlaying: boolean): AtStart => {
///   const started = handOverOrServe(appId(), paths, startPlaying, STEP_BOUND);
///   switch (started.kind) { ... }
/// };
/// ```
pub(crate) fn hand_over_at_start(
    paths: &[PathBuf],
    start_playing: bool,
) -> AtStart {
    // What:     `match` maps the crate's three outcomes to this module's three outcomes.
    // Why:      The main function names only this module's vocabulary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = handOverOrServe(appId(), paths, startPlaying, STEP_BOUND);
    // ```
    return match hand_over_or_serve(identity::app_id(), paths, start_playing, STEP_BOUND) {
        Started::HandedOver => AtStart::HandedOver,
        Started::Holding(holder) => AtStart::Holding(Arc::new(holder)),
        Started::Alone => AtStart::Alone,
    };
}

/// What:
///     `deliver_opens_to` registers `sender` with `holder` for every open or activation a later start sends,
///     including those that arrived before the engine existed.
/// Why:
///     The running player takes the files as a visit,
///     whose settings the engine reads on its own thread,
///     so the callback reads no file when macOS calls it on the window's thread,
///     and brings its window forward for files and for an activation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deliverOpensTo = (holder: Holder, sender: CommandSender): void => {
///   holder.deliverTo((opened) => {
///     frontForALaterStart(app, opened.activationToken);
///     if (opened.paths.length === 0) return;
///     sender.send({ kind: 'openNamedWithSavedSettings', paths: opened.paths, startPlaying: opened.startPlaying });
///   });
/// };
/// ```
pub(crate) fn deliver_opens_to(
    holder: &Holder,
    sender: CommandSender,
    window: Weak<AppWindow>,
) {
    // What:     `holder.deliver_to(move |opened| ...)` stores the callback and calls it for each open.
    // Why:      The helper thread calls the callback later, after this function has returned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // holder.deliverTo((opened) => { ... });
    // ```
    holder.deliver_to(move |opened| {
        // What:     `let token = opened.activation_token.clone();` keeps the caller's token for the window's thread.
        // Why:      `visit_command` consumes the opened batch below,
        //           and bringing the window forward is queued on the UI thread with this copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const token = opened.activationToken;
        // ```
        let token: Option<String> = opened.activation_token.clone();
        // What:     `window.upgrade_in_event_loop(move |app| ...)` queues `front_for_a_later_start` on the window's thread.
        // Why:      The helper thread must not touch the window directly;
        //           a closed event loop simply ignores the queued call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const _ = window.upgradeInEventLoop((app) => { frontForALaterStart(app, token); });
        // ```
        // What:     `token_for_window` is a second owner of the same token for the queued callback.
        // Why:      The outer callback runs once per open, so it cannot hand its only token away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tokenForWindow = token;
        // ```
        let token_for_window: Option<String> = token.clone();
        let _ = window.upgrade_in_event_loop(move |app| {
            crate::ui_window_focus::front_for_a_later_start(app, token_for_window);
        });
        // What:     `if opened.paths.is_empty()` handles an `Activate` call from a start without files.
        // Why:      The window was already queued to come forward or ask for attention;
        //           there is no visit to send when no file was named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (opened.paths.length === 0) return;
        // ```
        if opened.paths.is_empty() {
            // What:     `tracing::debug!` records the activation and whether it carried a token.
            // Why:      The trial and a bug report can see which path brought the window forward.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.debug('the running player was asked to come forward', hasToken);
            // ```
            tracing::debug!(
                has_activation_token = opened.activation_token.is_some(),
                "the running player was asked to come forward"
            );
            // What:     `activation_command` returns `Command::Play` when the activation asked to play.
            // Why:      The running player goes on playing its paused deck and does nothing when playing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const command = activationCommand(opened);
            // if (command) sender.send(command);
            // ```
            if let Some(command) = activation_command(&opened) {
                sender.send(command);
            }
            return;
        }
        // What:     `opened.activation_token` is the caller's token, logged for diagnosis.
        // Why:      The log records whether a token reached the running player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasToken = opened.activationToken !== undefined;
        // ```
        tracing::debug!(
            has_activation_token = opened.activation_token.is_some(),
            files = opened.paths.len(),
            "the running player took songs from a later start"
        );
        // What:     `sender.send(visit_command(opened))` queues the visit on the engine thread and wakes it.
        // Why:      The engine reads the saved settings itself, so the window's thread reads no session file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sender.send(visitCommand(opened));
        // ```
        sender.send(visit_command(opened));
    });
}

/// What:
///     `listen_for_files_opened_in_finder` adds the macOS delegate method that receives
///     songs and folders a person opens in Finder,
///     after Slint has made its event loop and before it runs.
/// Why:
///     macOS sends `application:openURLs:` to the running app's delegate instead of starting a second program;
///     on Linux and Windows there is nothing to add and this does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listenForFilesOpenedInFinder = (): void => {
///   installMacosOpenHandler();
/// };
/// ```
pub(crate) fn listen_for_files_opened_in_finder() {
    // What:     `install_macos_open_handler()` asks for the method to be added.
    // Why:      The holder from `hand_over_or_serve` is already wired and shares the same delivery state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installMacosOpenHandler();
    // ```
    monochromatic_opened_files::install_macos_open_handler();
}

/// What:
///     `activation_command` gives the command an empty activation sends to the engine.
/// Why:
///     A later start with `--start-playing` and no songs asks the running player to go on playing its paused deck;
///     one without the flag does nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function activationCommand(opened: Opened): Command | undefined {
///   return opened.start_playing ? { kind: 'play' } : undefined;
/// }
/// ```
pub(crate) fn activation_command(opened: &Opened) -> Option<Command> {
    // What:     `if opened.start_playing` returns the Play button's command.
    // Why:      The controller plays a paused loaded track and does nothing when already playing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return opened.startPlaying ? { kind: 'play' } : undefined;
    // ```
    if opened.start_playing {
        // What:     `Some(Command::Play)` asks the engine for explicit play.
        // Why:      It is the same command the Play button sends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'play' };
        // ```
        return Some(Command::Play);
    }
    // What:     `None` leaves the deck alone.
    // Why:      An activation without --start-playing only brings the window forward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `visit_command` turns one received open into the player's named visit,
///     whose settings the engine reads from the running player's session.
/// Why:
///     The mapping is one place,
///     so a test checks the visit without a bus or pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const visitCommand = (opened: Opened): Command => ({
///   kind: 'openNamedWithSavedSettings',
///   paths: opened.paths,
///   startPlaying: opened.startPlaying,
/// });
/// ```
pub(crate) fn visit_command(opened: Opened) -> Command {
    // What:     `Command::OpenNamedWithSavedSettings` carries the paths and the start-playing flag.
    // Why:      The engine reads the running player's saved settings on its own thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: 'openNamedWithSavedSettings', paths: opened.paths, startPlaying: opened.startPlaying };
    // ```
    return Command::OpenNamedWithSavedSettings {
        paths: opened.paths,
        start_playing: opened.start_playing,
    };
}

/// Unit tests of the late-start hand-over,
/// in the sidecar file `songs_from_a_later_start_tests.rs`.
/// Role of the module:
/// songs a later start hands to the player that already runs (D171).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './songs_from_a_later_start_tests';
/// ```
#[cfg(test)]
#[path = "songs_from_a_later_start_tests.rs"]
mod tests;
