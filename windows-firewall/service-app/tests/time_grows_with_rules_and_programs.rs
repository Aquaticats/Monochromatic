//! What:
//!     Times one `ReadAnswers` answer when many stored folder answers and many known programs exist,
//!     at two sizes,
//!     and fails when the time grows much faster than the list that grew.
//! Why:
//!     A person runs `wfwc rules` on a PC with many decisions and thousands of known programs.
//!     The service counts each folder's programs for every stored answer in that one reply;
//!     scanning all known programs or all new-today paths again for each one would pass every correctness test
//!     and only slow down for the person with the most rules and programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // time-grows-with-rules-and-programs.unit.test.ts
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
///     Stored answers and known programs are the input here,
///     and both grow as a person adds folder decisions and installs programs.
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

/// Import the service's pure decision core and its persisted state.
/// What:
///     `ServiceCore` holds the stored answers and the known programs and builds read replies,
///     and `ServiceData` is the record those lists live in.
/// Why:
///     `wfwc rules` asks the service for `ReadAnswers`,
///     whose pure reply builder is the work under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore, ServiceData } from '../src/index.ts';
/// ```
use wfwc_service_app::{
    ServiceCore,
    ServiceData,
};

/// Import the stored answer values and the message read request and reply.
/// What:
///     `Action` is allow or block,
///     `Expiry::Forever` keeps an answer active,
///     `Rule::new` builds a stored folder answer,
///     `Target::Folder` names one folder,
///     `PresentFile` is one program found on disk,
///     `Signature::Unchecked` says nobody read its signer,
///     `WindowsPath` is a path compared without letter case,
///     `LookupInput::default` is the empty lookup bundle a non-word read takes,
///     `Request::ReadAnswers` asks for the rules list,
///     and `Reply::Answers` carries it back.
/// Why:
///     The timed call is the same read request the service handles for `wfwc rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, LookupInput, PresentFile, Reply, Request, Rule, Signature, Target, WindowsPath } from 'wfwc-rule-core';
/// import { Reply as ServiceReply, Request as ServiceRequest } from 'wfwc-service-messages';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    LookupInput,
    PresentFile,
    Rule,
    Signature,
    Target,
    WindowsPath,
};
use wfwc_service_messages::{
    Reply,
    Request,
};

/// What:
///     The number of decided folders the measured Windows PC had,
///     next to its 2009 programs
///     (doc/what-was-measured-on-windows.md).
///     `usize` is the whole number type for counts (its siblings are `u32` and `u64`).
/// Why:
///     The fixed side of each measurement matches the PC the service was measured on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_FOLDER_ANSWERS = 49;
/// ```
const MEASURED_FOLDER_ANSWERS: usize = 49;

/// What:
///     The programs each of those 49 folders held in 2009 total,
///     `MEASURED_FOLDER_ANSWERS` times this constant being 2009.
/// Why:
///     The fixed side of the program-list measurement is the measured PC's program count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURED_PROGRAMS_PER_FOLDER = 41;
/// ```
const MEASURED_PROGRAMS_PER_FOLDER: usize = 41;

/// What:
///     The first number of folder answers the rules-list measurement builds,
///     against the measured 2009 programs.
/// Why:
///     The helper doubles it until the quickest run takes long enough to time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_STORED_ANSWERS = 16;
/// ```
const FIRST_STORED_ANSWERS: usize = 16;

/// What:
///     The first number of programs each of the 49 folders holds in the program-list measurement.
/// Why:
///     The helper doubles it until the quickest run takes long enough to time,
///     and four times it is the same order as the measured 2009 programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_PROGRAMS_PER_FOLDER = 10;
/// ```
const FIRST_PROGRAMS_PER_FOLDER: usize = 10;

/// What:
///     The clock moment every answer is checked against,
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
///     The boot id every answer is checked against.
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
///     the service core holding the folder answers and known programs,
///     how many folder answers it holds,
///     and the program count each folder answer must report.
/// Why:
///     The timed closure checks the reply against the size the input was built with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RulesAndProgramsInput = { core: ServiceCore; answeredFolders: number; programsPerFolder: number };
/// ```
struct RulesAndProgramsInput {
    /// The service core with its stored answers,
    /// known programs and new-today list.
    core: ServiceCore,
    /// How many folder answers the input holds.
    answered_folders: usize,
    /// How many programs sit inside each folder that has an answer.
    programs_per_folder: usize,
}

/// What:
///     `folder_path` names the folder of one folder answer.
/// Why:
///     Distinct folder paths let each answer count only its own programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderPath(folderIndex: number): string
/// ```
fn folder_path(folder_index: usize) -> String {
    return format!(r"C:\Folders\Folder{folder_index:05}");
}

/// What:
///     `folder_rule` builds one lasting block answer about one folder answer slot.
/// Why:
///     The answers list carries one folder answer per slot in the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderRule(folderIndex: number): Rule
/// ```
fn folder_rule(folder_index: usize) -> Rule {
    // `folder_path` supplies the folder text for the one answer.
    let path_text: String = folder_path(folder_index);
    // `Rule::new` builds a lasting block answer whose target is that folder.
    return Rule::new(
        format!("answer-{folder_index:05}").as_str(),
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(path_text.as_str()),
        },
        Expiry::Forever,
    );
}

/// What:
///     `present_programs` builds the found programs of `folder_count` folders,
///     each holding `programs_per_folder` paths.
/// Why:
///     Every folder answer gets programs to count,
///     and both the known-program list and the new-today list hold every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentPrograms(folderCount: number, programsPerFolder: number): PresentFile[]
/// ```
fn present_programs(
    folder_count: usize,
    programs_per_folder: usize,
) -> Vec<PresentFile> {
    // `Vec::new()` starts the found-program list empty.
    let mut files: Vec<PresentFile> = Vec::new();
    // `for folder_index in 0..folder_count` visits each folder once.
    for folder_index in 0..folder_count {
        // `folder_path` supplies the folder prefix of every path inside it.
        let folder_text: String = folder_path(folder_index);
        // `for program_index in 0..programs_per_folder` visits each program in this folder once.
        for program_index in 0..programs_per_folder {
            // `format!(...)` builds one program path inside the folder.
            let file_text: String = format!(r"{folder_text}\program{program_index:02}.exe");
            // `WindowsPath::new(...)` wraps the path text in the comparison type.
            let path: WindowsPath = WindowsPath::new(file_text.as_str());
            // `PresentFile { ... }` records the path as found and real with an unchecked signature.
            files.push(PresentFile {
                path: path.clone(),
                real_path: path,
                signer: Signature::Unchecked,
            });
        }
    }
    return files;
}

/// What:
///     `input_of` builds one core with `answer_count` folder answers and the given found programs,
///     and marks every found program as new today.
/// Why:
///     The same builder makes both the smaller and larger inputs of each measurement,
///     with one list fixed and one growing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputOf(answerCount: number, programsPerFolder: number): RulesAndProgramsInput
/// ```
fn input_of(
    answer_count: usize,
    programs_per_folder: usize,
) -> RulesAndProgramsInput {
    // `ServiceData::new()` starts the persisted state with every list empty.
    let mut data: ServiceData = ServiceData::new();
    // `for folder_index in 0..answer_count` adds one folder answer per slot.
    for folder_index in 0..answer_count {
        data.rules.push(folder_rule(folder_index));
    }
    // What:     `present_programs(MEASURED_FOLDER_ANSWERS, programs_per_folder)` builds programs
    //           in all 49 measured folders, whatever number of answers this input has.
    // Why:      The known programs stay the measured PC's 49 folders while the answers list grows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = presentPrograms(MEASURED_FOLDER_ANSWERS, programsPerFolder);
    // ```
    let files: Vec<PresentFile> = present_programs(MEASURED_FOLDER_ANSWERS, programs_per_folder);
    // `for file in &files` marks every found path new today as well.
    for file in &files {
        data.new_programs_today.push(file.path.clone());
    }
    // `data.present = files` stores the found programs in the persisted state.
    data.present = files;
    // `ServiceCore::new(data)` wraps the state as the core that answers read requests.
    return RulesAndProgramsInput {
        core: ServiceCore::new(data),
        answered_folders: answer_count,
        programs_per_folder,
    };
}

/// What:
///     `list_answers` sends the `ReadAnswers` request to the core,
///     checks that every answer reports the right program counts,
///     and hides the reply from the optimiser.
/// Why:
///     Both measurements time the same request and check the same result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listAnswers(input: RulesAndProgramsInput): void
/// ```
fn list_answers(input: &mut RulesAndProgramsInput) {
    // What:     `input.core.read_request(...)` builds the reply the service sends for `ReadAnswers`,
    //           taking the empty lookup bundle because this read asks for no word.
    // Why:      This is the whole work a person waits for with `wfwc rules`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reply = input.core.readRequest(Request.ReadAnswers, LookupInput.default(), NOW, BOOT, null);
    // ```
    let reply: Reply = input.core.read_request(
        &Request::ReadAnswers,
        LookupInput::default(),
        NOW_UNIX_SECONDS,
        CURRENT_BOOT_ID,
        None,
    );
    // What:     `let Reply::Answers { list } = reply else { ... }` takes the answer list out of the reply
    //           or stops the test when another kind came back.
    // Why:      The assertions need the listed answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reply.kind !== 'answers') throw new Error('expected an answers reply');
    // const list = reply.list;
    // ```
    let Reply::Answers {
        list,
    } = reply
    else {
        panic!("expected an answers reply");
    };
    // `assert_eq!` checks the reply holds one answer per folder slot the input built.
    assert_eq!(list.answers.len(), input.answered_folders);
    // `expected_programs` is the per-folder count as the `u32` the reply uses.
    let expected_programs: u32 =
        u32::try_from(input.programs_per_folder).expect("the program count fits u32");
    // `for (folder_index, answer) in list.answers.iter().enumerate()` visits each slot with its number.
    for (folder_index, answer) in list.answers.iter().enumerate() {
        // What:     A slot below the measured folder count holds programs,
        //           and a slot beyond it has no programs to count.
        // Why:      The expected count follows from the folder slot and the input size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = folderIndex < MEASURED_FOLDER_ANSWERS ? expectedPrograms : 0;
        // ```
        let expected: u32 = if folder_index < MEASURED_FOLDER_ANSWERS {
            expected_programs
        } else {
            0
        };
        assert_eq!(answer.folder_program_count, Some(expected));
        // Every program in the input was marked new today, so the new-today count matches.
        assert_eq!(answer.folder_new_today, expected);
    }
    // What:     `black_box(list)` keeps the answered list alive until after the timed call.
    // Why:      The compiler must not drop the work whose answer is not printed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // blackBox(list);
    // ```
    black_box(list);
}

/// What:
///     `input_of_measured_answers` builds an input with the measured 2009 programs
///     and the given number of folder answers.
/// Why:
///     The first measurement grows only the answers list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputOfMeasuredAnswers(answerCount: number): RulesAndProgramsInput
/// ```
fn input_of_measured_answers(answer_count: usize) -> RulesAndProgramsInput {
    return input_of(answer_count, MEASURED_PROGRAMS_PER_FOLDER);
}

/// What:
///     `input_of_measured_programs` builds an input with the measured 49 folder answers
///     and the given number of programs per folder.
/// Why:
///     The second measurement grows only the programs list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputOfMeasuredPrograms(programsPerFolder: number): RulesAndProgramsInput
/// ```
fn input_of_measured_programs(programs_per_folder: usize) -> RulesAndProgramsInput {
    return input_of(MEASURED_FOLDER_ANSWERS, programs_per_folder);
}

/// What:
///     Times one `ReadAnswers` reply over 2009 known programs while the number of folder answers grows,
///     at one size and at four times that size.
/// Why:
///     A scan of the answer list inside the answer list would grow with its square.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('answering the rules list grows with the stored answers', () => { ... });
/// ```
#[test]
fn answering_the_rules_list_grows_with_the_stored_answers() {
    assert_time_grows_linearly(
        "many stored folder answers beside 2009 known programs, listing the answers",
        FIRST_STORED_ANSWERS,
        input_of_measured_answers,
        list_answers,
    );
}

/// What:
///     Times one `ReadAnswers` reply over 49 folder answers while the known programs grow,
///     at one size and at four times that size.
/// Why:
///     Looking each known path up in the new-today list by scanning that list
///     would grow with the square of the program count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('answering the rules list grows with the known programs', () => { ... });
/// ```
#[test]
fn answering_the_rules_list_grows_with_the_known_programs() {
    assert_time_grows_linearly(
        "49 folder answers beside many known programs, listing the answers",
        FIRST_PROGRAMS_PER_FOLDER,
        input_of_measured_programs,
        list_answers,
    );
}
