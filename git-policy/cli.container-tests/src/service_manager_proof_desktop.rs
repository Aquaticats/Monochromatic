//! What:
//!  The desktop stand-in,
//!  its state and the manager reload records the reload proof judges.
//! Why:
//!  The harm the incident showed was an unrelated desktop service and its bound target ending;
//!  every proof step reads both and the manager's reload log.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startDesktop({ machine, probeDeadline }); desktop({ machine }); reloads({ machine });
//! ```

/// What:
///  `CONTAINER_RUNTIME_DIRECTORY` is the account runtime folder inside a proof container
///  and `MANAGER_LOG_PATH` is the log file its fixture user manager writes reload records to.
///  Their sibling typing the paths again here would drift from the scripts that write them.
/// Why:
///  the start script writes the two unit files under that folder and `reloads` reads that log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const containerRuntimeDirectory = '/run/user/0'; export const managerLogPath = '/run/user/0/user-manager.log';
/// ```
use crate::service_manager_proof_constants::{
    CONTAINER_RUNTIME_DIRECTORY,
    MANAGER_LOG_PATH,
};
/// What:
///  `ProofContext` is the effectful handle every step receives:
///  runner,
///  printer,
///  sleeper and started containers.
///  Its sibling module globals would share one machine list between proof runs.
/// Why:
///  each desktop read and start runs through the context's injected command seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await context.inside({ machine, script });
/// ```
use crate::service_manager_proof_context::ProofContext;
/// What:
///  `ServiceManagerProofError` is the refusal returned when the stand-in cannot be read or started.
///  Its sibling a plain `String` would not carry the error class captured outcomes name.
/// Why:
///  both functions below return it so a failed `podman exec` reaches the proof typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `Machine` names the one disposable container a proof step asks.
///  Its sibling a bare container string would lose the unit count the proof holds.
/// Why:
///  every desktop read and start names its machine in the `podman exec` it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
use crate::service_manager_proof_machine_types::Machine;

/// What:
///  `DesktopState` holds the desktop service's state,
///  its bound target's state
///  and the bus name's owner.
/// Why:
///  The proof judges both unit states and the bus name owner,
///  not a log line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DesktopState = { readonly service: string; readonly target: string; readonly owner: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DesktopState {
    /// The service's `ActiveState`.
    pub service: String,
    /// The target's `ActiveState`.
    pub target: String,
    /// The owner of the bus name,
    /// or `none`.
    pub owner: String,
}

/// What:
///  `desktop_probe_service_unit` is the generated service unit text.
/// Why:
///  Tests materialize it in a disposable folder and the start script writes it verbatim through a heredoc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [`[Unit]`, 'Description=Disposable desktop lifetime probe', '[Service]', 'Type=dbus', 'BusName=org.example.DesktopProbe', 'ExecStart=/usr/sbin/dbus-test-tool echo --session --name=org.example.DesktopProbe', `TimeoutStartSec=${probeDeadline}`, 'Restart=no'].join('\n')
/// ```
pub fn desktop_probe_service_unit(probe_deadline: &str) -> String {
    return format!(
        "[Unit]\nDescription=Disposable desktop lifetime probe\n[Service]\nType=dbus\nBusName=org.example.DesktopProbe\nExecStart=/usr/sbin/dbus-test-tool echo --session --name=org.example.DesktopProbe\nTimeoutStartSec={probe_deadline}\nRestart=no\n"
    );
}

/// What:
///  `desktop_probe_target_unit` is the generated target unit text bound to the service.
/// Why:
///  The target's own `ActiveState` is the second half of the stand-in's survival.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['[Unit]', 'Description=Disposable target bound to the desktop probe', 'Requires=desktop-probe.service', 'BindsTo=desktop-probe.service'].join('\n')
/// ```
pub fn desktop_probe_target_unit() -> String {
    return String::from(
        "[Unit]\nDescription=Disposable target bound to the desktop probe\nRequires=desktop-probe.service\nBindsTo=desktop-probe.service\n",
    );
}

/// What:
///  `desktop_start_script` builds the script that writes both unit files and starts the target.
/// Why:
///  The fixture starts the stand-in after seeding so seeding cannot be mistaken
///  for what an arm did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [`cat > ${unitDirectory}/desktop-probe.service <<'EOF'`, ...service lines, 'EOF', `cat > ${unitDirectory}/desktop-probe.target <<'EOF'`, ...target lines, 'EOF', 'systemctl --user start desktop-probe.target'].join('\n');
/// ```
pub fn desktop_start_script(probe_deadline: &str) -> String {
    let unit_directory: String = format!("{CONTAINER_RUNTIME_DIRECTORY}/systemd/user");
    return format!(
        "cat > {unit_directory}/desktop-probe.service <<'EOF'\n{}EOF\ncat > {unit_directory}/desktop-probe.target <<'EOF'\n{}EOF\nsystemctl --user start desktop-probe.target",
        desktop_probe_service_unit(probe_deadline),
        desktop_probe_target_unit()
    );
}

/// What:
///  `desktop_read_script` builds the three-question state read script.
/// Why:
///  One `podman exec` asks both unit states and the bus name owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['systemctl --user show --property=ActiveState --value desktop-probe.service', 'systemctl --user show --property=ActiveState --value desktop-probe.target', 'busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus GetNameOwner s org.example.DesktopProbe 2>/dev/null || echo none'].join('\n')
/// ```
pub fn desktop_read_script() -> String {
    return String::from(
        "systemctl --user show --property=ActiveState --value desktop-probe.service\nsystemctl --user show --property=ActiveState --value desktop-probe.target\nbusctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus GetNameOwner s org.example.DesktopProbe 2>/dev/null || echo none",
    );
}

/// What:
///  `describe` renders one desktop state in the line reports print.
/// Why:
///  Step lines and deaths quote this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `service=${state.service} target=${state.target} owner=${state.owner}`;
/// ```
pub fn describe(state: &DesktopState) -> String {
    return format!(
        "service={} target={} owner={}",
        state.service, state.target, state.owner
    );
}

/// What:
///  `is_alive` says whether both units are active and a bus name owner exists.
/// Why:
///  The proof fails when the unrelated desktop ends at any step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.service === 'active' && state.target === 'active' && state.owner !== 'none';
/// ```
pub fn is_alive(state: &DesktopState) -> bool {
    return state.service == "active" && state.target == "active" && state.owner != "none";
}

/// What:
///  `records_a_reload` says whether one manager log line records a finished reload.
/// Why:
///  The fixture counts only its manager's finished reload records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.includes('Reloading finished in');
/// ```
pub fn records_a_reload(line: &str) -> bool {
    return line.contains("Reloading finished in");
}

/// What:
///  `reload_duration` reduces one manager reload line to its duration tail.
/// Why:
///  Reports print the duration without the manager's surrounding sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const phrase = 'Reloading finished in '; const at = line.lastIndexOf(phrase); if (at === -1) return line; return `reload ${line.slice(at + phrase.length)}`;
/// ```
pub fn reload_duration(line: &str) -> String {
    let phrase: &str = "Reloading finished in ";
    return match line.rfind(phrase) {
        Some(at) => {
            let tail: &str = &line[at + phrase.len()..];
            format!("reload {tail}")
        }
        None => line.to_owned(),
    };
}

/// What:
///  `desktop` asks the machine for the stand-in's current state.
/// Why:
///  Every proof step reads the desktop stand-in after it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await inside({ machine, script: ... }); const [service = '', target = '', owner = ''] = answer.split('\n'); return { service, target, owner };
/// ```
pub fn desktop(
    context: &mut ProofContext,
    machine: &Machine,
) -> Result<DesktopState, ServiceManagerProofError> {
    let script: String = desktop_read_script();
    let answer: String = context.inside(machine, script.as_str())?;
    let mut parts = answer.split('\n');
    let service: String = parts.next().unwrap_or("").to_owned();
    let target: String = parts.next().unwrap_or("").to_owned();
    let owner: String = parts.next().unwrap_or("").to_owned();
    return Ok(DesktopState {
        service,
        target,
        owner,
    });
}

/// What:
///  `start_desktop` writes the stand-in units,
///  starts them and reads their state.
/// Why:
///  The stand-in must exist before the steps that would end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await inside({ machine, script: [...] }); const state = await desktop({ machine }); console.log(`desktop stand-in: ${describe({ state })}`); return state;
/// ```
pub fn start_desktop(
    context: &mut ProofContext,
    machine: &Machine,
    probe_deadline: &str,
) -> Result<DesktopState, ServiceManagerProofError> {
    let script: String = desktop_start_script(probe_deadline);
    context.inside(machine, script.as_str())?;
    let state: DesktopState = desktop(context, machine)?;
    context.line(format!("desktop stand-in: {}", describe(&state)).as_str());
    return Ok(state);
}

/// What:
///  `reloads` reads the manager's log and returns its finished-reload lines.
/// Why:
///  The proof counts manager-wide reloads after its planted reload and reports each duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const log = await inside({ machine, script: `cat ${managerLogPath} 2>/dev/null || true` }); return log.split('\n').filter((line) => line.includes('Reloading finished in'));
/// ```
pub fn reloads(
    context: &mut ProofContext,
    machine: &Machine,
) -> Result<Vec<String>, ServiceManagerProofError> {
    let script: String = format!("cat {MANAGER_LOG_PATH} 2>/dev/null || true");
    let log: String = context.inside(machine, script.as_str())?;
    let mut finished: Vec<String> = Vec::new();
    for line in log.split('\n') {
        if records_a_reload(line) {
            finished.push(line.to_owned());
        }
    }
    return Ok(finished);
}
