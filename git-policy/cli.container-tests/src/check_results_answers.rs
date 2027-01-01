//! What:
//!  The check answer names,
//!  task labels,
//!  record shapes and writers a gate's checks leave beside its log,
//!  exposed under the check result module prefix.
//! Why:
//!  The gate verdict sidecar already defines these records for its reader,
//!  and the check result group calls the same spelling rather than writing a second copy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './native-check-answers.ts';
//! ```

/// What:
///  Re-exports the task label,
///  named check list,
///  answer path and unit name helpers.
/// Why:
///  the check commands name their scopes and answer files with the same rules the verdict reader uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { answerFileNameOf, answersDirectoryOf, checksLogPathOf, checksUnitNameOf, namedChecks, scopeLabelOfTask } from './native-check-answers.ts';
/// ```
pub use crate::gate_verdict_check_answer_names::{
    answer_file_name_of,
    answers_directory_of,
    checks_log_path_of,
    checks_unit_name_of,
    named_checks,
    scope_label_of_task,
};
/// What:
///  Re-exports the answer record types and the schema and file name constants.
/// Why:
///  a check answer writer and its callers share the existing record shape and file spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { AnswersEnd, CheckAnswer, GateCheckAnswers, NamedCheck } from './native-check-answers.ts';
/// export { answersDirectorySuffix, checkAnswersSchemaVersion, endedAnswerFileName, startedAnswerFileName } from './native-check-answers.ts';
/// ```
pub use crate::gate_verdict_check_answer_types::{
    AnswersEnd,
    CheckAnswer,
    GateCheckAnswers,
    NamedCheck,
};
/// What:
///  Re-exports the three atomic record writers.
/// Why:
///  a run of checks leaves its start record,
///  one answer per check and its end record through these existing writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { writeAnswersEnded, writeAnswersStarted, writeCheckAnswerFile } from './native-check-answers.ts';
/// ```
pub use crate::gate_verdict_check_answer_write::{
    write_answers_ended,
    write_answers_started,
    write_check_answer_file,
};
/// What:
///  Re-exports the schema version and answer record file names.
/// Why:
///  a reader and a writer name the same files beside one gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { answersDirectorySuffix, checkAnswersSchemaVersion, endedAnswerFileName, startedAnswerFileName } from './native-check-answers.ts';
/// ```
pub use crate::gate_verdict_constants::{
    ANSWERS_DIRECTORY_SUFFIX,
    CHECK_ANSWERS_SCHEMA_VERSION,
    ENDED_ANSWER_FILE_NAME,
    RECORDED_CHECK_TASKS,
    STARTED_ANSWER_FILE_NAME,
};
