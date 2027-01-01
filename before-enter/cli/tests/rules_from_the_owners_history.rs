//! What:
//! The rules the owner picked after their shell history was read,
//! checked against the lines they were picked for.
//! Why:
//! Most of these change a line without asking,
//! so a pattern that matches too much would run something nobody typed.

use monochromatic_empty_home as _;

mod common;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The copies of the owner's rule files lie beside the tests,
/// and this leads to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// What:
/// A function that applies all rules to a line.
/// Why:
/// The lines go through all files together,
/// because a rule must also leave the lines of the other files alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { evaluate } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/applying_every_rule.ts';
/// ```
use before_enter::applying_rules_to_a_line::applying_every_rule::evaluate;

/// What:
/// What came out of applying all rules to a line.
/// Why:
/// The tests compare its line and whether it asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EvalResult } from '@monochromatic-dev/before-enter/applying_rules_to_a_line/what_a_rule_looks_at_and_changes.ts';
/// ```
use before_enter::applying_rules_to_a_line::what_a_rule_looks_at_and_changes::EvalResult;

/// What:
/// All rules,
/// ready to run,
/// with the files they came from.
/// Why:
/// Every test needs them,
/// and one function makes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CompiledProgram } from '@monochromatic-dev/before-enter/preparing_rules/rules_ready_to_run.ts';
/// ```
use before_enter::preparing_rules::rules_ready_to_run::CompiledProgram;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Each shell has its own grammar here,
/// and quotes and variables are read by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/before-enter/reading_shell_text/shell_names.ts';
/// ```
use before_enter::reading_shell_text::shell_names::Shell;

/// Makes the copies of the owner's rule files ready to run.
fn owner_rules() -> CompiledProgram {
    let directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("owner-rules");
    return common::compile_rules(&directory);
}

/// Runs every line through the owner's rules in every shell
/// and compares the line that comes out and whether the person is asked.
fn check_lines(
    cases: &[(&str, &str)],
    asks: bool,
) {
    let program: CompiledProgram = owner_rules();
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        for (input, expected) in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            assert_eq!(&result.line, expected, "shell {shell:?} input {input}");
            assert_eq!(result.hold, asks, "shell {shell:?} input {input}");
        }
    }
}

/// The owner typed each of these again with sudo straight away.
#[test]
fn commands_that_need_root_get_sudo() {
    check_lines(
        &[
            ("pacman -S vi", "sudo pacman -S vi"),
            ("pacman -Syu", "sudo COLUMNS=0 pacman -Syu"),
            ("pacman -Rns micro", "sudo pacman -Rns micro"),
            ("pacman -Sc", "sudo pacman -Sc"),
            ("cd x && pacman -S vi", "cd x && sudo pacman -S vi"),
            ("ufw status", "sudo ufw status"),
        ],
        false,
    );
}

/// Reading needs no root,
/// and a password question for it would be in the way.
#[test]
fn commands_that_only_read_stay_as_typed() {
    check_lines(
        &[
            ("pacman -Ss gh", "pacman -Ss gh"),
            ("pacman -Qi bash", "pacman -Qi bash"),
            ("pacman -Si bash", "pacman -Si bash"),
            ("sudo pacman -S vi", "sudo pacman -S vi"),
            ("ufw --help", "ufw --help"),
        ],
        false,
    );
}

/// The program is called helix on the owner's machine,
/// and sudo knows no alias.
#[test]
fn hx_starts_helix_also_after_sudo() {
    check_lines(
        &[
            ("hx", "helix"),
            ("hx notes.md", "helix notes.md"),
            ("sudo hx /etc/fstab", "sudo helix /etc/fstab"),
        ],
        false,
    );
}

/// A person who only wants to read the file can run the typed line.
#[test]
fn helix_on_a_system_file_offers_sudo() {
    check_lines(
        &[
            ("hx /etc/fstab", "sudo helix /etc/fstab"),
            ("helix /usr/share/x", "sudo helix /usr/share/x"),
        ],
        true,
    );
}

/// Shelly reads the wrong order as the name of a package and finds nothing.
/// Without `--latest` pnpm stays inside the version range it saved.
#[test]
fn shelly_and_pnpm_lines_say_what_was_meant() {
    check_lines(
        &[
            ("shelly aur search odytty", "shelly search aur odytty"),
            ("shelly search aur odytty", "shelly search aur odytty"),
            ("pnpm update -g", "pnpm update --global --latest"),
            ("pnpm up --global dsh", "pnpm update --global --latest dsh"),
            ("pnpm update -g --latest", "pnpm update -g --latest"),
            ("pnpm update -r --no-save", "pnpm update -r --no-save"),
        ],
        false,
    );
}

/// tsrs takes the options of tsc and has no list of them.
/// It refuses `--init`,
/// so the changed line never writes a file.
#[test]
fn tsc_runs_tsrs() {
    check_lines(
        &[
            ("tsc", "tsrs"),
            ("tsc --build", "tsrs --build"),
            (
                "NO_COLOR=1 tsc -p . --watch",
                "NO_COLOR=1 tsrs -p . --watch",
            ),
            ("cd x && tsc --noEmit", "cd x && tsrs --noEmit"),
            ("tsc --help", "tsc --help"),
            ("tsc --help --all", "tsc --help --all"),
            ("tsc --init", "tsrs --init"),
            ("tsrs --init", "tsrs --init"),
            ("tsc-alias", "tsc-alias"),
        ],
        false,
    );
}

/// The owner wants to read what to do instead,
/// and one message is enough for that.
#[test]
fn a_banned_init_says_what_to_write_instead() {
    let rule = include_str!("fixtures/owner-rules/tsc.jsonc");
    for line in ["tsc --init", "tsrs --init", "tsc -p . --init"] {
        let result = common::evaluate_inline(&[("tsc.jsonc", rule)], line, Shell::Fish, None);
        let told: Vec<String> = result
            .warnings
            .into_iter()
            .filter_map(|warning| return warning.text)
            .collect();
        assert_eq!(told.len(), 1, "{line}: {told:?}");
        assert!(
            told[0].contains("\"extends\": \"@monochromatic-dev/config-typescript/dom\""),
            "{line}: {told:?}"
        );
    }
}

/// Neither Spectacle nor Konsole is on the owner's machine any more.
#[test]
fn removed_programs_offer_their_replacement() {
    check_lines(
        &[
            ("spectacle", "lumine-capture"),
            ("spectacle -r", "lumine-capture"),
            ("konsole", "odytty"),
            ("konsole -e top", "odytty -e top"),
        ],
        true,
    );
}

/// With a variable,
/// a wildcard or the output of a command,
/// the typed line does not show what will be deleted,
/// so the person is asked and the trash is the offer.
#[test]
fn rm_of_names_the_shell_fills_in_goes_to_the_trash() {
    check_lines(
        &[
            ("rm *.log", "trash-put *.log"),
            ("rm a?.txt", "trash-put a?.txt"),
            ("rm [ab].txt", "trash-put [ab].txt"),
            ("rm -rf $DIR", "trash-put -rf $DIR"),
            ("rm -rf \"$DIR\"/x", "trash-put -rf \"$DIR\"/x"),
            ("rm \"a $X.txt\"", "trash-put \"a $X.txt\""),
            ("rm -- \"$F\"", "trash-put -- \"$F\""),
            ("rm $(cat list)", "trash-put $(cat list)"),
            ("cd x && rm -rf *", "cd x && trash-put -rf *"),
        ],
        true,
    );
}

/// Root has a trash of its own,
/// which the person would not think to look in,
/// so the question says where the files go.
#[test]
fn sudo_rm_of_names_the_shell_fills_in_says_where_the_trash_is() {
    let cases: [(&str, &str); 4] = [
        ("sudo rm *.log", "sudo trash-put *.log"),
        ("sudo rm -rf $DIR", "sudo trash-put -rf $DIR"),
        ("sudo rm $(cat list)", "sudo trash-put $(cat list)"),
        ("cd x && sudo rm -rf *", "cd x && sudo trash-put -rf *"),
    ];
    check_lines(&cases, true);
    let program: CompiledProgram = owner_rules();
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        for (input, _) in cases {
            let result: EvalResult = evaluate(&program, input, shell, None);
            let said: String = result
                .warnings
                .iter()
                .filter_map(|warning| return warning.text.clone())
                .collect();
            for place in ["/root/.local/share/Trash", "/home/.Trash-0"] {
                assert!(
                    said.contains(place),
                    "shell {shell:?} input {input} said {said}"
                );
            }
        }
        let own_trash: EvalResult = evaluate(&program, "rm *.log", shell, None);
        for warning in &own_trash.warnings {
            let text: String = warning.text.clone().unwrap_or_default();
            assert!(!text.contains("root"), "shell {shell:?} said {text}");
        }
    }
}

/// How to get the files back is needed after the command has run,
/// when the question is gone.
#[test]
fn rm_of_names_the_shell_fills_in_leaves_how_to_undo_it() {
    let program: CompiledProgram = owner_rules();
    for shell in [Shell::Bash, Shell::Zsh, Shell::Fish] {
        for (input, undo) in [
            (
                "rm *.log",
                ": Bring it back within a day with trash-restore.",
            ),
            (
                "sudo rm *.log",
                "See it with sudo trash-list, undo within a day with sudo trash-restore.",
            ),
        ] {
            let result: EvalResult = evaluate(&program, input, shell, None);
            let told: String = result
                .offers
                .iter()
                .flat_map(|offer| return &offer.rules)
                .filter_map(|rule| return rule.afterwards.clone())
                .collect();
            assert!(
                told.ends_with(undo),
                "shell {shell:?} input {input} said {told}"
            );
        }
    }
}

/// Here the line shows every name,
/// so rm does what it always did.
#[test]
fn rm_of_names_that_stand_in_the_line_stays_rm() {
    check_lines(
        &[
            ("rm notes.txt", "rm notes.txt"),
            ("rm -rf build", "rm -rf build"),
            ("rm -rf ~/old", "rm -rf ~/old"),
            ("rm '$literal.txt'", "rm '$literal.txt'"),
            ("rm \\*.txt", "rm \\*.txt"),
            ("rm \"it's fine.txt\"", "rm \"it's fine.txt\""),
            ("rmdir $X", "rmdir $X"),
            ("sudo rm /etc/old.conf", "sudo rm /etc/old.conf"),
            ("sudo rm -rf '/opt/a b'", "sudo rm -rf '/opt/a b'"),
        ],
        false,
    );
}
