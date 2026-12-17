//! What:
//!  guards on this package's mise task file for cross-platform Qt discovery.
//! Why:
//!  every task inherits the task file's environment,
//!  so a machine-specific
//!  QMAKE path or an unconditional Wayland platform would break other hosts
//!  before the application or its tests run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mise task environment', () => { ... });
//! ```

/// What:
///  the package task file embedded at compile time,
///  the same file mise reads.
/// Why:
///  the assertions compare the shipped task environment without running mise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taskFile = readFileSync(new URL('../mise.toml', import.meta.url), 'utf8');
/// ```
const TASK_FILE: &str = include_str!("../mise.toml");

/// What:
///  the Fedora-only absolute qmake path the task file used to pin.
/// Why:
///  this literal must not return to `[env]`,
///  where it overrides discovery on
///  hosts that install Qt elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PINNED_FEDORA_QMAKE = 'QMAKE = "/usr/bin/qmake6"';
/// ```
const PINNED_FEDORA_QMAKE: &str = "QMAKE = \"/usr/bin/qmake6\"";

/// What:
///  the unconditional Wayland platform assignment the run task used to force.
/// Why:
///  the run task must choose the platform from the session instead of forcing
///  Wayland on hosts without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNCONDITIONAL_WAYLAND_PLATFORM = "env: { ...process.env, QT_QPA_PLATFORM: 'wayland' },";
/// ```
const UNCONDITIONAL_WAYLAND_PLATFORM: &str =
    "env: { ...process.env, QT_QPA_PLATFORM: 'wayland' },";

/// What:
///  the environment read that identifies a Wayland session for the run task.
/// Why:
///  the test confirms the run task consults the session before forcing Wayland.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAYLAND_SESSION_READ = 'process.env.WAYLAND_DISPLAY';
/// ```
const WAYLAND_SESSION_READ: &str = "process.env.WAYLAND_DISPLAY";

/// What:
///  asserts that `[env]` does not pin QMAKE to the Fedora installation.
/// Why:
///  qt-build-utils treats a set QMAKE as authoritative and fails when that
///  path is absent,
///  so the task file must let its PATH search find Qt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('leaves QMAKE discovery to PATH', () => {
///   expect(taskFile).not.toContain(PINNED_FEDORA_QMAKE);
/// });
/// ```
#[test]
fn qmake_is_not_pinned_to_a_host_path() {
    assert!(
        !TASK_FILE.contains(PINNED_FEDORA_QMAKE),
        "mise.toml still pins QMAKE to the Fedora path"
    );
}

/// What:
///  asserts that the run task forces Wayland only when the session is Wayland.
/// Why:
///  an unconditional `QT_QPA_PLATFORM=wayland` stops the run task on hosts
///  whose session has no Wayland display.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('sets QT_QPA_PLATFORM only in a Wayland session', () => {
///   expect(taskFile).not.toContain(UNCONDITIONAL_WAYLAND_PLATFORM);
///   expect(taskFile).toContain(WAYLAND_SESSION_READ);
/// });
/// ```
#[test]
fn wayland_platform_is_only_forced_in_a_wayland_session() {
    assert!(
        !TASK_FILE.contains(UNCONDITIONAL_WAYLAND_PLATFORM),
        "mise.toml still forces QT_QPA_PLATFORM for every session"
    );
    assert!(
        TASK_FILE.contains(WAYLAND_SESSION_READ),
        "mise.toml does not read the session's Wayland display before choosing the Qt platform"
    );
}
