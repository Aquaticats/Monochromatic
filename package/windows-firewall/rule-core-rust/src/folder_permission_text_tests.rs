//! What:
//!     Controls the folder permission sentences against the accepted testdata.
//! Why:
//!     Every sentence a person reads when wfwc checks folder rights must match one fixture line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('folder permission text', () => { ... });
//! ```

/// Import the folder permission sentence functions under test.
/// What:
///     `crate::folder_permission_text` holds every sentence this feed uses.
/// Why:
///     The tests call each function once with the sample values from the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as text from './folder_permission_text';
/// ```
use crate::folder_permission_text::{
    built_acl_has_no_dacl,
    cannot_build_data_acl,
    cannot_create_data_folder,
    cannot_create_path,
    cannot_inspect_path,
    cannot_list_folder,
    cannot_move_data_path_aside,
    cannot_parse_administrators_sid,
    cannot_read_access_entries,
    cannot_read_account_identifier,
    cannot_read_folder_permissions,
    cannot_read_owner_and_rights,
    cannot_repair_data_folder,
    cannot_set_data_acl,
    data_folder_is_link_for_create,
    data_folder_is_link_for_trust,
    data_folder_not_a_folder,
    data_folder_not_admin_only,
    data_folder_wrong_owner,
    folder_has_no_dacl,
    install_folder_not_there,
    program_has_no_folder,
    refusing_ancestor_replacement,
    refusing_link,
    refusing_program_owner,
    refusing_program_writable,
    state_file_is_link,
    state_file_not_admin_only,
};

/// What:
///     `const FIXTURE` holds the accepted folder permission text at build time.
/// Why:
///     The accepted sentences live in testdata beside the other accepted text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = readFileSync('testdata/folder-permission-text.txt', 'utf8');
/// ```
const FIXTURE: &str = include_str!("../testdata/folder-permission-text.txt");

/// What:
///     `section(name) -> Vec<String>` returns the nonblank lines under one testdata heading.
/// Why:
///     Each test compares one headed group of accepted sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function section(name: string): string[]
/// ```
fn section(name: &str) -> Vec<String> {
    // What: Start with no collected lines.
    // Why: The list is built while walking the fixture text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    // What: Remember whether the wanted heading has been seen.
    // Why: Lines before it belong to other sections.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let inside = false;
    // ```
    let mut inside: bool = false;
    // What: Walk every fixture line in order.
    // Why: Headings and their following nonblank lines form one section.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of fixture.split('\n')) { ... }
    // ```
    for raw in FIXTURE.lines() {
        // What: Check whether this line is the wanted heading.
        // Why: The heading text alone identifies the section.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const heading = `=== ${name}`;
        // ```
        let heading: String = format!("=== {name}");
        // What: Handle a heading line by starting or ending collection.
        // Why: Every section ends at the next heading or comment line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (raw === heading) { inside = true; continue; }
        // if (raw.startsWith('=== ') || raw.startsWith('# ')) { inside = false; continue; }
        // ```
        if raw == heading {
            inside = true;
            continue;
        }
        if raw.starts_with("=== ") || raw.starts_with("# ") {
            inside = false;
            continue;
        }
        if !inside || raw.trim().is_empty() {
            // What: Skip lines outside the section and blank separators.
            // Why: Blank lines are layout only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!inside || raw.length === 0) continue;
            // ```
            continue;
        }
        // What: Add this accepted line.
        // Why: The comparison uses exact strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(raw);
        // ```
        lines.push(raw.to_string());
    }
    // What: Return the collected lines for the caller.
    // Why: Each test compares one section as a whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines;
    // ```
    return lines;
}

/// What:
///     Checks owner,
///     entry and missing-list sentences against the fixture.
/// Why:
///     These are the words shown when reading a folder's security fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reading owner and rights', () => { ... });
/// ```
#[test]
fn reading_owner_and_rights_match_the_fixture() {
    assert_eq!(
        section("Reading a folder's owner and rights"),
        vec![
            cannot_read_owner_and_rights(r"C:\ProgramData\wfwc", 5),
            cannot_read_account_identifier(r"C:\ProgramData\wfwc", "bad sid"),
            cannot_read_access_entries(r"C:\ProgramData\wfwc", "Windows error 87"),
            folder_has_no_dacl(r"C:\ProgramData\wfwc"),
            cannot_inspect_path(r"C:\ProgramData\wfwc", "access denied"),
        ]
    );
}

/// What:
///     Checks the program folder refusal sentences against the fixture.
/// Why:
///     The service start shows one of these when its program folder is unsafe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('program folder refusals', () => { ... });
/// ```
#[test]
fn program_folder_refusals_match_the_fixture() {
    assert_eq!(
        section("Running the service from its program folder"),
        vec![
            program_has_no_folder().to_string(),
            refusing_link(r"C:\Program Files\wfwc"),
            refusing_ancestor_replacement(r"C:\Program Files"),
            refusing_program_owner(r"C:\Program Files\wfwc"),
            refusing_program_writable(r"C:\Program Files\wfwc"),
        ]
    );
}

/// What:
///     Checks the data folder,
///     state file and repair sentences against the fixture.
/// Why:
///     Service start and install show these while checking and repairing the data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('data folder and state file', () => { ... });
/// ```
#[test]
fn data_folder_and_state_file_match_the_fixture() {
    assert_eq!(
        section("The service data folder and state file"),
        vec![
            data_folder_is_link_for_create(r"C:\ProgramData\wfwc"),
            data_folder_is_link_for_trust(r"C:\ProgramData\wfwc"),
            data_folder_not_a_folder(r"C:\ProgramData\wfwc"),
            data_folder_wrong_owner(r"C:\ProgramData\wfwc"),
            data_folder_not_admin_only(r"C:\ProgramData\wfwc"),
            state_file_is_link(r"C:\ProgramData\wfwc\service-state.json"),
            state_file_not_admin_only(r"C:\ProgramData\wfwc\service-state.json"),
            cannot_create_data_folder(r"C:\ProgramData\wfwc", "access denied"),
            cannot_create_path(r"C:\ProgramData\wfwc", "access denied"),
            cannot_list_folder(r"C:\ProgramData\wfwc", "access denied"),
            cannot_move_data_path_aside("link", "access denied"),
            cannot_build_data_acl("bad sddl"),
            cannot_set_data_acl(r"C:\ProgramData\wfwc", 5),
            built_acl_has_no_dacl().to_string(),
            cannot_parse_administrators_sid("bad sid"),
            cannot_repair_data_folder(r"C:\ProgramData\wfwc", 5),
        ]
    );
}

/// What:
///     Checks the install folder check sentences against the fixture.
/// Why:
///     Doctor shows these when it cannot read the install folder's permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('install folder check', () => { ... });
/// ```
#[test]
fn install_folder_check_matches_the_fixture() {
    assert_eq!(
        section("The install folder check"),
        vec![
            install_folder_not_there().to_string(),
            cannot_read_folder_permissions("access denied"),
        ]
    );
}
