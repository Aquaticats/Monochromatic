//! Execution of each control command against the live compositor state.

/// What:
///      Grouped `use` of the subsystems the command dispatcher reaches.
/// Why:
///       Execute runs on the main thread where the GL context and seat live.
use crate::{
    child,
    dnd,
    encoder,
    input,
    protocol::{
        Command,
        Response,
    },
    recorder,
    screenshot,
    state::Compositor,
};

/// Execute a command against the live compositor state (runs on the main thread).
///
/// What:
///      `pub(super) fn execute(state: &mut Compositor, command: Command) -> Response`.
///           Dispatches each command variant to its subsystem and maps the outcome to a `Response`.
/// Why:
///       The single place command semantics live;
///  called from the channel source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function execute(state, command): Response { ... }
/// ```
pub fn execute(
    state: &mut Compositor,
    command: Command,
) -> Response {
    // What:     `match command { ... }`. One arm per command variant.
    // Why:      Route to screenshot, input, resize, or lifecycle handling.
    match command {
        Command::Ping => return Response::Ok,
        Command::Screenshot(path) => {
            // What:     `match screenshot::capture(state, &path) { Ok(()) => Response::Ok,
            //           Err(err) => Response::Err(format!("{err:#}")) }`. Capture and map the
            //           result. `{err:#}` formats the anyhow error with its full context chain.
            // Why:      Report a screenshot failure with its cause.
            match screenshot::capture(state, &path) {
                Ok(()) => return Response::Ok,
                Err(err) => return Response::Err(format!("{err:#}")),
            }
        }
        Command::Click {
            x,
            y,
            button,
            ..
        } => {
            // What:     `input::click(state, x, y, button);`. Inject the click. A double click or
            //           a click with modifiers never gets here: the timeline plans it.
            // Why:      Perform the requested click.
            input::click(state, x, y, button);
            return Response::Ok;
        }
        Command::Wheel {
            x,
            y,
            horizontal,
            vertical,
            ..
        } => match crate::input_wheel::wheel(state, x, y, horizontal, vertical) {
            Ok(()) => return Response::Ok,
            Err(error) => return Response::Err(format!("{error:#}")),
        },
        Command::Drag {
            ..
        }
        | Command::Scroll {
            ..
        } => return Response::Err("timed pointer commands run through the timeline".to_string()),
        Command::Key {
            name,
            action,
        } => {
            // What:     `parse_chord(&name)` resolves every key of the chord; the first unknown
            //           name fails the whole command before any key is pressed.
            // Why:      Only inject keys we can map to an evdev code.
            match crate::key_chord::parse_chord(&name) {
                Ok(chord) => match crate::input_key::apply(state, &chord, action) {
                    Ok(()) => return Response::Ok,
                    Err(error) => return Response::Err(format!("{error:#}")),
                },
                Err(message) => return Response::Err(message),
            }
        }
        Command::Type(text) => {
            // What:     `input_text::type_text(state, &text)`. Type the run of text, switching to
            //           spare Unicode keys for characters the layout lacks.
            // Why:      Perform the requested typing.
            match crate::input_text::type_text(state, &text) {
                Ok(()) => return Response::Ok,
                Err(error) => return Response::Err(format!("{error:#}")),
            }
        }
        Command::RepeatInfo(change) => return crate::control_session::repeat_info(state, change),
        Command::Focus => return crate::window_list::focus_response(state),
        Command::Windows => return crate::window_list::windows_response(state),
        Command::CloseWindow(index) => return crate::window_list::close_response(state, index),
        Command::Cursor => return crate::control_session::cursor(state),
        Command::Gpu => return crate::control_session::gpu(state),
        Command::Accessibility => return crate::a11y_tree::response(state),
        Command::Ime => return crate::control_ime::response(state),
        Command::Speech(_request) => {
            return Response::Err(
                "speech reads are queued through the control loop timer".to_string(),
            );
        }
        Command::Orca(orca_command) => return crate::control_orca::run(state, &orca_command),
        Command::Display => {
            return Response::OkWith(state.socket_name.to_string_lossy().into_owned());
        }
        Command::Resize {
            width,
            height,
        } => {
            // What:     `screen::resize(state, width, height)`. Apply the new logical size.
            // Why:      Change the nested screen size at once, keeping the output scale.
            return crate::screen::resize(state, width, height);
        }
        Command::Scale(scale) => {
            // What:     `screen::switch_scale(state, scale)`. Apply the new output scale.
            // Why:      Keep the logical size so the client sees a scale change, not a resize.
            return crate::screen::switch_scale(state, scale);
        }
        Command::DropFile {
            paths,
            x,
            y,
        } => {
            // What:     `match dnd::drop_file(state, &paths, x, y) { Ok(()) => Response::Ok,
            //           Err(err) => Response::Err(format!("{err:#}")) }`. Originate the
            //           compositor-side drag; map the outcome. `{err:#}` renders the anyhow
            //           context chain.
            // Why:      Report a drop-file setup failure (missing file, unmapped app) with its
            //           cause; the drop itself completes asynchronously on the release timer.
            match dnd::drop_file(state, &paths, x, y) {
                Ok(()) => return Response::Ok,
                Err(err) => return Response::Err(format!("{err:#}")),
            }
        }
        Command::Record {
            dir,
            fps,
            format,
        } => {
            // What:     `match encoder::Format::parse(&format) { Ok(fmt) => ..., Err(message)
            //           => Response::Err(message) }`. Validate the format name first.
            // Why:      Reject an unknown format before touching the recorder.
            match encoder::Format::parse(&format) {
                Ok(fmt) => {
                    // What:     `match recorder::start(state, dir, fps, fmt) { Ok(()) =>
                    //           Response::Ok, Err(err) => Response::Err(format!("{err:#}")) }`.
                    //           Start recording; map the outcome.
                    // Why:      Begin the capture, reporting any setup failure.
                    match recorder::start(state, dir, fps, fmt) {
                        Ok(()) => return Response::Ok,
                        Err(err) => return Response::Err(format!("{err:#}")),
                    }
                }
                Err(message) => return Response::Err(message),
            }
        }
        Command::RecordStop => {
            // What:     `match recorder::stop(state) { Some(stats) => Response::OkWith(...),
            //           None => Response::Err("not recording") }`. Stop and report the
            //           measured statistics as the response payload.
            // Why:      Make the achieved fps / drop count observable to the caller.
            match recorder::stop(state) {
                Some(stats) => {
                    return Response::OkWith(format!(
                        "captured={} dropped={} failures={} seconds={:.3} fps={:.1}",
                        stats.captured, stats.dropped, stats.failures, stats.seconds, stats.fps
                    ));
                }
                None => return Response::Err("not recording".to_string()),
            }
        }
        Command::ColorScheme(preference) => {
            // What:     `.as_ref()` turns the owned optional portal into an optional borrow,
            //           so the state keeps owning it.
            // Why:      Only the private portal started by `--color-scheme` is ever switched;
            //           without one the helper refuses instead of reaching another bus.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return switchColorScheme(state.appearancePortal, preference);
            // ```
            return crate::control_color_scheme::switch(
                state.appearance_portal.as_ref(),
                preference,
            );
        }
        Command::AccentColor(color) => {
            return crate::control_accent::switch(state.appearance_portal.as_ref(), color);
        }
        Command::Notification(verb) => {
            return crate::control_notification::run(state.notifications.as_ref(), &verb);
        }
        Command::Job(verb) => {
            return crate::control_job::run(state.notifications.as_ref(), &verb);
        }
        Command::Move {
            x,
            y,
        } => {
            // What:     `input_pointer::move_pointer(state, x, y)`. Moves the pointer with no
            //           button, mapping a failure to an `err` line.
            // Why:      Hover is the only effect; the hosted client sees enter and motion events.
            match crate::input_pointer::move_pointer(state, x, y) {
                Ok(()) => return Response::Ok,
                Err(err) => return Response::Err(format!("{err:#}")),
            }
        }
        Command::Button {
            action,
            button,
        } => {
            // What:     `input_pointer::button(state, action, button)`. Presses or releases at
            //           the current pointer position; a repeated state answers `err`.
            // Why:      Lets a test hold a press across a pause and a movement.
            match crate::input_pointer::button(state, action, button) {
                Ok(()) => return Response::Ok,
                Err(err) => return Response::Err(format!("{err:#}")),
            }
        }
        Command::Title => return crate::control_window::title_response(state),
        Command::AppId => return crate::control_window::app_id_response(state),
        Command::Launcher => {
            // What:     `control_launcher::latest(state.launcher.as_ref(), state.start_time)`.
            //           Reads the newest update from the listener, or refuses without a bus.
            // Why:      The start time is the clock every update is stamped with.
            return crate::control_launcher::latest(state.launcher.as_ref(), state.start_time);
        }
        Command::LauncherLog {
            count,
        } => {
            return crate::control_launcher::log(state.launcher.as_ref(), count);
        }
        Command::LauncherClear => {
            return crate::control_launcher::clear(state.launcher.as_ref());
        }
        Command::Quit => {
            // Ask hosted client to close before tearing down its Wayland connection.
            child::request_hosted_client_shutdown(state);
            return Response::Ok;
        }
    }
}
