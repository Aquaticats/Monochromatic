//! What:
//! Starts a second shell inside a project and checks that leaving the project in it
//! restores a set variable and takes an appended text out.
//! Why:
//! The record travels in the environment,
//! so a shell inside another one lets go of the project too.

use monochromatic_empty_home as _;

mod common;

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use common::{
    Session,
    World,
    folder,
    pwsh_quote,
    world,
    write_project,
};
use folder_variables::shells::Shell;

const ALLOWED: &str = r#"{
  "allowed": [
    { "name": ["HCLOUD_LOCATION"], "value": ["[a-z]{3}[0-9]"], "in": ["~/work/.*"] },
    { "name": ["NODE_OPTIONS"], "value": ["--max-old-space-size=[0-9]+"], "in": ["~/work/.*"] }
  ]
}"#;

fn set_node_options(shell: Shell) -> String {
    return match shell {
        Shell::Fish => String::from("set -gx NODE_OPTIONS --require=old.js"),
        Shell::Bash | Shell::Zsh => String::from("export NODE_OPTIONS=--require=old.js"),
        Shell::Pwsh => String::from("$env:NODE_OPTIONS = '--require=old.js'"),
    };
}

fn inner_command(
    shell: Shell,
    script: &Path,
) -> String {
    return match shell {
        Shell::Bash => format!("bash --noprofile --norc {}", script.display()),
        Shell::Zsh => format!("zsh -f {}", script.display()),
        Shell::Fish => format!("fish --no-config {}", script.display()),
        Shell::Pwsh => format!(
            "pwsh -NoLogo -NoProfile -File {}",
            pwsh_quote(&script.display().to_string())
        ),
    };
}

fn write_inner_script(
    world: &World,
    shell: Shell,
    saved_functions: Option<&PathBuf>,
) -> PathBuf {
    let script: PathBuf = world.home.join("inner_script.ps1");
    let start: String = match saved_functions {
        Some(path) => match shell {
            Shell::Bash | Shell::Zsh | Shell::Fish => format!("source {}", path.display()),
            Shell::Pwsh => format!(". {}", pwsh_quote(&path.display().to_string())),
        },
        None => match shell {
            Shell::Bash => String::from("eval \"$(folder-variables init bash)\""),
            Shell::Zsh => String::from("eval \"$(folder-variables init zsh)\""),
            Shell::Fish => String::from("folder-variables init fish | source"),
            Shell::Pwsh => String::from(
                "Invoke-Expression ((& folder-variables init pwsh) -join [Environment]::NewLine)",
            ),
        },
    };
    let text: String = match shell {
        Shell::Pwsh => format!(
            "{start}\nSet-Location /\nWrite-Output (\"SET=<{{0}}> APP=<{{1}}>\" -f $env:HCLOUD_LOCATION, $env:NODE_OPTIONS)\n"
        ),
        Shell::Bash | Shell::Zsh | Shell::Fish => format!(
            "{start}\ncd /\nprintf 'SET=<%s> APP=<%s>\\n' \"$HCLOUD_LOCATION\" \"$NODE_OPTIONS\"\n"
        ),
    };
    fs::write(&script, text).expect("write inner script");
    return script;
}

#[test]
fn a_shell_inside_a_shell_leaves_the_project_for_a_set_and_an_appended_variable() {
    let cases: [(&str, Shell, Shell, bool); 10] = [
        ("fish starts bash", Shell::Fish, Shell::Bash, false),
        ("bash starts bash", Shell::Bash, Shell::Bash, false),
        ("bash starts zsh", Shell::Bash, Shell::Zsh, false),
        (
            "bash starts bash with only the saved functions",
            Shell::Bash,
            Shell::Bash,
            true,
        ),
        ("pwsh starts bash", Shell::Pwsh, Shell::Bash, false),
        ("pwsh starts zsh", Shell::Pwsh, Shell::Zsh, false),
        ("pwsh starts fish", Shell::Pwsh, Shell::Fish, false),
        ("bash starts pwsh", Shell::Bash, Shell::Pwsh, false),
        ("zsh starts pwsh", Shell::Zsh, Shell::Pwsh, false),
        ("fish starts pwsh", Shell::Fish, Shell::Pwsh, false),
    ];
    for (name, outer, inner_shell, saved) in cases {
        let world: World = world(Some(ALLOWED));
        let project: PathBuf = folder(&world, "work/proj");
        write_project(
            &project,
            r#"{ "HCLOUD_LOCATION": "nbg1", "NODE_OPTIONS": { "append": "--max-old-space-size=4096", "separator": " " } }"#,
        );
        let functions: Option<PathBuf> = if saved {
            Some(world.home.join("saved_functions.sh"))
        } else {
            None
        };
        let mut session: Session = Session::start(outer, &world, &[], &[]);
        let answer_1 = session.type_line(&set_node_options(outer));
        assert!(answer_1.text.contains("P> "), "{name}: {}", answer_1.text);
        session.type_line(&format!("cd {}", project.display()));
        if let Some(path) = &functions {
            let saved_answer = session.type_line(&format!("for f in $(compgen -A function __folder_variables) cd; do declare -f \"$f\" || true; done > {}", path.display()));
            assert!(
                saved_answer.text.contains("P> "),
                "{name}: {}",
                saved_answer.text
            );
            let saved_text: String = fs::read_to_string(path).expect("read saved functions");
            assert!(
                saved_text.contains("__folder_variables_ask"),
                "{name}: saved functions have no hook: {saved_text}"
            );
        }
        let script: PathBuf = write_inner_script(&world, inner_shell, functions.as_ref());
        let inner_line: String = inner_command(inner_shell, &script);
        let answer_2 = session.type_line(&inner_line);
        assert!(
            answer_2.text.contains("SET=<> APP=<--require=old.js>"),
            "{name}: {}",
            answer_2.text
        );
    }
}
