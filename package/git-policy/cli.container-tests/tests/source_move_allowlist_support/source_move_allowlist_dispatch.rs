//! What:
//!  Dispatch the allow-list line,
//!  proof,
//!  folder and summary fixture requests to the Rust port.
//! Why:
//!  The replay compares one JSON outcome against the captured TypeScript value or refusal,
//!  using only the port's typed boundary functions and disposable fixtures.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // switch (request.operation) { case 'allowLine': return allowLine(...); ... }
//! ```

/// Import paths for disposable fixture roots.
use std::path::Path;
/// Import JSON values for requests and outcomes.
use serde_json::Value;
/// Import the ordered collections.
use git_policy_cli_container_tests::source_move_allow_collections::OrderedStringMap;
/// Import the allow-list line branches and dispatch.
use git_policy_cli_container_tests::source_move_allow_context::allow_line_context;
use git_policy_cli_container_tests::source_move_allow_folders::{
    entry_of,
    group_paths_of,
};
use git_policy_cli_container_tests::source_move_allow_group_lines::{
    a_group_file_line_of_the_moved_folder,
    a_names_group_line_that_names_the_moved_folder,
    a_summary_missing_line_that_names_the_moved_folder,
};
use git_policy_cli_container_tests::source_move_allow_lines::allow_line;
use git_policy_cli_container_tests::source_move_allow_model::{
    AllowLineProof,
    AllowLineResult,
    MovedEnd,
    NamesGroupProofInput,
    SplitUseLineInput,
    SummaryMissingLinesInput,
    UseProofInput,
};
use git_policy_cli_container_tests::source_move_allow_proof::{
    an_allow_list_line_the_move_cannot_write,
    line_may_stand,
    proved_allow_lines,
};
use git_policy_cli_container_tests::source_move_allow_refusal::SourceFolderMoveRefusalError;
use git_policy_cli_container_tests::source_move_allow_summary_missing::summary_missing_lines;
use git_policy_cli_container_tests::source_move_allow_text::{
    module_path_of_folder,
    text_names_folder,
};
use git_policy_cli_container_tests::source_move_allow_use_proof::{
    names_group_proof,
    split_use_line,
    use_proof,
};

use super::common::{
    json_of,
    refusal_outcome,
    success_outcome,
};
use super::dispatch_io::outcome_io;
use super::parse::{
    allow_options,
    group,
    map,
    placements,
    proofs,
    split_indexes,
    strings,
    text,
};

/// Run one captured request that the simple dispatch handles,
/// or delegate the graph half.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return { ok: true, value: await runOperation(request) }; } catch (error) { return { ok: false, error: { name: error.name, message: error.message } }; }
/// ```
pub fn outcome_of(
    request: &Value,
    root: &Path,
) -> Value {
    let operation: String = text(request, "operation");
    match operation.as_str() {
        "allowLine" => {
            let options = allow_options(request);
            return match allow_line(&options) {
                Ok(answer) => success_outcome(json_of(answer)),
                Err(error) => refusal_outcome(&error),
            };
        }
        "aGroupFileLineOfTheMovedFolder" => {
            let context = allow_line_context(allow_options(request));
            return match a_group_file_line_of_the_moved_folder(&context) {
                Ok(answer) => success_outcome(json_of(answer)),
                Err(error) => refusal_outcome(&error),
            };
        }
        "aSummaryMissingLineThatNamesTheMovedFolder" => {
            let context = allow_line_context(allow_options(request));
            let answer: AllowLineResult =
                a_summary_missing_line_that_names_the_moved_folder(&context);
            return success_outcome(json_of(answer));
        }
        "aNamesGroupLineThatNamesTheMovedFolder" => {
            let context = allow_line_context(allow_options(request));
            return match a_names_group_line_that_names_the_moved_folder(&context) {
                Ok(answer) => success_outcome(json_of(answer)),
                Err(error) => refusal_outcome(&error),
            };
        }
        "provedAllowLines" => {
            let lines: Vec<String> = strings(request.get("lines"));
            let proof_list: Vec<AllowLineProof> = proofs(request.get("proofs"));
            let answer = proved_allow_lines(&lines, &proof_list);
            return success_outcome(json_of(answer));
        }
        "lineMayStand" => {
            let stood: String = text(request, "stood");
            let next: String = text(request, "next");
            let proof = AllowLineProof {
                used_by: strings(request["proof"].get("usedBy")),
                stood_before: strings(request["proof"].get("stoodBefore")),
            };
            return success_outcome(Value::Bool(line_may_stand(
                &stood,
                &next,
                &proof,
            )));
        }
        "anAllowListLineTheMoveCannotWrite" => {
            let line: String = text(request, "line");
            let word: String = text(request, "word");
            return success_outcome(Value::String(
                an_allow_list_line_the_move_cannot_write(&line, &word),
            ));
        }
        "splitUseLine" => {
            let moved_end: MovedEnd = match text(request, "movedEnd").as_str() {
                "left" => MovedEnd::Left,
                _ => MovedEnd::Right,
            };
            let input = SplitUseLineInput {
                other: text(request, "other"),
                placements: placements(request.get("placements")),
                old_source_text: map(request.get("oldSourceText")),
                moved_end,
                folder_paths: map(request.get("folderPaths")),
                split_indexes: split_indexes(request.get("splitIndexes")),
                source_root: text(request, "sourceRoot"),
                level_take: request["levelTake"]
                    .as_bool()
                    .expect("levelTake is a boolean"),
            };
            return success_outcome(json_of(split_use_line(&input)));
        }
        "useProof" => {
            let moved_end: MovedEnd = match text(request, "movedEnd").as_str() {
                "left" => MovedEnd::Left,
                _ => MovedEnd::Right,
            };
            let below_only: bool = request
                .get("belowOnly")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let input = UseProofInput {
                placements: placements(request.get("placements")),
                old_source_text: map(request.get("oldSourceText")),
                folder: text(request, "folder"),
                target: text(request, "target"),
                moved_end,
                split_indexes: split_indexes(request.get("splitIndexes")),
                source_root: text(request, "sourceRoot"),
                below_only,
            };
            return success_outcome(json_of(use_proof(&input)));
        }
        "namesGroupProof" => {
            let input = NamesGroupProofInput {
                placements: placements(request.get("placements")),
                old_source_text: map(request.get("oldSourceText")),
                target: text(request, "target"),
                group_path: text(request, "groupPath"),
                source_root: text(request, "sourceRoot"),
            };
            return success_outcome(json_of(names_group_proof(&input)));
        }
        "summaryMissingLines" => {
            let input = SummaryMissingLinesInput {
                words: strings(request.get("words")),
                group: text(request, "group"),
                placements: placements(request.get("placements")),
                old_source_text: map(request.get("oldSourceText")),
                folder_paths: map(request.get("folderPaths")),
                crate_root: text(request, "crateRoot"),
                source_root: text(request, "sourceRoot"),
                group_record: group(&request["groupRecord"]),
                split_indexes: split_indexes(request.get("splitIndexes")),
                level_take: request["levelTake"]
                    .as_bool()
                    .expect("levelTake is a boolean"),
            };
            return success_outcome(json_of(summary_missing_lines(&input)));
        }
        "modulePathOfFolder" => {
            return success_outcome(Value::String(module_path_of_folder(
                &text(request, "path"),
                &text(request, "sourceRoot"),
            )));
        }
        "groupPathsOf" => {
            let found: Vec<String> = group_paths_of(
                &group(&request["group"]),
                &text(request, "sourceRoot"),
                request["levelTake"]
                    .as_bool()
                    .expect("levelTake is a boolean"),
            );
            return success_outcome(super::common::string_array(&found));
        }
        "entryOf" => {
            let groups: Vec<String> = strings(request.get("groups"));
            return success_outcome(Value::String(entry_of(
                &text(request, "path"),
                &groups,
            )));
        }
        "textNamesFolder" => {
            let source_paths: Vec<String> = strings(request.get("sourcePaths"));
            let folder_paths: OrderedStringMap<String> =
                map(request.get("folderPaths"));
            let found: bool = text_names_folder(
                &text(request, "text"),
                &text(request, "folder"),
                &text(request, "sourceRoot"),
                &source_paths,
                &folder_paths,
            );
            return success_outcome(Value::Bool(found));
        }
        _ => {
            if let Some(outcome) = outcome_io(operation.as_str(), request, root) {
                return outcome;
            }
            return refusal_outcome(&SourceFolderMoveRefusalError::new(format!(
                "unknown fixture operation {operation}"
            )));
        }
    }
}
