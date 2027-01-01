//! What:
//!  Exact-equality dispatch for the captured line,
//!  renamer,
//!  carrying and refusal operations.
//! Why:
//!  The reference corpus covers every helper exported by the module group,
//!  and splitting the dispatch keeps each test file short while every case is still compared.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // switch (testCase.operation) { case 'modDeclarationOf': ... }
//! ```

/// Import the fixture helpers.
use super::test_cases::{
    FixtureCase,
    assert_same,
    expected,
    number_field,
    placements_from_value,
    string_list_field,
    text_field,
};
/// Import the carrying readers and their answers.
use crate::module_index_carried_items::carried_items_of;
/// Import the entry carrying readers:
/// whole carried entries,
/// and the module each file belongs to.
use crate::module_index_entry_carrying::{
    carried_entries_of,
    module_of_file_of,
};
/// Import the reader that returns the path a fenced block belongs to.
use crate::module_index_item_carrying::path_of_block;
/// Import the identifier and line predicate readers.
use crate::module_index_line_declarations::{
    mod_declaration_of,
    path_value_in,
    read_use_item,
    use_line_of,
    use_module_of,
};
/// Import the identifier and line record types and the small line-text readers the helper cases call directly.
use crate::module_index_line_text::{
    Identifier,
    UseItem,
    UseLine,
    backticked_name,
    doc_words,
    identifier_at,
    is_blank_doc_line,
    is_continuation_line,
    is_doc_line,
    is_entry_line,
    is_fence_opening,
    paragraph_words,
    skip_spaces,
    visibility_end,
};
/// Import the old index parser and re-export name reader.
/// Import the old index parser and re-export name reader.
use crate::module_index_old_index_reading::parse_old_index;
/// Import the parsed-index,
/// finding and unsplit-line records.
use crate::module_index_parts::{
    LineFinding,
    ParsedOldIndex,
    UnsplitLine,
};
/// Import the answers the two carrying readers give,
/// so a case's expected record can be typed into them.
use crate::module_index_reading_parts::{
    CarriedEntriesAnswer,
    CarriedItemsAnswer,
};
/// Import the reader that lists the names one `use` line re-exports.
use crate::module_index_reexports::reexported_names_of;
/// Import the refusal sentence helpers.
use crate::module_index_refusal_sentences::{
    findings_of,
    unsplit_line,
};
/// Import the renamers.
use crate::module_index_renaming::{
    declaration_renamed,
    entry_renamed,
    fence_for,
    path_renamed,
    use_renamed,
};
/// Import ordered maps for one expected map comparison.
use std::collections::BTreeMap;

/// Compare one actual record against its typed expected fixture record.
fn same<T: std::fmt::Debug + PartialEq + serde::de::DeserializeOwned>(
    actual: T,
    fixture_case: &FixtureCase,
) {
    assert_same(actual, fixture_case);
}

/// Run one captured helper operation on its input and compare the typed answer.
pub(super) fn run_helper_case(fixture_case: &FixtureCase) {
    let input = &fixture_case.input;
    match fixture_case.operation.as_str() {
        "modDeclarationOf" => {
            let line: String = text_field(input, "line");
            same(mod_declaration_of(&line), fixture_case);
        }
        "useLineOf" => {
            let line: String = text_field(input, "line");
            let info: UseLine = use_line_of(&line);
            same(info, fixture_case);
        }
        "readUseItem" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            let from: usize = number_field(input, "from");
            let item: UseItem = read_use_item(&lines, from);
            same(item, fixture_case);
        }
        "useModuleOf" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            same(use_module_of(&lines), fixture_case);
        }
        "reexportedNamesOf" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            let module: String = text_field(input, "module");
            same(reexported_names_of(&lines, &module), fixture_case);
        }
        "pathValueIn" => {
            let line: String = text_field(input, "line");
            same(path_value_in(&line), fixture_case);
        }
        "identifierAt" => {
            let text: String = text_field(input, "text");
            let from: usize = number_field(input, "from");
            let identifier: Identifier = identifier_at(&text, from);
            same(identifier, fixture_case);
        }
        "skipSpaces" => {
            let text: String = text_field(input, "text");
            let from: usize = number_field(input, "from");
            same(skip_spaces(&text, from), fixture_case);
        }
        "visibilityEnd" => {
            let text: String = text_field(input, "text");
            let from: usize = number_field(input, "from");
            same(visibility_end(&text, from), fixture_case);
        }
        "isBlankDocLine" => {
            let line: String = text_field(input, "line");
            same(is_blank_doc_line(&line), fixture_case);
        }
        "isDocLine" => {
            let line: String = text_field(input, "line");
            same(is_doc_line(&line), fixture_case);
        }
        "docWords" => {
            let line: String = text_field(input, "line");
            same(doc_words(&line), fixture_case);
        }
        "paragraphWords" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            same(paragraph_words(&lines), fixture_case);
        }
        "isFenceOpening" => {
            let line: String = text_field(input, "line");
            same(is_fence_opening(&line), fixture_case);
        }
        "isEntryLine" => {
            let line: String = text_field(input, "line");
            same(is_entry_line(&line), fixture_case);
        }
        "isContinuationLine" => {
            let line: String = text_field(input, "line");
            same(is_continuation_line(&line), fixture_case);
        }
        "backtickedName" => {
            let text: String = text_field(input, "text");
            same(backticked_name(&text), fixture_case);
        }
        "declarationRenamed" => {
            let declaration: String = text_field(input, "declaration");
            let name: String = text_field(input, "name");
            let target_module: String = text_field(input, "targetModule");
            same(
                declaration_renamed(&declaration, &name, &target_module),
                fixture_case,
            );
        }
        "pathRenamed" => {
            let line: String = text_field(input, "line");
            let target_module: String = text_field(input, "targetModule");
            same(path_renamed(&line, &target_module), fixture_case);
        }
        "useRenamed" => {
            let lines: Vec<String> = string_list_field(input, "lines");
            let module: String = text_field(input, "module");
            let target_module: String = text_field(input, "targetModule");
            same(use_renamed(&lines, &module, &target_module), fixture_case);
        }
        "entryRenamed" => {
            let line: String = text_field(input, "line");
            let file: String = text_field(input, "file");
            let target_module: String = text_field(input, "targetModule");
            same(entry_renamed(&line, &file, &target_module), fixture_case);
        }
        "fenceFor" => {
            let fence: Vec<String> = string_list_field(input, "fence");
            let old_folder: String = text_field(input, "oldFolderName");
            let target_folder: String = text_field(input, "targetFolder");
            same(fence_for(&fence, &old_folder, &target_folder), fixture_case);
        }
        "moduleOfFileOf" => {
            let text: String = text_field(input, "text");
            let parsed: ParsedOldIndex = parse_old_index(&text);
            let actual_map: BTreeMap<String, String> = module_of_file_of(&parsed);
            let pairs: Vec<(String, String)> = expected(fixture_case);
            let wanted_map: BTreeMap<String, String> = pairs.into_iter().collect();
            assert_eq!(actual_map, wanted_map, "{}", fixture_case.name);
        }
        "pathOfBlock" => {
            let block: Vec<String> = string_list_field(input, "block");
            same(path_of_block(&block), fixture_case);
        }
        "carriedItemsOf" => {
            let text: String = text_field(input, "text");
            let parsed: ParsedOldIndex = parse_old_index(&text);
            let placements = placements_from_value(&input["placements"]);
            let every_target: Vec<String> = string_list_field(input, "everyTargetFolder");
            let folder_path: String = text_field(input, "folderPath");
            let answer: CarriedItemsAnswer =
                carried_items_of(&parsed, &placements, &every_target, &folder_path);
            same(answer, fixture_case);
        }
        "carriedEntriesOf" => {
            let text: String = text_field(input, "text");
            let parsed: ParsedOldIndex = parse_old_index(&text);
            let placements = placements_from_value(&input["placements"]);
            let module_of_file: BTreeMap<String, String> = module_of_file_of(&parsed);
            let answer: CarriedEntriesAnswer =
                carried_entries_of(&parsed, &placements, &module_of_file);
            same(answer, fixture_case);
        }
        "unsplitLine" => {
            let finding: LineFinding =
                serde_json::from_value(input["finding"].clone()).expect("finding is typed");
            let folder: String = text_field(input, "folder");
            let line: UnsplitLine = unsplit_line(&finding, &folder);
            same(line, fixture_case);
        }
        "findingsOf" => {
            let findings: Vec<LineFinding> =
                serde_json::from_value(input["findings"].clone()).expect("findings are typed");
            let folder: String = text_field(input, "folder");
            let lines: Vec<UnsplitLine> = findings_of(&findings, &folder);
            same(lines, fixture_case);
        }
        other => panic!("helper corpus runner does not handle operation '{other}'"),
    }
}
