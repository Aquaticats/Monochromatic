//! Rust sample records for the captured report and write plan wire shapes.

use git_policy_cli_container_tests::source_move_model_records::AllowListPlan;
use git_policy_cli_container_tests::source_move_model_records::CarriedFolder;
use git_policy_cli_container_tests::source_move_model_records::MadeLink;
use git_policy_cli_container_tests::source_move_model_records::MovedPath;
use git_policy_cli_container_tests::source_move_model_records::OldTopDocsPage;
use git_policy_cli_container_tests::source_move_model_records::PathRewrite;
use git_policy_cli_container_tests::source_move_model_records::WritePlan;
use git_policy_cli_container_tests::source_move_model_records::WritePlanItemList;
use git_policy_cli_container_tests::source_move_model_report_records::AddedAllowLine;
use git_policy_cli_container_tests::source_move_model_report_records::AllowListRenamedLine;
use git_policy_cli_container_tests::source_move_model_report_records::AllowListReport;
use git_policy_cli_container_tests::source_move_model_report_records::IndexReport;
use git_policy_cli_container_tests::source_move_model_report_records::LevelTake;
use git_policy_cli_container_tests::source_move_model_report_records::MoveCheckReport;
use git_policy_cli_container_tests::source_move_model_report_records::MoveCommitReport;
use git_policy_cli_container_tests::source_move_model_report_records::MoveReport;
use git_policy_cli_container_tests::source_move_model_report_records::ReportItemList;
use git_policy_cli_container_tests::source_move_model_report_records::RewrittenFile;
use git_policy_cli_container_tests::source_move_model_report_records::Widened;
use git_policy_cli_container_tests::source_move_model_report_records::WidenedField;
use git_policy_cli_container_tests::source_move_model_report_records::WideningSummary;
use git_policy_cli_container_tests::source_placement::FilePlacement;
use git_policy_cli_container_tests::source_placement::RefusedFile;
use git_policy_cli_container_tests::source_placement::SplitIndexPlacement;
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// The sample placement every shape uses.
pub fn sample_placement() -> FilePlacement {
    return FilePlacement {
        source: "native/source_folder/alpha.rs".to_string(),
        module: "alpha".to_string(),
        target: "native/target_folder/alpha.rs".to_string(),
        target_module: "alpha".to_string(),
        target_folder: "target_folder".to_string(),
        module_path: "target_folder".to_string(),
        shelf: None,
        crate_name: "cli".to_string(),
        rule: "the planning data's row for this module".to_string(),
    };
}

/// The sample split index every shape embeds.
pub fn sample_split_index() -> SplitIndexPlacement {
    return SplitIndexPlacement {
        source: "native/source_folder/mod.rs".to_string(),
        target_folder: "target_folder".to_string(),
        target: "native/target_folder/mod.rs".to_string(),
        module_path: "target_folder".to_string(),
        text: "pub mod alpha;\n".to_string(),
        carried: vec!["pub mod alpha;".to_string()],
        reexported_names: vec!["Alpha".to_string()],
        old_paragraph: "//! What:\n//!  The fixture.".to_string(),
        old_note_after_the_list: String::new(),
    };
}

/// The sample allow-list report both reports share.
pub fn sample_allow_report() -> AllowListReport {
    let mut before: BTreeMap<String, usize> = BTreeMap::new();
    before.insert("uses".to_string(), 2);
    let mut after: BTreeMap<String, usize> = BTreeMap::new();
    after.insert("uses".to_string(), 3);
    return AllowListReport {
        path: "layout-allow-list/folder-rule.txt".to_string(),
        before_lines: 2,
        after_lines: 3,
        before_by_first_word: before,
        after_by_first_word: after,
        renamed: vec![AllowListRenamedLine {
            from: "src/native/source_folder".to_string(),
            to: vec!["src/native/target_folder".to_string()],
        }],
        deleted: vec!["src/native/source_folder/deleted".to_string()],
        added: vec![AddedAllowLine {
            line: "uses src/native/target_folder -> src/native/other".to_string(),
            used_by: vec!["native/target_folder/alpha.rs".to_string()],
            stood_before: vec!["native/source_folder/alpha.rs".to_string()],
        }],
    };
}

/// The sample index report both reports share.
pub fn sample_index_report() -> IndexReport {
    return IndexReport {
        path: "src/native/target_folder/mod.rs".to_string(),
        block_order: vec!["alpha.rs".to_string(), "beta.rs".to_string()],
        written_order: vec!["alpha.rs".to_string(), "beta.rs".to_string()],
        wrote_list: true,
        job_sentence: Some("The fixture folder.".to_string()),
        uses_row: Some(vec!["native/source_folder".to_string()]),
    };
}

/// The sample widened items both reports share.
pub fn sample_widened() -> Vec<Widened> {
    return vec![Widened {
        file: "src/native/source_folder/alpha.rs".to_string(),
        line: 4,
        item: "Alpha".to_string(),
        used_by: "src/native/target_folder/beta.rs".to_string(),
        folder: "target_folder".to_string(),
    }];
}

/// The sample widened fields both reports share.
pub fn sample_widened_fields() -> Vec<WidenedField> {
    return vec![WidenedField {
        file: "src/native/source_folder/alpha.rs".to_string(),
        line: 6,
        type_name: "Alpha".to_string(),
    }];
}

/// The sample widening summary both reports share.
pub fn sample_widening() -> WideningSummary {
    return WideningSummary {
        lines: 2,
        outside_tests: 1,
        fields: 1,
    };
}

/// The sample move report.
pub fn sample_move_report() -> MoveReport {
    return MoveReport {
        dry_run: false,
        level_take: Some(LevelTake {
            entries: 3,
        }),
        nothing_to_move: false,
        source_folder: "native/source_folder".to_string(),
        target_folders: vec!["target_folder".to_string()],
        placements: vec![sample_placement()],
        refused: vec![RefusedFile {
            source: "native/x.rs".to_string(),
            message: "the refusal sentence".to_string(),
        }],
        moved: vec![MovedPath {
            from: "src/native/source_folder/alpha.rs".to_string(),
            to: "src/native/target_folder/alpha.rs".to_string(),
        }],
        rewritten: vec![RewrittenFile {
            path: "src/native/lib.rs".to_string(),
            lines: vec![1, 3],
        }],
        allow_list: Some(sample_allow_report()),
        item_list: Some(ReportItemList {
            path: "items.txt".to_string(),
            lines: 12,
            renamed: 2,
        }),
        index: vec![sample_index_report()],
        reported_target_folders: vec!["target_folder".to_string()],
        split_indexes: vec![sample_split_index()],
        removed: vec!["src/native/source_folder/mod.rs".to_string()],
        formatted: vec!["src/native/target_folder/alpha.rs".to_string()],
        widened: sample_widened(),
        widened_fields: sample_widened_fields(),
        widening: sample_widening(),
        start_commit: Some("0123456789abcdef0123456789abcdef01234567".to_string()),
        check: Some(MoveCheckReport {
            command: "cargo check".to_string(),
            exit_code: 0,
        }),
        commit: Some(MoveCommitReport {
            message: "refactor(cli): the fixture moves".to_string(),
            paths: vec!["src/native/target_folder/alpha.rs".to_string()],
            hash: "fedcba9876543210fedcba9876543210fedcba98".to_string(),
        }),
    };
}

/// The sample write plan.
pub fn sample_write_plan() -> WritePlan {
    let mut folder_paths: BTreeMap<String, String> = BTreeMap::new();
    folder_paths.insert("target_folder".to_string(), "target_folder".to_string());
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    texts.insert(
        "src/target_folder/alpha.rs".to_string(),
        "//! Alpha.\n".to_string(),
    );
    let mut child_folders: BTreeSet<String> = BTreeSet::new();
    child_folders.insert("child_folder".to_string());
    return WritePlan {
        source_root: "native".to_string(),
        level_take: true,
        folder_paths,
        moved: vec![MovedPath {
            from: "src/native/source_folder/alpha.rs".to_string(),
            to: "src/target_folder/alpha.rs".to_string(),
        }],
        rewritten: vec![RewrittenFile {
            path: "src/native/lib.rs".to_string(),
            lines: vec![2],
        }],
        texts,
        allow_list: Some(AllowListPlan {
            path: "layout-allow-list/folder-rule.txt".to_string(),
            text: "uses src/target_folder\n".to_string(),
            report: sample_allow_report(),
        }),
        item_list: Some(WritePlanItemList {
            path: "items.txt".to_string(),
            text: "target_folder::alpha\n".to_string(),
            lines: 1,
            renamed: 1,
        }),
        index: vec![sample_index_report()],
        split_indexes: vec![sample_split_index()],
        removed: vec!["src/native/source_folder/mod.rs".to_string()],
        links_made: vec![MadeLink {
            path: "src/native/target_folder/uses/testing".to_string(),
            to: "native/testing".to_string(),
        }],
        removed_links: vec!["src/native/source_folder/uses/old".to_string()],
        widened: sample_widened(),
        widened_fields: sample_widened_fields(),
        widening: sample_widening(),
        old_top_docs: Some(OldTopDocsPage {
            path: "doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md".to_string(),
            text: "//! old\n".to_string(),
            paragraphs: 1,
        }),
        carried: vec![CarriedFolder {
            from: "source_folder".to_string(),
            path_under_src: "native/source_folder".to_string(),
            to: vec!["src/target_folder/".to_string()],
            under: vec!["src/native/source_folder".to_string()],
        }],
        rewrites: vec![PathRewrite {
            from: "src/native/source_folder/alpha.rs".to_string(),
            to: "src/target_folder/alpha.rs".to_string(),
            a_whole_path: None,
            a_list_of_every_target_folder: None,
        }],
        child_folders,
    };
}
