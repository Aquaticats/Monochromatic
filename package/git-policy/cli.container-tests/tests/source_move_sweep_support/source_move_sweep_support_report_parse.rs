//! Test-only parser for captured camelCase report fixture records.

use crate::source_move_sweep_support_report::TestMoveReport;
use crate::source_move_sweep_support_report_lists::{
    TestAddedAllowLine,
    TestAllowListReport,
    TestCheck,
    TestCommit,
    TestItemList,
    TestRenamedAllowLine,
};
use crate::source_move_sweep_support_report_values::{
    TestIndexReport,
    TestMovedPath,
    TestRewrittenFile,
    TestWidened,
    TestWidening,
    number_of,
    placement_of,
    split_of,
    strings_of,
    text_of,
};
use git_policy_cli_container_tests::source_placement::{
    FilePlacement,
    RefusedFile,
    SplitIndexPlacement,
};
use serde_json::Value;

pub fn parse_move_report(value: &Value) -> TestMoveReport {
    let mut placements: Vec<FilePlacement> = Vec::new();
    if let Some(items) = value.get("placements").and_then(Value::as_array) {
        for item in items {
            placements.push(placement_of(item));
        }
    }
    let mut refused: Vec<RefusedFile> = Vec::new();
    if let Some(items) = value.get("refused").and_then(Value::as_array) {
        for item in items {
            refused.push(RefusedFile {
                source: text_of(item, "source"),
                message: text_of(item, "message"),
            });
        }
    }
    let mut moved: Vec<TestMovedPath> = Vec::new();
    if let Some(items) = value.get("moved").and_then(Value::as_array) {
        for item in items {
            moved.push(TestMovedPath {
                from: text_of(item, "from"),
                to: text_of(item, "to"),
            });
        }
    }
    let mut rewritten: Vec<TestRewrittenFile> = Vec::new();
    if let Some(items) = value.get("rewritten").and_then(Value::as_array) {
        for item in items {
            let mut lines: Vec<usize> = Vec::new();
            if let Some(numbers) = item.get("lines").and_then(Value::as_array) {
                for number in numbers {
                    lines.push(
                        usize::try_from(number.as_u64().unwrap_or(0)).unwrap_or(0),
                    );
                }
            }
            rewritten.push(TestRewrittenFile {
                path: text_of(item, "path"),
                lines,
            });
        }
    }
    let mut index: Vec<TestIndexReport> = Vec::new();
    if let Some(items) = value.get("index").and_then(Value::as_array) {
        for item in items {
            let uses_row: Option<Vec<String>> = item
                .get("usesRow")
                .and_then(Value::as_array)
                .map(|_row| return strings_of(item, "usesRow"));
            index.push(TestIndexReport {
                path: text_of(item, "path"),
                block_order: strings_of(item, "blockOrder"),
                written_order: strings_of(item, "writtenOrder"),
                wrote_list: item
                    .get("wroteList")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                job_sentence: item
                    .get("jobSentence")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                uses_row,
            });
        }
    }
    let mut split_indexes: Vec<SplitIndexPlacement> = Vec::new();
    if let Some(items) = value.get("splitIndexes").and_then(Value::as_array) {
        for item in items {
            split_indexes.push(split_of(item));
        }
    }
    let mut widened: Vec<TestWidened> = Vec::new();
    if let Some(items) = value.get("widened").and_then(Value::as_array) {
        for item in items {
            widened.push(TestWidened {
                file: text_of(item, "file"),
                line: number_of(item, "line"),
                item: text_of(item, "item"),
                used_by: text_of(item, "usedBy"),
                folder: text_of(item, "folder"),
            });
        }
    }
    let widening_value: &Value = value.get("widening").unwrap_or(&Value::Null);
    let allow_list: Option<TestAllowListReport> = value.get("allowList").map(|entry| {
        let mut renamed: Vec<TestRenamedAllowLine> = Vec::new();
        if let Some(items) = entry.get("renamed").and_then(Value::as_array) {
            for item in items {
                renamed.push(TestRenamedAllowLine {
                    from: text_of(item, "from"),
                    to: strings_of(item, "to"),
                });
            }
        }
        let mut added: Vec<TestAddedAllowLine> = Vec::new();
        if let Some(items) = entry.get("added").and_then(Value::as_array) {
            for item in items {
                added.push(TestAddedAllowLine {
                    line: text_of(item, "line"),
                    used_by: strings_of(item, "usedBy"),
                    stood_before: strings_of(item, "stoodBefore"),
                });
            }
        }
        return TestAllowListReport {
            path: text_of(entry, "path"),
            before_lines: number_of(entry, "beforeLines"),
            after_lines: number_of(entry, "afterLines"),
            renamed,
            deleted: strings_of(entry, "deleted"),
            added,
        };
    });
    let item_list: Option<TestItemList> = value.get("itemList").map(|entry| {
        return TestItemList {
            path: text_of(entry, "path"),
            lines: number_of(entry, "lines"),
            renamed: number_of(entry, "renamed"),
        };
    });
    let check: Option<TestCheck> = value.get("check").map(|entry| {
        // The captured exit code converted into a signed status.
        let exit_code: i32 = i32::try_from(entry.get("exitCode").and_then(Value::as_i64).unwrap_or(0))
            .unwrap_or(i32::MAX);
        return TestCheck {
            command: text_of(entry, "command"),
            exit_code,
        };
    });
    let commit: Option<TestCommit> = value.get("commit").map(|entry| {
        return TestCommit {
            message: text_of(entry, "message"),
            paths: strings_of(entry, "paths"),
            hash: text_of(entry, "hash"),
        };
    });
    let level_take: Option<usize> = value
        .get("levelTake")
        .and_then(|entry| return entry.get("entries"))
        .and_then(Value::as_u64)
        .and_then(|count| return usize::try_from(count).ok());
    return TestMoveReport {
        dry_run: value
            .get("dryRun")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        nothing_to_move: value
            .get("nothingToMove")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        source_folder: text_of(value, "sourceFolder"),
        target_folders: strings_of(value, "targetFolders"),
        placements,
        refused,
        moved,
        rewritten,
        index,
        reported_target_folders: strings_of(value, "reportedTargetFolders"),
        split_indexes,
        removed: strings_of(value, "removed"),
        formatted: strings_of(value, "formatted"),
        widened,
        widening: TestWidening {
            lines: number_of(widening_value, "lines"),
            outside_tests: number_of(widening_value, "outsideTests"),
            fields: number_of(widening_value, "fields"),
        },
        start_commit: value
            .get("startCommit")
            .and_then(Value::as_str)
            .map(str::to_string),
        check,
        commit,
        allow_list,
        item_list,
        level_take,
    };
}
