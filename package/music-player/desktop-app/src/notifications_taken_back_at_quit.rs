//! Taking back what Windows still shows of the player's notifications when the player ends

/// What:
///     `fn take_the_standing_notifications_back()` asks Windows to remove every notification of this app
///     and logs how long that took.
///     `match` picks the branch of what the call came to:
///     `Ok(())` is done,
///     `Err(error)` carries what went wrong.
/// Why:
///     Windows keeps a notification in its list after the app that sent it has ended,
///     and a click on it there would find no player.
///     A failure is only logged:
///     the player is ending,
///     and nothing it does could wait for this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheStandingNotificationsBack(): void {
///   const started = performance.now();
///   try { clearHistory(WINDOWS_APP_USER_MODEL_ID); log.info(...); }
///   catch (error) { log.warn(...); }
/// }
/// ```
pub(super) fn take_the_standing_notifications_back() {
    let started = std::time::Instant::now();
    match monochromatic_desktop_notification::windows::clear_history(
        music_player::identity::WINDOWS_APP_USER_MODEL_ID,
    ) {
        Ok(()) => tracing::info!(
            elapsed_ms = started.elapsed().as_millis() as u64,
            "standing notifications were taken back at quit"
        ),
        Err(error) => tracing::warn!(
            error = %error,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "standing notifications could not be taken back at quit"
        ),
    }
}
