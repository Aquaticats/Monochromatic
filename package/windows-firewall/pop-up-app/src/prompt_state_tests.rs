//! What:
//!     Tests for the pop-up state machine:
//!     defaults,
//!     countdown,
//!     choices,
//!     clicks and every answer path.
//! Why:
//!     This logic runs without a window on Linux,
//!     so the rules the owner fixed must be proven here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('prompt state', () => { ... });
//! ```

/// Import the state machine under test.
/// What:
///     `crate::prompt_state` holds `PromptState`,
/// the scope kinds,
/// list kinds and the countdown constant from this crate.
/// Why:
///     Tests drive every transition through the public methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListKind, PromptState, ScopeChoice, COUNTDOWN_SECONDS } from './prompt_state';
/// ```
use crate::prompt_state::{
    COUNTDOWN_SECONDS,
    ListKind,
    PromptState,
    ScopeChoice,
};

/// Import the question types used to build fixtures.
/// What:
///     `crate::question` holds `Question` and `Connection`.
/// Why:
///     Each test starts from a realistic outgoing question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Connection, Question } from './question';
/// ```
use crate::question::{
    Connection,
    Protocol,
    Question,
    parse_line,
};

/// Import the answer types compared in results.
/// What:
///     `crate::answer` holds `Answer`,
/// `AnsweredBy`,
/// `Decision`,
/// `DurationOption` and `Scope`.
/// Why:
///     Tests assert exact answer values after clicks,
/// ticks and closing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer, AnsweredBy, Decision, DurationOption, Scope } from './answer';
/// ```
use crate::answer::{
    Answer,
    AnsweredBy,
    Decision,
    DurationOption,
    Scope,
};

/// Import the click classification the answers depend on.
/// What:
///     `crate::input_source::ClickSource` distinguishes hardware clicks from others.
/// Why:
///     The hardware-only person rule is central to these tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClickSource } from './input_source';
/// ```
use crate::input_source::{
    ClickSource,
    InputDevice,
};

/// What:
///     `fn outgoing_question` builds a fixed outgoing TCP question.
/// Why:
///     Most tests share one realistic outgoing fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outgoingQuestion(): Question
/// ```
fn outgoing_question() -> Question {
    // What: Return a question with a signer, protocol, port and address.
    // Why: Every outgoing question offers all three scopes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name: 'cargo.exe', path: 'C:\\cargo.exe', signer: 'Rust', connection: { protocol: 'tcp', port: 443, address: 'example.test' } };
    // ```
    return Question {
        name: "cargo.exe".to_string(),
        path: "C:\\cargo.exe".to_string(),
        signer: Some("Rust".to_string()),
        connection: Connection {
            protocol: Protocol::Tcp,
            port: 443,
            address: "example.test".to_string(),
        },
    };
}

/// What:
///     Checks the owner's starting choices and countdown value.
/// Why:
///     The first shown labels and "Block (30)" come from this initial state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('defaults', () => { ... });
/// ```
#[test]
fn defaults_are_this_program_until_restart_and_thirty_seconds() {
    // What: Create a state from the outgoing fixture.
    // Why: The default values are read from the created state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let state = PromptState::new(outgoing_question());
    assert_eq!(state.scope_choice(), ScopeChoice::Program);
    assert_eq!(state.duration(), DurationOption::UntilRestart);
    assert_eq!(state.seconds_left(), COUNTDOWN_SECONDS);
    assert_eq!(state.seconds_left(), 30);
    assert_eq!(state.scope_label(), "this program");
    assert_eq!(state.duration_label(), "until the PC restarts");
    assert_eq!(state.block_label(), "Block (30)");
    assert_eq!(state.available_scopes().len(), 3);
}

/// What:
///     Checks that the countdown answers Block at its end with the current time
///     and scope and the countdown author mark.
/// Why:
///     This is the owner's "at its end the answer is block for the time shown".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('countdown answer', () => { ... });
/// ```
#[test]
fn countdown_answers_block_after_thirty_ticks() {
    // What: Create a state and tick it through the countdown.
    // Why: The final tick must produce the Block answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let mut state = PromptState::new(outgoing_question());
    // What: Run twenty-nine ticks and check only the last one answers.
    // Why: One early answer would end the window before its time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 29; i++) expect(state.tick()).toBeUndefined();
    // ```
    for _ in 0..29 {
        // What: Tick one second and assert no answer yet.
        // Why: The countdown is thirty seconds, not twenty-nine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(state.tick()).toBeUndefined();
        // ```
        assert!(state.tick().is_none());
    }
    // What: Check the visible number after twenty-nine seconds.
    // Why: The button shows one second left before the last tick.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(state.secondsLeft()).toBe(1);
    // ```
    assert_eq!(state.seconds_left(), 1);
    assert_eq!(state.block_label(), "Block (1)");
    // What: Take the thirtieth tick and inspect its answer.
    // Why: It must be Block, current duration, current scope, countdown author.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = state.tick();
    // ```
    let answer = state.tick().expect("the thirtieth tick answers");
    assert_eq!(
        answer,
        Answer {
            decision: Decision::Block,
            duration: DurationOption::UntilRestart,
            scope: Scope::Program,
            answered_by: AnsweredBy::Countdown,
        }
    );
    assert_eq!(state.seconds_left(), 0);
    // What: Tick again after zero and check no second answer appears.
    // Why: One question gives back one answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(state.tick()).toBeUndefined();
    // ```
    assert!(state.tick().is_none());
}

/// What:
///     Checks that choosing a time before the tick reaches zero makes the
///     countdown answer Block with that chosen time.
/// Why:
///     "for the time shown" means the chosen lifetime at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('countdown uses chosen time', () => { ... });
/// ```
#[test]
fn countdown_uses_the_chosen_time_and_scope() {
    // What: Select the five-minute time and the port scope before ticking.
    // Why: The final answer must carry both chosen values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let mut state = PromptState::new(outgoing_question());
    // What: Pick the time list's second row (5 minutes).
    // Why: The row index matches DurationOption::ALL order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pickDuration(1);
    // ```
    state.pick_duration(1);
    // What: Pick the scope list's second row (this port).
    // Why: The port scope is index one of the outgoing list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pickScope(1);
    // ```
    state.pick_scope(1);
    assert_eq!(state.duration(), DurationOption::Minutes5);
    assert_eq!(state.scope_choice(), ScopeChoice::ProgramPort);
    // What: Run all remaining ticks until the countdown answers.
    // Why: The answer must carry the new values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answer; for (let i = 0; i < 30 && !answer; i++) answer = state.tick();
    // ```
    let mut answer: Option<Answer> = None;
    for _ in 0..30 {
        // What: Take one tick if no answer has arrived yet.
        // Why: The loop stops asking once the countdown answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!answer) answer = state.tick();
        // ```
        if answer.is_none() {
            // What: Store the tick's result, if any.
            // Why: The last tick produces the answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // answer = state.tick();
            // ```
            answer = state.tick();
        }
    }
    assert_eq!(
        answer,
        Some(Answer {
            decision: Decision::Block,
            duration: DurationOption::Minutes5,
            scope: Scope::ProgramPort {
                port: 443,
                protocol: Protocol::Tcp,
            },
            answered_by: AnsweredBy::Countdown,
        })
    );
}

/// What:
///     Checks that opening either choice stops the countdown permanently.
/// Why:
///     The owner requires the stop to last for good,
///     even after closing the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('opening choice stops countdown', () => { ... });
/// ```
#[test]
fn opening_a_choice_stops_the_countdown_for_good() {
    // What: Open the scope list and run more ticks than the countdown had left.
    // Why: No tick may produce an answer after the choice was opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let mut state = PromptState::new(outgoing_question());
    // What: Open the scope choice at the start.
    // Why: The countdown must stop from then on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.openScopeList();
    // ```
    state.open_scope_list();
    assert_eq!(state.open_list(), Some(ListKind::Scope));
    // What: Tick forty times, well past thirty seconds.
    // Why: Every tick must return no answer because the countdown is stopped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 40; i++) expect(state.tick()).toBeUndefined();
    // ```
    for _ in 0..40 {
        // What: Assert one stopped tick produces no answer.
        // Why: A single answer would break the permanent stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(state.tick()).toBeUndefined();
        // ```
        assert!(state.tick().is_none());
    }
    assert_eq!(state.seconds_left(), 30);
    // What: Close the list and tick again.
    // Why: The countdown must stay stopped after the list closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.closeList(); expect(state.tick()).toBeUndefined();
    // ```
    state.close_list();
    assert_eq!(state.open_list(), None);
    assert!(state.tick().is_none());
    // What: Open the time list next and check the same permanent stop.
    // Why: Both choice lists share the rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.openTimeList(); expect(state.tick()).toBeUndefined();
    // ```
    let mut other_state = PromptState::new(outgoing_question());
    other_state.open_time_list();
    assert_eq!(other_state.open_list(), Some(ListKind::Time));
    assert!(other_state.tick().is_none());
}

/// What:
///     Checks toggling the same list closed and switching from one list to the other.
/// Why:
///     Opening one of two choices must work predictably under the non-activating window condition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('list toggling', () => { ... });
/// ```
#[test]
fn opening_the_same_choice_closes_and_the_other_switches() {
    // What: Open scope, open scope again, then switch to time and back.
    // Why: Covers every toggle transition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let mut state = PromptState::new(outgoing_question());
    state.open_scope_list();
    state.open_scope_list();
    assert_eq!(state.open_list(), None);
    state.open_scope_list();
    state.open_time_list();
    assert_eq!(state.open_list(), Some(ListKind::Time));
    state.open_scope_list();
    assert_eq!(state.open_list(), Some(ListKind::Scope));
}

/// What:
///     Checks every scope and time row pick,
///     including the address scope and invalid row indices.
/// Why:
///     The lists report row numbers,
///     so mapping rows to labels and answers is what makes both lists work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('picking list rows', () => { ... });
/// ```
#[test]
fn picking_rows_selects_scope_and_duration() {
    // What: Pick the address scope and check its label and answer value.
    // Why: Outgoing questions offer the address choice as row three.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let mut state = PromptState::new(outgoing_question());
    state.pick_scope(2);
    assert_eq!(state.scope_choice(), ScopeChoice::ProgramAddress);
    assert_eq!(state.scope_label(), "this program, only example.test");
    // What: Pick the twelve-hour lifetime as the sixth row.
    // Why: The time list order maps rows directly to DurationOption::ALL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pickDuration(5);
    // ```
    state.pick_duration(5);
    assert_eq!(state.duration(), DurationOption::Hours12);
    assert_eq!(state.duration_label(), "12 hours");
    // What: Take the Allow answer with a hardware click.
    // Why: The answer must carry the address scope and the twelve-hour time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = state.allow('hardware');
    // ```
    let answer = state.allow(ClickSource::hardware(InputDevice::Mouse));
    assert_eq!(
        answer,
        Answer {
            decision: Decision::Allow,
            duration: DurationOption::Hours12,
            scope: Scope::ProgramAddress {
                address: "example.test".to_string(),
            },
            answered_by: AnsweredBy::Person,
        }
    );
    // What: Try out-of-range row numbers for both lists.
    // Why: A stale index must leave the selected values untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pickScope(99); state.pickDuration(99);
    // ```
    state.pick_scope(99);
    state.pick_duration(99);
    assert_eq!(state.scope_choice(), ScopeChoice::ProgramAddress);
    assert_eq!(state.duration(), DurationOption::Hours12);
}

/// What:
///     Checks that a hardware click is a person and any other click is marked as needing permission on both buttons.
/// Why:
///     This is the security rule the attacker test also checks on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('click source rule', () => { ... });
/// ```
#[test]
fn hardware_clicks_are_people_and_other_clicks_need_permission() {
    // What: Create a state and read both buttons under both click sources.
    // Why: Four combinations cover the entire click rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion());
    // ```
    let state = PromptState::new(outgoing_question());
    // What: Check Allow from hardware and from another source.
    // Why: Only hardware may become a person's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(state.allow('hardware').answeredBy).toBe('person');
    // ```
    assert_eq!(
        state
            .allow(ClickSource::hardware(InputDevice::Mouse))
            .answered_by,
        AnsweredBy::Person
    );
    assert_eq!(
        state
            .allow(ClickSource::not_hardware(InputDevice::Mouse))
            .answered_by,
        AnsweredBy::NeedsPermission
    );
    assert_eq!(
        state
            .allow(ClickSource::hardware(InputDevice::Mouse))
            .decision,
        Decision::Allow
    );
    // What: Check Block from hardware and from another source.
    // Why: Block follows the same hardware-only rule as Allow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(state.block('hardware').answeredBy).toBe('person');
    // ```
    assert_eq!(
        state
            .block(ClickSource::hardware(InputDevice::Mouse))
            .answered_by,
        AnsweredBy::Person
    );
    assert_eq!(
        state
            .block(ClickSource::not_hardware(InputDevice::Mouse))
            .answered_by,
        AnsweredBy::NeedsPermission
    );
    assert_eq!(
        state
            .block(ClickSource::hardware(InputDevice::Mouse))
            .decision,
        Decision::Block
    );
}

/// What:
///     Checks that closing the window answers Block as the countdown's end.
/// Why:
///     The owner requires closing to count as the countdown's end at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('closing answers block', () => { ... });
/// ```
#[test]
fn closing_answers_block_as_the_countdown_end() {
    // What: Choose a time and close the state.
    // Why: The close answer must use the shown time and the countdown mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion()); state.pickDuration(6);
    // ```
    let mut state = PromptState::new(outgoing_question());
    state.pick_duration(6);
    assert_eq!(state.duration(), DurationOption::UntilRestart);
    // What: Build the close answer and compare it.
    // Why: Closing is a Block answer, never an allow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(state.close()).toEqual({ decision: 'block', duration: 'until-restart', scope: { kind: 'program' }, answered_by: 'countdown' });
    // ```
    assert_eq!(
        state.close(),
        Answer {
            decision: Decision::Block,
            duration: DurationOption::UntilRestart,
            scope: Scope::Program,
            answered_by: AnsweredBy::Countdown,
        }
    );
}

/// What:
///     Checks that each tick updates the Block label's number.
/// Why:
///     The visible countdown is what tells the person time is running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('block label counts down', () => { ... });
/// ```
#[test]
fn block_label_counts_down_each_tick() {
    // What: Tick once and check the label dropped from thirty to twenty-nine.
    // Why: The countdown is shown on the Block button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion()); state.tick();
    // ```
    let mut state = PromptState::new(outgoing_question());
    // What: Advance one second.
    // Why: The button must show the remaining seconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.tick();
    // ```
    assert!(state.tick().is_none());
    assert_eq!(state.seconds_left(), 29);
    assert_eq!(state.block_label(), "Block (29)");
}

/// What:
///     Checks that the scope button names the concrete port or address.
/// Why:
///     The person must be able to tell two narrowed choices apart before choosing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('scope labels name port and address', () => { ... });
/// ```
#[test]
fn scope_label_names_the_port_and_address() {
    // What: Pick the port scope and read the button label.
    // Why: The label must say which port the answer covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion()); state.pickScope(1);
    // ```
    let mut state = PromptState::new(outgoing_question());
    state.pick_scope(1);
    assert_eq!(state.scope_label(), "this program, only port 443");
    // What: Pick the address scope and read its button label.
    // Why: The label must say which address the answer covers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pickScope(2); expect(state.scopeLabel()).toBe('this program, only example.test');
    // ```
    state.pick_scope(2);
    assert_eq!(state.scope_label(), "this program, only example.test");
}

/// What:
///     Checks that a stopped countdown removes the frozen number from Block.
/// Why:
///     A stopped countdown is only "Block";
///     keeping "Block (29)" looks like it still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('stopped countdown label is only Block', () => { ... });
/// ```
#[test]
fn stopped_countdown_label_is_only_block() {
    // What: Tick once and then open a choice list.
    // Why: Opening a choice stops the countdown permanently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = new PromptState(outgoingQuestion()); state.tick(); state.openScopeList();
    // ```
    let mut state = PromptState::new(outgoing_question());
    assert!(state.tick().is_none());
    assert_eq!(state.block_label(), "Block (29)");
    state.open_scope_list();
    assert_eq!(state.block_label(), "Block");
}

/// What:
///     Checks that UDP is named in the sentence and port scope label while TCP stays plain.
/// Why:
///     The protocol belongs in the response only where saying it helps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('udp is named in port choice', () => { ... });
/// ```
#[test]
fn udp_is_named_in_the_port_choice_but_tcp_is_not() {
    // What: Parse a UDP question and pick the port scope.
    // Why: The UDP port rule needs the protocol shown to the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(udpJson); const state = new PromptState(q); state.pickScope(1);
    // ```
    let udp_line = r#"{"name":"dns.exe","path":"C:\\dns.exe","connection":{"protocol":"udp","port":5353,"address":"2001:db8::1"}}"#;
    let udp = parse_line(udp_line).expect("udp question parses");
    let mut state = PromptState::new(udp);
    state.pick_scope(1);
    assert_eq!(state.scope_label(), "this program, only UDP port 5353");
    // What: Parse a TCP question and pick the port scope.
    // Why: TCP needs no protocol words in the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(tcpJson); const state = new PromptState(q); state.pickScope(1);
    // ```
    let tcp_line = r#"{"name":"web.exe","path":"C:\\web.exe","connection":{"protocol":"tcp","port":443,"address":"20.42.65.92"}}"#;
    let tcp = parse_line(tcp_line).expect("tcp question parses");
    let mut tcp_state = PromptState::new(tcp);
    tcp_state.pick_scope(1);
    assert_eq!(tcp_state.scope_label(), "this program, only port 443");
}

/// What:
///     Checks that a UDP port answer carries UDP and keeps the address and port.
/// Why:
///     A firewall rule for one port needs the protocol it applies to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('udp port answer', () => { ... });
/// ```
#[test]
fn udp_port_scope_keeps_udp_protocol() {
    // What: Build a UDP question and pick its port scope.
    // Why: The resulting answer must carry protocol udp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const q = parseLine(udpJson); const state = new PromptState(q); state.pickScope(1);
    // ```
    let udp_line = r#"{"name":"dns.exe","path":"C:\\dns.exe","connection":{"protocol":"udp","port":5353,"address":"2001:db8::1"}}"#;
    let udp = parse_line(udp_line).expect("udp question parses");
    let mut state = PromptState::new(udp);
    state.pick_scope(1);
    let answer = state.allow(ClickSource::hardware(InputDevice::Mouse));
    assert_eq!(
        crate::answer::to_json(&answer).expect("an answer serializes"),
        r#"{"decision":"allow","duration":"until-restart","scope":{"kind":"program-port","port":5353,"protocol":"udp"},"answered_by":"person"}"#
    );
}
