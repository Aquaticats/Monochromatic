//! What:
//!  Times answering which stored rules apply to one program against many stored rules,
//!  at two list sizes,
//!  and fails when the time grows much faster than the list.
//! Why:
//!  A person's rules list grows with every answer they give,
//!  and the service asks which rules apply whenever it reconciles a program;
//!  a scan of the whole list inside the scan of the whole list would pass every correctness test
//!  and only slow down for the person with the most rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-rules.unit.test.ts
//! ```

// What:     `#![cfg(unix)]` keeps this whole file out of other systems' builds,
//           because the measuring crate reads the thread's processor clock, which Unix has.
// Why:      The repository's growth helper is compiled on Unix only.
//
// In TS you'd write (pseudocode):
// ```ts
// if (process.platform !== 'win32') { /* ... */ }
// ```
#![cfg(unix)]

use monochromatic_empty_home as _;

/// Import the repository's growth measurement.
/// What:
///     `assert_time_grows_linearly` times one function at two input sizes,
///     four times apart,
///     in turns on the thread's processor clock,
///     and fails the test when the larger size takes more than eight times the smaller.
/// Why:
///     Stored rules are the input here,
/// and its size grows as a person adds rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertTimeGrowsLinearly } from '@monochromatic-dev/time-growth-with-input-size';
/// ```
use monochromatic_time_growth_with_input_size::assert_time_grows_linearly;
/// Import the hiding of a value from the optimiser.
/// What:
///     `black_box(x)` returns `x` while telling the compiler to assume the value is used.
/// Why:
///     The answer the timed call returns must not be skipped as unread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent.
/// ```
use std::hint::black_box;
/// Import the borrowed Windows path type.
/// What:
///     `WindowsPath` is one Windows path whose equality ignores letter case.
/// Why:
///     Every stored target and the program path use Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../src/index.ts';
/// ```
use wfwc_rule_core::WindowsPath;
/// Import the stored rule and its target pieces.
/// What:
///     `Action`,
/// `Expiry`,
/// `PortProtocol`,
/// `Rule` and `Target` are the stored answer and the kinds of thing it covers;
///     `Rule::new` builds one from its four fields.
/// Why:
///     The test builds a list of ordinary stored port rules that answer for no program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PortProtocol, Rule, Target } from '../src/index.ts';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    PortProtocol,
    Rule,
    Target,
};
/// Import the place one program is found and the question which rules apply.
/// What:
///     `ProgramPlace` is one path where the program was found with its signer,
///     and `answers_for_program` returns every active stored rule that applies to that place.
/// Why:
///     The service asks this question for each program it reconciles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramPlace, answersForProgram } from '../src/index.ts';
/// ```
use wfwc_rule_core::{
    ProgramPlace,
    answers_for_program,
};

/// What:
///     The first number of stored rules the measurement starts from.
///     `usize` is the whole number type for counts (its siblings are `u32` and `u64`).
/// Why:
///     The helper doubles it until the quickest run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_RULE_COUNT = 500;
/// ```
const FIRST_RULE_COUNT: usize = 500;
/// What:
///     The clock moment every rule is checked against,
///     in Unix seconds.
/// Why:
///     All rules last forever,
///     so every active check passes and none is skipped by time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOW_UNIX_SECONDS = 1_000;
/// ```
const NOW_UNIX_SECONDS: i64 = 1_000;
/// What:
///     The boot id every rule is checked against.
///     `u32` is the width the Windows registry gives the boot id.
/// Why:
///     All rules last forever,
///     so the boot id changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CURRENT_BOOT_ID = 1;
/// ```
const CURRENT_BOOT_ID: u32 = 1;

/// What:
///     One sized input:
///     the stored rules,
///     the one program path asked about and the rule count.
/// Why:
///     The timed closure checks the answer's length against the count the input was built with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RulesInput = { rules: Rule[]; path: WindowsPath; count: number };
/// ```
struct RulesInput {
    /// The stored rules of this size.
    rules: Vec<Rule>,
    /// One program path no rule covers.
    path: WindowsPath,
    /// How many rules the list holds.
    count: usize,
}

/// What:
///     Builds `count` lasting port rules on different local ports.
/// Why:
///     Every rule is active and a port rule never answers for a program,
///     so the whole list is walked without folder or path work masking the list scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulesInput(count: number): RulesInput
/// ```
fn rules_input(count: usize) -> RulesInput {
    // What:     `(0..count).map(...).collect()` builds an owned list with one rule per index.
    // Why:      The rule count is the input size the measurement varies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rules: Rule[] = Array.from({ length: count }, (_, index) => portRule(index));
    // ```
    let rules: Vec<Rule> = (0..count)
        .map(|index: usize| {
            // What:     `u16::try_from` narrows the one-based port number to the 16-bit width a port has;
            //           `expect` stops the test if the remainder could not fit, which it always does.
            // Why:      The modulo keeps every port in the range a Windows rule can hold.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const port = 1 + (index % 65535);
            // ```
            let port: u16 =
                u16::try_from(1 + (index % usize::from(u16::MAX))).expect("a port number fits u16");
            // `Rule::new` builds a lasting allow rule for that port and protocol.
            return Rule::new(
                format!("P{index:05}").as_str(),
                Action::Allow,
                Target::Port {
                    port,
                    protocol: PortProtocol::Tcp,
                },
                Expiry::Forever,
            );
        })
        .collect();
    return RulesInput {
        rules,
        path: WindowsPath::new(r"C:\outside\app.exe"),
        count,
    };
}

/// What:
///     Times `answers_for_program` over a list of lasting port rules no program answer uses,
///     at one size and at four times that size.
/// Why:
///     A hidden-by-ending scan repeated for every rule would grow with the square of the list.
///     With that scan planted the test grew 15.76 times for four times the rules and failed.
///     On 2026-12-25,
///     five runs on a rented Google Cloud machine (4 vCPUs,
///     n4-standard-4,
///     16 GiB,
///     Intel Xeon Platinum 8581C CPU @ 2.10 GHz) after the active-ending list was made once per call
///     measured growth of 3.70 to 3.96 times for four times the rules;
///     the helper's shared limit is eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('answering for one program grows with the rules list', () => { ... });
/// ```
#[test]
fn answering_for_one_program_grows_with_the_rules_list() {
    assert_time_grows_linearly(
        "many stored port rules, answering for one program none of them covers",
        FIRST_RULE_COUNT,
        rules_input,
        |input: &mut RulesInput| {
            // What:     One place holds a borrowed program path and no signer.
            // Why:      The question is the same call the service makes for one found program.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const places: ProgramPlace[] = [{ path: input.path }];
            // ```
            let places: [ProgramPlace<'_>; 1] = [ProgramPlace {
                path: &input.path,
                signer: None,
            }];
            // What:     `answers_for_program` returns every active stored rule that answers for this place.
            // Why:      Its result is the work under test.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answers = answersForProgram(input.rules, places, NOW_UNIX_SECONDS, CURRENT_BOOT_ID);
            // ```
            let answers: Vec<&Rule> = answers_for_program(
                input.rules.as_slice(),
                places.as_slice(),
                NOW_UNIX_SECONDS,
                CURRENT_BOOT_ID,
            );
            // `assert!` fails unless the answer is empty, as no port rule covers a program.
            assert!(answers.is_empty(), "{} rules matched", answers.len());
            // `black_box` keeps the answer alive so the compiler cannot drop the call.
            black_box(answers);
            // The count field keeps the builder's size visible to the closure's borrow checker.
            black_box(input.count);
        },
    );
}
