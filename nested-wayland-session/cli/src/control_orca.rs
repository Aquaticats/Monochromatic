//! Answers the `orca` control command by calling the session's Orca over D-Bus.

/// Imports the wire response and the parsed Orca command.
use crate::protocol::{
    OrcaCommand,
    Response,
};
/// Imports the compositor state holding the running screen reader.
use crate::state::Compositor;

/// Runs one parsed Orca command against the session's Orca.
///
/// What:
///      `pub fn run(state: &mut Compositor, command: &OrcaCommand) -> Response`.
///  Refuses without a screen reader,
///  then asks the running screen reader to check Orca's readiness,
///  helpers,
///  and D-Bus response.
/// Why:
///       The control command must never report success when it could not reach Orca.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOrca(state: Compositor, command: OrcaCommand): Response {
///   const reader = state.screenReader;
///   if (!reader) return err("no screen reader (start with --screen-reader orca)");
///   try {
///     const payload = reader.callOrcaCommand(command);
///     return payload ? ok(payload) : ok();
///   } catch (error) {
///     return err(String(error));
///   }
/// }
/// ```
pub fn run(
    state: &mut Compositor,
    command: &OrcaCommand,
) -> Response {
    let Some(reader) = state.screen_reader.as_mut() else {
        return Response::Err(crate::control_speech::no_screen_reader_message().to_string());
    };
    match reader.call_orca_command(command) {
        Ok(payload) => {
            if payload.is_empty() {
                return Response::Ok;
            }
            return Response::OkWith(payload);
        }
        Err(error) => return Response::Err(format!("{error:#}")),
    }
}
