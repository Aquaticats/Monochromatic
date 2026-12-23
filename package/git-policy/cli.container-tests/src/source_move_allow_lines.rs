//! What:
//!  One allow-list line dispatched to the branch its first word names.
//! Why:
//!  Every line of `layout-allow-list/folder-rule.txt` is rewritten by exactly one branch,
//!  and a kind the tool cannot rewrite stops the move with a refusal naming the line and folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { allowLine } from './native-source-folder-move-the-allow-list-lines.ts';
//! ```

/// Import the per-line context builder.
use crate::source_move_allow_context::allow_line_context;
/// Import the line branch readers.
use crate::source_move_allow_folder_named::names_group_of_a_folder_inside_the_moved_one;
use crate::source_move_allow_group_lines::{
    a_group_file_line_of_the_moved_folder,
    a_names_group_line_of_the_moved_folder,
    a_names_group_line_that_names_the_moved_folder,
    a_summary_missing_line_that_names_the_moved_folder,
};
use crate::source_move_allow_link_lines::{
    a_glob_line_of_the_moved_folder,
    a_link_into_the_moved_folder,
    a_link_out_of_the_moved_folder,
};
use crate::source_move_allow_missing_lines::{
    a_missing_link_beside_the_moved_folder,
    a_missing_link_that_uses_the_moved_folder,
    a_missing_link_the_moved_folder_uses,
};
use crate::source_move_allow_model::{
    AllowLineAnswer,
    AllowLineOptions,
    AllowLineResult,
    MovedEnd,
    SplitUseLineInput,
    SummaryMissingLinesInput,
    no_allow_line_answer,
};
use crate::source_move_allow_proof::an_allow_list_line_the_move_cannot_write;
use crate::source_move_allow_summary_missing::summary_missing_lines;
use crate::source_move_allow_text::{
    SourceFolderMoveRefusalError,
    word_of,
};
use crate::source_move_allow_two_ended::a_two_ended_line_with_a_nested_end;
use crate::source_move_allow_use_proof::split_use_line;

/// The third word index a two-ended line writes its arrow at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIRD_WORD = 3;
/// ```
const THIRD_WORD: usize = 3;

/// The count of words a two-ended line writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_OF_A_TWO_ENDED_LINE = 4;
/// ```
const WORDS_OF_A_TWO_ENDED_LINE: usize = 4;

/// One line of the allow list,
/// rewritten by the branch its first word names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allowLine(options) { ... }
/// ```
pub fn allow_line(
    options: &AllowLineOptions,
) -> Result<AllowLineResult, SourceFolderMoveRefusalError> {
    let old_path: String = format!("src/{}", options.source_folder);
    let old_prefix: String = format!("{old_path}/");
    let uses_old_folder: bool = options.line.split(' ').any(|word| {
        return word == old_path.as_str() || word.starts_with(&old_prefix);
    });
    if !uses_old_folder {
        return Ok(no_allow_line_answer());
    }
    let words: Vec<String> = options
        .line
        .split(' ')
        .map(|word| return word.to_string())
        .collect();
    let first_word: &str = match words.first() {
        Some(found) => found.as_str(),
        None => "",
    };
    if (first_word == "uses" || first_word == "missing-link")
        && word_of(&words, 1)? == old_path
        && words.last().map(String::as_str) == Some(old_path.as_str())
    {
        return Ok(AllowLineResult::Answered(AllowLineAnswer {
            lines: Vec::new(),
            added: Vec::new(),
        }));
    }
    let context = allow_line_context(options.clone());
    let second: &str = context.second.as_str();
    if first_word == "missing-link"
        && words.get(2).map(String::as_str) == Some("->")
        && words.get(THIRD_WORD).map(String::as_str) == Some(old_path.as_str())
    {
        return Ok(AllowLineResult::Answered(
            a_missing_link_the_moved_folder_uses(&context),
        ));
    }
    if first_word == "missing-link"
        && words.get(2).map(String::as_str) == Some("->")
        && words.get(1).map(String::as_str) == Some(old_path.as_str())
    {
        return Ok(AllowLineResult::Answered(
            a_missing_link_that_uses_the_moved_folder(&context)?,
        ));
    }
    if first_word == "missing-link"
        && words.get(2).map(String::as_str) == Some(old_path.as_str())
    {
        return Ok(AllowLineResult::Answered(
            a_missing_link_beside_the_moved_folder(&context)?,
        ));
    }
    let uses_prefix: String = format!("{old_path}/uses/");
    if first_word == "link" && second.starts_with(&uses_prefix) {
        return Ok(AllowLineResult::Answered(
            a_link_out_of_the_moved_folder(&context),
        ));
    }
    let uses_suffix: String = format!("/uses/{}", options.old_folder);
    if first_word == "link" && second.ends_with(&uses_suffix) {
        return Ok(AllowLineResult::Answered(
            a_link_into_the_moved_folder(&context),
        ));
    }
    if first_word == "uses"
        && words.len() == WORDS_OF_A_TWO_ENDED_LINE
        && words.get(2).map(String::as_str) == Some("->")
        && words.get(THIRD_WORD).map(String::as_str) == Some(old_path.as_str())
    {
        let answer: AllowLineAnswer = split_use_line(&SplitUseLineInput {
            other: context.second.clone(),
            placements: options.placements.clone(),
            old_source_text: options.old_source_text.clone(),
            moved_end: MovedEnd::Right,
            folder_paths: options.folder_paths.clone(),
            split_indexes: options.split_indexes.clone(),
            source_root: options.source_root.clone(),
            level_take: options.level_take,
        });
        return Ok(AllowLineResult::Answered(answer));
    }
    if first_word == "uses"
        && words.len() == WORDS_OF_A_TWO_ENDED_LINE
        && words.get(2).map(String::as_str) == Some("->")
        && second == old_path
    {
        let other: String = word_of(&words, THIRD_WORD)?;
        let answer: AllowLineAnswer = split_use_line(&SplitUseLineInput {
            other,
            placements: options.placements.clone(),
            old_source_text: options.old_source_text.clone(),
            moved_end: MovedEnd::Left,
            folder_paths: options.folder_paths.clone(),
            split_indexes: options.split_indexes.clone(),
            source_root: options.source_root.clone(),
            level_take: options.level_take,
        });
        return Ok(AllowLineResult::Answered(answer));
    }
    if first_word == "names-group" && second.starts_with(&old_prefix) {
        let answer: Option<AllowLineAnswer> =
            names_group_of_a_folder_inside_the_moved_one(
                &context.words,
                &context.old_path,
                &options.source_folder,
                &options.placements,
                &options.new_source_text,
                &options.folder_paths,
                &options.source_root,
                options.level_take,
            )?;
        if let Some(found) = answer {
            return Ok(AllowLineResult::Answered(found));
        }
    }
    if first_word == "names-group" && second == old_path {
        return Ok(AllowLineResult::Answered(
            a_names_group_line_of_the_moved_folder(&context)?,
        ));
    }
    if first_word == "names-group"
        && words.get(2).map(String::as_str) == Some(old_path.as_str())
    {
        let answer: AllowLineResult =
            a_names_group_line_that_names_the_moved_folder(&context)?;
        if matches!(answer, AllowLineResult::Answered(_)) {
            return Ok(answer);
        }
    }
    if first_word == "summary-missing" && second == old_path {
        let answer: AllowLineResult =
            a_summary_missing_line_that_names_the_moved_folder(&context);
        if matches!(answer, AllowLineResult::Answered(_)) {
            return Ok(answer);
        }
    }
    if first_word == "summary-missing"
        && words.get(2).map(String::as_str) == Some(old_path.as_str())
    {
        let group_word: String = match words.get(1) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        let answer: AllowLineAnswer = summary_missing_lines(
            &SummaryMissingLinesInput {
                words: context.words.clone(),
                group: group_word,
                placements: options.placements.clone(),
                old_source_text: options.old_source_text.clone(),
                folder_paths: options.folder_paths.clone(),
                crate_root: options.crate_root.clone(),
                source_root: options.source_root.clone(),
                group_record: options.group.clone(),
                split_indexes: options.split_indexes.clone(),
                level_take: options.level_take,
            },
        );
        return Ok(AllowLineResult::Answered(answer));
    }
    if first_word == "group-file" && second == old_path {
        return Ok(AllowLineResult::Answered(
            a_group_file_line_of_the_moved_folder(&context)?,
        ));
    }
    if first_word == "unused-link" && second.starts_with(&uses_prefix) {
        return Ok(AllowLineResult::Answered(AllowLineAnswer {
            lines: Vec::new(),
            added: Vec::new(),
        }));
    }
    if first_word == "glob" && second.starts_with(&old_prefix) {
        return Ok(match a_glob_line_of_the_moved_folder(&context) {
            Some(answer) => AllowLineResult::Answered(answer),
            None => no_allow_line_answer(),
        });
    }
    if (first_word == "uses" || first_word == "missing-link")
        && words.get(2).map(String::as_str) == Some("->")
        && words.len() == WORDS_OF_A_TWO_ENDED_LINE
        && let Some(answer) = a_two_ended_line_with_a_nested_end(&context)
    {
        return Ok(AllowLineResult::Answered(answer));
    }
    return Err(SourceFolderMoveRefusalError::new(
        an_allow_list_line_the_move_cannot_write(&options.line, &old_path),
    ));
}
