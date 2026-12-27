//! What:
//! Types appended values,
//! edits and folder lists into the three real shells.
//! Why:
//! Taking an append back as plain text would cut an edited value apart or leave an empty item behind.

mod common;

use std::path::PathBuf;

use common::{
    Session,
    World,
    folder,
    world,
    write_project,
};
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["NODE_OPTIONS"], "value": ["--max-old-space-size=[0-9]+"], "in": ["~/work/.*"] },
    { "name": ["BASE"], "value": ["added"], "in": ["~/work/.*"] }
  ]
}"#;

fn shells() -> [Shell; 3] {
    return [Shell::Bash, Shell::Zsh, Shell::Fish];
}

#[test]
fn an_edited_appended_value_is_left_as_the_person_left_it() {
    for shell in shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "NODE_OPTIONS": { "append": "--max-old-space-size=40", "separator": " " } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line("export NODE_OPTIONS=--require=old.js");
        session.type_line(&format!("cd {}", project.display()));
        let answer_1 = session.type_line("printf 'VAL=<%s>\\n' \"$NODE_OPTIONS\"");
        assert!(
            answer_1
                .text
                .contains("VAL=<--require=old.js --max-old-space-size=40>"),
            "{shell:?}: {}",
            answer_1.text
        );
        session.type_line("export NODE_OPTIONS=--require=old.js\\ --max-old-space-size=4096");
        session.type_line("cd /");
        let answer_2 = session.type_line("printf 'VAL=<%s>\\n' \"$NODE_OPTIONS\"");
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
    for shell in shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "BASE": { "append": "added", "separator": ":" } }"#,
        );
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        let unset_base: &str = match shell {
            Shell::Fish => "set -e -g BASE",
            Shell::Bash | Shell::Zsh => "unset BASE",
        };
        session.type_line(unset_base);
        session.type_line(&format!("cd {}", project.display()));
        session.type_line("export BASE=\"front:$BASE:back\"");
        session.type_line("cd /");
        let answer_1 = session.type_line("printf 'VAL=<%s>\\n' \"$BASE\"");
        assert!(
            answer_1.text.contains("VAL=<front:back>"),
            "{shell:?}: {}",
            answer_1.text
        );
        session.type_line(unset_base);
        session.type_line(&format!("cd {}", project.display()));
        session.type_line("export BASE=\"$BASE:back\"");
        session.type_line("cd /");
        let answer_2 = session.type_line("printf 'VAL=<%s>\\n' \"$BASE\"");
        assert!(
            answer_2.text.contains("VAL=<back>"),
            "{shell:?}: {}",
            answer_2.text
        );
    }
}
