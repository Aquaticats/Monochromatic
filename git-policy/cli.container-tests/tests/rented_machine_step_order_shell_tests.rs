//! What:
//!  Runs the generated preparation,
//!  gate and checks scripts with stand-in programs
//!  and watches the order their steps begin and end in.
//! Why:
//!  Steps that need nothing from each other have to run beside each other,
//!  every line that needs a step has to come after the wait for it,
//!  and a step that fails beside another has to name itself and keep its lines whole.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the order of the rented machine steps', () => {});
//! ```

use monochromatic_empty_home as _;

/// Import the preparation script of a gate or checks call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateCallPrepareScriptOf } from '../src/remote_prepare_gate_call_script';
/// ```
use git_policy_cli_container_tests::remote_prepare_gate_call_script::gate_call_prepare_script_of;

/// Import the gate's script with a checks deadline and the script of a checks machine beside a gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateScriptOf, checksScriptBesideAGateOf } from '../src/remote_prepare_gate_scripts';
/// ```
use git_policy_cli_container_tests::remote_prepare_gate_scripts::{
    checks_script_beside_a_gate_of,
    gate_script_of,
};

/// Import the checks the gate runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RECORDED_CHECK_TASKS } from '../src/gate_verdict_constants';
/// ```
use git_policy_cli_container_tests::gate_verdict_constants::RECORDED_CHECK_TASKS;

/// Import the commit a call fetches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RentedFetchedCommit } from '../src/rented_commit_source';
/// ```
use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;

/// Import the standard library's file functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// The stand-in machine shared with the marker's controls.
mod rented_machine_world_support;

/// Import the stand-in machine and its helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { World, newWorld, writeProgram, writeMarker, wantedReleases, runScript } from './rented_machine_world_support';
/// ```
use rented_machine_world_support::{
    World,
    new_world,
    run_script,
    wanted_releases,
    write_marker,
    write_program,
};

/// The commit every case fetches.
const COMMIT: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// Every step the preparation starts beside another,
/// when each of its tools has to be downloaded.
const BESIDE_THE_PREPARATION: &[&str] = &[
    "commit-fetch",
    "git-manual-pages",
    "pants",
    "openssh",
    "rust-toolchain",
    "container-engine",
    "node",
    "linter",
];

/// What:
///  `fetched` is the commit the calls of these cases name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fetched = { commit: COMMIT, remoteUrl: 'https://example.invalid/repo.git' };
/// ```
fn fetched() -> RentedFetchedCommit {
    return RentedFetchedCommit {
        commit: String::from(COMMIT),
        // Copy the baked-in address into an owned `String`.
        remote_url: String::from("https://example.invalid/repo.git"),
    };
}

/// What:
///  `Behaviour` says what the stand-ins do beyond logging.
///  `Option<&str>` is a borrowed step name or `None`;
///  `bool` is true or false.
/// Why:
///  One set of stand-ins serves every case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Behaviour = { slow?: [step: string, until: string]; fails?: string; meet: boolean };
/// ```
#[derive(Default)]
struct Behaviour<'a> {
    /// This step's download does not end before the event named beside it has happened,
    /// or before a few seconds have gone by while the script waits for that very download.
    slow: Option<(&'a str, &'a str)>,
    /// This step's download fails with status 22.
    fails: Option<&'a str>,
    /// Every step's download waits until every step has begun its own.
    meet: bool,
}

/// What:
///  `stand_in_of` returns the shell text of one stand-in's part in a step:
///  it records that the step began,
///  waits and fails as told,
///  and records that it ended.
///  The step's name arrives in the shell variable `step`.
/// Why:
///  The order of the records is the order the script ran things in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function standInOf(world: World, behaviour: Behaviour): string
/// ```
fn stand_in_of(
    world: &World,
    behaviour: &Behaviour<'_>,
) -> String {
    // `.display()` renders a path as text.
    let events: String = world
        .calls
        .with_file_name("events.log")
        .display()
        .to_string();
    // `.unwrap_or("")` gives the empty name, which no step has, when no step was named.
    let (slow, until): (&str, &str) = behaviour.slow.unwrap_or(("", ""));
    let fails: &str = behaviour.fails.unwrap_or("");
    // What:     `usize::from(bool)` is 1 or 0; `*` multiplies.
    // Why:      A meeting of no steps is over at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meeting = behaviour.meet ? BESIDE_THE_PREPARATION.length : 0;
    // ```
    let meeting: usize = usize::from(behaviour.meet) * BESIDE_THE_PREPARATION.len();
    // The stand-in writes half a line, waits and finishes it, so that two steps printing at once would mix.
    return format!(
        "printf 'began %s\\n' \"$step\" >> '{events}'
printf 'half of %s' \"$step\"
looks=0
while test \"$(grep --count '^began ' '{events}')\" -lt {meeting}; do
  looks=$((looks + 1))
  if test $looks -gt 200; then printf 'met-nobody %s\\n' \"$step\" >> '{events}'; break; fi
  sleep 0.05
done
if test \"$step\" = '{slow}'; then
  looks=0
  until grep --quiet --line-regexp '{until}' '{events}' || test $looks -ge 60; do
    looks=$((looks + 1))
    sleep 0.05
  done
fi
printf ' and the rest of %s\\n' \"$step\"
if test \"$step\" = '{fails}'; then printf 'failed %s\\n' \"$step\" >> '{events}'; exit 22; fi
printf 'ended %s\\n' \"$step\" >> '{events}'
"
    );
}

/// What:
///  `prepare_world` is a stand-in machine for the preparation of a gate call:
///  with no marker every tool is downloaded,
///  and each step's download or fetch behaves as told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareWorld(prefix: string, behaviour: Behaviour): World
/// ```
fn prepare_world(
    prefix: &str,
    behaviour: &Behaviour<'_>,
) -> World {
    let world: World = new_world(prefix);
    let events: String = world
        .calls
        .with_file_name("events.log")
        .display()
        .to_string();
    fs::write(world.calls.with_file_name("events.log"), "").expect("events file");
    let part: String = stand_in_of(&world, behaviour);
    let programs = world.programs.as_path();
    // The download stand-in knows its step by the address it is asked for.
    write_program(
        programs.join("curl").as_path(),
        format!(
            "#!/bin/sh
out=
prev=
for arg in \"$@\"; do if test \"$prev\" = --output; then out=\"$arg\"; fi; prev=\"$arg\"; done
for url in \"$@\"; do :; done
case \"$url\" in
  *git-manpages*) step=git-manual-pages ;;
  */pants.*) step=pants ;;
  *powershell*) step=pwsh ;;
  *openssh-*) step=openssh ;;
  *rustup-init*) step=rust-toolchain ;;
  *podman-linux*) step=container-engine ;;
  *node-v*) step=node ;;
  *monochromatic-lint-*) step=linter ;;
  *) step= ;;
esac
case \"$*\" in *rustup-init*) printf '%s\\n' '#!/bin/sh' 'exit 0' > \"$out\" ;; *) printf 'downloaded\\n' > \"$out\" ;; esac
if test -n \"$step\"; then
{part}fi
"
        )
        .as_str(),
    );
    // One Git for every place a script finds one: the system's, the image's and the built one.
    let git: String = format!(
        "#!/bin/sh
printf 'git %s\\n' \"$*\" >> '{calls}'
if test \"$1\" != -C; then exit 0; fi
folder=$2
shift 2
case $1 in
  init) mkdir --parents \"$folder/.git\" ;;
  remote) if test \"$2\" = get-url; then exit 1; fi ;;
  rev-parse) cat \"$folder/.git/stand-in-head\" 2> /dev/null ;;
  fetch)
step=commit-fetch
{part}    if grep --quiet 'the system Git' /usr/bin/git 2> /dev/null; then :; fi
    ;;
  checkout) printf '%s\\n' '{COMMIT}' > \"$folder/.git/stand-in-head\" ;;
esac
",
        calls = world.calls.display()
    );
    write_program(programs.join("git").as_path(), git.as_str());
    write_program(world.root.join("usr/bin/git").as_path(), git.as_str());
    // `runuser --user NAME --` runs what follows; `timeout N` runs what follows.
    write_program(
        programs.join("runuser").as_path(),
        "#!/bin/sh\nshift 3\nexec \"$@\"\n",
    );
    write_program(
        programs.join("timeout").as_path(),
        "#!/bin/sh\nshift\nexec \"$@\"\n",
    );
    // The hand-over of the account's files is the line everything started beside has to be done by.
    write_program(
        programs.join("chown").as_path(),
        format!("#!/bin/sh\nif test \"$1\" = --recursive; then printf 'hand-over\\n' >> '{events}'; fi\n")
            .as_str(),
    );
    // The replacement of the system's Git is the line a fetch with that Git has to be done by.
    write_program(
        programs.join("ln").as_path(),
        format!(
            "#!/bin/sh\nfor last in \"$@\"; do :; done\ncase \"$last\" in */usr/bin/git) printf 'replace-system-git\\n' >> '{events}' ;; esac\nexec /usr/bin/ln \"$@\"\n"
        )
        .as_str(),
    );
    return world;
}

/// What:
///  `events_of` returns the recorded events of a case,
///  one a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const eventsOf = (world: World) => readFileSync(...).split('\n');
/// ```
fn events_of(world: &World) -> Vec<String> {
    return fs::read_to_string(world.calls.with_file_name("events.log"))
        .expect("events read")
        .lines()
        // Each borrowed line becomes an owned `String`.
        .map(String::from)
        .collect();
}

/// What:
///  `at` returns where an event stands among the events,
///  and fails the test when it never happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = (events: string[], event: string) => { const i = events.indexOf(event); assert(i >= 0); return i; };
/// ```
fn at(
    events: &[String],
    event: &str,
) -> usize {
    return events
        .iter()
        .position(|seen| return seen == event)
        .unwrap_or_else(|| panic!("{event} never happened: {events:#?}"));
}

/// Runs the gate call's preparation in a stand-in machine and returns its status,
/// output and events.
fn prepared(world: &World) -> (i32, String, Vec<String>) {
    let commit: RentedFetchedCommit = fetched();
    let script: String = gate_call_prepare_script_of(&world.pins, Some(&commit));
    let (status, stdout, stderr) = run_script(world, script.as_str());
    return (status, format!("{stdout}{stderr}"), events_of(world));
}

#[test]
fn every_step_of_the_preparation_that_needs_no_other_runs_beside_the_others() {
    let world = prepare_world(
        "steps-meet-",
        &Behaviour {
            meet: true,
            ..Behaviour::default()
        },
    );
    let (status, said, events) = prepared(&world);
    assert_eq!(status, 0, "{said}");
    assert!(
        !events
            .iter()
            .any(|event| return event.starts_with("met-nobody")),
        "a step ran while another had not begun: {events:#?}"
    );
    // Two steps printing at once never share a line.
    for step in BESIDE_THE_PREPARATION {
        let line: String = format!("half of {step} and the rest of {step}");
        assert!(
            said.lines().any(|seen| return seen == line),
            "{line} in {said}"
        );
        let timeline: String = fs::read_to_string(
            world
                .root
                .join("home/ubuntu/git-policy-cli-rented/rented-timeline.log"),
        )
        .expect("timeline reads");
        assert!(
            timeline.contains(&format!(" step-began {step}\n")),
            "{timeline}"
        );
        assert!(
            timeline.contains(&format!(" step-ended {step} 0\n")),
            "{timeline}"
        );
        assert!(
            said.contains(&format!("RENTED-MACHINE: step {step} began at ")),
            "{said}"
        );
        assert!(
            said.contains(&format!("RENTED-MACHINE: step {step} ended at ")),
            "{said}"
        );
    }
}

#[test]
fn each_step_started_beside_is_over_before_the_accounts_files_are_handed_over() {
    for step in BESIDE_THE_PREPARATION {
        let world = prepare_world(
            format!("steps-wait-{step}-").as_str(),
            &Behaviour {
                slow: Some((step, "hand-over")),
                ..Behaviour::default()
            },
        );
        let (status, said, events) = prepared(&world);
        assert_eq!(status, 0, "{step}: {said}");
        assert!(
            at(&events, format!("ended {step}").as_str()) < at(&events, "hand-over"),
            "{step} was still running at the hand-over: {events:#?}"
        );
    }
}

#[test]
fn a_fetch_with_the_systems_git_is_over_before_that_git_is_replaced() {
    let world = prepare_world(
        "steps-relink-",
        &Behaviour {
            slow: Some(("commit-fetch", "replace-system-git")),
            ..Behaviour::default()
        },
    );
    let (status, said, events) = prepared(&world);
    assert_eq!(status, 0, "{said}");
    assert!(
        at(&events, "ended commit-fetch") < at(&events, "replace-system-git"),
        "{events:#?}"
    );
}

#[test]
fn a_fetch_with_the_images_git_does_not_hold_the_git_step() {
    let world = prepare_world(
        "steps-image-git-",
        &Behaviour {
            slow: Some(("commit-fetch", "hand-over")),
            ..Behaviour::default()
        },
    );
    write_marker(&world, wanted_releases(&world.pins).as_slice());
    // The image's Git is the same stand-in as the system's.
    fs::copy(
        world.programs.join("git"),
        world.root.join("opt/mvm-dev-tools/git/bin/git"),
    )
    .expect("image Git stand-in");
    let (status, said, events) = prepared(&world);
    assert_eq!(status, 0, "{said}");
    // The fetch is collected after the Git step has ended: that step did not wait for it.
    let git_ended: usize = said
        .find("RENTED-MACHINE: step git ended")
        .expect("git step ends");
    let fetch_ended: usize = said
        .find("RENTED-MACHINE: step commit-fetch ended")
        .expect("fetch step ends");
    assert!(git_ended < fetch_ended, "{said}");
    assert!(
        at(&events, "ended commit-fetch") < at(&events, "hand-over"),
        "{events:#?}"
    );
    let calls: String = fs::read_to_string(world.calls.as_path()).expect("calls read");
    assert!(calls.contains("fetch --quiet --depth=1 origin"), "{calls}");
}

#[test]
fn a_step_that_fails_beside_the_others_names_itself_and_ends_the_preparation_with_its_status() {
    let world = prepare_world(
        "steps-fail-",
        &Behaviour {
            fails: Some("openssh"),
            slow: Some(("linter", "hand-over")),
            ..Behaviour::default()
        },
    );
    let (status, said, events) = prepared(&world);
    assert_eq!(status, 22, "{said}");
    assert!(
        said.contains("RENTED-MACHINE: step openssh failed with status 22"),
        "{said}"
    );
    assert!(!said.contains("RENTED-MACHINE: prepared"), "{said}");
    // The steps still running are waited for, and their lines are printed.
    at(&events, "ended linter");
    assert!(
        said.contains("half of linter and the rest of linter"),
        "{said}"
    );
    let timeline: String = fs::read_to_string(
        world
            .root
            .join("home/ubuntu/git-policy-cli-rented/rented-timeline.log"),
    )
    .expect("timeline reads");
    assert!(timeline.contains(" step-ended openssh 22\n"), "{timeline}");
}

#[test]
fn a_step_that_fails_in_the_scripts_own_shell_names_itself() {
    let world = prepare_world("steps-fail-here-", &Behaviour::default());
    write_program(
        world.programs.join("mandb").as_path(),
        "#!/bin/sh\nexit 0\n",
    );
    write_program(world.programs.join("make").as_path(), "#!/bin/sh\nexit 3\n");
    let (status, said, _events) = prepared(&world);
    assert_eq!(status, 3, "{said}");
    assert!(
        said.contains("RENTED-MACHINE: step git failed with status 3"),
        "{said}"
    );
}

#[test]
fn an_early_fetch_that_fails_leaves_the_answer_to_the_calls_own_fetch_step() {
    let world = prepare_world(
        "steps-fetch-fails-",
        &Behaviour {
            fails: Some("commit-fetch"),
            ..Behaviour::default()
        },
    );
    let (status, said, _events) = prepared(&world);
    assert_eq!(status, 0, "{said}");
    assert!(
        said.contains("RENTED-MACHINE: step commit-fetch failed with status 22"),
        "{said}"
    );
    assert!(said.contains("RENTED-MACHINE: prepared"), "{said}");
}

#[test]
fn output_that_ends_without_a_newline_does_not_join_the_next_line() {
    let world = prepare_world("steps-newline-", &Behaviour::default());
    write_program(
        world.root.join("usr/sbin/sshd").as_path(),
        "#!/bin/sh\nprintf 'no newline at the end'\n",
    );
    let (status, said, _events) = prepared(&world);
    assert_eq!(status, 0, "{said}");
    assert!(
        said.lines()
            .any(|line| return line == "no newline at the end"),
        "{said}"
    );
}

/// What:
///  `gate_world` is a stand-in machine for the gate's and the checks' scripts.
///  A crate fetch and the install of the Node packages each wait for the other to have begun,
///  and each crate fetch then takes a while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateWorld(prefix: string): World
/// ```
fn gate_world(prefix: &str) -> World {
    let world: World = new_world(prefix);
    let events: String = world
        .calls
        .with_file_name("events.log")
        .display()
        .to_string();
    // `pants_args` and `pants_paths` are where each direct Pants call records its words and first search path entry.
    let pants_args: String = world
        .calls
        .with_file_name("pants-args.log")
        .display()
        .to_string();
    let pants_paths: String = world
        .calls
        .with_file_name("pants-paths.log")
        .display()
        .to_string();
    fs::write(pants_args.as_str(), "").expect("pants-args log writes");
    fs::write(pants_paths.as_str(), "").expect("pants-paths log writes");
    fs::write(world.calls.with_file_name("events.log"), "").expect("events file");
    let programs = world.programs.as_path();
    write_program(
        programs.join("runuser").as_path(),
        "#!/bin/sh\nshift 3\nexec \"$@\"\n",
    );
    write_program(
        programs.join("timeout").as_path(),
        "#!/bin/sh\nshift\nexec \"$@\"\n",
    );
    write_program(
        programs.join("git").as_path(),
        format!("#!/bin/sh\ncase \"$*\" in *rev-parse*) printf '%s\\n' '{COMMIT}' ;; esac\n")
            .as_str(),
    );
    write_program(
        programs.join("cargo").as_path(),
        format!(
            "#!/bin/sh
case $1 in
  fetch)
    printf 'began crates\\n' >> '{events}'
    looks=0
    until grep --quiet '^began install' '{events}'; do
      looks=$((looks + 1))
      if test $looks -gt 200; then printf 'met-nobody crates\\n' >> '{events}'; break; fi
      sleep 0.05
    done
    case \"$*\" in *cli.fuzz*)
      looks=0
      until grep --quiet '^checks-began' '{events}' || test $looks -ge 60; do looks=$((looks + 1)); sleep 0.05; done ;;
    esac
    printf 'ended crates\\n' >> '{events}' ;;
  build) printf 'gate-program-build\\n' >> '{events}' ;;
esac
"
        )
        .as_str(),
    );
    write_program(
        programs.join("pnpm").as_path(),
        format!(
            "#!/bin/sh
printf 'began install\\n' >> '{events}'
looks=0
until grep --quiet '^began crates' '{events}'; do
  looks=$((looks + 1))
  if test $looks -gt 200; then printf 'met-nobody install\\n' >> '{events}'; break; fi
  sleep 0.05
done
printf 'installed\\n' >> '{events}'
"
        )
        .as_str(),
    );
    // The checks start Pants directly, which records that the checks began, its arguments and its first search path entry.
    write_program(
        programs.join("pants").as_path(),
        format!(
            "#!/bin/sh\nprintf 'checks-began\\n' >> '{events}'\nprintf '%s\\n' \"$*\" >> '{pants_args}'\nprintf '%s\\n' \"${{PATH%%:*}}\" >> '{pants_paths}'\n"
        )
        .as_str(),
    );
    // A launcher must never be started; this stand-in records any call that still reaches it.
    write_program(
        programs.join("launcher").as_path(),
        format!("#!/bin/sh\nprintf 'launcher-ran\\n' >> '{events}'\n").as_str(),
    );
    // The account's Cargo home, which the preparation leaves behind.
    fs::create_dir_all(world.root.join("home/ubuntu/.cargo")).expect("Cargo home");
    let home = world.root.join("home/ubuntu/git-policy-cli-rented");
    for folder in [
        "repository/.git",
        "repository/package/git-policy/cli",
        "repository/package/git-policy/cli.container-tests",
    ] {
        fs::create_dir_all(home.join(folder)).expect("repository folder");
    }
    return world;
}

/// Runs a gate's or a checks' script in a stand-in machine,
/// its own search path replaced by the stand-ins'.
fn run_stage_script(
    world: &World,
    script: &str,
) -> (String, Vec<String>) {
    let programs: String = world.programs.display().to_string();
    // The script's `export PATH=` line would put the real programs first.
    let kept: String = script
        .lines()
        .map(|line| {
            if line.starts_with("export PATH=/") {
                return format!("export PATH={programs}:$PATH");
            }
            return String::from(line);
        })
        .collect::<Vec<String>>()
        .join("\n");
    // `set -o pipefail` needs bash, which the machine's `/bin/sh` is by the time these scripts run.
    let bash: String = format!("exec bash <<'SCRIPT'\n{kept}\nSCRIPT\n");
    let (_status, stdout, stderr) = run_script(world, bash.as_str());
    return (format!("{stdout}{stderr}"), events_of(world));
}

/// Where the last of the crate fetches ended.
fn crates_ended(events: &[String]) -> usize {
    return events
        .iter()
        .rposition(|event| return event == "ended crates")
        .unwrap_or_else(|| panic!("no crate was fetched: {events:#?}"));
}

#[test]
fn the_gate_script_fetches_crates_beside_the_install_and_waits_before_the_checks_and_the_program() {
    let world = gate_world("gate-order-");
    let commit: RentedFetchedCommit = fetched();
    let script: String = gate_script_of("/mnt/shared/gate-subject.tar.gz", 900, Some(&commit));
    let (said, events) = run_stage_script(&world, script.as_str());
    assert!(
        !events
            .iter()
            .any(|event| return event.starts_with("met-nobody")),
        "{events:#?}"
    );
    assert!(
        crates_ended(&events) < at(&events, "checks-began"),
        "{events:#?}\n{said}"
    );
    assert!(
        crates_ended(&events) < at(&events, "gate-program-build"),
        "{events:#?}\n{said}"
    );
    for step in [
        "commit-checkout",
        "cargo-fetch",
        "pnpm-install",
        "build-context-folder",
    ] {
        assert!(
            said.contains(&format!("RENTED-MACHINE: step {step} ended at ")),
            "{step}: {said}"
        );
    }
}

#[test]
fn the_checks_script_fetches_crates_beside_the_install_and_waits_before_the_checks() {
    let world = gate_world("checks-order-");
    let commit: RentedFetchedCommit = fetched();
    let script: String =
        checks_script_beside_a_gate_of("/mnt/shared/gate-subject.tar.gz", 900, Some(&commit));
    let (said, events) = run_stage_script(&world, script.as_str());
    assert!(
        !events
            .iter()
            .any(|event| return event.starts_with("met-nobody")),
        "{events:#?}"
    );
    assert!(
        crates_ended(&events) < at(&events, "checks-began"),
        "{events:#?}\n{said}"
    );
}

/// What:
///  Every check calls Pants directly with the repository's package commands on its path,
///  and no check reaches a launcher.
/// Why:
///  the environment launcher is gone,
///  and a package command such as the Pants system binaries lives in the repository's `node_modules/.bin`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(events).not.toContain('launcher-ran');
/// expect(eachPantsCall.path.startsWith(`${repository}/node_modules/.bin:`)).toBe(true);
/// ```
#[test]
fn checks_run_pants_with_the_repository_package_commands_on_path_and_no_launcher() {
    // `commit` is the commit both scripts check out.
    let commit: RentedFetchedCommit = fetched();
    // `scripts` are the gate and checks scripts with the same deadline and fetched commit.
    let scripts: [(&str, String); 2] = [
        (
            "gate-checks-path-",
            gate_script_of("/mnt/shared/gate-subject.tar.gz", 900, Some(&commit)),
        ),
        (
            "checks-checks-path-",
            checks_script_beside_a_gate_of("/mnt/shared/gate-subject.tar.gz", 900, Some(&commit)),
        ),
    ];
    for (prefix, script) in scripts {
        // `world` is the disposable stand-in machine this script runs in.
        let world: World = gate_world(prefix);
        let (_said, events) = run_stage_script(&world, script.as_str());
        assert!(
            !events.iter().any(|event| return event == "launcher-ran"),
            "a check reached the launcher: {events:#?}"
        );
        // `args_text` and `paths_text` are the direct Pants calls' recorded words and first search path entries.
        let args_text: String = fs::read_to_string(world.calls.with_file_name("pants-args.log"))
            .expect("pants-args log reads");
        let paths_text: String = fs::read_to_string(world.calls.with_file_name("pants-paths.log"))
            .expect("pants-paths log reads");
        // `args` are the argument lists each Pants call received.
        let mut args: Vec<&str> = args_text.lines().collect();
        args.sort_unstable();
        // `expected_args` are the LISTS every check should have run, in sorted order.
        let mut expected_args: Vec<String> = RECORDED_CHECK_TASKS
            .iter()
            .map(|task| return format!("--no-pantsd export-codegen {task}"))
            .collect();
        expected_args.sort_unstable();
        assert_eq!(
            args,
            expected_args
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>(),
            "{args_text}"
        );
        // `paths` are the first search path entries each Pants call received.
        let paths: Vec<&str> = paths_text.lines().collect();
        assert_eq!(paths.len(), RECORDED_CHECK_TASKS.len(), "{paths_text}");
        // `expected_path` is the repository's package command folder at the front of each search path.
        let expected_path: String = format!(
            "{}/home/ubuntu/git-policy-cli-rented/repository/node_modules/.bin",
            world.root.display()
        );
        for path in paths {
            assert_eq!(path, expected_path.as_str(), "{paths_text}");
        }
    }
}
