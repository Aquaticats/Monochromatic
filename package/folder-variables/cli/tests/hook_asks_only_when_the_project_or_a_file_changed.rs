//! What:
//! Types cds inside a project,
//! leaving and entering it again into the three real shells.
//! Why:
//! The hook compares the project's file and the text of both files,
//! so moving inside a project starts nothing and shows no message again.

mod common;

use std::fs;
use std::path::PathBuf;

use common::{
    Session,
    World,
    folder,
    log_starts,
    world,
    write_project,
};
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

fn shells() -> [Shell; 3] {
    return [Shell::Bash, Shell::Zsh, Shell::Fish];
}

fn starts(log: &PathBuf) -> usize {
    return fs::read_to_string(log)
        .map(|text| return text.lines().count())
        .unwrap_or(0);
}

#[test]
fn cds_inside_a_project_start_nothing_say_nothing_and_entering_again_says_it_again() {
    for shell in shells() {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        let inner: PathBuf = folder(&world, "work/proj/inner");
        write_project(&project, r#"{ "NOT_ALLOWED": "x" }"#);
        let log: PathBuf = log_starts(&world);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        let before_enter: usize = starts(&log);
        let answer_1 = session.type_line(&format!("cd {}", project.display()));
        assert_eq!(
            answer_1.text.matches("is not set").count(),
            1,
            "{shell:?}: {}",
            answer_1.text
        );
        let after_enter: usize = starts(&log);
        assert!(
            after_enter > before_enter,
            "{shell:?}: entering started nothing"
        );
        let answer_2 = session.type_line(&format!("cd {}", inner.display()));
        assert!(
            !answer_2.text.contains("is not set"),
            "{shell:?}: moving inside said it again: {}",
            answer_2.text
        );
        assert_eq!(
            starts(&log),
            after_enter,
            "{shell:?}: moving inside started the program"
        );
        let answer_3 = session.type_line(&format!("cd {}", project.display()));
        assert!(
            !answer_3.text.contains("is not set"),
            "{shell:?}: moving back inside said it again: {}",
            answer_3.text
        );
        assert_eq!(
            starts(&log),
            after_enter,
            "{shell:?}: moving back inside started the program"
        );
        let answer_4 = session.type_line("cd /");
        assert!(
            !answer_4.text.contains("is not set"),
            "{shell:?}: leaving said it again: {}",
            answer_4.text
        );
        let answer_5 = session.type_line(&format!("cd {}", project.display()));
        assert_eq!(
            answer_5.text.matches("is not set").count(),
            1,
            "{shell:?}: entering again said: {}",
            answer_5.text
        );
        assert!(
            !world.home.join("state").join("folder-variables").exists(),
            "{shell:?}: a marker file was left behind"
        );
    }
}
