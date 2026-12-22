//! Running the AT Driver `interaction.userIntent` command.
//!
//! `pressKeys` checks that a hosted application has keyboard focus,
//! plans the WebDriver raw keys,
//! and injects them through the nested seat and Orca's keyboard monitor.

/// The compositor state holding the nested seat.
use crate::state::Compositor;
/// The root AT Driver value holding connections.
use super::AtDriver;
/// The response builders.
use super::answers_and_events::{
    empty_result,
    error_response,
    success_response,
};
/// The intent type and error codes.
use super::at_driver_commands::{
    ERROR_CANNOT_SIMULATE_KEYBOARD,
    ERROR_INVALID_ARGUMENT,
    ERROR_INVALID_OS_FOCUS_STATE,
    ERROR_UNKNOWN_USER_INTENT,
    UserIntent,
};
/// Queuing a response and an error for a connection.
use super::driver_connection_answers::{
    send_error_from_anyhow,
    send_text,
};
/// The screen-reader helper health check.
use super::screen_reader_health::check_driver_helpers;
/// WebDriver key planning and injection.
use super::webdriver_keys_to_key_events::{
    apply_key_sequence,
    plan_press_keys,
};

/// Runs one `interaction.userIntent` command.
///
/// What:
///      `fn run_user_intent(state, driver, connection, id, intent)`.
///  Unknown intents answer `unknown user intent`;
///  `pressKeys` checks focus,
///  plans the WebDriver keys,
///  and injects them through the nested seat.
/// Why:
///      A key press must not silently succeed without a focused hosted application.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runUserIntent(state, driver, connection, id, intent) { ... }
/// ```
pub(super) fn run_user_intent(
    state: &mut Compositor,
    driver: &mut AtDriver,
    connection: u64,
    id: u64,
    intent: &UserIntent,
) {
    if let Err(error) = check_driver_helpers(state) {
        send_error_from_anyhow(driver, connection, id, &error);
        return;
    }
    let keys = match intent {
        UserIntent::Unknown(name) => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_UNKNOWN_USER_INTENT,
                    &format!("interaction.userIntent does not support {name:?}"),
                ),
            );
            return;
        }
        UserIntent::PressKeys {
            keys,
        } => keys,
    };
    let has_keyboard = match state.seat.get_keyboard() {
        Some(_keyboard) => true,
        None => false,
    };
    if !has_keyboard {
        send_text(
            driver,
            connection,
            error_response(
                Some(id),
                ERROR_CANNOT_SIMULATE_KEYBOARD,
                "the nested seat has no keyboard to simulate keys on",
            ),
        );
        return;
    }
    let has_focus = match state.seat.get_keyboard() {
        Some(keyboard) => keyboard.current_focus().is_some(),
        None => false,
    };
    if !has_focus {
        send_text(
            driver,
            connection,
            error_response(
                Some(id),
                ERROR_INVALID_OS_FOCUS_STATE,
                "no hosted application has keyboard focus in this session",
            ),
        );
        return;
    }
    let sequence = match plan_press_keys(keys) {
        Ok(sequence) => sequence,
        Err(message) => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_INVALID_ARGUMENT,
                    &message,
                ),
            );
            return;
        }
    };
    match apply_key_sequence(state, &sequence) {
        Ok(()) => {
            send_text(driver, connection, success_response(id, empty_result()));
        }
        Err(error) => {
            send_text(
                driver,
                connection,
                error_response(
                    Some(id),
                    ERROR_CANNOT_SIMULATE_KEYBOARD,
                    &format!("{error:#}"),
                ),
            );
        }
    }
}
