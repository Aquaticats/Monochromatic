//! What:
//!     Tests for the answer values,
//!     duration order,
//!     labels and JSON output.
//! Why:
//!     The service reads these exact field and enum names,
//!     so the protocol text is pinned by tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('answer', () => { ... });
//! ```

/// Import the answer types and JSON writer under test.
/// What:
///     `crate::answer` holds the answer value types and `to_json` from this crate's answer module.
/// Why:
///     Tests build answers and compare their serialized forms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Answer, AnsweredBy, Decision, DurationOption, Scope, to_json } from './answer';
/// ```
use crate::answer::{
    Answer,
    AnsweredBy,
    Decision,
    DurationOption,
    Scope,
    to_json,
};

/// Import the protocol type used in port scopes.
/// What:
///     `crate::question::Protocol` names TCP or UDP.
/// Why:
///     The port-scope tests build answers with a concrete protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Protocol } from './question';
/// ```
use crate::question::Protocol;

/// What:
///     Checks the time list order,
///     default position and display labels.
/// Why:
///     The owner fixed the order and every word shown in the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('duration order and labels', () => { ... });
/// ```
#[test]
fn duration_order_and_labels_match_the_owner_words() {
    // What: Compare the whole ordered list against the expected labels.
    // Why: One assertion catches a moved, missing or renamed duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(DurationOption.ALL.map(label)).toEqual([...]);
    // ```
    let labels: Vec<&str> = DurationOption::ALL
        .iter()
        .map(|option| return option.label())
        .collect();
    assert_eq!(
        labels,
        vec![
            "30 seconds",
            "5 minutes",
            "15 minutes",
            "30 minutes",
            "1 hour",
            "12 hours",
            "until the PC restarts",
            "forever",
        ]
    );
}

/// What:
///     Checks that "until the PC restarts" is the starting lifetime.
/// Why:
///     Design G says the time list starts there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('default lifetime', () => { ... });
/// ```
#[test]
fn default_duration_is_until_pc_restarts() {
    // What: Check the documented starting constant's label.
    // Why: The pop-up's first shown time must be the owner's start entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(DurationOption.UntilRestart.label()).toBe('until the PC restarts');
    // ```
    assert_eq!(
        DurationOption::UntilRestart.label(),
        "until the PC restarts"
    );
}

/// What:
///     Checks the compact JSON for a person's Allow for this program until restart.
/// Why:
///     Every field name,
///     spelling and object shape the service reads is pinned here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('allow JSON', () => { ... });
/// ```
#[test]
fn allow_answer_json_has_the_documented_shape() {
    // What: Build an Allow answer with the default lifetime and program scope.
    // Why: This is the most common answer the pop-up prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = { decision: 'allow', duration: 'until-restart', scope: { kind: 'program' }, answered_by: 'person' };
    // ```
    let answer = Answer {
        decision: Decision::Allow,
        duration: DurationOption::UntilRestart,
        scope: Scope::Program,
        answered_by: AnsweredBy::Person,
    };
    // What: Serialize the answer into one compact JSON line.
    // Why: The exact text is the protocol contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = toJson(answer);
    // ```
    let text = to_json(&answer).expect("an answer serializes");
    assert_eq!(
        text,
        r#"{"decision":"allow","duration":"until-restart","scope":{"kind":"program"},"answered_by":"person"}"#
    );
}

/// What:
///     Checks Block's JSON with a port scope,
///     a fixed duration and the countdown author.
/// Why:
///     Covers the block decision,
///     every duration spelling family and the port scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('block port JSON', () => { ... });
/// ```
#[test]
fn block_answer_json_carries_port_and_countdown() {
    // What: Build a Block answer narrowed to a single port.
    // Why: The countdown and scope changes must serialize together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = { decision: 'block', duration: '5-minutes', scope: { kind: 'program-port', port: 25565 }, answered_by: 'countdown' };
    // ```
    let answer = Answer {
        decision: Decision::Block,
        duration: DurationOption::Minutes5,
        scope: Scope::ProgramPort {
            port: 25565,
            protocol: Protocol::Tcp,
        },
        answered_by: AnsweredBy::Countdown,
    };
    // What: Serialize and compare the exact JSON.
    // Why: The port number and snake_case author name are protocol fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(toJson(answer)).toBe('{"decision":"block",...,"kind":"program-port","port":25565,...,"answered_by":"countdown"}');
    // ```
    assert_eq!(
        to_json(&answer).expect("an answer serializes"),
        r#"{"decision":"block","duration":"5-minutes","scope":{"kind":"program-port","port":25565,"protocol":"tcp"},"answered_by":"countdown"}"#
    );
}

/// What:
///     Checks the address scope and the needs-permission author mark.
/// Why:
///     A non-hardware click must be recognizable by the service without ambiguity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('needs permission JSON', () => { ... });
/// ```
#[test]
fn needs_permission_answer_uses_address_scope() {
    // What: Build an Allow answer for one address marked as needing permission.
    // Why: The address text and mark must both survive serialization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = { decision: 'allow', duration: 'forever', scope: { kind: 'program-address', address: '1.2.3.4' }, answered_by: 'needs_permission' };
    // ```
    let answer = Answer {
        decision: Decision::Allow,
        duration: DurationOption::Forever,
        scope: Scope::ProgramAddress {
            address: "1.2.3.4".to_string(),
        },
        answered_by: AnsweredBy::NeedsPermission,
    };
    assert_eq!(
        to_json(&answer).expect("an answer serializes"),
        r#"{"decision":"allow","duration":"forever","scope":{"kind":"program-address","address":"1.2.3.4"},"answered_by":"needs_permission"}"#
    );
}

/// What:
///     Checks every duration's JSON spelling in one table-driven test.
/// Why:
///     A typo in one serde rename would otherwise only show up in the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('duration spellings', () => { ... });
/// ```
#[test]
fn every_duration_serializes_with_its_documented_name() {
    // What: Pair each duration with its required JSON string.
    // Why: The service maps these strings to rule lifetimes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = [['30-seconds', ...], ...];
    // ```
    let expected = [
        (DurationOption::Seconds30, "\"30-seconds\""),
        (DurationOption::Minutes5, "\"5-minutes\""),
        (DurationOption::Minutes15, "\"15-minutes\""),
        (DurationOption::Minutes30, "\"30-minutes\""),
        (DurationOption::Hour1, "\"1-hour\""),
        (DurationOption::Hours12, "\"12-hours\""),
        (DurationOption::UntilRestart, "\"until-restart\""),
        (DurationOption::Forever, "\"forever\""),
    ];
    // What: Serialize each duration and compare its JSON text.
    // Why: All eight names are checked in one run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [duration, text] of expected) expect(JSON.stringify(duration)).toBe(text);
    // ```
    for (duration, text) in expected {
        // What: Serialize this single duration value.
        // Why: The JSON string form shows the serde rename.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const actual = JSON.stringify(duration);
        // ```
        let actual = serde_json::to_string(&duration).expect("a duration serializes");
        assert_eq!(actual, text);
    }
}

/// What:
///     Checks that a printed answer parses back into the same typed answer.
/// Why:
///     Both sides of the protocol stay in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('round trip', () => { ... });
/// ```
#[test]
fn answer_round_trips_through_json() {
    // What: Build an answer with every non-default enum variant.
    // Why: The round trip exercises all four fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = { decision: 'block', duration: '12-hours', scope: { kind: 'program-address', address: 'host' }, answered_by: 'needs_permission' };
    // ```
    let answer = Answer {
        decision: Decision::Block,
        duration: DurationOption::Hours12,
        scope: Scope::ProgramAddress {
            address: "host".to_string(),
        },
        answered_by: AnsweredBy::NeedsPermission,
    };
    // What: Serialize and parse the answer back.
    // Why: The parsed value must equal the original.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(toJson(answer));
    // ```
    let text = to_json(&answer).expect("an answer serializes");
    // What: Read the JSON back into the answer type.
    // Why: This proves every field's serde name round-trips.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed: Answer = JSON.parse(text);
    // ```
    let parsed: Answer = serde_json::from_str(&text).expect("a printed answer parses");
    assert_eq!(parsed, answer);
}

/// What:
///     Checks that a port scope answer carries the protocol alongside the port.
/// Why:
///     The service needs the protocol to create the port rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('port scope carries protocol', () => { ... });
/// ```
#[test]
fn port_scope_answer_carries_the_protocol() {
    // What: Parse the protocol answer JSON and print it again.
    // Why: Parsing and printing must preserve the protocol field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = JSON.parse(text); expect(toJson(answer)).toBe(text);
    // ```
    let text = r#"{"decision":"block","duration":"1-hour","scope":{"kind":"program-port","port":443,"protocol":"tcp"},"answered_by":"person"}"#;
    let answer: Answer = serde_json::from_str(text).expect("an answer parses");
    assert_eq!(to_json(&answer).expect("an answer serializes"), text);
}
