//! What:
//!     The rule core of wfwc:
//!     one kind of stored rule for a program file,
//!     a folder or visitors on a port,
//!     which answers apply,
//!     update following,
//!     the exact Windows rules that must exist and their conflicts,
//!     and the versioned JSON file that stores them.
//! Why:
//!     This piece has no Windows dependency,
//!     so every decision is tested on Linux before the Windows code uses it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `windows_path.rs`:
//!   Windows path text that compares without regard to letter case.
//! - `windows_programs.rs`:
//!   recognizing `svchost.exe` and `System` as Windows itself rather than an ordinary program file.
//! - `update_following.rs`:
//!   matching a program across version folder changes with the same valid signer.
//! - `rule.rs`:
//!   the one stored rule,
//!   its id,
//!   action,
//!   target,
//!   expiry,
//!   direction,
//!   protocol and networks.
//! - `left_alone.rs`:
//!   why an older rule or folder stayed untouched after take-over,
//!   as plain kinds and their person sentences.
//! - `rule_choice.rs`:
//!   turning one stored rule into the plain description screens read.
//! - `answer_name.rs`:
//!   the safe Windows rule name one stored answer gives its Windows rules.
//! - `answer_replacement.rs`:
//!   putting a new answer in place of the stored answer for the same thing.
//! - `precedence.rs`:
//!   the program and deepest folder answers that apply to a file.
//! - `windows_rules.rs`:
//!   exact Windows Firewall rules,
//!   conflicts,
//!   and the smallest additions and removals.
//! - `store.rs`:
//!   reading and atomically writing the one versioned JSON rules file.
//! - `word_lookup_types.rs`:
//!   the lookup inputs and results.
//! - `word_lookup_text.rs`:
//!   recognizing paths and numbers and comparing names.
//! - `word_lookup.rs`:
//!   finding which program file or folder one typed word means.
//! - `folder_permission_text.rs`:
//!   the sentences a person reads when wfwc checks who may change a folder.
//! - `screen/text.rs`:
//!   spoken counts and times,
//!   display width and safe external names.
//! - `screen/layout.rs`:
//!   emphasised spans,
//!   width wrapping and final colouring.
//! - `screen/layout/wrap.rs`:
//!   line wrapping and hanging detail columns.
//! - `screen/question.rs`:
//!   a screen's question and what each answer means.
//! - `screen.rs`:
//!   the screen value and its final rendering.
//! - `screen/values.rs`:
//!   the plain values every screen builder takes.
//! - `screen/rows.rs`:
//!   aligned numbered rows for stopped programs and program choices.
//! - `screen/rule_choices.rs`:
//!   descriptions and rows for existing firewall rule choices.
//! - `screen/rule_order.rs`:
//!   which stored answers the rules list shows first and the cap on unanswered answers.
//! - `screen/rule_rows.rs`:
//!   aligned stored rule rows and their details.
//! - `screen/unanswered_group.rs`:
//!   the compact group of answers nobody gave.
//! - `screen/rule_changes.rs`:
//!   changing an existing rule,
//!   its duration,
//!   port and audience choices.
//! - `screen/rule_change_confirmation.rs`:
//!   the question before a rule change and the refusal for a managed rule.
//! - `screen/stopped.rs`:
//!   the stopped list,
//!   first notices and lookup words.
//! - `screen/rules.rs`:
//!   the rules list,
//!   rule choices and deletion confirmation.
//! - `screen/changes.rs`:
//!   confirmations before a change,
//!   conflicts and undo.
//! - `screen/command_values.rs`:
//!   the plain setup and duration-change screen values.
//! - `screen/command_states.rs`:
//!   command states the recording does not show.
//! - `screen/setup_screens.rs`:
//!   the setup plan and what holds at the end.
//! - `screen/takeover_offer.rs`:
//!   the one-question offer to take an older wfwc's place.
//! - `screen/takeover_alerts.rs`:
//!   plain problem kinds from raw planner messages.
//! - `screen/takeover_refusals.rs`:
//!   refused plans and unreadable parts in plain words.
//! - `screen/takeover_outcomes.rs`:
//!   decline,
//!   non-terminal,
//!   not-built and doctor words.
//! - `screen/duration_confirmation.rs`:
//!   the question before changing how long one answer lasts.
//! - `screen/answer_deletion.rs`:
//!   forgetting one of the person's own program,
//!   folder or port answers.
//! - `screen/outcomes.rs`:
//!   permission,
//!   done,
//!   failure and nothing-to-undo screens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { WindowsPath } from './windows_path.ts';
//! export { followsUpdate } from './update_following.ts';
//! export { Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Protocol, Rule, Target, removeEnded } from './rule.ts';
//! export { windowsRuleName } from './answer_name.ts';
//! export { AnswerReplacement, ReplacedRule, putAnswer } from './answer_replacement.ts';
//! export { answersForFile } from './precedence.ts';
//! export { DesiredRules, PresentFile, RuleChanges, RuleConflict, WindowsRule, computeWindowsRules, planChanges, reconcile } from './windows_rules.ts';
//! export { StoredRules, StoreError, readRulesFile, writeRulesFile, RULES_FILE_VERSION } from './store.ts';
//! export { ExistingKind, ExistingPath, LookupInput, ProgramFile, ProgramMatch, ProgramSource, RefusedProgram, ResolvedWord } from './word_lookup_types.ts';
//! export { resolveWord } from './word_lookup.ts';
//! export * as screen from './screen.ts';
//! ```

/// What:
///     `mod answer_name` declares the file `src/answer_name.rs`,
///     which builds the safe Windows rule name one stored answer gives its Windows rules.
/// Why:
///     The Windows piece and the rule comparison both read this one name from the stored answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as answer_name from './answer_name.ts';
/// ```
pub mod answer_name;
/// What:
///     `mod answer_replacement` declares the file `src/answer_replacement.rs`,
///     which puts a new answer in place of the stored answer for the same thing.
/// Why:
///     It is public so commands can replace an answer and undo can restore what it replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as answer_replacement from './answer_replacement.ts';
/// ```
pub mod answer_replacement;
/// What:
///     `mod file_fingerprint` declares the file `src/file_fingerprint.rs`,
///     which fingerprints one program file's bytes.
/// Why:
///     The console and the raised part compare the service program by bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as file_fingerprint from './file_fingerprint.ts';
/// ```
pub mod file_fingerprint;
/// What:
///     `mod folder_permission_text` declares the sentences a person reads when wfwc checks who may change a folder.
/// Why:
///     The service and command share one owner of those words and one testdata file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as folder_permission_text from './folder_permission_text.ts';
/// ```
pub mod folder_permission_text;
/// What:
///     `mod install_layout` declares the install marker file name and texts this build owns.
/// Why:
///     Setup and take-over write the same marker into the install folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as install_layout from './install_layout.ts';
/// ```
pub mod install_layout;
/// What:
///     `pub mod left_alone` declares the left-alone reason kinds and their person sentences.
/// Why:
///     The service sends one reason kind over its read channel and the screens turn it into words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as leftAlone from './left_alone.ts';
/// ```
pub mod left_alone;
/// What:
///     `pub mod pop_up_text` declares the pop-up's labels,
///     sentences and diagnostics.
/// Why:
///     Rule core holds every word a person reads,
///     including the window's words and its testdata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pop_up_text from './pop_up_text.ts';
/// ```
pub mod pop_up_text;
/// What:
///     `mod precedence` declares the file `src/precedence.rs`,
///     which returns the answers that apply for one present file.
/// Why:
///     It is public so callers can explain which answers apply without computing Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as precedence from './precedence.ts';
/// ```
pub mod precedence;
/// What:
///     `mod rule` declares the file `src/rule.rs`,
///     which holds the one stored rule and its targets,
///     limits and expiry.
/// Why:
///     It is public so every command and the storage file use the same rule type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as rule from './rule.ts';
/// ```
pub mod rule;
/// What:
///     `mod rule_choice` declares the file `src/rule_choice.rs`,
///     which turns one stored rule into the plain description screens read.
/// Why:
///     It is public so commands and the service describe an answered rule the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as rule_choice from './rule_choice.ts';
/// ```
pub mod rule_choice;
/// What:
///     `mod screen` declares the file `src/screen.rs`,
///     the one place that writes every word a person reads.
/// Why:
///     It is public so every command shares the same screens,
///     emphasis and answer meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as screen from './screen.ts';
/// ```
pub mod screen;
/// What:
///     `pub mod signature` declares the three-case signature state type.
/// Why:
///     Present files and the signature cache need the same checked/unchecked distinction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as signature from './signature.ts';
/// ```
pub mod signature;
/// What:
///     `mod store` declares the file `src/store.rs`,
///     which reads and atomically writes the versioned JSON rules file.
/// Why:
///     It is public so the command and the service share one file format and refusal message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as store from './store.ts';
/// ```
pub mod store;
/// What:
///     `pub mod takeover_ending` declares the take-over ending names and their JSON line.
/// Why:
///     The service writes and the command reads one ending line with names defined in this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_ending from './takeover_ending.ts';
/// ```
pub mod takeover_ending;
/// What:
///     `pub mod takeover_failure_reason` declares the structured why of a failed step and its sentence.
/// Why:
///     The service sends it and the failure screen prints it as plain words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_failure_reason from './takeover_failure_reason.ts';
/// ```
pub mod takeover_failure_reason;
/// What:
///     `mod takeover_progress` declares the JSON progress line reader and progress state.
/// Why:
///     Reading each line and knowing rollback words is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as takeover_progress from './takeover_progress.ts';
/// ```
pub mod takeover_progress;
/// What:
///     `mod update_following` declares the file `src/update_following.rs`,
///     which decides whether a stored program rule follows a moved program.
/// Why:
///     It is public so callers can ask the update question directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as update_following from './update_following.ts';
/// ```
pub mod update_following;
/// What:
///     `mod windows_file_rules` declares the sibling file that builds the Windows rule for one program file
///     inside a folder answer.
/// Why:
///     `windows_rules.rs` calls it for every present file and stays under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as windows_file_rules from './windows_file_rules.ts';
/// ```
#[path = "windows_file_rules.rs"]
pub(crate) mod windows_file_rules;
/// What:
///     `mod windows_path` declares the file `src/windows_path.rs`,
///     which holds Windows paths as case-insensitive text.
/// Why:
///     It is public so callers can build paths and compare them with the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as windows_path from './windows_path.ts';
/// ```
pub mod windows_path;
/// What:
///     `mod windows_programs` declares the file `src/windows_programs.rs`,
///     which tells `svchost.exe` and `System` apart from ordinary program files.
/// Why:
///     Commands,
///     screens and the service ask this one module whether a program is Windows itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as windowsPrograms from './windows_programs.ts';
/// ```
pub mod windows_programs;
/// What:
///     `mod windows_rules` declares the file `src/windows_rules.rs`,
///     which computes exact Windows Firewall rules,
///     conflicts and their smallest changes.
/// Why:
///     It is public so the Windows piece receives only exact rules to add and remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as windows_rules from './windows_rules.ts';
/// ```
pub mod windows_rules;
/// What:
///     `mod word_lookup` declares the file `src/word_lookup.rs`,
///     which finds which program file or folder one typed word means.
/// Why:
///     It is public so the command and the pop-up resolve a typed word the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as word_lookup from './word_lookup.ts';
/// ```
pub mod word_lookup;
/// What:
///     `mod word_lookup_text` declares the file `src/word_lookup_text.rs`,
///     which recognizes paths and numbers and compares names.
/// Why:
///     It is public so the resolver and its tests reach the spelling checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as word_lookup_text from './word_lookup_text.ts';
/// ```
pub mod word_lookup_text;
/// What:
///     `mod word_lookup_types` declares the file `src/word_lookup_types.rs`,
///     which holds the lookup inputs,
///     the result shapes and the internal candidate order.
/// Why:
///     It is public so the lookup result types keep one home beside their resolver.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as word_lookup_types from './word_lookup_types.ts';
/// ```
pub mod word_lookup_types;

/// What:
///     `pub use answer_name::windows_rule_name` passes the Windows rule name builder at the crate root.
/// Why:
///     Callers name Windows rules for answers through this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { windowsRuleName } from './answer_name.ts';
/// ```
pub use answer_name::windows_rule_name;
/// What:
///     `put_answer` puts a new answer into the stored rules,
///     replacing the answer already there for the same thing.
///     `AnswerReplacement` and `ReplacedRule` record what it changed so undo can restore it.
/// Why:
///     Commands change an answer through this one function and undo restores what came back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerReplacement, ReplacedRule, putAnswer } from './answer_replacement.ts';
/// ```
pub use answer_replacement::{
    AnswerReplacement,
    ReplacedRule,
    put_answer,
};
/// What:
///     `FileFingerprint` is a file's byte length and SHA-256 digest;
///     `fingerprint_bytes` and `fingerprint_file` compute it from bytes or a path.
/// Why:
///     The console and the raised part compare the service program by its bytes through these names at the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FileFingerprint, fingerprintBytes, fingerprintFile } from './file_fingerprint.ts';
/// ```
pub use file_fingerprint::{
    FileFingerprint,
    fingerprint_bytes,
    fingerprint_file,
};
/// What:
///     `INSTALL_LAYOUT_MARKER_FILE` names the marker file,
///     its two text constants say setup finished or a take-over is under way,
///     and `InstallMarker`,
///     `classify_install_marker` and `install_marker_leads_to_plan` read a found marker back.
/// Why:
///     Setup writes the marker and every command that starts after it reads
///     the same file name and text from the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { INSTALL_LAYOUT_MARKER_FILE, INSTALL_LAYOUT_MARKER_TEXT, INSTALL_LAYOUT_TAKEOVER_TEXT,
///   InstallMarker, KEPT_OLDER_SUFFIX, classifyInstallMarker,
///   installMarkerLeadsToPlan } from './install_layout.ts';
/// ```
pub use install_layout::{
    INSTALL_LAYOUT_MARKER_FILE,
    INSTALL_LAYOUT_MARKER_TEXT,
    INSTALL_LAYOUT_TAKEOVER_TEXT,
    InstallMarker,
    KEPT_OLDER_SUFFIX,
    classify_install_marker,
    install_marker_leads_to_plan,
};
/// What:
///     The precedence question exported for callers that only need which answers apply.
/// Why:
///     The pop-up and `wfwc rules` can show all answers without reconciling Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ProgramPlace, answersForFile, answersForProgram } from './precedence.ts';
/// ```
pub use precedence::{
    ProgramPlace,
    answers_for_file,
    answers_for_program,
};
/// What:
///     The stored rule,
///     its action,
///     target,
///     expiry,
///     limits,
///     direction,
///     protocols,
///     networks and the ended-rule remover.
/// Why:
///     Commands build and filter stored rules through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Action, Direction, Expiry, Limit, Networks, PortLimit, PortProtocol, Protocol, Rule, Target, removeEnded } from './rule.ts';
/// ```
pub use rule::{
    Action,
    Direction,
    Expiry,
    Limit,
    Networks,
    PortLimit,
    PortProtocol,
    Protocol,
    Rule,
    Target,
    remove_ended,
};
/// What:
///     `rule_choice_from_rule` turns one stored rule into the plain description screens read.
/// Why:
///     Undo and rule screens describe a stored rule through one shared shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ruleChoiceFromRule } from './rule_choice.ts';
/// ```
pub use rule_choice::rule_choice_from_rule;
/// What:
///     The versioned rules file type,
///     its error and the read and write functions.
/// Why:
///     Every command loads and saves its rules through this one file format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { StoredRules, StoreError, readRulesFile, writeRulesFile, RULES_FILE_VERSION } from './store.ts';
/// ```
pub use store::{
    RULES_FILE_VERSION,
    StoreError,
    StoredRules,
    read_rules_file,
    write_rules_file,
};
/// What:
///     The take-over ending value,
///     its line formatters and its line reader exported at the crate root.
/// Why:
///     The service and the command share one definition of every ending name and its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { TakeoverEnding, TakeoverEndingDetails, TAKEOVER_ENDING_WHAT, formatTakeoverEndingLine, formatTakeoverEndingLineWithDetails, formatTakeoverEndingLineWithState, parseTakeoverEndingDetails, parseTakeoverEndingLine } from './takeover_ending.ts';
/// ```
pub use takeover_ending::{
    TAKEOVER_ENDING_WHAT,
    TakeoverEnding,
    TakeoverEndingDetails,
    format_takeover_ending_line,
    format_takeover_ending_line_with_details,
    format_takeover_ending_line_with_direction,
    format_takeover_ending_line_with_reasons,
    format_takeover_ending_line_with_state,
    parse_takeover_ending_details,
    parse_takeover_ending_line,
};
/// What:
///     `TakeoverFailureReason` is the structured why of a failed take-over step.
/// Why:
///     The service sends it in the ending line and the failure screen writes its plain sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { TakeoverFailureReason } from './takeover_failure_reason.ts';
/// ```
pub use takeover_failure_reason::TakeoverFailureReason;
/// What:
///     `TakeoverProgressLine` is one parsed JSON progress line,
///     `TakeoverProgressState` tracks the running take-over,
///     and `parse_takeover_progress_line` reads one line of text into them.
/// Why:
///     The console and the raised part read every service progress line through these names at the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { TakeoverProgressLine, TakeoverProgressState, parseTakeoverProgressLine } from './takeover_progress.ts';
/// ```
pub use takeover_progress::{
    TakeoverProgressLine,
    TakeoverProgressState,
    parse_takeover_progress_line,
};
/// What:
///     `follows_update` says whether a stored program rule follows a file
///     that moved to a new version folder under the same valid signer.
/// Why:
///     Callers ask the update question from the crate root without naming the update-following module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { followsUpdate } from './update_following.ts';
/// ```
pub use update_following::follows_update;
/// What:
///     `WindowsPath` is one Windows path stored as text whose equality and hash ignore letter case.
/// Why:
///     Callers build and compare paths from the crate root without naming the path module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WindowsPath } from './windows_path.ts';
/// ```
pub use windows_path::WindowsPath;
/// What:
///     `WindowsProgramRole`,
///     `windows_program_role`,
///     `is_shared_service_host`,
///     `is_windows_itself` and `is_never_asked_about` are the one classifier of Windows itself.
/// Why:
///     Every crate calls these names at the crate root to recognize `svchost.exe` and `System`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WindowsProgramRole, windowsProgramRole, isSharedServiceHost, isWindowsItself, isNeverAskedAbout, windowsItself } from './windows_programs.ts';
/// ```
pub use windows_programs::{
    WindowsProgramRole,
    is_never_asked_about,
    is_shared_service_host,
    is_windows_itself,
    windows_itself,
    windows_program_role,
};
/// What:
///     The exact Windows rule types,
///     conflicts,
///     desired rules and smallest-change functions.
/// Why:
///     The Windows piece applies only this list of exact additions and removals and shows conflicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { DesiredRules, PresentFile, RuleChanges, RuleConflict, WindowsRule, computeWindowsRules, planChanges, reconcile } from './windows_rules.ts';
/// ```
pub use windows_rules::{
    DesiredRules,
    PresentFile,
    RuleChanges,
    RuleConflict,
    Signature,
    WindowsRule,
    compute_windows_rules,
    plan_changes,
    reconcile,
};
/// What:
///     The lookup inputs,
///     the result of resolving one word and the function that resolves it.
/// Why:
///     Commands and screens share these names to find what a typed word means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ExistingKind, ExistingPath, LookupInput, ProgramFile, ProgramMatch, ProgramSource, RefusedProgram, ResolvedWord } from './word_lookup_types.ts';
/// export { resolveWord } from './word_lookup.ts';
/// ```
pub use word_lookup::{
    ExistingKind,
    ExistingPath,
    LookupInput,
    ProgramFile,
    ProgramMatch,
    ProgramSource,
    RefusedProgram,
    ResolvedWord,
    resolve_word,
};
