//! What:
//!  The scripted state and answers a fake `podman exec` returns during replay.
//! Why:
//!  The service-manager proof tests need no real container,
//!  manager,
//!  bus or installation;
//!  these rules reproduce the fake stand-in's captured answers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let state = { desktopAlive: false, reloadCount: 0 }; function answer(script) { ... }
//! ```

use git_policy_cli_container_tests::service_manager_proof_command_runner::CommandOutcome;
use git_policy_cli_container_tests::service_manager_proof_constants::CONTAINER_RUNTIME_DIRECTORY;
use git_policy_cli_container_tests::service_manager_proof_unit_text::earlier_service_text;
use std::collections::BTreeMap;

/// One fake manager and container state,
/// reset when `podman run` starts.
#[derive(Clone, Debug, Default)]
pub struct FakeState {
    /// Whether the desktop stand-in units are active.
    pub desktop_alive: bool,
    /// How many failed-unit reads happened.
    pub failed_unit_calls: u64,
    /// How many finished reload lines the manager log holds.
    pub reload_count: u64,
    /// How many commit-count reads happened.
    pub rev_list_calls: u64,
    /// How many system-manager readiness checks happened.
    pub system_checks: u64,
    /// Output files background commits wrote,
    /// keyed by change name.
    pub background_outputs: BTreeMap<String, String>,
}

/// Build a successful command outcome with the given standard output.
pub fn ok_output(stdout: &str) -> CommandOutcome {
    return CommandOutcome {
        status: Some(0),
        signal: None,
        stdout: stdout.to_owned(),
        stderr: String::new(),
    };
}

/// Build a failed command outcome with the given status and standard error.
pub fn failed_output(
    status: i32,
    stderr: &str,
) -> CommandOutcome {
    return CommandOutcome {
        status: Some(status),
        signal: None,
        stdout: String::new(),
        stderr: stderr.to_owned(),
    };
}

/// Read the text between one prefix and the next single quote.
fn quoted_after(
    script: &str,
    prefix: &str,
) -> String {
    let at: usize = match script.find(prefix) {
        Some(value) => value + prefix.len(),
        None => return String::new(),
    };
    let rest: &str = &script[at..];
    return match rest.find('\'') {
        Some(end) => rest[..end].to_owned(),
        None => String::new(),
    };
}

/// Read the unit count after the `while` loop's `-lt` word.
fn units_in_load_script(script: &str) -> f64 {
    let marker: &str = "-lt ";
    let at: usize = match script.find(marker) {
        Some(value) => value + marker.len(),
        None => return 0.0,
    };
    let rest: &str = &script[at..];
    let end: usize = rest
        .find(|character: char| return character.is_whitespace() || character == ']')
        .unwrap_or(rest.len());
    return rest[..end].parse::<f64>().unwrap_or(0.0);
}

/// Read a `/run/user/0/<name>.out` change name from a waited script.
fn waited_change(script: &str) -> String {
    let marker: &str = "/run/user/0/";
    let at: usize = match script.find(marker) {
        Some(value) => value + marker.len(),
        None => return String::new(),
    };
    let rest: &str = &script[at..];
    return match rest.find(".out") {
        Some(end) => rest[..end].to_owned(),
        None => String::new(),
    };
}

/// Answer one captured script from the fake state and scenario name.
pub fn answer_script(
    state: &mut FakeState,
    scenario: &str,
    script: &str,
) -> CommandOutcome {
    if scenario == "transport-once" && state.system_checks == 0 && script == "true" {
        state.system_checks += 1;
        return failed_output(1, "can only create exec sessions on running containers\n");
    }
    if script == "true" {
        return ok_output("");
    }
    if script == "refused-script" {
        return failed_output(1, "fake podman: refused refusalscript\n");
    }
    if script.contains("systemctl is-system-running") {
        state.system_checks += 1;
        return ok_output("running\n");
    }
    if script.contains("StartTransientUnit") {
        let units: f64 = units_in_load_script(script);
        state.reload_count += 1;
        return ok_output(format!("{}\n", units + 1.0).as_str());
    }
    if script.contains("dbus-daemon --session") {
        return ok_output("");
    }
    if script.contains("cat > /run/user/0/systemd/user/desktop-probe.service") {
        state.desktop_alive = true;
        return ok_output("");
    }
    if script.contains("systemctl --user show --property=ActiveState") {
        return ok_output(if state.desktop_alive {
            "active\nactive\n:1.4\n"
        } else {
            "inactive\ninactive\nnone\n"
        });
    }
    if script == format!("cat {CONTAINER_RUNTIME_DIRECTORY}/user-manager.log 2>/dev/null || true") {
        let mut log: String = String::new();
        for _ in 0..state.reload_count {
            log.push_str("systemd[1]: Reloading finished in 487 ms.\n");
        }
        return ok_output(log.as_str());
    }
    if script == "systemctl --user daemon-reload" {
        state.reload_count += if scenario == "planted-double" { 2 } else { 1 };
        if scenario != "planted-not-killed" {
            state.desktop_alive = false;
        }
        return ok_output("");
    }
    if script
        .contains("cat > /run/user/0/systemd/user/monochromatic-git-policy-cli@.service <<'EOF'")
    {
        return ok_output("");
    }
    if script.starts_with("grep --max-count=1 \"^ExecStart=\"") {
        if script.contains("2>/dev/null || echo none") {
            return ok_output(
                "ExecStart=/run/user/0/monochromatic-git-policy-cli-bin monochromatic-git-policy-cli service run --journal %S/monochromatic-git-policy-cli/service/%i --git /usr/bin/git --instance %i\n",
            );
        }
        let line: &str = earlier_service_text()
            .lines()
            .find(|candidate| return candidate.starts_with("ExecStart="))
            .unwrap_or("");
        return ok_output(format!("{line}\n").as_str());
    }
    if script.contains("cp /opt/release-a/git /opt/release-b/git") {
        return ok_output("");
    }
    if script.starts_with("chmod +x ") || script.starts_with("mkdir --parents ") {
        return ok_output("");
    }
    if script.contains("chown 0:0 /work") {
        return ok_output("");
    }
    if script.contains("& echo started") {
        let change: String = quoted_after(script, "commit --message '");
        let mut status: i32 = 0;
        if scenario == "background-fail" && change == "window-a" {
            status = 1;
        }
        if scenario == "background-second-fail" && change == "window-b" {
            status = 1;
        }
        let output: String = format!("[main abc1234] {change}\n 1 file changed\nstatus={status}\n");
        state.background_outputs.insert(change, output);
        return ok_output("started\n");
    }
    if script.contains("grep --quiet '^status='") {
        let change: String = waited_change(script);
        let output: String = state
            .background_outputs
            .get(change.as_str())
            .cloned()
            .unwrap_or_default();
        return ok_output(output.as_str());
    }
    if script.contains("PIPESTATUS") {
        let change: String = quoted_after(script, "commit --message '");
        let mut status: i32 = 0;
        if scenario == "install-commit-fails" && change == "install" {
            status = 1;
        }
        if scenario == "second-commit-fails" && change == "second-worktree" {
            status = 1;
        }
        return ok_output(
            format!("[main abc1234] {change}\n 1 file changed\nstatus={status}\n").as_str(),
        );
    }
    if script.contains("set +e")
        && script.contains("cd /work/")
        && script.contains("echo \"status=$?\"")
    {
        let change: String = quoted_after(script, "commit --message '");
        let mut status: i32 = 0;
        if scenario == "commit-fails" && change == "a1" {
            status = 1;
        }
        if scenario == "desktop-dies" && change == "b1" {
            state.desktop_alive = false;
        }
        if scenario == "reload-asked" && change == "b1" {
            state.reload_count += 1;
        }
        return ok_output(
            format!("[main abc1234] {change}\n 1 file changed\nstatus={status}\n").as_str(),
        );
    }
    if script.contains("( printf 'base") && script.trim_end().ends_with("wait") {
        let mut lines: Vec<String> = vec![
            String::from("done p1 0"),
            String::from("done p2 0"),
            String::from("done p3 0"),
            String::from("done p4 0"),
        ];
        if scenario == "caller-fails" {
            lines[1] = String::from("done p2 1");
        }
        return ok_output(format!("{}\n", lines.join("\n")).as_str());
    }
    if script.starts_with("readlink ") {
        return ok_output("/opt/release-old/git\n");
    }
    if script == "rm -rf /opt/release-old" {
        return ok_output("");
    }
    if script == "date +%s" {
        return ok_output("1760000000\n");
    }
    if script.contains("systemctl --user restart") {
        return ok_output(
            "monochromatic-git-policy-cli@work-one.service\nmonochromatic-git-policy-cli@work-two.service\n 2 active\n",
        );
    }
    if script.contains("journalctl --no-pager --output=short-iso --since=@")
        && script.contains("grep -E 'monochromatic-git-policy-cli@|started release='")
    {
        if scenario == "no-starts" {
            return ok_output("");
        }
        let start_one: &str = "2026-11-13T00:00:01+0000 machine systemd[1]: monochromatic-git-policy-cli@work-one.service: started release=0.6.1-alpha.21\n";
        let start_two: &str = "2026-11-13T00:00:02+0000 machine systemd[1]: monochromatic-git-policy-cli@work-two.service: started release=0.6.1-alpha.21\n";
        if scenario == "exec-failure" {
            return ok_output(format!("{start_one}2026-11-13T00:00:03+0000 machine systemd[1]: monochromatic-git-policy-cli@work-two.service: Failed to locate executable: 203/EXEC\n").as_str());
        }
        if scenario == "start-limit" {
            return ok_output(format!("{start_one}2026-11-13T00:00:03+0000 machine systemd[1]: monochromatic-git-policy-cli@work-two.service: start-limit-hit\n").as_str());
        }
        return ok_output(format!("{start_one}{start_two}").as_str());
    }
    if script.contains("--unit 'monochromatic-git-policy-cli@*'") {
        return ok_output(
            "2026-11-13T00:00:01+0000 machine monochromatic-git-policy-cli@work-one.service: started release=0.6.1-alpha.21\n2026-11-13T00:00:02+0000 machine monochromatic-git-policy-cli@work-two.service: exiting reason=success\n",
        );
    }
    if script.contains("list-units --state=failed") {
        state.failed_unit_calls += 1;
        let failed: bool = (scenario == "failed-before" && state.failed_unit_calls >= 1)
            || (scenario == "failed-after" && state.failed_unit_calls >= 2);
        return ok_output(if failed {
            "monochromatic-git-policy-cli@work-two.service\n"
        } else {
            ""
        });
    }
    if script.contains("rm -f /run/user/0/systemd/user/monochromatic-git-policy-cli-worktree-notes/*.units-the-manager-read") {
        return ok_output("");
    }
    if script.contains("rev-list --count HEAD") {
        state.rev_list_calls += 1;
        let mut count: u64 = if state.rev_list_calls == 1 { 2 } else { 4 };
        if scenario == "added-wrong" && state.rev_list_calls >= 2 {
            count = 5;
        }
        return ok_output(format!("{count}\n").as_str());
    }
    return failed_output(
        1,
        format!("fake podman: unhandled script: {script}\n").as_str(),
    );
}
