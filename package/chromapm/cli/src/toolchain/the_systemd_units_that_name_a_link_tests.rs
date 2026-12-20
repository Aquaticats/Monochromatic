//! What:
//! The controls of keeping an exposure link that a systemd user unit still names:
//! a unit in the account's user unit folder,
//! a unit that names the link through `%h`,
//! a transient unit under the runtime folder,
//! a unit naming another path that keeps nothing,
//! and `list` reporting a kept link as drift with that reason.
//! Why:
//! chromapm `0.3.0-alpha.10` removed `.cache/chromapm-bin/node` while installed user units still named it,
//! and `pi-plugins-refresh.service` failed with status 203 at 20:08:55
//! (`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
//! section "No link for a tool chromapm takes from the distribution").
//! The defect is that nothing asked the units before the removal,
//! so each control below writes a disposable home with one unit file and reads the rebuilt farm and its report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-systemd-units-that-name-a-link-tests.ts
//! // one control per state of the unit folders and the link removal
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `symlink` from `std::os::unix::fs`,
/// which makes the symbolic link an install leaves in the farm.
use std::os::unix::fs::symlink;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Host` from `super::context`,
/// the machine the status report observes.
use super::context::Host;
/// Imports `Rig` from `super::fakes`,
/// the disposable scope, lock and fakes a control runs against.
use super::fakes::{
    Rig,
    write_executable,
};
/// Imports `render_lock` from `super::lock`.
use super::lock::render_lock;
/// Imports `OsFamily` from `super::model`.
use super::model::OsFamily;
/// Imports `repo_scope` from `super::scope`,
/// which builds a scope whose worktree lies under the disposable home.
use super::scope::repo_scope;
/// Imports `run_status` from `super::status_cmd`,
/// the `list` command.
use super::status_cmd::run_status;
/// Imports `sync_tools` from `super::sync`,
/// the one command that runs the farm's removal after its installs.
use super::sync::sync_tools;
/// Imports `format_sync_report` from `super::sync_report_text`,
/// the builder of the lines `install` prints.
use super::sync_report_text::format_sync_report;

/// The name of the link no row declares,
/// which a unit may still name.
const A_LINK_NAME: &str = "keptbin";

/// The name of another link path a unit may name instead,
/// which must not keep the first link.
const ANOTHER_LINK_NAME: &str = "otherbin";

/// What:
/// A rig whose lock declares no tool and whose plan is empty,
/// so a sync does nothing but the steps after its installs,
/// and the farm's removal runs over links alone.
/// Why:
/// A control of the unit question must read the kept link's own line,
/// and a fixture tool that cannot install would put its failure beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRigWithNoTools(): Rig { const rig = Rig.new(); rig.lock.tools.clear(); writeLock(rig); return rig; }
/// ```
fn a_rig_with_no_tools() -> Rig {
    let mut rig: Rig = Rig::new();
    rig.lock.tools.clear();
    fs::write(&rig.scope.lock_file, render_lock(&rig.lock))
        .expect("publish the empty lock");
    return rig;
}

/// What:
/// The same rig whose worktree lies inside its disposable home,
/// so a unit can name a link below `%h`.
/// Why:
/// The sample rig puts its worktree beside its home,
/// and `%h` expands to the home alone;
/// a unit naming `%h/work/.cache/chromapm-bin/...` only names the real link when the worktree is below the home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRigWhoseWorktreeIsUnderHome(): Rig { ... }
/// ```
fn a_rig_whose_worktree_is_under_home() -> Rig {
    let mut rig: Rig = Rig::new();
    rig.lock.tools.clear();
    let worktree: PathBuf = rig.scope.home.join("work");
    fs::create_dir_all(&worktree).expect("make the worktree below home");
    rig.scope = repo_scope(&worktree, &rig.env).expect("a scope below home");
    fs::write(&rig.scope.lock_file, render_lock(&rig.lock))
        .expect("publish the empty lock");
    return rig;
}

/// What:
/// A program beside the farm that a farm link points at.
/// Why:
/// The control is about the link's name,
/// and a link whose target is there is the ordinary shape an install leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProgramBesideTheFarm(rig: Rig): PathBuf
/// ```
fn a_program_beside_the_farm(rig: &Rig) -> PathBuf {
    let program: PathBuf = rig.scope.root.join("build").join(A_LINK_NAME);
    write_executable(&program);
    return program;
}

/// What:
/// Writes `lines` into the account's user unit folder inside the disposable home,
/// under `file_name`,
/// and answers the unit file's path.
/// Why:
/// Every control names one unit file and reads that path back in the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aUserUnit(rig: Rig, fileName: string, lines: string[]): PathBuf
/// ```
fn a_user_unit(
    rig: &Rig,
    file_name: &str,
    lines: &[&str],
) -> PathBuf {
    let folder: PathBuf = rig
        .scope
        .home
        .join(".config")
        .join("systemd")
        .join("user");
    fs::create_dir_all(&folder).expect("make the account's user unit folder");
    let unit: PathBuf = folder.join(file_name);
    fs::write(&unit, lines.join("\n") + "\n").expect("write the unit file");
    return unit;
}

/// What:
/// Writes `lines` into the transient unit folder under the runtime folder,
/// which the rig's environment names,
/// and answers the unit file's path.
/// Why:
/// A transient unit is one the manager keeps under `$XDG_RUNTIME_DIR/systemd/transient`,
/// and the control has to build that folder inside the disposable home and hand the variable in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aTransientUnit(rig: Rig, fileName: string, lines: string[]): PathBuf
/// ```
fn a_transient_unit(
    rig: &Rig,
    file_name: &str,
    lines: &[&str],
) -> PathBuf {
    let runtime: PathBuf = rig.scope.home.join("run");
    let folder: PathBuf = runtime.join("systemd").join("transient");
    fs::create_dir_all(&folder).expect("make the transient unit folder");
    let unit: PathBuf = folder.join(file_name);
    fs::write(&unit, lines.join("\n") + "\n").expect("write the transient unit");
    return unit;
}

/// What:
/// The farm holding one link called `A_LINK_NAME`,
/// pointing at a program beside the farm.
/// Why:
/// Four controls differ only in the unit file that names this link or another path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aFarmWithOneLink(rig: Rig): PathBuf
/// ```
fn a_farm_with_one_link(rig: &Rig) -> PathBuf {
    fs::create_dir_all(&rig.scope.exposure_dir).expect("make the farm");
    let program: PathBuf = a_program_beside_the_farm(rig);
    let link: PathBuf = rig.scope.exposure_dir.join(A_LINK_NAME);
    symlink(&program, &link).expect("leave an undeclared link in the farm");
    return link;
}

/// What:
/// The text of a path as the assertion reads it,
/// which is one spelling of the disposable folder's own path.
/// Why:
/// The report shows the path with the sentence rule,
/// and the disposable folder holds only characters that rule leaves alone,
/// so the literal path is what the line contains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: Path): string { return path.toString(); }
/// ```
fn path_text(path: &Path) -> String {
    return path.to_string_lossy().to_string();
}

/// What:
/// Runs the full sync over the rig and answers the printed report.
/// Why:
/// The control reads what a person sees and the farm the run left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theReport(rig: Rig): string { return formatSyncReport(syncTools(rig.context(), undefined)); }
/// ```
fn the_report(rig: &Rig) -> String {
    let report = sync_tools(&rig.context(), None);
    return format_sync_report(&report);
}

/// What:
/// Asserts the farm kept the link and the report names the link, the unit file, the line and the fix.
/// Why:
/// The task's sentence is one line naming all four facts,
/// so a line missing any of them leaves a person without the place to change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectKeptAndNamed(text: string, link: Path, unit: Path, lineNumber: number, lineText: string): void
/// ```
fn expect_kept_and_named(
    text: &str,
    link: &Path,
    unit: &Path,
    line_number: usize,
    line_text: &str,
) {
    assert!(
        fs::symlink_metadata(link).is_ok(),
        "the unit names the link, so the rebuild keeps it: {text}"
    );
    let expected_start: String = format!(
        "chromapm install: left the exposure link {} ",
        path_text(link)
    );
    let kept_line: Option<&str> = text
        .lines()
        .find(|line| return line.starts_with(&expected_start));
    let kept_line: &str = kept_line.unwrap_or_else(|| {
        panic!("the report has one line about the kept link: {text}");
    });
    assert!(
        kept_line.contains(&path_text(unit)),
        "the line names the unit file: {kept_line}"
    );
    assert!(
        kept_line.contains(&format!("line {line_number}")),
        "the line names the line number of the unit file: {kept_line}"
    );
    assert!(
        kept_line.contains(line_text),
        "the line names the unit file's line: {kept_line}"
    );
    assert!(
        kept_line.contains(A_LINK_NAME) && kept_line.contains("by name"),
        "the line says what fixes the unit: {kept_line}"
    );
}

// What:
// `#[test] fn a_rebuild_keeps_an_exposure_link_a_user_unit_names()`
// plants a link no row declares and a user unit naming it by its full path,
// runs the full install,
// and reads the farm and the report.
// Why:
// The checkout's `node` link was removed by the install of 20:07:35 while
// `pi-plugins-refresh.service` still named it,
// and this is that state with a disposable home and a unit of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// test('a rebuild keeps an exposure link a user unit names', () => { ... });
// ```
#[test]
fn a_rebuild_keeps_an_exposure_link_a_user_unit_names() {
    let rig: Rig = a_rig_with_no_tools();
    let link: PathBuf = a_farm_with_one_link(&rig);
    let line: String = format!("ExecStart={} --flag", path_text(&link));
    let unit: PathBuf = a_user_unit(
        &rig,
        "pi-plugins-refresh.service",
        &["[Service]", line.as_str()],
    );
    let text: String = the_report(&rig);
    expect_kept_and_named(&text, &link, &unit, 2, line.as_str());
}

// What:
// `#[test] fn a_rebuild_keeps_an_exposure_link_a_unit_names_through_the_home_specifier()`
// puts the disposable worktree below its home,
// writes a unit whose `ExecStart` names the link through `%h`,
// and reads the farm and the report.
// Why:
// An installed unit such as `toolchain-daily-update.service` spelled the checkout as `%h/Monochromatic/...`,
// so a reader that compared the unit's text with the link's literal path would miss the unit the incident is about.
//
// In TS you'd write (pseudocode):
// ```ts
// test('a rebuild keeps an exposure link a unit names through the home specifier', () => { ... });
// ```
#[test]
fn a_rebuild_keeps_an_exposure_link_a_unit_names_through_the_home_specifier() {
    let rig: Rig = a_rig_whose_worktree_is_under_home();
    let link: PathBuf = a_farm_with_one_link(&rig);
    let line: String = format!("ExecStart=%h/work/.cache/chromapm-bin/{A_LINK_NAME} --flag");
    let unit: PathBuf = a_user_unit(
        &rig,
        "toolchain-daily-update.service",
        &["[Service]", line.as_str()],
    );
    let text: String = the_report(&rig);
    expect_kept_and_named(&text, &link, &unit, 2, line.as_str());
}

// What:
// `#[test] fn a_rebuild_keeps_an_exposure_link_a_transient_unit_names()`
// hands the rig a runtime folder under its home,
// writes the unit under `systemd/transient`,
// and reads the farm and the report.
// Why:
// A transient unit a run started with `systemd-run --user` names the same links
// and lives in `$XDG_RUNTIME_DIR/systemd/transient` rather than the config folder,
// so a reader of the config folder alone would remove the link it still names.
//
// In TS you'd write (pseudocode):
// ```ts
// test('a rebuild keeps an exposure link a transient unit names', () => { ... });
// ```
#[test]
fn a_rebuild_keeps_an_exposure_link_a_transient_unit_names() {
    let mut rig: Rig = a_rig_with_no_tools();
    let runtime: PathBuf = rig.scope.home.join("run");
    rig.env = rig
        .env
        .with("XDG_RUNTIME_DIR", path_text(&runtime).as_str());
    let link: PathBuf = a_farm_with_one_link(&rig);
    let line: String = format!("ExecStart={} --flag", path_text(&link));
    let unit: PathBuf = a_transient_unit(
        &rig,
        "run-1234.scope",
        &["[Scope]", line.as_str()],
    );
    let text: String = the_report(&rig);
    expect_kept_and_named(&text, &link, &unit, 2, line.as_str());
}

// What:
// `#[test] fn a_unit_naming_another_path_does_not_keep_the_link()`
// writes two units,
// one naming another link in the same folder and one naming a longer path that begins with the link's path,
// runs the full install,
// and reads the farm and the report.
// Why:
// A reader that kept a link on any unit naming a path in the same folder,
// or on a prefix match,
// would keep every link the farm holds while a unit names one of them.
//
// In TS you'd write (pseudocode):
// ```ts
// test('a unit naming another path does not keep the link', () => { ... });
// ```
#[test]
fn a_unit_naming_another_path_does_not_keep_the_link() {
    for which_path in ["another link", "a longer path"] {
        let rig: Rig = a_rig_with_no_tools();
        let link: PathBuf = a_farm_with_one_link(&rig);
        let other: PathBuf = rig.scope.exposure_dir.join(ANOTHER_LINK_NAME);
        let named: String = match which_path {
            "another link" => path_text(&other),
            _ => format!("{}-extra", path_text(&link)),
        };
        let line: String = format!("ExecStart={named} --flag");
        let _unit: PathBuf = a_user_unit(
            &rig,
            "another.service",
            &["[Service]", line.as_str()],
        );
        let text: String = the_report(&rig);
        assert!(
            fs::symlink_metadata(&link).is_err(),
            "no unit names this link's own path, so the rebuild removes it: {text}"
        );
        assert!(
            text.contains(&format!(
                "chromapm install: removed the exposure link {A_LINK_NAME} "
            )),
            "the report names the removal: {text}"
        );
    }
}

// What:
// `#[test] fn list_reports_a_kept_link_as_drift_with_the_unit_and_line()`
// plants an undeclared link with a unit naming it,
// runs `list`,
// and reads the report's drift line.
// Why:
// An install keeps the link and a person who runs `list` must see why the toolchain is not in sync,
// with the unit file and line that fix it,
// or the kept link looks like a farm that is in sync.
//
// In TS you'd write (pseudocode):
// ```ts
// test('list reports a kept link as drift with the unit and line', () => { ... });
// ```
#[test]
fn list_reports_a_kept_link_as_drift_with_the_unit_and_line() {
    let (_directory, scope, env) = super::fixtures::sample_scope_on_disk();
    let mut lock = super::fixtures::sample_lock();
    lock.tools
        .retain(|tool| return tool.declaration.id == "cargo:fd-find");
    let plan_text = "{ \"schemaVersion\": 1, \"tools\": { \"cargo:fd-find\": { \"request\": \"cargo:fd-find@latest\", \"route\": \"cargo-binstall\", \"manager\": \"cargo\", \"packageId\": \"fd-find\", \"bins\": [\"fd\"] } } }";
    fs::write(&scope.plan_file, plan_text).expect("write the plan");
    fs::write(&scope.lock_file, render_lock(&lock)).expect("write the lock");
    super::fakes_cargo::finish_install(
        &super::cargo_installs::version_directory(&scope.toolchain_root, "fd-find", "1.2.3"),
        "fd-find",
        "1.2.3",
        &["fd"],
    );
    fs::create_dir_all(&scope.exposure_dir).expect("make the farm");
    let program: PathBuf = scope.root.join("build").join(A_LINK_NAME);
    write_executable(&program);
    let link: PathBuf = scope.exposure_dir.join(A_LINK_NAME);
    symlink(&program, &link).expect("leave a link no row declares");
    let line: String = format!("ExecStart={} --flag", path_text(&link));
    let unit_folder: PathBuf = scope.home.join(".config").join("systemd").join("user");
    fs::create_dir_all(&unit_folder).expect("make the user unit folder");
    let unit: PathBuf = unit_folder.join("kept.service");
    fs::write(&unit, format!("[Service]\n{line}\n")).expect("write the unit");
    let host: Host = Host {
        platform: "linux-x64".to_string(),
        family: Some(OsFamily::Linux),
        rustup_host: std::cell::RefCell::new(None),
    };
    let runner = super::fakes::FakeRunner::new();
    let report = run_status(&scope, &env, &runner, &host).expect("a report");
    assert!(report.drifted, "the kept link is drift: {}", report.text);
    let drift_line: Option<&str> = report
        .text
        .lines()
        .find(|report_line| return report_line.starts_with("drift   exposure-link "));
    let drift_line: &str = drift_line.unwrap_or_else(|| {
        panic!("the report has one drift line for the kept link: {}", report.text);
    });
    assert!(
        drift_line.contains(&path_text(&link)),
        "the drift line names the link: {drift_line}"
    );
    assert!(
        drift_line.contains(&path_text(&unit)),
        "the drift line names the unit file: {drift_line}"
    );
    assert!(
        drift_line.contains("line 2") && drift_line.contains(&line),
        "the drift line names the unit's line: {drift_line}"
    );
    assert!(
        drift_line.contains("by name"),
        "the drift line says what fixes the unit: {drift_line}"
    );
}
