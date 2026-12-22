//! What:
//!  Contract test for a retired index's top doc returned without its file list.
//! Why:
//!  The captured TypeScript test keeps the paragraph,
//!  note and fence whole and leaves out the file list,
//!  and the split must keep that exact behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe(theTopDocWithoutTheList.name, { children: [ it(...) ] });
//! ```

/// Import exact corpus equality running.
use super::reference_corpus_tests::run_case;
/// Import the fixture case loader and string field helper.
use super::test_cases::{
    case_named,
    text_field,
};
/// Import the retired top-doc helper.
use crate::module_index_old_index_reading::the_top_doc_without_the_list;

#[test]
fn gives_back_a_retired_indexs_paragraph_and_fence_whole_and_leaves_its_file_list_out() {
    let fixture_case = case_named("ts-retired-top-doc");
    run_case(&fixture_case);
    let text: String = text_field(&fixture_case.input, "text");
    let top_doc: String = the_top_doc_without_the_list(&text);
    assert!(top_doc.contains("//!  The folder a move retires."));
    assert!(top_doc.contains("//! A note the folder writes after its list."));
    assert!(top_doc.contains("//! // a_folder/index.ts: one export per child folder below."));
    assert!(!top_doc.contains("a_file.rs"));
    assert!(!top_doc.contains("pub mod a_file;"));
    assert_eq!(top_doc.split("\n\n").count(), 3);
    for line in top_doc.split('\n') {
        assert!(line.is_empty() || line.starts_with("//!"), "{line}");
    }
}
