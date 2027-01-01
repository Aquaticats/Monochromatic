//! What:
//! Types appended values,
//! edits and folder lists into the four real shells.
//! Why:
//! Taking an append back as plain text would cut an edited value apart or leave an empty item behind.

use monochromatic_empty_home as _;

mod common;

use std::path::PathBuf;

use common::{
    Session,
    World,
    folder,
    print_var_command,
    set_var_command,
    unset_var_command,
    world,
    write_project,
};

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["NODE_OPTIONS"], "value": ["--max-old-space-size=[0-9]+( --trace-warnings)?", "--trace-warnings"], "in": ["~/work/.*"] },
    { "name": ["BASE"], "value": ["added"], "in": ["~/work/.*"] }
  ]
}"#;

#[test]
fn an_edited_appended_value_is_left_as_the_person_left_it() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "NODE_OPTIONS": { "append": "--max-old-space-size=40", "separator": " " } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(shell, "NODE_OPTIONS", "--require=old.js"));
        session.type_line(&format!("cd {}", project.display()));
        let answer_1 = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            answer_1
                .text
                .contains("VAL=<--require=old.js --max-old-space-size=40>"),
            "{shell:?}: {}",
            answer_1.text
        );
        session.type_line(&set_var_command(
            shell,
            "NODE_OPTIONS",
            "--require=old.js --max-old-space-size=4096",
        ));
        session.type_line("cd /");
        let answer_2 = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            answer_2
                .text
                .contains("VAL=<--require=old.js --max-old-space-size=4096>"),
            "{shell:?}: {}",
            answer_2.text
        );
    }
}

#[test]
fn a_folder_list_the_person_added_to_in_front_and_behind_loses_only_the_appended_item() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "BASE": { "append": "added", "separator": ":" } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        let unset_base: String = unset_var_command(shell, "BASE");
        session.type_line(&unset_base);
        session.type_line(&format!("cd {}", project.display()));
        session.type_line(&set_var_command(shell, "BASE", "front:added:back"));
        session.type_line("cd /");
        let answer_1 = session.type_line(&print_var_command(shell, "BASE"));
        assert!(
            answer_1.text.contains("VAL=<front:back>"),
            "{shell:?}: {}",
            answer_1.text
        );
        session.type_line(&unset_base);
        session.type_line(&format!("cd {}", project.display()));
        session.type_line(&set_var_command(shell, "BASE", "added:back"));
        session.type_line("cd /");
        let answer_2 = session.type_line(&print_var_command(shell, "BASE"));
        assert!(
            answer_2.text.contains("VAL=<back>"),
            "{shell:?}: {}",
            answer_2.text
        );
    }
}

/// What:
/// A project appends several options at once,
/// and leaving takes all of them out,
/// also on the second visit.
/// Why:
/// Such a text holds the separator itself.
/// Looked for as one item it is never found,
/// so it would stay and grow with every visit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const visit of [1, 2]) { type('cd project'); type('cd /'); expect(value()).toBe('--require=old.js'); }
/// ```
#[test]
fn several_options_appended_at_once_are_all_taken_out_on_every_visit() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "NODE_OPTIONS": { "append": "--max-old-space-size=40 --trace-warnings", "separator": " " } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(shell, "NODE_OPTIONS", "--require=old.js"));
        for _visit in ["first", "second"] {
            session.type_line(&format!("cd {}", project.display()));
            let inside = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
            assert!(
                inside
                    .text
                    .contains("VAL=<--require=old.js --max-old-space-size=40 --trace-warnings>"),
                "{shell:?}: {}",
                inside.text
            );
            session.type_line("cd /");
            let outside = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
            assert!(
                outside.text.contains("VAL=<--require=old.js>"),
                "{shell:?}: {}",
                outside.text
            );
        }
    }
}

/// What:
/// The person already has the option that the project appends,
/// and it stands in front of another one.
/// Why:
/// Taking the first one out would leave their options in another order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type('export NODE_OPTIONS="--trace-warnings --no-deprecation"'); type('cd project'); type('cd /');
/// expect(value()).toBe('--trace-warnings --no-deprecation');
/// ```
#[test]
fn an_option_the_person_had_already_keeps_its_place() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "NODE_OPTIONS": { "append": "--trace-warnings", "separator": " " } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&set_var_command(
            shell,
            "NODE_OPTIONS",
            "--trace-warnings --no-deprecation",
        ));
        session.type_line(&format!("cd {}", project.display()));
        let inside = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            inside
                .text
                .contains("VAL=<--trace-warnings --no-deprecation --trace-warnings>"),
            "{shell:?}: {}",
            inside.text
        );
        session.type_line("cd /");
        let outside = session.type_line(&print_var_command(shell, "NODE_OPTIONS"));
        assert!(
            outside
                .text
                .contains("VAL=<--trace-warnings --no-deprecation>"),
            "{shell:?}: {}",
            outside.text
        );
    }
}
