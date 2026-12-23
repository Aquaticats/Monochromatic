//! What:
//!     Every word the pop-up window,
//!     its choice lists and its standard-error lines show.
//! Why:
//!     Rule core is the one place that writes a person's words,
//!     so the window paints text from here and tests compare it with the accepted testdata.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function allowLabel(): string;
//! export function blockLabel(remaining: number | undefined): string;
//! export function durationLabel(period: PopUpDuration): string;
//! ```

/// What:
///     `enum PopUpDuration` names the eight answer lifetimes the time list offers.
/// Why:
///     The pop-up's JSON enum and this label map share one list of periods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopUpDuration = '30-seconds' | '5-minutes' | '15-minutes' | '30-minutes' | '1-hour' | '12-hours' | 'until-restart' | 'forever';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopUpDuration {
    /// What:
    ///     `PopUpDuration::Seconds30` is the thirty-second lifetime.
    /// Why:
    ///     The time list offers it first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '30-seconds'
    /// ```
    Seconds30,
    /// What:
    ///     `PopUpDuration::Minutes5` is the five-minute lifetime.
    /// Why:
    ///     The time list offers it second.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '5-minutes'
    /// ```
    Minutes5,
    /// What:
    ///     `PopUpDuration::Minutes15` is the fifteen-minute lifetime.
    /// Why:
    ///     The time list offers it third.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '15-minutes'
    /// ```
    Minutes15,
    /// What:
    ///     `PopUpDuration::Minutes30` is the thirty-minute lifetime.
    /// Why:
    ///     The time list offers it fourth.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '30-minutes'
    /// ```
    Minutes30,
    /// What:
    ///     `PopUpDuration::Hour1` is the one-hour lifetime.
    /// Why:
    ///     The time list offers it fifth.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '1-hour'
    /// ```
    Hour1,
    /// What:
    ///     `PopUpDuration::Hours12` is the twelve-hour lifetime.
    /// Why:
    ///     The time list offers it sixth.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // '12-hours'
    /// ```
    Hours12,
    /// What:
    ///     `PopUpDuration::UntilRestart` is the lifetime until the PC restarts.
    /// Why:
    ///     The time list starts on this owner-chosen entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'until-restart'
    /// ```
    UntilRestart,
    /// What:
    ///     `PopUpDuration::Forever` is the lifetime that never ends by itself.
    /// Why:
    ///     The time list offers it last.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // 'forever'
    /// ```
    Forever,
}

/// What:
///     `fn allow_label() -> &'static str` returns the Allow action button's words.
/// Why:
///     The button label comes from one place instead of the markup holding a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowLabel(): string { return 'Allow'; }
/// ```
pub fn allow_label() -> &'static str {
    // What: Return the fixed Allow button word.
    // Why: The window and its tests compare this one owner-chosen label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'Allow';
    // ```
    return "Allow";
}

/// What:
///     `fn block_label(remaining_seconds) -> String` builds the Block button's label,
///     with the countdown number only while the countdown runs.
/// Why:
///     The button shows `Block (30)` while counting and plain `Block` once a choice stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockLabel(remainingSeconds: number | undefined): string
/// ```
pub fn block_label(remaining_seconds: Option<u32>) -> String {
    // What: Read the remaining seconds, or `None` for a stopped countdown.
    // Why: A stopped countdown shows no frozen number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remaining = remainingSeconds;
    // ```
    let remaining = match remaining_seconds {
        // What: Use the running countdown's remaining seconds.
        // Why: The button number decreases each tick.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Some(value) => value
        // ```
        Some(value) => value,
        // What: Return the plain stopped-countdown label.
        // Why: Opening a choice stopped the timer for good.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // None => return 'Block';
        // ```
        None => return "Block".to_string(),
    };
    // What: Format the label with the remaining count.
    // Why: The shown text starts as Block (30) and counts down.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Block (${remaining})`;
    // ```
    return format!("Block ({remaining})");
}

/// What:
///     `fn duration_label(period: PopUpDuration) -> &'static str` returns one time-list word.
/// Why:
///     The time button and every time-list row share the owner's exact wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function durationLabel(period: PopUpDuration): string
/// ```
pub fn duration_label(period: PopUpDuration) -> &'static str {
    // What: Match the period and return its accepted words.
    // Why: Every row reads this one label without allocating.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (period) { ... }
    // ```
    let text = match period {
        // What: Return the thirty-second label.
        // Why: The first time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case '30-seconds': return '30 seconds';
        // ```
        PopUpDuration::Seconds30 => "30 seconds",
        // What: Return the five-minute label.
        // Why: The second time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case '5-minutes': return '5 minutes';
        // ```
        PopUpDuration::Minutes5 => "5 minutes",
        // What: Return the fifteen-minute label.
        // Why: The third time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case '15-minutes': return '15 minutes';
        // ```
        PopUpDuration::Minutes15 => "15 minutes",
        // What: Return the thirty-minute label.
        // Why: The fourth time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case '30-minutes': return '30 minutes';
        // ```
        PopUpDuration::Minutes30 => "30 minutes",
        // What: Return the one-hour label.
        // Why: The fifth time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case '1-hour': return '1 hour';
        // ```
        PopUpDuration::Hour1 => "1 hour",
        // What: Return the twelve-hour label.
        // Why: The sixth time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case '12-hours': return '12 hours';
        // ```
        PopUpDuration::Hours12 => "12 hours",
        // What: Return the until-restart label.
        // Why: The default time button and row use the owner's full wording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'until-restart': return 'until the PC restarts';
        // ```
        PopUpDuration::UntilRestart => "until the PC restarts",
        // What: Return the forever label.
        // Why: The last time-list row uses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'forever': return 'forever';
        // ```
        PopUpDuration::Forever => "forever",
    };
    // What: Return the chosen label text.
    // Why: The caller paints it directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text;
}

/// What:
///     `fn scope_program_label() -> &'static str` returns the whole-program scope words.
/// Why:
///     The starting scope button and its first row use this wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeProgramLabel(): string { return 'this program'; }
/// ```
pub fn scope_program_label() -> &'static str {
    // What: Return the fixed whole-program label.
    // Why: The default scope row and button share it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'this program';
    // ```
    return "this program";
}

/// What:
///     `fn scope_port_label(port, udp) -> String` returns the port scope words.
/// Why:
///     The port scope names the port and UDP only where the protocol changes the rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopePortLabel(port: number, udp: boolean): string
/// ```
pub fn scope_port_label(
    port: u16,
    udp: bool,
) -> String {
    // What: Add UDP to the label when the question used UDP.
    // Why: TCP needs no protocol words in the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (udp) return `this program, only UDP port ${port}`;
    // ```
    if udp {
        // What: Return the UDP port wording.
        // Why: The person sees which protocol the port rule uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `this program, only UDP port ${port}`;
        // ```
        return format!("this program, only UDP port {port}");
    }
    // What: Return the plain TCP port wording.
    // Why: TCP is the common case and needs no extra words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `this program, only port ${port}`;
    // ```
    return format!("this program, only port {port}");
}

/// What:
///     `fn scope_address_label(address) -> String` returns the address scope words.
/// Why:
///     The address scope names the remote address the answer covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scopeAddressLabel(address: string): string
/// ```
pub fn scope_address_label(address: &str) -> String {
    // What: Put the address after the shared scope prefix.
    // Why: The row and button show which address the answer covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `this program, only ${address}`;
    // ```
    return format!("this program, only {address}");
}

/// What:
///     `fn message_sentence(address, port, udp) -> String` builds the sentence under the program name.
/// Why:
///     The person must see the address and port that was refused,
///     and UDP where naming it helps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageSentence(address: string, port: number, udp: boolean): string
/// ```
pub fn message_sentence(
    address: &str,
    port: u16,
    udp: bool,
) -> String {
    // What: Add UDP to the sentence when the question used UDP.
    // Why: UDP changes the firewall rule and is worth saying.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (udp) return `was stopped from reaching ${address}, port ${port} (UDP).`;
    // ```
    if udp {
        // What: Return the UDP sentence.
        // Why: The sentence names both the protocol and the target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `was stopped from reaching ${address}, port ${port} (UDP).`;
        // ```
        return format!("was stopped from reaching {address}, port {port} (UDP).");
    }
    // What: Return the plain TCP sentence.
    // Why: Saying TCP adds no needed detail for the usual case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `was stopped from reaching ${address}, port ${port}.`;
    // ```
    return format!("was stopped from reaching {address}, port {port}.");
}

/// What:
///     `fn signer_sentence(cleaned_signer) -> String` builds the signature line.
/// Why:
///     The owner fixed both wordings,
///     and an empty cleaned signer means the unsigned line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signerSentence(cleanedSigner: string): string
/// ```
pub fn signer_sentence(cleaned_signer: &str) -> String {
    // What: Check whether the cleaned signer has any visible text.
    // Why: A blank signer is the same situation as no signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cleanedSigner.length === 0) return 'Not signed.';
    // ```
    if cleaned_signer.is_empty() {
        // What: Return the fixed unsigned line.
        // Why: The owner named these exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'Not signed.';
        // ```
        return "Not signed.".to_string();
    }
    // What: Format the signed sentence naming the signer and its updates.
    // Why: The answer also covers updates signed by the same company.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Signed by ${cleanedSigner}. Your answer also covers its updates.`;
    // ```
    return format!("Signed by {cleaned_signer}. Your answer also covers its updates.");
}

/// What:
///     `fn path_middle_marker() -> &'static str` returns the marker placed inside a shortened path.
/// Why:
///     A long path keeps both ends and one accepted middle marker between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathMiddleMarker(): string { return '...'; }
/// ```
pub fn path_middle_marker() -> &'static str {
    // What: Return the three-dot marker.
    // Why: The shortened path shows it where folders were omitted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '...';
    // ```
    return "...";
}

/// What:
///     `fn empty_question_message() -> &'static str` returns the blank-input refusal.
/// Why:
///     The parser refuses an empty line with this exact sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyQuestionMessage(): string { return 'question is empty'; }
/// ```
pub fn empty_question_message() -> &'static str {
    // What: Return the empty-question sentence.
    // Why: The parser and its tests share one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'question is empty';
    // ```
    return "question is empty";
}

/// What:
///     `fn invalid_question_message(detail) -> String` wraps a JSON parse failure.
/// Why:
///     The refusal says the question JSON was wrong and keeps the detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalidQuestionMessage(detail: string): string
/// ```
pub fn invalid_question_message(detail: &str) -> String {
    // What: Prefix the parser detail with the failed field kind.
    // Why: The service log names what was refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `invalid question JSON: ${detail}`;
    // ```
    return format!("invalid question JSON: {detail}");
}

/// What:
///     `fn empty_name_message() -> &'static str` returns the missing-name refusal.
/// Why:
///     A blank heading would hide the program's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyNameMessage(): string { return 'name is empty'; }
/// ```
pub fn empty_name_message() -> &'static str {
    // What: Return the missing-name sentence.
    // Why: The parser and its tests share one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'name is empty';
    // ```
    return "name is empty";
}

/// What:
///     `fn empty_path_message() -> &'static str` returns the missing-path refusal.
/// Why:
///     The person needs the whole path before answering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyPathMessage(): string { return 'path is empty'; }
/// ```
pub fn empty_path_message() -> &'static str {
    // What: Return the missing-path sentence.
    // Why: The parser and its tests share one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'path is empty';
    // ```
    return "path is empty";
}

/// What:
///     `fn invalid_connection_message() -> &'static str` returns the invalid-target refusal.
/// Why:
///     A zero port or empty address cannot make a firewall rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalidConnectionMessage(): string { return 'connection port or address is invalid'; }
/// ```
pub fn invalid_connection_message() -> &'static str {
    // What: Return the invalid-connection sentence.
    // Why: The parser and its tests share one text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'connection port or address is invalid';
    // ```
    return "connection port or address is invalid";
}

/// What:
///     `fn standard_input_read_error(detail) -> String` wraps a failed standard-input read.
/// Why:
///     A closed or broken standard input cannot supply a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standardInputReadError(detail: string): string
/// ```
pub fn standard_input_read_error(detail: &str) -> String {
    // What: Prefix the read failure with the input it was reading.
    // Why: The service log says which read failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot read standard input: ${detail}`;
    // ```
    return format!("cannot read standard input: {detail}");
}

/// What:
///     `fn windows_only_message() -> &'static str` returns the non-Windows refusal.
/// Why:
///     A caller on Linux learns that no window can be shown there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsOnlyMessage(): string { return 'the pop-up window only runs on Windows'; }
/// ```
pub fn windows_only_message() -> &'static str {
    // What: Return the Windows-only sentence.
    // Why: A non-Windows run prints it to standard error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the pop-up window only runs on Windows';
    // ```
    return "the pop-up window only runs on Windows";
}

/// What:
///     `fn slint_backend_start_error(detail) -> String` wraps a backend start failure.
/// Why:
///     Without a backend no window can open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slintBackendStartError(detail: string): string
/// ```
pub fn slint_backend_start_error(detail: &str) -> String {
    // What: Prefix the platform failure with the backend start step.
    // Why: The caller reports why the Slint backend did not start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot start the Slint backend: ${detail}`;
    // ```
    return format!("cannot start the Slint backend: {detail}");
}

/// What:
///     `fn pop_up_create_error(detail) -> String` wraps a component creation failure.
/// Why:
///     No window means no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function popUpCreateError(detail: string): string
/// ```
pub fn pop_up_create_error(detail: &str) -> String {
    // What: Prefix the platform failure with the creation step.
    // Why: The service log needs the platform reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot create the pop-up: ${detail}`;
    // ```
    return format!("cannot create the pop-up: {detail}");
}

/// What:
///     `fn pop_up_show_error(detail) -> String` wraps a show failure.
/// Why:
///     A window that never showed must return an error instead of a countdown answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function popUpShowError(detail: string): string
/// ```
pub fn pop_up_show_error(detail: &str) -> String {
    // What: Prefix the platform failure with the show step.
    // Why: The caller exits without an answer line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot show the pop-up: ${detail}`;
    // ```
    return format!("cannot show the pop-up: {detail}");
}

/// What:
///     `fn event_loop_failed(detail) -> String` wraps an event-loop failure.
/// Why:
///     A broken event loop cannot produce an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventLoopFailed(detail: string): string
/// ```
pub fn event_loop_failed(detail: &str) -> String {
    // What: Prefix the platform failure with the event loop.
    // Why: The caller reports why the loop stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the event loop failed: ${detail}`;
    // ```
    return format!("the event loop failed: {detail}");
}

/// What:
///     `fn window_closed_without_answer() -> &'static str` returns the missing-answer failure.
/// Why:
///     Closing without a recorded answer must not print a guessed answer line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowClosedWithoutAnswer(): string { return 'the window closed without an answer'; }
/// ```
pub fn window_closed_without_answer() -> &'static str {
    // What: Return the closed-without-answer sentence.
    // Why: The caller reports this window failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the window closed without an answer';
    // ```
    return "the window closed without an answer";
}

/// What:
///     `fn pop_up_window_missing() -> &'static str` returns the never-shown failure.
/// Why:
///     A window that never appeared must not end as a countdown answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function popUpWindowMissing(): string { return 'the pop-up window did not appear'; }
/// ```
pub fn pop_up_window_missing() -> &'static str {
    // What: Return the window-missing sentence.
    // Why: The start-up failure reports it after the retry limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'the pop-up window did not appear';
    // ```
    return "the pop-up window did not appear";
}

/// What:
///     `fn event_loop_stop_error(detail) -> String` wraps a failed quit request.
/// Why:
///     A failure to stop the event loop belongs in the service log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventLoopStopError(detail: string): string
/// ```
pub fn event_loop_stop_error(detail: &str) -> String {
    // What: Prefix the failure with the stop-event-loop step.
    // Why: The log sentence names what failed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot stop the event loop: ${detail}`;
    // ```
    return format!("cannot stop the event loop: {detail}");
}

/// What:
///     `fn choice_list_show_failed() -> &'static str` returns the bare list-show failure.
/// Why:
///     Showing a list may fail without a platform detail to quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceListShowFailed(): string { return 'cannot show the choice list'; }
/// ```
pub fn choice_list_show_failed() -> &'static str {
    // What: Return the bare list-show failure sentence.
    // Why: The window still works from its buttons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'cannot show the choice list';
    // ```
    return "cannot show the choice list";
}

/// What:
///     `fn choice_list_show_error(detail) -> String` wraps a list show failure with detail.
/// Why:
///     A failed list show leaves the question answerable by its buttons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceListShowError(detail: string): string
/// ```
pub fn choice_list_show_error(detail: &str) -> String {
    // What: Prefix the platform failure with the list show step.
    // Why: The service log records the detail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot show the choice list: ${detail}`;
    // ```
    return format!("cannot show the choice list: {detail}");
}

/// What:
///     `fn choice_list_hide_error(detail) -> String` wraps a list hide failure.
/// Why:
///     A failed hide is logged while the question still ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceListHideError(detail: string): string
/// ```
pub fn choice_list_hide_error(detail: &str) -> String {
    // What: Prefix the platform failure with the list hide step.
    // Why: The log records why the list stayed visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot hide the choice list: ${detail}`;
    // ```
    return format!("cannot hide the choice list: {detail}");
}

/// What:
///     `fn choice_list_create_error(detail) -> String` wraps a list component creation failure.
/// Why:
///     A list that cannot be created leaves the question answerable by its buttons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceListCreateError(detail: string): string
/// ```
pub fn choice_list_create_error(detail: &str) -> String {
    // What: Prefix the platform failure with the list create step.
    // Why: The log records why no list component exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot create the choice list: ${detail}`;
    // ```
    return format!("cannot create the choice list: {detail}");
}

/// What:
///     `fn choice_list_style_failed() -> &'static str` returns the unstyled-list warning.
/// Why:
///     A list shown without its style still lets the person pick a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function choiceListStyleFailed(): string { return 'cannot style the choice list'; }
/// ```
pub fn choice_list_style_failed() -> &'static str {
    // What: Return the list-style failure sentence.
    // Why: The final placement retry reports it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 'cannot style the choice list';
    // ```
    return "cannot style the choice list";
}

/// What:
///     `fn answer_serialization_error(detail) -> String` wraps a failed answer JSON write.
/// Why:
///     A serialization failure must report a sentence instead of panicking the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerSerializationError(detail: string): string
/// ```
pub fn answer_serialization_error(detail: &str) -> String {
    // What: Prefix the serializer detail with the answer write step.
    // Why: The service log names what could not be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `cannot write the answer: ${detail}`;
    // ```
    return format!("cannot write the answer: {detail}");
}

/// What:
///     `fn stderr_line(detail) -> String` prefixes a diagnostic for standard error.
/// Why:
///     Every line the pop-up prints begins with its program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stderrLine(detail: string): string
/// ```
pub fn stderr_line(detail: &str) -> String {
    // What: Prefix the diagnostic with the pop-up program name.
    // Why: The service log identifies which program wrote the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `wfwc-popup: ${detail}`;
    // ```
    return format!("wfwc-popup: {detail}");
}

/// What:
///     `mod tests;` pulls in the sidecar tests for pop-up text.
/// Why:
///     The repository keeps unit tests in `*_tests.rs` records beside the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './pop_up_text.test';
/// ```
#[cfg(test)]
#[path = "pop_up_text_tests.rs"]
mod tests;
