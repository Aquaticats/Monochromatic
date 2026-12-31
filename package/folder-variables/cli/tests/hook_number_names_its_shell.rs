//! What:
//! Runs doctor from a hooked shell and from a child shell without the hook.
//! Why:
//! FOLDER_VARIABLES_HOOK holds the number of the hooked shell and is inherited,
//! so doctor compares it with the shell it was started from.

use monochromatic_empty_home as _;

mod common;

use std::path::PathBuf;

use common::{
    Session,
    World,
    folder,
    world,
    write_project,
};

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] }
  ]
}"#;

#[test]
fn doctor_says_the_hook_is_loaded_in_its_shell_and_not_in_a_child_without_it() {
    for shell in common::shells() {
        let world: World = world(Some(ALLOWED));
        common::install_hook_lines(&world);
        let project: PathBuf = folder(&world, "work/proj");
        write_project(&project, r#"{ "HCLOUD_LOCATION": "nbg1" }"#);
        let mut session: Session = Session::start(shell, &world, &[], &[]);
        session.type_line(&format!("cd {}", project.display()));
        let answer_1 = session.type_line("folder-variables doctor");
        assert!(
            !answer_1
                .text
                .contains("the hook is not loaded in this terminal"),
            "{shell:?}: doctor in the hooked shell said it is not loaded: {}",
            answer_1.text
        );
        let answer_2 =
            session.type_line("bash --noprofile --norc -c 'folder-variables doctor; true'");
        assert!(
            answer_2
                .text
                .contains("the hook is not loaded in this terminal"),
            "{shell:?}: doctor in a child shell without the hook did not say so: {}",
            answer_2.text
        );
    }
}
