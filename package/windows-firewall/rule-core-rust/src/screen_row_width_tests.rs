//! Controls for how the first stopped and rules rows wrap at three widths.

/// What:
///     `super::fixture_support` holds the shared test builders:
///     `program_rule`,
///     `folder_rule`,
///     `rule_entry`,
///     `program_match`,
///     `stopped_entry` and `NOW`.
/// Why:
///     The width control builds the first stopped and rules rows
///     and renders them at three widths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOW, folderRule, programMatch, programRule, ruleEntry, stoppedEntry } from './fixture_support.ts';
/// ```
use super::fixture_support::*;
/// What:
///     `super::*` is the `screen` module:
///     its `Screen`,
///     `RenderOptions`,
///     `StoppedList`,
///     `RulesList` values and the `stopped_list_screen` / `rules_list_screen` builders under control.
/// Why:
///     The control renders those two real screens through the same module a command uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as screen from './screen.ts';
/// ```
use super::*;

/// Returns the whole first numbered row block,
/// including its wrapped lines and path.
fn first_row_block(
    screen: &Screen,
    width: usize,
) -> String {
    let text: String = screen.render(RenderOptions::plain(width));
    let mut block: Vec<&str> = Vec::new();
    let mut started: bool = false;
    for line in text.lines() {
        if !started {
            if line.starts_with("    1  ") {
                started = true;
                block.push(line);
            }
            continue;
        }
        if line.starts_with("    2  ") || line.is_empty() {
            break;
        }
        block.push(line);
    }
    return block.join("\n");
}

/// The first stopped and rules rows are whole text at 60,
/// 70 and 90 columns.
#[test]
fn first_stopped_and_rules_rows_match_as_whole_text_at_60_70_and_90() {
    let nightly_path: &str =
        r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe";
    let lenovo_path: &str =
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe";
    let stopped_entries: Vec<StoppedEntry> = vec![
        stopped_entry(
            program_match(nightly_path, None, None, 655, false),
            Some(NOW - 120),
        ),
        stopped_entry(
            program_match(lenovo_path, None, Some("Lenovo"), 48, false),
            None,
        ),
    ];
    let stopped: StoppedList = StoppedList {
        entries: stopped_entries,
        notices: StatusNotices::all_good(),
        left_out_count: 0,
        outbound_allows_by_default: false,
    };
    let stopped_screen: Screen = stopped_list_screen(&stopped, NOW);
    let stopped_60: String = [
        "    1  cargo.exe  655 times, 2 minutes ago",
        r"       C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
    ]
    .join("\n");
    let stopped_70: String = [
        "    1  cargo.exe  655 times, 2 minutes ago",
        r"       C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
    ]
    .join("\n");
    let stopped_90: String = [
        "    1  cargo.exe  655 times, 2 minutes ago",
        r"       C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
    ]
    .join("\n");
    assert_eq!(first_row_block(&stopped_screen, 60), stopped_60);
    assert_eq!(first_row_block(&stopped_screen, 70), stopped_70);
    assert_eq!(first_row_block(&stopped_screen, 90), stopped_90);

    let rule_entries: Vec<RuleEntry> = vec![
        rule_entry(
            folder_rule(r"C:\Program Files\Adobe", Action::Block, Expiry::Forever),
            None,
            Some(FolderSummary {
                program_count: 267,
                with_own_decision: 0,
                new_today: 1,
            }),
            None,
            None,
            false,
        ),
        rule_entry(
            program_rule(nightly_path, Action::Allow, None, None, Expiry::Forever),
            None,
            None,
            None,
            None,
            false,
        ),
    ];
    let rules: RulesList = RulesList {
        entries: rule_entries,
        notices: StatusNotices::all_good(),
        left_alone_count: 0,
    };
    let rules_screen: Screen = rules_list_screen(&rules, NOW);
    let rules_60: String = [
        r"    1  blocked   C:\Program Files\Adobe",
        "                 267 programs, 1 new today",
    ]
    .join("\n");
    let rules_70: String =
        [r"    1  blocked   C:\Program Files\Adobe  267 programs, 1 new today"].join("\n");
    let rules_90: String = rules_70.clone();
    assert_eq!(first_row_block(&rules_screen, 60), rules_60);
    assert_eq!(first_row_block(&rules_screen, 70), rules_70);
    assert_eq!(first_row_block(&rules_screen, 90), rules_90);
}
