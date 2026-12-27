//! What:
//! Takes away the `podman-lean.service` and `podman-lean.timer` files an older installed program wrote,
//! once,
//! without reloading the user manager and without stopping a pass that runs.
//! Why:
//! The automatic service replaces the old hourly timer,
//! and the old timer would start a second pass beside the service.
//! A file whose first line says it was written by this program or by `podman-lean` is one of ours;
//! every other file is left alone,
//! and a second run finds nothing to do.

/// Import the installed user manager steps that never reload the manager.
use monochromatic_installing_a_user_unit::manager_commands::{
    RunProgram,
    absent_unit,
    make_the_manager_let_go,
    systemctl,
};
/// Import the process-environment module for the manager's folders.
use std::env;
/// Import the file and directory calls of the two unit files.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the bounded runner of a manager command.
use crate::lean::podman_real::run_program;

/// Import the old unit file names from the limits file.
use crate::lean::service_units::{
    OLD_SERVICE_NAME,
    OLD_TIMER_NAME,
};

/// The first lines of the old service file that either program wrote.
const SERVICE_FIRST_LINES: [&str; 2] = [
    "# One pass of podman-lean: it removes what Podman leaves behind after its age.",
    "# One pass of podman-shadow lean: it removes what Podman leaves behind after its age.",
];

/// The first lines of the old timer file that either program wrote.
const TIMER_FIRST_LINES: [&str; 2] = [
    "# Starts podman-lean.service each hour. Written by `podman-lean service-install`.",
    "# Starts podman-lean.service each hour. Written by `podman-shadow lean service-install`.",
];

/// What:
/// `first_line_is_one_of` says whether the file at `path` starts with one of the known writer lines.
/// Why:
/// A unit file a person wrote by hand must stay untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstLineIsOneOf = (path: string, lines: readonly string[]): boolean => { try { const first = readFileSync(path, 'utf8').split('\n')[0]; return lines.includes(first); } catch { return false; } };
/// ```
fn first_line_is_one_of(
    path: &Path,
    lines: &[&str],
) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    let Some(first) = text.lines().next() else {
        return false;
    };
    return lines.iter().any(|wanted| return first == *wanted);
}

/// What:
/// `unit_directories` names the user unit folders of the manager's environment.
/// Why:
/// The old install wrote under `HOME/.config/systemd/user`,
/// while a manager with `XDG_CONFIG_HOME` reads its units from there as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitDirectories = (): string[] => { const out: string[] = []; if (process.env.HOME) out.push(join(process.env.HOME, '.config/systemd/user')); if (process.env.XDG_CONFIG_HOME) out.push(join(process.env.XDG_CONFIG_HOME, 'systemd/user')); return out; };
/// ```
fn unit_directories() -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = Vec::new();
    if let Some(home) = env::var_os("HOME").filter(|value| return !value.is_empty()) {
        directories.push(PathBuf::from(home).join(".config/systemd/user"));
    }
    if let Some(config) = env::var_os("XDG_CONFIG_HOME").filter(|value| return !value.is_empty()) {
        let path: PathBuf = PathBuf::from(config).join("systemd/user");
        if !directories.contains(&path) {
            directories.push(path);
        }
    }
    return directories;
}

/// What:
/// `disable_the_old_timer` removes the timer's enablement link without a reload of the manager.
/// Why:
/// A timer left enabled would come back at the next login or boot even after its file is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function disableTheOldTimer(run: RunProgram): string | undefined { try { systemctl(run, ['disable', '--no-reload', 'podman-lean.timer']); return undefined; } catch (reason) { return absentUnit(reason) ? undefined : reason; } }
/// ```
fn disable_the_old_timer(run: RunProgram) -> Option<String> {
    return match systemctl(run, &["disable", "--no-reload", OLD_TIMER_NAME]) {
        Ok(_) => None,
        Err(reason) if absent_unit(&reason) => None,
        Err(reason) => Some(format!(
            "could not disable {OLD_TIMER_NAME}: {reason}"
        )),
    };
}

/// What:
/// `take_away_the_old_units_in` removes the old matching unit files in these folders and answers the lines to log.
/// Why:
/// The manager steps never stop the old service,
/// so a pass that runs is not cut;
/// the files are removed even while the manager still holds that running copy,
/// and a second call with no matching file asks the manager nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeAwayTheOldUnitsIn(directories: string[], run: RunProgram): string[] { const found = ...; if (found.length === 0) return []; try { makeTheManagerLetGo(run, 'podman-lean.service', 'podman-lean.timer', ['podman-lean.service', 'podman-lean.timer']); } catch (reason) { lines.push(reason); } const disabled = disableTheOldTimer(run); ... for (const path of found) { removeSync(path); lines.push(`removed ${path}`); } return lines; }
/// ```
pub fn take_away_the_old_units_in(
    directories: &[PathBuf],
    run: RunProgram,
) -> Vec<String> {
    let mut found: Vec<PathBuf> = Vec::new();
    for directory in directories {
        let service: PathBuf = directory.join(OLD_SERVICE_NAME);
        if first_line_is_one_of(&service, &SERVICE_FIRST_LINES) {
            found.push(service);
        }
        let timer: PathBuf = directory.join(OLD_TIMER_NAME);
        if first_line_is_one_of(&timer, &TIMER_FIRST_LINES) {
            found.push(timer);
        }
    }
    if found.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<String> = Vec::new();
    match make_the_manager_let_go(
        run,
        OLD_SERVICE_NAME,
        OLD_TIMER_NAME,
        &[OLD_SERVICE_NAME, OLD_TIMER_NAME],
    ) {
        Ok(still_held) => {
            if !still_held.is_empty() {
                lines.push(format!(
                    "the manager still holds {}; a running pass continues under it",
                    still_held.join(" | ")
                ));
            }
        }
        Err(reason) => lines.push(format!(
            "could not make the manager let go of the old units: {reason}"
        )),
    }
    if let Some(problem) = disable_the_old_timer(run) {
        lines.push(problem);
    }
    for path in found {
        match fs::remove_file(&path) {
            Ok(()) => lines.push(format!("removed the old unit {}", path.display())),
            Err(error) => lines.push(format!("could not remove {}: {error}", path.display())),
        }
    }
    return lines;
}

/// What:
/// `take_away_the_old_units` removes the old units from the manager's own folders with the bounded runner.
/// Why:
/// The service calls this once when it starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeAwayTheOldUnits = (): string[] => takeAwayTheOldUnitsIn(unitDirectories(), runProgram);
/// ```
pub fn take_away_the_old_units() -> Vec<String> {
    return take_away_the_old_units_in(&unit_directories(), run_program);
}
