//! Test-only report record parsed from captured camelCase fixture JSON.
//!
//! It implements the narrow report view traits so printer cases reuse the
//! captured TypeScript report shapes without adding a production report type.

use crate::source_move_sweep_support_report_lists::{
    TestAllowListReport,
    TestCheck,
    TestCommit,
    TestItemList,
};
use crate::source_move_sweep_support_report_values::{
    TestIndexReport,
    TestMovedPath,
    TestRewrittenFile,
    TestWidened,
    TestWidening,
};
use git_policy_cli_container_tests::source_move_sweep_report_views::MoveReportView;
use git_policy_cli_container_tests::source_placement::{
    FilePlacement,
    RefusedFile,
    SplitIndexPlacement,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestMoveReport {
    pub dry_run: bool,
    pub nothing_to_move: bool,
    pub source_folder: String,
    pub target_folders: Vec<String>,
    pub placements: Vec<FilePlacement>,
    pub refused: Vec<RefusedFile>,
    pub moved: Vec<TestMovedPath>,
    pub rewritten: Vec<TestRewrittenFile>,
    pub index: Vec<TestIndexReport>,
    pub reported_target_folders: Vec<String>,
    pub split_indexes: Vec<SplitIndexPlacement>,
    pub removed: Vec<String>,
    pub formatted: Vec<String>,
    pub widened: Vec<TestWidened>,
    pub widening: TestWidening,
    pub start_commit: Option<String>,
    pub check: Option<TestCheck>,
    pub commit: Option<TestCommit>,
    pub allow_list: Option<TestAllowListReport>,
    pub item_list: Option<TestItemList>,
    pub level_take: Option<usize>,
}

impl MoveReportView for TestMoveReport {
    type AllowList = TestAllowListReport;
    type Check = TestCheck;
    type Commit = TestCommit;
    type Index = TestIndexReport;
    type ItemList = TestItemList;
    type MovedPath = TestMovedPath;
    type RewrittenFile = TestRewrittenFile;
    type Widened = TestWidened;
    type Widening = TestWidening;

    fn dry_run(&self) -> bool {
        return self.dry_run;
    }

    fn nothing_to_move(&self) -> bool {
        return self.nothing_to_move;
    }

    fn source_folder(&self) -> &str {
        return self.source_folder.as_str();
    }

    fn target_folders(&self) -> &[String] {
        return self.target_folders.as_slice();
    }

    fn placements(&self) -> &[FilePlacement] {
        return self.placements.as_slice();
    }

    fn refused(&self) -> &[RefusedFile] {
        return self.refused.as_slice();
    }

    fn moved(&self) -> &[Self::MovedPath] {
        return self.moved.as_slice();
    }

    fn rewritten(&self) -> &[Self::RewrittenFile] {
        return self.rewritten.as_slice();
    }

    fn index(&self) -> &[Self::Index] {
        return self.index.as_slice();
    }

    fn reported_target_folders(&self) -> &[String] {
        return self.reported_target_folders.as_slice();
    }

    fn split_indexes(&self) -> &[SplitIndexPlacement] {
        return self.split_indexes.as_slice();
    }

    fn removed(&self) -> &[String] {
        return self.removed.as_slice();
    }

    fn formatted(&self) -> &[String] {
        return self.formatted.as_slice();
    }

    fn widened(&self) -> &[Self::Widened] {
        return self.widened.as_slice();
    }

    fn widening(&self) -> &Self::Widening {
        return &self.widening;
    }

    fn start_commit(&self) -> Option<&str> {
        return self.start_commit.as_deref();
    }

    fn check(&self) -> Option<&Self::Check> {
        return self.check.as_ref();
    }

    fn commit(&self) -> Option<&Self::Commit> {
        return self.commit.as_ref();
    }

    fn allow_list(&self) -> Option<&Self::AllowList> {
        return self.allow_list.as_ref();
    }

    fn item_list(&self) -> Option<&Self::ItemList> {
        return self.item_list.as_ref();
    }

    fn level_take(&self) -> Option<usize> {
        return self.level_take;
    }
}
