//! Test-only view values for captured report printer cases.

use git_policy_cli_container_tests::source_move_sweep_report_views::{
    IndexReportView,
    MovedPathView,
    RewrittenFileView,
    WidenedView,
    WideningView,
};
use git_policy_cli_container_tests::source_placement::{
    FilePlacement,
    SplitIndexPlacement,
};
use serde_json::Value;

pub fn text_of(
    value: &Value,
    key: &str,
) -> String {
    return value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
}

pub fn strings_of(
    value: &Value,
    key: &str,
) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    if let Some(items) = value.get(key).and_then(Value::as_array) {
        for item in items {
            texts.push(item.as_str().unwrap_or("").to_string());
        }
    }
    return texts;
}

pub fn number_of(
    value: &Value,
    key: &str,
) -> usize {
    return usize::try_from(value.get(key).and_then(Value::as_u64).unwrap_or(0))
        .unwrap_or(0);
}

pub fn placement_of(value: &Value) -> FilePlacement {
    return FilePlacement {
        source: text_of(value, "source"),
        module: text_of(value, "module"),
        target: text_of(value, "target"),
        target_module: text_of(value, "targetModule"),
        target_folder: text_of(value, "targetFolder"),
        module_path: text_of(value, "modulePath"),
        shelf: value
            .get("shelf")
            .and_then(Value::as_str)
            .map(str::to_string),
        crate_name: text_of(value, "crate"),
        rule: text_of(value, "rule"),
    };
}

pub fn split_of(value: &Value) -> SplitIndexPlacement {
    return SplitIndexPlacement {
        source: text_of(value, "source"),
        target_folder: text_of(value, "targetFolder"),
        target: text_of(value, "target"),
        module_path: text_of(value, "modulePath"),
        text: text_of(value, "text"),
        carried: strings_of(value, "carried"),
        reexported_names: strings_of(value, "reexportedNames"),
        old_paragraph: text_of(value, "oldParagraph"),
        old_note_after_the_list: text_of(value, "oldNoteAfterTheList"),
    };
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestMovedPath {
    pub from: String,
    pub to: String,
}

impl MovedPathView for TestMovedPath {
    fn from(&self) -> &str {
        return self.from.as_str();
    }

    fn to(&self) -> &str {
        return self.to.as_str();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestRewrittenFile {
    pub path: String,
    pub lines: Vec<usize>,
}

impl RewrittenFileView for TestRewrittenFile {
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    fn lines(&self) -> &[usize] {
        return self.lines.as_slice();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestIndexReport {
    pub path: String,
    pub block_order: Vec<String>,
    pub written_order: Vec<String>,
    pub wrote_list: bool,
    pub job_sentence: Option<String>,
    pub uses_row: Option<Vec<String>>,
}

impl IndexReportView for TestIndexReport {
    fn path(&self) -> &str {
        return self.path.as_str();
    }

    fn block_order(&self) -> &[String] {
        return self.block_order.as_slice();
    }

    fn written_order(&self) -> &[String] {
        return self.written_order.as_slice();
    }

    fn wrote_list(&self) -> bool {
        return self.wrote_list;
    }

    fn job_sentence(&self) -> Option<&str> {
        return self.job_sentence.as_deref();
    }

    fn uses_row(&self) -> Option<&[String]> {
        return self.uses_row.as_deref();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestWidened {
    pub file: String,
    pub line: usize,
    pub item: String,
    pub used_by: String,
    pub folder: String,
}

impl WidenedView for TestWidened {
    fn file(&self) -> &str {
        return self.file.as_str();
    }

    fn line(&self) -> usize {
        return self.line;
    }

    fn item(&self) -> &str {
        return self.item.as_str();
    }

    fn used_by(&self) -> &str {
        return self.used_by.as_str();
    }

    fn folder(&self) -> &str {
        return self.folder.as_str();
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestWidening {
    pub lines: usize,
    pub outside_tests: usize,
    pub fields: usize,
}

impl WideningView for TestWidening {
    fn lines(&self) -> usize {
        return self.lines;
    }

    fn outside_tests(&self) -> usize {
        return self.outside_tests;
    }

    fn fields(&self) -> usize {
        return self.fields;
    }
}
