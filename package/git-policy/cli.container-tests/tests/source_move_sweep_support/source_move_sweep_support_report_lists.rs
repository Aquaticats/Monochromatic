//! Test-only allow-list,
//! item-list,
//! check and commit report views.

use git_policy_cli_container_tests::source_move_sweep_report_views::{
    AddedAllowLineView,
    AllowListReportView,
    CheckView,
    CommitView,
    ItemListView,
    RenamedAllowLineView,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAddedAllowLine {
    pub line: String,
    pub used_by: Vec<String>,
    pub stood_before: Vec<String>,
}

impl AddedAllowLineView for TestAddedAllowLine {
    fn line(&self) -> &str {
        return self.line.as_str();
    }

    fn used_by(&self) -> &[String] {
        return self.used_by.as_slice();
    }

    fn stood_before(&self) -> &[String] {
        return self.stood_before.as_slice();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestRenamedAllowLine {
    pub from: String,
    pub to: Vec<String>,
}

impl RenamedAllowLineView for TestRenamedAllowLine {
    fn from(&self) -> &str {
        return self.from.as_str();
    }

    fn to(&self) -> &[String] {
        return self.to.as_slice();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestAllowListReport {
    pub path: String,
    pub before_lines: usize,
    pub after_lines: usize,
    pub renamed: Vec<TestRenamedAllowLine>,
    pub deleted: Vec<String>,
    pub added: Vec<TestAddedAllowLine>,
}

impl AllowListReportView for TestAllowListReport {
    type Added = TestAddedAllowLine;
    type Renamed = TestRenamedAllowLine;

    fn path(&self) -> &str {
        return self.path.as_str();
    }

    fn before_lines(&self) -> usize {
        return self.before_lines;
    }

    fn after_lines(&self) -> usize {
        return self.after_lines;
    }

    fn renamed(&self) -> &[Self::Renamed] {
        return self.renamed.as_slice();
    }

    fn deleted(&self) -> &[String] {
        return self.deleted.as_slice();
    }

    fn added(&self) -> &[Self::Added] {
        return self.added.as_slice();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestItemList {
    pub path: String,
    pub lines: usize,
    pub renamed: usize,
}

impl ItemListView for TestItemList {
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    fn lines(&self) -> usize {
        return self.lines;
    }

    fn renamed(&self) -> usize {
        return self.renamed;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCheck {
    pub command: String,
    pub exit_code: i32,
}

impl CheckView for TestCheck {
    fn command(&self) -> &str {
        return self.command.as_str();
    }

    fn exit_code(&self) -> i32 {
        return self.exit_code;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCommit {
    pub message: String,
    pub paths: Vec<String>,
    pub hash: String,
}

impl CommitView for TestCommit {
    fn message(&self) -> &str {
        return self.message.as_str();
    }

    fn paths(&self) -> &[String] {
        return self.paths.as_slice();
    }

    fn hash(&self) -> &str {
        return self.hash.as_str();
    }
}
