//! The unit tests of the words the shadow prints for each entry the PATH lookup passed over:
//! one line per reason,
//! with the path as this crate shows a path,
//! and nothing at all when there is nothing to say.

/// Imports the reasons and the record each line is built from.
use crate::lookup_skip::{
    PassedOver,
    SkipReason,
};
/// Imports the line builder under test.
use crate::passed_over_line::passed_over_line;
/// Imports the io module for the family of failure the system's own sentence belongs to.
use std::io;
/// Imports the owned path type.
use std::path::PathBuf;

/// The tool's name every line is built for.
const NAME: &str = "pnpm";

/// What:
/// `fn one(reason: SkipReason) -> Vec<PassedOver>` makes a one-entry list holding `path` with `reason`.
/// Why:
/// Each test below is about one reason,
/// and this keeps the entry the same everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const one = (reason: SkipReason): PassedOver[] => [{ path: '/somewhere/pnpm', reason }];
/// ```
fn one(reason: SkipReason) -> Vec<PassedOver> {
    // What:     `PathBuf::from("/somewhere/pnpm")` builds an owned path from a text literal (the borrowed sibling is
    // `&Path`).
    // Why:      Every case is about the reason, so the path is a stand-in that says which file the reason is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ path: '/somewhere/pnpm', reason }];
    // ```
    return vec![PassedOver {
        path: PathBuf::from("/somewhere/pnpm"),
        reason,
    }];
}

#[test]
fn nothing_to_say_is_the_empty_text() {
    let block: String = passed_over_line(&[], NAME);

    assert!(
        block.is_empty(),
        "a search that passed nothing over added a line: {block}"
    );
}

#[test]
fn one_entry_opens_with_the_count_in_the_singular_and_names_the_path() {
    let block: String = passed_over_line(&one(SkipReason::Folder), NAME);

    assert!(block.starts_with("pnpm-shadow: "), "{block}");
    assert!(block.contains("1 entry on PATH"), "{block}");
    assert!(block.contains("\"/somewhere/pnpm\""), "{block}");
    assert!(
        block.contains("is a folder, not a program"),
        "the reason is not in the line: {block}"
    );
    assert_eq!(
        block.trim_end().lines().count(),
        3,
        "one entry costs more than the opening line, its own line and the closing one: {block}"
    );
}

#[test]
fn two_entries_open_with_the_count_in_the_plural() {
    let mut entries: Vec<PassedOver> = one(SkipReason::Folder);
    entries.push(PassedOver {
        path: PathBuf::from("/another/pnpm"),
        reason: SkipReason::DanglingLink,
    });

    let block: String = passed_over_line(&entries, NAME);

    assert!(block.contains("2 entries on PATH"), "{block}");
    assert_eq!(
        block.trim_end().lines().count(),
        4,
        "the opening line, one line per entry and the closing line are not what the block holds: {block}"
    );
}

#[test]
fn a_dangling_link_says_what_an_upgrade_leaves_behind() {
    let block: String = passed_over_line(&one(SkipReason::DanglingLink), NAME);

    assert!(
        block.contains("leads to no file, which an upgrade in progress leaves behind"),
        "{block}"
    );
}

#[test]
fn a_file_with_no_execute_bit_names_the_command_that_repairs_it() {
    let block: String = passed_over_line(&one(SkipReason::NoExecuteBit), NAME);

    assert!(block.contains("no execute bit"), "{block}");
    assert!(block.contains("chmod +x"), "{block}");
}

#[test]
fn a_file_this_account_may_not_execute_says_the_bit_is_there_and_the_account_may_not_use_it() {
    let block: String = passed_over_line(&one(SkipReason::NotExecutableByThisAccount), NAME);

    assert!(
        block.contains("is a file this account may not execute"),
        "{block}"
    );
    assert!(
        block.contains("although its mode holds an execute bit"),
        "the line does not say the bit is there: {block}"
    );
    // What:     `!block.contains("is a file with no execute bit")` asks that the sentence for a file that has none is
    // not printed for this case.
    // Why:      A person sent to add a bit that is already set runs a command that changes nothing for them,
    // which is the repair the issue says must not be named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(block).not.toContain('is a file with no execute bit');
    // ```
    assert!(
        !block.contains("is a file with no execute bit"),
        "the line for a missing bit is printed for a file that has one: {block}"
    );
    assert!(
        block.contains("if this account owns the file"),
        "the line does not say when `chmod +x` helps: {block}"
    );
    assert!(
        block.contains("if that changes nothing put the real pnpm behind it on PATH"),
        "the line names no repair for a file whose mode already allows execution: {block}"
    );
}

#[test]
fn a_socket_is_named_as_no_regular_file() {
    let block: String = passed_over_line(&one(SkipReason::NotARegularFile), NAME);

    assert!(block.contains("is not a regular file"), "{block}");
}

#[test]
fn an_empty_entry_says_it_is_never_searched() {
    let entries: Vec<PassedOver> = vec![PassedOver {
        path: PathBuf::new(),
        reason: SkipReason::EmptyEntry,
    }];

    let block: String = passed_over_line(&entries, NAME);

    assert!(block.contains("is never searched"), "{block}");
    assert!(
        block.contains("\"\""),
        "the empty path is not shown: {block}"
    );
}

#[test]
fn a_path_the_system_will_not_describe_carries_the_systems_own_sentence() {
    let block: String = passed_over_line(
        &one(SkipReason::Undescribed {
            kind: io::ErrorKind::PermissionDenied,
            system_text: "Too many levels of symbolic links (os error 40)".to_string(),
        }),
        NAME,
    );

    assert!(block.contains("cannot be looked at"), "{block}");
    assert!(
        block.contains("Too many levels of symbolic links"),
        "{block}"
    );
    assert!(block.contains("PermissionDenied"), "{block}");
}

#[test]
fn this_shadows_own_program_says_it_is_the_shadow_and_says_where_the_real_one_goes() {
    let block: String = passed_over_line(&one(SkipReason::IsThisShadow), NAME);

    assert!(block.contains("is this shadow's own program"), "{block}");
    assert!(block.contains("keep it"), "{block}");
    assert!(
        block.contains("put the folder that holds the real pnpm"),
        "{block}"
    );
}

#[test]
fn an_entry_an_earlier_start_picked_says_so_and_says_where_to_put_the_real_one() {
    let block: String = passed_over_line(&one(SkipReason::PassedOverByAnEarlierStart), NAME);

    assert!(
        block.contains("was already tried by an earlier start of this shadow"),
        "{block}"
    );
    assert!(block.contains("put the real pnpm before it"), "{block}");
}

#[test]
fn a_shadow_on_path_is_named_with_the_identity_it_carries() {
    let block: String = passed_over_line(
        &one(SkipReason::Shadow {
            identity: "monochromatic-pnpm-shadow 0.0.0".to_string(),
        }),
        NAME,
    );

    assert!(block.contains("is or leads to a shadow of pnpm"), "{block}");
    assert!(
        block.contains("monochromatic-pnpm-shadow 0.0.0"),
        "the line does not say which shadow stands there: {block}"
    );
}

/// What:
/// `fn an_entry_named(name: &str) -> Vec<PassedOver>` makes a one-entry list whose path's last segment is `name`.
/// Why:
/// The escaping is about the characters of a path,
/// and a test that needs a newline in a folder name needs a path built from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const anEntryNamed = (name: string): PassedOver[] => [{ path: `/somewhere/${name}/pnpm`, reason: { kind: 'no-execute-bit' } }];
/// ```
fn an_entry_named(name: &str) -> Vec<PassedOver> {
    // What:     `PathBuf::from("/somewhere")` starts an owned path and `.join(name)` appends one segment.
    // Why:      The segment is what the line must escape, so it is built from the caller's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ path: `/somewhere/${name}/pnpm`, reason: { kind: 'no-execute-bit' } }];
    // ```
    let path: PathBuf = PathBuf::from("/somewhere").join(name).join(NAME);
    return vec![PassedOver {
        path,
        reason: SkipReason::NoExecuteBit,
    }];
}

#[test]
fn a_folder_whose_name_holds_a_newline_costs_one_line_like_any_other() {
    let plain: String = passed_over_line(&an_entry_named("plain"), NAME);
    let with_newline: String = passed_over_line(&an_entry_named("new\nline"), NAME);

    assert_eq!(
        with_newline.trim_end().lines().count(),
        plain.trim_end().lines().count(),
        "the name added a line of its own: {with_newline:?}"
    );
    assert!(
        with_newline.contains("\\n"),
        "the newline is not shown escaped: {with_newline:?}"
    );
}

#[test]
fn a_system_sentence_holding_a_newline_costs_one_line_like_any_other() {
    let plain: String = passed_over_line(
        &one(SkipReason::Undescribed {
            kind: io::ErrorKind::PermissionDenied,
            system_text: "Permission denied (os error 13)".to_string(),
        }),
        NAME,
    );
    let with_newline: String = passed_over_line(
        &one(SkipReason::Undescribed {
            kind: io::ErrorKind::PermissionDenied,
            system_text: "Permission denied\nos error 13".to_string(),
        }),
        NAME,
    );

    assert_eq!(
        with_newline.trim_end().lines().count(),
        plain.trim_end().lines().count(),
        "the system's sentence added a line of its own: {with_newline:?}"
    );
}

#[test]
fn the_closing_line_says_which_state_the_list_leaves_out() {
    let block: String = passed_over_line(&one(SkipReason::Folder), NAME);

    assert!(
        block.contains("a folder that holds no `pnpm` at all is left out of this list"),
        "the list does not say the ordinary empty folder is left out: {block}"
    );
    assert!(
        block.contains("it holds nothing named `pnpm`"),
        "the list does not say why the ordinary empty folder is left out: {block}"
    );
}
