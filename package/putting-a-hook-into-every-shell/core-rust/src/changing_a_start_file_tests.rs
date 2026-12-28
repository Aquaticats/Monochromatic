//! What:
//! The line ends and the byte order mark of a start file.
//! Why:
//! A file of Windows keeps its bytes when a line comes and goes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('changing a start file', () => {});
//! ```

/// What:
/// Files.
/// Why:
/// One test writes the bytes of a start file and reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// A folder for one test,
/// which is deleted when the test ends.
/// Why:
/// The settings of this computer stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use crate::a_folder_for_one_test::fixture;

/// What:
/// The functions under test.
/// Why:
/// They add the line,
/// recognize it and take it out again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addTheLine, isTheLineThere, removeTheLine } from './changing_a_start_file.ts';
/// ```
use super::{
    add_the_line,
    is_the_line_there,
    remove_the_line,
};

/// What:
/// The tool,
/// shell and line of these tests.
/// Why:
/// One tool writes the same block into each text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tool } from './a_tool_with_a_hook.ts';
/// import { lineFor } from './the_line_of_a_shell.ts';
/// import { Shell } from './the_shells.ts';
/// ```
use crate::a_tool_with_a_hook::Tool;
use crate::settings_files_of_shells::SettingsFile;
use crate::the_line_of_a_shell::line_for;
use crate::the_shells::Shell;

/// What:
/// The three bytes of a byte order mark in UTF-8.
/// Why:
/// The file test writes raw bytes and checks that these come back unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTE_ORDER_MARK_BYTES = Buffer.from('\uFEFF', 'utf8');
/// ```
const BYTE_ORDER_MARK_BYTES: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// What:
/// A tool of these tests.
/// Why:
/// Each test adds and removes its block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const demo = (shell: Shell): Tool => new Tool('demo', '# Loads the hook of demo. To change that, type: demo init', 'demo init', [shell]);
/// ```
fn demo_tool(shell: Shell) -> Tool {
    return Tool::new(
        "demo",
        "# Loads the hook of demo. To change that, type: demo init",
        "demo init",
        &[shell],
    );
}

/// A file that uses the line ends of Windows keeps them,
/// and its byte order mark stays at the start.
#[test]
fn text_of_windows_keeps_its_line_ends_and_mark() {
    let tool = demo_tool(Shell::Bash);
    let block: String = format!("{}\r\n{}\r\n", tool.comment, line_for(&tool, Shell::Bash));
    for before in [
        "\u{feff}one\r\ntwo\r\n".to_owned(),
        "\u{feff}one\r\n\r\n# two\r\nthree\r\n".to_owned(),
        "one\r\ntwo".to_owned(),
    ] {
        let added: String = add_the_line(&tool, Shell::Bash, &before);
        assert!(is_the_line_there(&tool, Shell::Bash, &added));
        assert!(added.contains(&block), "{added:?}");
        assert!(
            before.starts_with('\u{feff}') == added.starts_with('\u{feff}'),
            "{added:?}"
        );
        assert_eq!(
            added.matches('\n').count(),
            added.matches("\r\n").count(),
            "{added:?}"
        );
        assert_eq!(
            add_the_line(&tool, Shell::Bash, &added),
            added,
            "adding twice changed the text"
        );
        assert_eq!(remove_the_line(&tool, Shell::Bash, &added), before);
    }
}

/// A file that holds only a byte order mark gets its block behind it,
/// and the mark is no line of its own.
#[test]
fn a_mark_alone_stays_at_the_start() {
    let tool = demo_tool(Shell::Bash);
    let before: &str = "\u{feff}";
    let added: String = add_the_line(&tool, Shell::Bash, before);
    assert!(
        added.starts_with(&format!("\u{feff}{}\n", tool.comment)),
        "{added:?}"
    );
    assert!(is_the_line_there(&tool, Shell::Bash, &added));
    assert_eq!(remove_the_line(&tool, Shell::Bash, &added), before);
}

/// A line added before before-enter stays behind the byte order mark,
/// and the comment of before-enter stays directly above its line.
#[test]
fn a_line_in_front_of_before_enter_stays_behind_the_mark() {
    let shell = Shell::Bash;
    let before_tool = Tool::new(
        "before-enter",
        "# Checks typed lines before they run. To change that, type: before-enter init",
        "before-enter init",
        &[shell],
    );
    let other = demo_tool(shell);
    let before: String = format!(
        "\u{feff}{}\r\n{}\r\n",
        before_tool.comment,
        line_for(&before_tool, shell)
    );
    let added: String = add_the_line(&other, shell, &before);
    assert!(
        added.starts_with(&format!("\u{feff}{}\r\n", other.comment)),
        "{added:?}"
    );
    let other_at: usize = added
        .find(&other.comment)
        .expect("the other comment is there");
    let before_enter_at: usize = added
        .find(&before_tool.comment)
        .expect("the before-enter comment is there");
    assert!(other_at < before_enter_at, "{added:?}");
    assert_eq!(remove_the_line(&other, shell, &added), before);
}

/// A before-enter line that stands earlier is moved to the end
/// without losing the line ends of Windows or the byte order mark.
#[test]
fn moving_a_before_enter_line_keeps_line_ends_and_mark() {
    let shell = Shell::Bash;
    let before_tool = Tool::new(
        "before-enter",
        "# Checks typed lines before they run. To change that, type: before-enter init",
        "before-enter init",
        &[shell],
    );
    let before: String = format!(
        "\u{feff}{}\r\n{}\r\none\r\ntwo\r\n",
        before_tool.comment,
        line_for(&before_tool, shell),
    );
    let added: String = add_the_line(&before_tool, shell, &before);
    assert!(added.starts_with('\u{feff}'), "{added:?}");
    assert_eq!(added.matches('\u{feff}').count(), 1, "{added:?}");
    assert_eq!(
        added.matches('\n').count(),
        added.matches("\r\n").count(),
        "{added:?}"
    );
    let expected: String = format!(
        "\u{feff}one\r\ntwo\r\n\r\n{}\r\n{}\r\n",
        before_tool.comment,
        line_for(&before_tool, shell),
    );
    assert_eq!(added, expected);
}

/// An earlier command's line is replaced without losing the line ends of Windows or the byte order mark.
#[test]
fn replacing_an_earlier_line_keeps_line_ends_and_mark() {
    let tool = demo_tool(Shell::Bash).replacing_earlier_start_commands(&["demo hook"]);
    let before: &str = "\u{feff}one\r\neval \"$(demo hook bash)\"\r\ntwo\r\n";
    let added: String = add_the_line(&tool, Shell::Bash, before);
    assert!(added.starts_with('\u{feff}'), "{added:?}");
    assert_eq!(added.matches('\u{feff}').count(), 1, "{added:?}");
    assert!(!added.contains("demo hook"), "{added:?}");
    assert_eq!(
        added.matches('\n').count(),
        added.matches("\r\n").count(),
        "{added:?}"
    );
    let expected: String = format!(
        "\u{feff}one\r\ntwo\r\n\r\n{}\r\n{}\r\n",
        tool.comment,
        line_for(&tool, Shell::Bash),
    );
    assert_eq!(added, expected);
}

/// The bytes of a file on disk with a byte order mark and the line ends of Windows
/// come back exactly after a line was added and taken out again.
#[test]
fn a_file_on_disk_gives_back_the_same_bytes() {
    let home = fixture("changing-a-start-file-windows-text");
    let file = SettingsFile {
        shell: Shell::Bash,
        path: home.join(".bashrc"),
    };
    let tool = demo_tool(Shell::Bash);
    let mut before: Vec<u8> = BYTE_ORDER_MARK_BYTES.to_vec();
    before.extend_from_slice(b"one\r\n# two\r\nthree\r\n");
    fs::write(&file.path, &before).expect("writes");
    file.add_the_line(&tool).expect("adds");
    let with_line: Vec<u8> = fs::read(&file.path).expect("reads");
    assert_eq!(
        &with_line[..BYTE_ORDER_MARK_BYTES.len()],
        &BYTE_ORDER_MARK_BYTES
    );
    let added: String = String::from_utf8(with_line.clone()).expect("is text");
    assert!(added.starts_with("\u{feff}one\r\n# two\r\nthree\r\n"));
    assert!(added.contains(&format!(
        "{}\r\n{}\r\n",
        tool.comment,
        line_for(&tool, Shell::Bash)
    )));
    assert_eq!(
        added.matches('\n').count(),
        added.matches("\r\n").count(),
        "every line of the file uses \\r\\n"
    );
    file.remove_the_line(&tool).expect("removes");
    assert_eq!(fs::read(&file.path).expect("reads"), before);
}
