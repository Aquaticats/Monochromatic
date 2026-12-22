//! What:
//!  Extra edge cases and fixture index digest checks for the split module
//!  export capture.
//! Why:
//!  The captured index is checked without reading the host checkout,
//!  and the extra cases cover malformed and empty inputs beside the named suite.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(moduleShapeOf({ text })).toEqual(shape);
//! ```

/// Import the line-preserving blanking adapter.
use crate::blanking::blank_non_code_preserving_lines;
/// Import the extra document and index verification helpers.
use crate::support::{
    ExtraCasesDocument,
    extra_cases_document,
    verify_fixture_index,
};
/// Import the inline module shape reader.
use git_policy_cli_container_tests::split_module_exports_inline_modules_in_a_text::module_shape_of;
/// Import the re-export path reader and its borrowed input record.
use git_policy_cli_container_tests::split_module_exports_whether_a_path_stays_inside_a_body::{
    ReExportPath,
    re_exports_a_name_of_an_inline_module,
};

#[test]
fn fixture_index_digests_match_the_committed_cases() {
    verify_fixture_index();
}

#[test]
fn extra_module_shape_cases_match_the_capture() {
    let document: ExtraCasesDocument = extra_cases_document();
    for extra_case in document.module_shape_of {
        let actual = module_shape_of(&extra_case.text);
        assert_eq!(actual, extra_case.shape, "shape case {}", extra_case.name);
    }
}

#[test]
fn extra_re_export_path_cases_match_the_capture() {
    let document: ExtraCasesDocument = extra_cases_document();
    for extra_case in document.re_exports {
        let actual: bool = re_exports_a_name_of_an_inline_module(ReExportPath {
            code: &extra_case.code,
            at: extra_case.at,
            enclosing: extra_case.enclosing,
            shape: &extra_case.shape,
        });
        assert_eq!(
            actual, extra_case.result,
            "re-export case {}",
            extra_case.name
        );
    }
}

#[test]
fn extra_blanking_cases_match_the_capture() {
    let document: ExtraCasesDocument = extra_cases_document();
    for extra_case in document.text_outside {
        let actual: String = blank_non_code_preserving_lines(&extra_case.text);
        assert_eq!(actual, extra_case.code, "blanking case {}", extra_case.name);
    }
}
