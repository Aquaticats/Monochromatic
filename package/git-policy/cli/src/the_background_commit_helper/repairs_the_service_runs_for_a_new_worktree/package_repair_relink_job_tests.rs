//! Controls of the service's relinking:
//! which tools run,
//! in which order,
//! and what a tool that fails leaves behind.

use super::relink_with;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RelinkEntry,
    RelinkProof,
    SearchPathOfTheAdd,
    encode,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::PathBuf;
use std::time::Duration;

/// What:
///  The bound after which a tool of these controls would be announced,
///  which none of them is about:
///  an hour,
///  so no tool a control here waits for is announced while it waits.
/// Why:
///  A notice inside a control would put a line on the process's standard error and make a run's own output say
///  something no control asked for;
///  one name per value keeps a control that is about something else from carrying a figure of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NOTICE_INSIDE_A_CONTROL = 3_600_000;
/// ```
const NO_NOTICE_INSIDE_A_CONTROL: Duration = Duration::from_secs(3600);

/// What:
///  The longest a tool's start is given in these controls,
///  which none of them is about.
/// Why:
///  The fixture programs a control starts answer their start at once,
///  so a bound no control reaches keeps a start's bound out of what a control measures.
const A_START_NO_CONTROL_REACHES: Duration = Duration::from_secs(60);

/// What:
///  The longest a notice's write is given in these controls,
///  which none of them is about.
/// Why:
///  No control here stops draining a descriptor,
///  so a write a reader could hold is a state only the notice's own control in
///  `the_real_git_and_the_stand_ins_a_control_starts/the_tool_a_repair_runs_tests.rs` builds.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// A worktree whose copy needs both tools,
/// a directory of fixture tools,
/// and where the tools name their starts.
struct Scene {
    /// The fixture root,
    /// removed at the end.
    root: PathBuf,
    /// The new worktree.
    worktree: PathBuf,
    /// The repository's common directory,
    /// which the record names.
    common: PathBuf,
    /// The directory of fixture tools.
    bin: PathBuf,
    /// Where fixture tools append one line per start.
    record: PathBuf,
    /// The environment that searches only the fixture directory.
    environment: RepairEnvironment,
}

/// What a launcher record names when the worktree's own lock is another checkout's:
/// the stale state a copy leaves behind.
const ELSEWHERE: &str = "/elsewhere/chromapm.lock.json";

/// Build a scene whose worktree is a linked worktree of the repository the record names,
/// and holds a pnpm layout and a stale launcher record.
fn scene(name: &str) -> Scene {
    let root: PathBuf = fixture(name);
    let worktree: PathBuf = root.join("worktree");
    let common: PathBuf = root.join("common");
    let bin: PathBuf = root.join("bin");
    for directory in [
        &worktree.join("node_modules"),
        &worktree.join(".cache/chromapm-launchers"),
        &common,
        &bin,
    ] {
        std::fs::create_dir_all(directory).expect("directory");
    }
    std::fs::write(worktree.join("pnpm-lock.yaml"), b"lockfileVersion: '9.0'\n").expect("lockfile");
    std::fs::write(worktree.join("chromapm.lock.json"), b"{}\n").expect("the worktree's own lock");
    std::fs::write(
        worktree.join(".cache/chromapm-launchers/own.launch"),
        format!("{{\"lockFile\":\"{ELSEWHERE}\"}}\n").as_bytes(),
    )
    .expect("launcher");
    // The registration `git worktree add` leaves: a `.git` file naming the worktree's own directory under
    // the repository's `worktrees`, which is what makes this directory the record's own worktree.
    let admin: PathBuf = common.join("worktrees/topic");
    std::fs::create_dir_all(admin.as_path()).expect("the worktree's administrative directory");
    std::fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", admin.display()),
    )
    .expect("the .git file");
    // The two records Git writes beside a registration: the pointer's reciprocal back-link and the common directory
    //  the registration belongs to. A copied pointer in a replacement directory has neither of the first.
    std::fs::write(
        admin.join("gitdir"),
        format!("{}\n", worktree.join(".git").display()),
    )
    .expect("the registration's back-link");
    std::fs::write(admin.join("commondir"), b"../..\n")
        .expect("the registration's common directory");
    let record: PathBuf = root.join("record");
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(bin.clone().into_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        start_directory: Ok(root.to_path_buf()),
    };
    return Scene {
        root,
        worktree,
        common,
        bin,
        record,
        environment,
    };
}

/// What:
///  A fixture tool that names its start,
///  the search path it was given,
///  and then ends with `status`.
/// Why:
///   The record of starts is what proves which tool ran where,
///   and the search path is what proves the tool sees the path the add resolved it on;
/// a tool that must not touch the worktree's state leaves it as the copy left it.
fn recording_tool(
    scene: &Scene,
    program: &str,
    status: u8,
) -> String {
    return format!(
        "#!/bin/sh\necho \"{program} $* in $(pwd -P)\" >> '{started}'\nprintf '%s\\n' \"$PATH\" >> '{paths}'\nexit {status}\n",
        started = scene.record.display(),
        paths = search_paths(scene).display()
    );
}

/// Where the fixture tools name the search path they ran with.
fn search_paths(scene: &Scene) -> PathBuf {
    return scene.root.join("paths");
}

/// The search paths the fixture tools named.
fn paths(scene: &Scene) -> String {
    return std::fs::read_to_string(search_paths(scene).as_path()).unwrap_or_default();
}

/// What:
///  A fixture chromapm that names its start and then rewrites the launcher record as a real install does.
/// Why:
///   The toolchain repair reads the records again after the install,
/// so a control whose install left them stale would report a failed toolchain,
/// and the record of starts must still show which tool ran where.
fn installing_toolchain(
    scene: &Scene,
    status: u8,
) -> String {
    let launcher: PathBuf = scene.worktree.join(".cache/chromapm-launchers/own.launch");
    let own: PathBuf = scene.worktree.join("chromapm.lock.json");
    return format!(
        "#!/bin/sh\necho \"chromapm $* in $(pwd -P)\" >> '{started}'\nprintf '{{\"lockFile\":\"%s\"}}\\n' '{own}' > '{launcher}'\nexit {status}\n",
        started = scene.record.display(),
        own = own.display(),
        launcher = launcher.display()
    );
}

/// The record one scene's relink is queued as,
/// naming both tools.
fn item_of_the_scene(
    scene: &Scene,
    tools: Vec<RelinkTool>,
) -> WorkItem {
    let entry: RelinkEntry = RelinkEntry {
        root: scene.worktree.clone(),
        search_path: SearchPathOfTheAdd::Set(
            scene
                .environment
                .search_path
                .clone()
                .expect("the scene's search path"),
        ),
        tools,
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: None,
    };
    return item_of(
        scene.common.as_path(),
        scene.worktree.as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
}

/// What:
///  The identity a path names now,
///  as the record carries it for a main checkout.
/// Why:
///  A main checkout's record proves its directory and repository by identity,
///  and a control builds the record from the same routine the merge does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityOfPath = (path) => pathIdentity(path) ?? throw new Error('the path has no identity');
/// ```
fn identity_of_a_path(path: &std::path::Path) -> crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId{
    return crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(path)
        .expect("the path has an identity");
}

/// What:
///  Build a scene whose worktree is the repository's main checkout,
///  with a pnpm layout.
/// Why:
///  The main checkout has a `.git` folder instead of a linked worktree's pointer,
///  so its delayed relink carries the main-checkout proof and must be proved without a registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = mainCheckoutScene(name); // { worktree: join(root, 'repo'), common: join(worktree, '.git'), ... }
/// ```
fn main_checkout_scene(name: &str) -> Scene {
    let root: PathBuf = fixture(name);
    let worktree: PathBuf = root.join("repo");
    let common: PathBuf = worktree.join(".git");
    let modules: PathBuf = worktree.join("node_modules");
    let bin: PathBuf = root.join("bin");
    for directory in [&common, &modules, &bin] {
        std::fs::create_dir_all(directory).expect("directory");
    }
    std::fs::write(worktree.join("pnpm-lock.yaml"), b"lockfileVersion: '9.0'\n").expect("lockfile");
    let record: PathBuf = root.join("record");
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(bin.clone().into_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        start_directory: Ok(root.to_path_buf()),
    };
    return Scene {
        root,
        worktree,
        common,
        bin,
        record,
        environment,
    };
}

/// What:
///  The record a main checkout's delayed relink is queued as,
///  carrying the identities of the checkout directory and its `.git` directory.
/// Why:
///  The service proves those two identities before it starts a tool,
///  so the control's record must be the shape the merge writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = itemOf(scene.common, scene.worktree, { root: scene.worktree, searchPath, tools, proof: { kind: 'main-checkout', checkout, repository } });
/// ```
fn item_of_a_main_checkout(
    scene: &Scene,
    tools: Vec<RelinkTool>,
) -> WorkItem {
    let entry: RelinkEntry = RelinkEntry {
        root: scene.worktree.clone(),
        search_path: SearchPathOfTheAdd::Set(
            scene
                .environment
                .search_path
                .clone()
                .expect("the scene's search path"),
        ),
        tools,
        proof: RelinkProof::MainCheckout {
            checkout: identity_of_a_path(scene.worktree.as_path()),
            repository: identity_of_a_path(scene.common.as_path()),
        },
        same_allowance_as: None,
    };
    return item_of(
        scene.common.as_path(),
        scene.worktree.as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
}

/// What:
///  A main checkout whose branch `lock-change` merged brings relinks its packages.
/// Why:
///  Issue 7376:
///  the service must accept a main checkout's record when the folder is still that checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = mainCheckoutScene('relink-job-main'); executable(join(scene.bin, 'pnpm'), recordingTool(scene, 'pnpm', 0));
/// assert(relink(scene, itemOfMain(scene, ['pnpm'])) === 'done'); assert(starts(scene).includes('pnpm install --offline --frozen-lockfile in '));
/// ```
#[test]
fn a_main_checkout_record_relinks_the_packages_when_the_checkout_is_still_main() {
    let scene: Scene = main_checkout_scene("relink-job-main");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_a_main_checkout(&scene, vec![RelinkTool::Pnpm]);
    assert_eq!(relink(&scene, &item), Verdict::Done);
    let named: String = starts(&scene);
    assert!(
        named.contains("pnpm install --offline --frozen-lockfile in "),
        "the main checkout's pnpm ran the frozen offline install: {named}"
    );
    assert!(
        named
            .trim_end()
            .ends_with(scene.worktree.to_str().expect("utf8")),
        "the install ran in the main checkout: {named}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A main-checkout record whose folder was replaced by another main-checkout-shaped directory starts no tool.
/// Why:
///  A record outlives the merge that wrote it,
///  and the replacement carries the same path and a `.git` folder,
///  so only the identity the merge recorded tells it apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = itemOfMain(scene, ['pnpm']); rm -rf scene.worktree; recreateWithGitDir(scene.worktree);
/// const verdict = relink(scene, item); assert(verdict.kind === 'skipped'); assert(starts(scene) === '');
/// ```
#[test]
fn a_record_whose_folder_is_no_longer_that_main_checkout_is_left_alone() {
    let scene: Scene = main_checkout_scene("relink-job-main-replaced");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_a_main_checkout(&scene, vec![RelinkTool::Pnpm]);
    std::fs::remove_dir_all(scene.worktree.as_path()).expect("the main checkout is removed");
    std::fs::create_dir_all(scene.worktree.join(".git")).expect("a replacement .git folder");
    std::fs::create_dir_all(scene.worktree.join("node_modules"))
        .expect("a replacement node_modules");
    std::fs::write(
        scene.worktree.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("a replacement lockfile");
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Skipped(words) = verdict else {
        panic!("a replacement folder is left alone: {verdict:?}");
    };
    assert!(
        words.contains("no longer the directory the relink record named"),
        "the refusal names the replaced directory: {words}"
    );
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started in a directory the record was not written for"
    );
    remove(scene.root.as_path());
}

/// What:
///  A main-checkout record whose folder became a bare repository starts no tool.
/// Why:
///  A bare repository has no worktree root and no `.git` folder,
///  so the record's main-checkout proof must leave it alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = itemOfMain(scene, ['pnpm']); rm -rf scene.common; write HEAD, objects, refs at scene.worktree;
/// const verdict = relink(scene, item); assert(verdict.kind === 'skipped'); assert(starts(scene) === '');
/// ```
#[test]
fn a_main_checkout_record_whose_checkout_became_a_bare_repository_starts_no_tool() {
    let scene: Scene = main_checkout_scene("relink-job-main-bare");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_a_main_checkout(&scene, vec![RelinkTool::Pnpm]);
    std::fs::remove_dir_all(scene.common.as_path()).expect("the .git folder is removed");
    std::fs::write(scene.worktree.join("HEAD"), b"ref: refs/heads/main\n").expect("HEAD");
    std::fs::create_dir_all(scene.worktree.join("objects")).expect("objects");
    std::fs::create_dir_all(scene.worktree.join("refs")).expect("refs");
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Skipped(words) = verdict else {
        panic!("a bare repository is left alone: {verdict:?}");
    };
    assert!(
        words.contains("no main checkout of"),
        "the refusal names the missing main checkout: {words}"
    );
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started in a directory that is no main checkout"
    );
    remove(scene.root.as_path());
}

/// What:
///  A main-checkout record whose `.git` folder was replaced by another directory starts no tool.
/// Why:
///  The checkout directory keeps its path and identity,
///  so only the repository identity in the record tells that `.git` is another directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = itemOfMain(scene, ['pnpm']); rm -rf scene.common; mkdir scene.common;
/// const verdict = relink(scene, item); assert(verdict.kind === 'skipped'); assert(starts(scene) === '');
/// ```
#[test]
fn a_main_checkout_record_whose_git_directory_was_replaced_starts_no_tool() {
    let scene: Scene = main_checkout_scene("relink-job-main-git-replaced");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_a_main_checkout(&scene, vec![RelinkTool::Pnpm]);
    std::fs::remove_dir_all(scene.common.as_path()).expect("the .git folder is removed");
    std::fs::create_dir_all(scene.common.as_path()).expect("a replacement .git folder");
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Skipped(words) = verdict else {
        panic!("a replacement .git folder is left alone: {verdict:?}");
    };
    assert!(
        words.contains("is not the repository the relink record named"),
        "the refusal names the replaced repository: {words}"
    );
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started for a repository the record did not name"
    );
    remove(scene.root.as_path());
}

/// What:
///  A main-checkout record whose `node_modules` is a link out of the checkout starts no tool.
/// Why:
///  An install through that link would rewrite the files of the directory it names,
///  so the main checkout is left alone as a linked worktree is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = itemOfMain(scene, ['pnpm']); rm -rf node_modules; symlink(outside, node_modules);
/// assert(relink(scene, item) === 'done'); assert(starts(scene) === '');
/// ```
#[test]
fn a_main_checkout_record_whose_node_modules_leaves_the_checkout_starts_no_tool() {
    let scene: Scene = main_checkout_scene("relink-job-main-modules-out");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_a_main_checkout(&scene, vec![RelinkTool::Pnpm]);
    let outside: PathBuf = scene.root.join("outside-modules");
    std::fs::create_dir_all(outside.as_path()).expect("the outside modules");
    std::fs::remove_dir_all(scene.worktree.join("node_modules").as_path())
        .expect("the checkout's node_modules is removed");
    std::os::unix::fs::symlink(
        outside.as_path(),
        scene.worktree.join("node_modules").as_path(),
    )
    .expect("the node_modules link");
    assert_eq!(relink(&scene, &item), Verdict::Done);
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started through a node_modules link out of the checkout"
    );
    remove(scene.root.as_path());
}

/// Run the relinking as the service's round does.
fn relink(
    scene: &Scene,
    item: &WorkItem,
) -> Verdict {
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(relink_with(item, &scene.environment))
        .expect("the relinking runs");
}

/// The starts the fixture tools named.
fn starts(scene: &Scene) -> String {
    return std::fs::read_to_string(scene.record.as_path()).unwrap_or_default();
}

/// How long a control waits for a relink that must answer without waiting for anything,
/// before it releases whatever the relink is waiting for and reports.
const ANSWER_BOUND: Duration = Duration::from_secs(5);

/// Make a named pipe at `path`,
/// which blocks whoever opens it for reading until a writer comes.
fn make_a_named_pipe(path: &std::path::Path) {
    use std::os::unix::ffi::OsStrExt as _;
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("path text");
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    let made: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(made, 0, "mkfifo {}", path.display());
}

/// A fixture tool that names its start and then replaces the worktree directory with an unrelated one,
/// keeping a copy of the registration's pointer so only the directory's own identity tells them apart.
fn replacing_tool(scene: &Scene) -> String {
    let admin: PathBuf = scene.common.join("worktrees/topic");
    return format!(
        "#!/bin/sh\necho \"pnpm $* in $(pwd -P)\" >> '{started}'\ncd /\n/bin/rm -rf '{worktree}' 2>>'{started}'\n/bin/mkdir -p '{worktree}/node_modules' '{worktree}/.cache/chromapm-launchers' 2>>'{started}'\nprintf \"lockfileVersion: '9.0'\\n\" > '{worktree}/pnpm-lock.yaml'\nprintf '{{\"lockFile\":\"{elsewhere}\"}}\\n' > '{worktree}/.cache/chromapm-launchers/own.launch'\nprintf 'gitdir: %s\\n' '{admin}' > '{worktree}/.git'\nexit 0\n",
        started = scene.record.display(),
        worktree = scene.worktree.display(),
        admin = admin.display(),
        elsewhere = ELSEWHERE,
    );
}

/// What:
///  Both tools run in the worktree,
/// in the order the record names them,
/// and the relink is done.
/// Why:
///   Moving the work to the service must change nothing about what the tools do:
/// pnpm's install and chromapm's install still run in the new worktree,
/// with the switches each repair owns.
#[test]
fn both_tools_run_in_the_worktree_in_the_records_order() {
    let scene: Scene = scene("relink-job-both");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    executable(
        scene.bin.join("chromapm").as_path(),
        installing_toolchain(&scene, 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm, RelinkTool::Toolchain]);
    assert_eq!(relink(&scene, &item), Verdict::Done);
    let named: String = starts(&scene);
    let lines: Vec<&str> = named.lines().collect();
    assert_eq!(lines.len(), 2, "{named}");
    assert!(
        lines[0].starts_with("pnpm install --offline --frozen-lockfile in "),
        "{named}"
    );
    assert!(
        lines[1].starts_with("chromapm install --frozen-lockfile in "),
        "{named}"
    );
    for line in lines {
        assert!(
            line.ends_with(scene.worktree.to_str().expect("utf8")),
            "{named}"
        );
    }
    let launcher: String =
        std::fs::read_to_string(scene.worktree.join(".cache/chromapm-launchers/own.launch"))
            .expect("the launcher record");
    assert!(
        !launcher.contains(ELSEWHERE),
        "the install left the record stale: {launcher}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A tool that fails is named in the verdict,
/// the next tool still runs,
/// and the record keeps its claim for another try.
/// Why:
///   One tool's failure must not leave the other tool's state unrelinked,
///   the person is told which tool failed and with what,
///   and a failure this machine's ordinary conditions produce (two installers in one `node_modules`)
///   passes when the tool runs alone.
/// The words are the tool's own and name no command:
/// the notice a given-up record leaves quotes them beside the commands the record asked for.
#[test]
fn a_tool_that_fails_is_named_the_next_still_runs_and_the_record_is_tried_again() {
    let scene: Scene = scene("relink-job-fails");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 3).as_bytes(),
    );
    executable(
        scene.bin.join("chromapm").as_path(),
        installing_toolchain(&scene, 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm, RelinkTool::Toolchain]);
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Retry(reason) = verdict else {
        panic!("a failing tool is a failure that can pass: {verdict:?}")
    };
    assert!(reason.starts_with("pnpm: "), "{reason}");
    assert!(
        reason.contains("exit status 3"),
        "the words are not the tool's own: {reason}"
    );
    let named: String = starts(&scene);
    assert!(
        named.contains("chromapm"),
        "the toolchain install did not run: {named}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A record naming a tool this release does not know fails,
/// and starts nothing.
/// Why:
///   A record a person or another release wrote must be reported rather than acted on,
/// and a tool the service cannot name is no work it may guess at.
#[test]
fn a_record_naming_no_known_tool_fails_and_starts_nothing() {
    let scene: Scene = scene("relink-job-unknown");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let mut item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    item.parent = String::from("{\"root\":\"/w\",\"tools\":[\"npm\"]}");
    let verdict: Verdict = relink(&scene, &item);
    assert!(matches!(verdict, Verdict::Failed(_)), "{verdict:?}");
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started for a record this release cannot read"
    );
    remove(scene.root.as_path());
}

/// What:
///  A worktree whose state a person's own command already relinked starts no tool and is done.
/// Why:
///   The record is written before the wake and may be drained after the person ran the install by hand,
/// so a tool with nothing to do is not an error.
#[test]
fn a_worktree_that_needs_nothing_starts_no_tool() {
    let scene: Scene = scene("relink-job-nothing");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    executable(
        scene.bin.join("chromapm").as_path(),
        installing_toolchain(&scene, 0).as_bytes(),
    );
    std::fs::remove_dir(scene.worktree.join("node_modules")).expect("remove node_modules");
    std::fs::remove_file(scene.worktree.join("pnpm-lock.yaml")).expect("remove the lockfile");
    std::fs::remove_file(scene.worktree.join(".cache/chromapm-launchers/own.launch"))
        .expect("remove the launcher record");
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm, RelinkTool::Toolchain]);
    assert_eq!(relink(&scene, &item), Verdict::Done);
    assert_eq!(starts(&scene), "");
    remove(scene.root.as_path());
}

/// What:
///  A record whose worktree was removed and replaced by an unrelated directory touches nothing there.
/// Why:
///   A queued record outlives the worktree it was written for:
/// a service that died holds a claim that runs out and requeues it,
/// and a person may remove the worktree and put their own directory at that path meanwhile.
/// The install rewrites state in place,
/// so starting it in whatever directory now holds the recorded path would modify package state this record was
/// never written for.
#[test]
fn a_delayed_relink_leaves_a_replacement_directory_alone() {
    let scene: Scene = scene("relink-job-replaced-path");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    executable(
        scene.bin.join("chromapm").as_path(),
        installing_toolchain(&scene, 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm, RelinkTool::Toolchain]);
    std::fs::remove_dir_all(scene.worktree.as_path()).expect("the worktree is removed");
    std::fs::create_dir_all(scene.worktree.join("node_modules"))
        .expect("a replacement node_modules");
    std::fs::write(
        scene.worktree.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("a replacement lockfile");
    assert!(
        !scene.worktree.join(".git").exists(),
        "the replacement is no worktree of the repository"
    );
    let verdict: Verdict = relink(&scene, &item);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a replacement directory is left alone: {verdict:?}; it started {:?}",
        starts(&scene)
    );
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started in a directory the record was not written for"
    );
    assert_eq!(
        paths(&scene),
        "",
        "a tool was started in a directory the record was not written for"
    );
    remove(scene.root.as_path());
}

/// What:
///  The install is the program the add resolved,
/// on the add's search path,
/// whatever path the service process was started with.
/// Why:
///   The owner decided that the repair starts whatever pnpm is first on the person's path,
/// and the service is a resident process of another session,
/// so its own path may hold no pnpm or another one.
/// The record is the only thing the service reads,
/// so the path the add resolved on has to travel with it.
#[test]
fn the_service_starts_the_program_the_add_resolved() {
    let scene: Scene = scene("relink-job-service-path");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    let empty: PathBuf = scene.root.join("service-search-path");
    std::fs::create_dir_all(empty.as_path()).expect("an empty search path for the service");
    let service_environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(empty.clone().into_os_string()),
        ..scene.environment.clone()
    };
    let verdict: Verdict =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(relink_with(&item, &service_environment))
            .expect("the relinking runs");
    assert_eq!(
        verdict,
        Verdict::Done,
        "the service could not start the pnpm the add found"
    );
    let named: String = starts(&scene);
    assert!(
        named
            .trim_end()
            .ends_with(scene.worktree.to_str().expect("utf8")),
        "the install did not run in the worktree: {named}"
    );
    let path: String = paths(&scene);
    assert!(
        path.contains(scene.bin.to_str().expect("utf8")),
        "the install did not see the add's search path: {path}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A replacement directory that keeps a copy of the old pointer is left alone,
///  because the registration it names does not point back at it.
/// Why:
///   A queued record outlives the worktree it was written for,
/// and a person may put their own directory at that path with a copy of the pointer the old worktree had.
/// The registration Git writes carries a `gitdir` back-link naming the worktree's own pointer,
/// so a directory that has the pointer but not the back-link is no worktree of this repository,
/// and its package state is not rewritten.
#[test]
fn a_replacement_carrying_the_old_pointer_is_left_alone() {
    let scene: Scene = scene("relink-job-stale-pointer");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    executable(
        scene.bin.join("chromapm").as_path(),
        installing_toolchain(&scene, 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm, RelinkTool::Toolchain]);
    let old_pointer: Vec<u8> = std::fs::read(scene.worktree.join(".git")).expect("the old pointer");
    std::fs::remove_dir_all(scene.worktree.as_path()).expect("the worktree is removed");
    std::fs::create_dir_all(scene.worktree.join("node_modules"))
        .expect("a replacement node_modules");
    std::fs::write(
        scene.worktree.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("a replacement lockfile");
    std::fs::write(scene.worktree.join(".git"), old_pointer.as_slice())
        .expect("a copy of the old pointer");
    std::fs::remove_file(scene.common.join("worktrees/topic/gitdir"))
        .expect("the registration points back at nothing");
    let verdict: Verdict = relink(&scene, &item);
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a copied pointer is no registration: {verdict:?}; it started {:?}",
        starts(&scene)
    );
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started in a directory the record was not written for"
    );
    remove(scene.root.as_path());
}

/// What:
///  A `.git` that is a named pipe is refused instead of waited for.
/// Why:
///   Reading the pointer with `std::fs::read` waits inside `open(2)` for a writer of a pipe,
/// and that read happens before any tool starts,
/// so no quiet window and no ceiling applies to it:
/// one malformed pointer would hold the service's round for ever
/// (`SPEC.md`,
/// "Every wait has a bound").
#[test]
fn a_pointer_that_is_a_named_pipe_is_refused_without_waiting() {
    use std::io::Write as _;
    let scene: Scene = scene("relink-job-pointer-pipe");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    let pointer: PathBuf = scene.worktree.join(".git");
    let old_pointer: Vec<u8> = std::fs::read(pointer.as_path()).expect("the old pointer");
    std::fs::remove_file(pointer.as_path()).expect("the regular pointer is removed");
    make_a_named_pipe(pointer.as_path());
    let (sender, receiver) = std::sync::mpsc::channel::<Verdict>();
    let environment: RepairEnvironment = scene.environment.clone();
    let worker_item: WorkItem = item.clone();
    let worker: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let verdict: Verdict = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(relink_with(
            &worker_item,
            &environment,
        ))
        .expect("the relinking runs");
        let _ = sender.send(verdict);
    });
    let answered: Result<Verdict, std::sync::mpsc::RecvTimeoutError> =
        receiver.recv_timeout(ANSWER_BOUND);
    if answered.is_err() {
        // Release the reader so this control reports what it found instead of leaving a thread waiting for ever.
        let mut writer: std::fs::File = std::fs::OpenOptions::new()
            .write(true)
            .open(pointer.as_path())
            .expect("release the reader");
        writer
            .write_all(old_pointer.as_slice())
            .expect("write the pointer");
        drop(writer);
    }
    let verdict: Verdict = match answered {
        Ok(found) => found,
        Err(_) => receiver
            .recv_timeout(ANSWER_BOUND)
            .expect("the released reader lets the relinking finish"),
    };
    worker.join().expect("join the relinking");
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a pointer that is no regular file is no registration: {verdict:?}"
    );
    assert_eq!(
        starts(&scene),
        "",
        "a tool was started for a directory whose pointer cannot be read as a file"
    );
    remove(scene.root.as_path());
}

/// What:
///  A worktree replaced between two tools of one record starts no further tool.
/// Why:
///   The tools of one record run one after another and the first can take a minute,
/// so the directory that was proved to be the record's worktree can be gone by the time the next tool starts.
/// The replacement keeps a copy of the pointer and the registration still points back at that path,
/// so only the directory's own identity tells it from the worktree the run began in.
#[test]
fn a_worktree_replaced_between_two_tools_starts_no_further_tool() {
    let scene: Scene = scene("relink-job-replaced-between-tools");
    executable(
        scene.bin.join("pnpm").as_path(),
        replacing_tool(&scene).as_bytes(),
    );
    executable(
        scene.bin.join("chromapm").as_path(),
        installing_toolchain(&scene, 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm, RelinkTool::Toolchain]);
    let verdict: Verdict = relink(&scene, &item);
    let named: String = starts(&scene);
    assert!(
        !named.contains("chromapm"),
        "the second tool ran in a directory the record was not written for: {named}"
    );
    assert!(
        matches!(verdict, Verdict::Skipped(_)),
        "a worktree replaced between two tools is named as left alone: {verdict:?}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A toolchain tool that names itself,
///  its start,
///  and then rewrites the launcher record as a real install does.
/// Why:
///   Two programs can stand for one tool,
/// the add's own link and one the service's search path holds,
/// and only the name each records tells which one the service started.
fn toolchain_tool(
    scene: &Scene,
    label: &str,
) -> String {
    let launcher: PathBuf = scene.worktree.join(".cache/chromapm-launchers/own.launch");
    let own: PathBuf = scene.worktree.join("chromapm.lock.json");
    return format!(
        "#!/bin/sh\necho \"{label} $* in $(pwd -P)\" >> '{started}'\nprintf '{{\"lockFile\":\"%s\"}}\\n' '{own}' > '{launcher}'\nexit 0\n",
        started = scene.record.display(),
        own = own.display(),
        launcher = launcher.display()
    );
}

/// What:
///  An add whose environment held no search path does not let the service's own search path choose the tool.
/// Why:
///   With no `PATH` the add selects the worktree's own `.cache/chromapm-bin/chromapm`,
/// and the service is a resident process of another session whose own path may hold a different one.
/// A record that cannot say "the add had no search path" makes the service start its own chromapm instead
/// of the program the add resolved.
#[test]
fn an_add_with_no_search_path_does_not_borrow_the_services_path() {
    let scene: Scene = scene("relink-job-no-add-search-path");
    let own_link: PathBuf = scene.worktree.join(".cache/chromapm-bin/chromapm");
    std::fs::create_dir_all(own_link.parent().expect("the link's directory"))
        .expect("the worktree's toolchain link directory");
    executable(
        own_link.as_path(),
        toolchain_tool(&scene, "own-link").as_bytes(),
    );
    let service_bin: PathBuf = scene.root.join("service-bin");
    std::fs::create_dir_all(service_bin.as_path()).expect("the service's own search path");
    executable(
        service_bin.join("chromapm").as_path(),
        toolchain_tool(&scene, "service-path").as_bytes(),
    );
    let add_environment: RepairEnvironment = RepairEnvironment {
        search_path: None,
        ..scene.environment.clone()
    };
    let needed: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::ToolchainNeed =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::need_within_the_budget(
                scene.worktree.as_path(),
                &add_environment,
                &the_program(),
            ),
        )
        .expect("the need is decided")
        .expect("the launcher records are read");
    assert!(
        matches!(
            needed,
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::install::ToolchainNeed::Needed
        ),
        "the worktree's own link is the program the add resolved"
    );
    let entry: RelinkEntry = RelinkEntry {
        root: scene.worktree.clone(),
        search_path: SearchPathOfTheAdd::Unset,
        tools: vec![RelinkTool::Toolchain],
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: None,
    };
    let item: WorkItem = item_of(
        scene.common.as_path(),
        scene.worktree.as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
    let service_environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(service_bin.clone().into_os_string()),
        ..scene.environment.clone()
    };
    let verdict: Verdict =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(relink_with(&item, &service_environment))
            .expect("the relinking runs");
    let named: String = starts(&scene);
    assert!(
        !named.contains("service-path"),
        "the service started the chromapm of its own search path for an add that had none: {named}"
    );
    assert!(
        named.contains("own-link"),
        "the worktree's own link is the program the add selected: {named}"
    );
    assert_eq!(verdict, Verdict::Done, "{verdict:?}");
    remove(scene.root.as_path());
}

/// What:
///  A relink the service begins after the worktree was removed finds no worktree there and settles skipped.
/// Why:
///  The removal deletes the directory the record names,
///  so the record must settle without starting a tool or putting anything back.
#[test]
fn a_relink_after_the_worktree_was_removed_settles_as_no_worktree_any_more() {
    let scene: Scene = scene("relink-job-worktree-removed");
    executable(
        scene.bin.join("pnpm").as_path(),
        recording_tool(&scene, "pnpm", 0).as_bytes(),
    );
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    std::fs::remove_dir_all(scene.worktree.as_path()).expect("the worktree is removed");
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Skipped(words) = verdict else {
        panic!("a removed worktree settles skipped: {verdict:?}");
    };
    assert!(
        words.contains("this directory is no worktree of the repository any more"),
        "the service journal names the removed worktree: {words}"
    );
    assert_eq!(
        starts(&scene),
        "",
        "no tool starts for a worktree that is gone"
    );
    assert!(
        !scene.worktree.exists(),
        "nothing puts the removed directory back"
    );
    remove(scene.root.as_path());
}

/// What:
///  A registration that cannot be read now keeps the record for another try.
/// Why:
///   A permission or an input-output error may pass,
/// and the worktree may still need its relink,
/// so answering "left as it is" settles a repair nobody did
/// and no record is left to try again.
/// The control makes the read answer the way a refused read does,
/// because the gate runs this suite as root,
/// where no mode makes a file unreadable.
#[test]
fn a_registration_that_cannot_be_read_now_is_tried_again() {
    let scene: Scene = scene("relink-job-undecided-read");
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    let entry: RelinkEntry =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::decode(item.parent.as_str())
            .expect("the record's entry");
    let held: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job_worktree_proof::HeldWorktree =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job_worktree_proof::HeldWorktree::open(
            scene.worktree.as_path(),
        )
        .expect("the worktree is held open");
    let answered: Option<Verdict> = {
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::THE_RECORD_READ_ANSWERS_UNDECIDED
            .with(|answer| answer.set(true));
        let refusal: Option<Verdict> = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job_worktree_proof::refusal_of_a_replaced_or_unregistered_worktree(&item, &entry, &held);
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::THE_RECORD_READ_ANSWERS_UNDECIDED
            .with(|answer| answer.set(false));
        refusal
    };
    let Some(verdict) = answered else {
        panic!("a registration that cannot be read is a refusal")
    };
    assert!(
        matches!(verdict, Verdict::Retry(_)),
        "a read that may pass must keep the record: {verdict:?}"
    );
    remove(scene.root.as_path());
}

/// What:
///  The words a refusal is settled with name the worktree the record carries,
///  not a descriptor the run reads it through.
/// Why:
///  the pointer is read through the directory the run holds open,
///  so the path inside the read is `/proc/self/fd/<descriptor>/.git`,
///  which is nothing the person typed and nothing they could look for;
///  the service's journal is what they read,
///  and it has to name the directory the record names.
#[test]
fn a_refusal_names_the_worktree_the_record_carries() {
    let scene: Scene = scene("relink-job-refusal-words");
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    // A directory at the recorded path that is no Git worktree at all.
    std::fs::remove_file(scene.worktree.join(".git")).expect("the pointer is removed");
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Skipped(words) = verdict else {
        panic!("a directory with no pointer is left as it is: {verdict:?}")
    };
    assert!(
        words.contains(scene.worktree.to_str().expect("utf8")),
        "the words name the worktree the record carries: {words}"
    );
    assert!(
        !words.contains("/proc/self/fd"),
        "the words name no descriptor the person cannot look for: {words}"
    );
    remove(scene.root.as_path());
}

/// What:
///  The program's own part of a repair,
///  as the toolchain need takes it,
///  so a control calls the same call the repair makes.
/// Why:
///  The value is what the library cannot do itself,
///  and a control that built one of its own would test a program nobody runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgram = () => theRepairServedByThisProgram();
/// ```
fn the_program() -> std::sync::Arc<
    dyn monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
>{
    return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::the_repair_served_by_this_program();
}

/// What:
///  A stand-in pnpm whose offline install refuses for missing metadata
///  and whose online install ends with `online_status`.
/// Why:
///  The service's own relink must turn the first refusal into one online install,
///  and both controls below differ only in that online end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missingMetadataTool = (scene, onlineStatus) => executable(join(scene.bin, 'pnpm'), script);
/// ```
fn missing_metadata_tool(
    scene: &Scene,
    online_status: u8,
) {
    executable(
        scene.bin.join("pnpm").as_path(),
        format!(
            "#!/bin/sh\necho \"pnpm $*\" >> '{started}'\ncase \" $* \" in\n  *\" --offline \"*)\n    printf '%s\\n' 'Error: ERR_PNPM_META_FETCH_FAIL' '' '  × installing dependencies' '  ╰─▶ ERR_PNPM_NO_OFFLINE_META: Failed to resolve @napi-rs/tar-freebsd-x64 in package mirror /home/user/.cache/pnpm/v12/metadata/https%3A+registry.npmjs.org/@napi-rs/tar-freebsd-x64.jsonl' >&2\n    exit 1\n    ;;\n  *)\n    printf '%s\\n' 'ERR_PNPM_RESOLVING_NPM_RESOLVER_NETWORK_ERROR: getaddrinfo ENOTFOUND registry.npmjs.org' >&2\n    exit {online_status}\n    ;;\nesac\n",
            started = scene.record.display(),
        )
        .as_bytes(),
    );
}

/// What:
///  A relink whose offline install lacks metadata returns done with the package note.
/// Why:
///  The service must carry the package and the network use into the done record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = relink(scene, item); assert(verdict.kind === 'doneWithNote' && verdict.note.includes('@napi-rs/tar-freebsd-x64'));
/// ```
#[test]
fn a_relink_whose_offline_install_lacks_metadata_returns_done_with_the_package_note() {
    let scene: Scene = scene("relink-job-missing-meta");
    missing_metadata_tool(&scene, 0);
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::DoneWithNote(note) = verdict else {
        panic!("the online install finishes the relink: {verdict:?}")
    };
    assert!(note.contains("@napi-rs/tar-freebsd-x64"), "{note}");
    assert!(note.contains("with the network"), "{note}");
    let named: String = starts(&scene);
    let lines: Vec<&str> = named.lines().collect();
    assert_eq!(lines.len(), 2, "{named}");
    assert!(
        lines[0].starts_with("pnpm install --offline --frozen-lockfile"),
        "{named}"
    );
    assert!(
        lines[1].starts_with("pnpm install --frozen-lockfile") && !lines[1].contains("--offline"),
        "{named}"
    );
    remove(scene.root.as_path());
}

/// What:
///  A relink whose online install fails too retries naming both failures.
/// Why:
///  The failed record and its notice must say both installs failed and name the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdict = relink(scene, item); assert(verdict.kind === 'retry' && verdict.text.includes('offline install failed') && verdict.text.includes('with the network failed'));
/// ```
#[test]
fn a_relink_whose_online_install_fails_too_retries_naming_both_failures() {
    let scene: Scene = scene("relink-job-both-fail");
    missing_metadata_tool(&scene, 1);
    let item: WorkItem = item_of_the_scene(&scene, vec![RelinkTool::Pnpm]);
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Retry(reason) = verdict else {
        panic!("both installs failed, which may pass on another try: {verdict:?}")
    };
    assert!(reason.contains("@napi-rs/tar-freebsd-x64"), "{reason}");
    assert!(reason.contains("the offline install failed"), "{reason}");
    assert!(
        reason.contains("the install with the network failed"),
        "{reason}"
    );
    let named: String = starts(&scene);
    assert_eq!(named.lines().count(), 2, "{named}");
    remove(scene.root.as_path());
}

/// What:
///  Two relinks running side by side both finish with their package note.
/// Why:
///  The online run adds no lock and shares no mutable state between relinks,
///  so two worktrees whose offline metadata is missing must both settle done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [first, second] = await Promise.all([relink(a), relink(b)]); assert(both doneWithNote);
/// ```
#[test]
fn two_relinks_side_by_side_both_finish_with_their_package_note() {
    let first_scene: Scene = scene("relink-job-side-by-side-first");
    let second_scene: Scene = scene("relink-job-side-by-side-second");
    missing_metadata_tool(&first_scene, 0);
    missing_metadata_tool(&second_scene, 0);
    let first_item: WorkItem = item_of_the_scene(&first_scene, vec![RelinkTool::Pnpm]);
    let second_item: WorkItem = item_of_the_scene(&second_scene, vec![RelinkTool::Pnpm]);
    let (first_verdict, second_verdict): (Verdict, Verdict) = std::thread::scope(|scope| {
        let first = scope.spawn(|| {
            return relink(&first_scene, &first_item);
        });
        let second = scope.spawn(|| {
            return relink(&second_scene, &second_item);
        });
        return (
            first.join().expect("the first relink finished"),
            second.join().expect("the second relink finished"),
        );
    });
    for (scene, verdict) in [
        (&first_scene, first_verdict),
        (&second_scene, second_verdict),
    ] {
        let Verdict::DoneWithNote(note) = verdict else {
            panic!("the online install finishes the relink: {verdict:?}")
        };
        assert!(note.contains("@napi-rs/tar-freebsd-x64"), "{note}");
        assert!(note.contains("with the network"), "{note}");
        let named: String = starts(scene);
        let lines: Vec<&str> = named.lines().collect();
        assert_eq!(lines.len(), 2, "{named}");
        assert!(
            lines[0].starts_with("pnpm install --offline --frozen-lockfile"),
            "{named}"
        );
        assert!(
            lines[1].starts_with("pnpm install --frozen-lockfile")
                && !lines[1].contains("--offline"),
            "{named}"
        );
    }
    remove(first_scene.root.as_path());
    remove(second_scene.root.as_path());
}

/// What:
///  The record a new worktree's add queues names its folder and the source folder it may borrow from,
///  with the tool names the previous release's service reads.
/// Why:
///  This release's service hands the folder to chromapm,
///  while a service of the previous release still running reads its own tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item = newWorktreeItem(scene, source); // parent = { root, searchPath, tools: ['pnpm', 'toolchain'], sameAllowanceAs: source }
/// ```
fn new_worktree_item(
    scene: &Scene,
    source: &std::path::Path,
) -> WorkItem {
    let search_path: String = scene
        .environment
        .search_path
        .clone()
        .expect("the scene's search path")
        .to_string_lossy()
        .into_owned();
    let entry: RelinkEntry = RelinkEntry {
        root: scene.worktree.clone(),
        search_path: SearchPathOfTheAdd::Set(std::ffi::OsString::from(search_path)),
        tools: vec![RelinkTool::Pnpm, RelinkTool::Toolchain],
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: Some(source.to_path_buf()),
    };
    let parent: String = encode(&entry).expect("the new worktree's payload");
    return WorkItem {
        kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Relink,
        repository: scene.worktree.clone(),
        git_dir: scene.common.clone(),
        branch_ref: String::from(
            crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RELINK_REFERENCE,
        ),
        oid: String::from("0123456789abcdef0123456789abcdef01234567"),
        parent,
        created: crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso(),
        tries: 0,
        transport: false,
    };
}

/// What:
///  A fixture chromapm that records its arguments,
///  answers `status`,
///  and writes `words` on standard error.
/// Why:
///  The three failing cases and the successful case differ only in what the program answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeExecutable(scene.bin + '/chromapm', `#!/bin/sh\nprintf '%s\n' "$*" >> '${record}'\nprintf '%s\n' '${words}' >&2\nexit ${status}\n`);
/// ```
fn recording_chromapm(
    scene: &Scene,
    status: u8,
    words: &str,
) -> PathBuf {
    let record: PathBuf = scene.root.join("chromapm-record");
    // What: the words with each single quote closed, escaped and reopened for the shell.
    // Why:  clap's answer quotes the option, and a bare '{words}' loses those quotes.
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = words.replaceAll("'", "'\\''");
    // ```
    let quoted: String = words.replace('\'', "'\\''");
    executable(
        scene.bin.join("chromapm").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{record}'\nprintf '%s\\n' '{quoted}' >&2\nexit {status}\n",
            record = record.display(),
        )
        .as_bytes(),
    );
    return record;
}

/// What:
///  One new worktree's record calls chromapm once with the folder and the flags,
///  and starts no pnpm of its own.
/// Why:
///  The add's one call of chromapm replaces the wrapper's own relink:
///  it names the folder,
///  the frozen lockfile,
///  the source it may borrow from and the background switch.
#[test]
fn a_new_worktrees_record_calls_chromapm_once_with_the_folder_and_flags() {
    let scene: Scene = scene("relink-job-new-worktree");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    let record: PathBuf = recording_chromapm(&scene, 0, "");
    let pnpm_record: PathBuf = scene.root.join("pnpm-record");
    executable(
        scene.bin.join("pnpm").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexit 0\n",
            pnpm_record.display()
        )
        .as_bytes(),
    );
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    assert_eq!(verdict, Verdict::Done, "{verdict:?}");
    let lines: Vec<String> = std::fs::read_to_string(record.as_path())
        .expect("chromapm recorded its start")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 1, "chromapm ran once: {lines:?}");
    assert!(
        lines[0].contains("install --frozen-lockfile")
            && lines[0].contains("--folder")
            && lines[0].contains(scene.worktree.to_str().expect("utf8"))
            && lines[0].contains("--same-allowance-as")
            && lines[0].contains(source.to_str().expect("utf8"))
            && lines[0].contains("--background"),
        "the call names the folder and the flags: {}",
        lines[0]
    );
    assert!(
        !pnpm_record.exists(),
        "the wrapper started pnpm itself: {}",
        std::fs::read_to_string(pnpm_record.as_path()).unwrap_or_default()
    );
    remove(scene.root.as_path());
}

/// What:
///  A new worktree whose folder needs no package work is still offered to chromapm once,
///  and settles done without a notice.
/// Why:
///  Chromapm decides whether anything is stale,
///  not the wrapper;
///  nothing to do is a success and no line is owed the person.
#[test]
fn a_new_worktrees_record_where_nothing_is_stale_settles_done() {
    let scene: Scene = scene("relink-job-new-worktree-fresh");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    let record: PathBuf = scene.root.join("chromapm-record");
    executable(
        scene.bin.join("chromapm").as_path(),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\necho 'chromapm install: nothing to reuse and nothing to fetch'\nexit 0\n",
            record.display()
        )
        .as_bytes(),
    );
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    assert_eq!(verdict, Verdict::Done, "{verdict:?}");
    let lines: Vec<String> = std::fs::read_to_string(record.as_path())
        .expect("chromapm recorded its start")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 1, "chromapm ran once: {lines:?}");
    assert!(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(
            scene.common.join("worktrees/topic").as_path(),
        )
        .is_empty(),
        "nothing to do left a notice"
    );
    remove(scene.root.as_path());
}

/// What:
///  A missing chromapm leaves one notice naming the chromapm command,
///  and the next call of that notice shows it once.
/// Why:
///  The worktree is already made;
///  the person is told once that its package state was not repaired and which command repairs it.
#[test]
fn a_new_worktrees_record_without_chromapm_tells_the_person_once() {
    let scene: Scene = scene("relink-job-new-worktree-missing");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    // No chromapm on the search path, no worktree link and no launcher record naming one.
    let _removed: std::io::Result<()> =
        std::fs::remove_file(scene.worktree.join(".cache/chromapm-launchers/own.launch"));
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Failed(reason) = &verdict else {
        panic!("a missing chromapm fails the record once: {verdict:?}");
    };
    assert!(reason.contains("chromapm was not found"), "{reason}");
    let git_dir: PathBuf = scene.common.join("worktrees/topic");
    let notices: Vec<String> =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(git_dir.as_path());
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0].contains("pants --no-pantsd run //:chromapm.install"),
        "the notice names the wrapper's chromapm command: {}",
        notices[0]
    );
    assert!(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(git_dir.as_path())
            .is_empty(),
        "the notice was shown twice"
    );
    remove(scene.root.as_path());
}

/// What:
///  A chromapm too old to answer `install --background` is told in the same one line,
///  and no old command is tried.
/// Why:
///  An unknown option ends chromapm with status 2;
///  the wrapper knows no older command to fall back to and retries nothing.
#[test]
fn a_new_worktrees_record_with_an_old_chromapm_tells_the_person_once() {
    let scene: Scene = scene("relink-job-new-worktree-old");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    // Copied from the real chromapm 0.3.0-alpha.19 answer to
    // `chromapm install --frozen-lockfile --folder <folder> --same-allowance-as <source> --background`
    // (release `monochromatic-chromapm-v0.3.0-alpha.19`, measured 2026-12-31):
    // `error: unexpected argument '--folder' found`, exit 2; that release names the first unknown
    // option it meets, and a later old release meeting `--folder` names `--background` the same way.
    let answer: &str = "error: unexpected argument '--folder' found\n\n  tip: to pass '--folder' as a value, use '-- --folder'\n\nUsage: chromapm install --frozen-lockfile [TOOL]...\n\nFor more information, try '--help'.\n";
    let record: PathBuf = recording_chromapm(&scene, 2, answer);
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Failed(reason) = &verdict else {
        panic!("an old chromapm fails the record once: {verdict:?}");
    };
    assert!(
        reason.contains("too old to answer install --background"),
        "{reason}"
    );
    assert!(
        reason.contains("unexpected argument"),
        "chromapm's own words reach the record: {reason}"
    );
    let lines: Vec<String> = std::fs::read_to_string(record.as_path())
        .expect("chromapm recorded its start")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 1, "an old chromapm is tried once: {lines:?}");
    let notices: Vec<String> =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(
            scene.common.join("worktrees/topic").as_path(),
        );
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0].contains("pants --no-pantsd run //:chromapm.install"),
        "the notice names the wrapper's chromapm command: {}",
        notices[0]
    );
    remove(scene.root.as_path());
}

/// What:
///  A plan chromapm refuses ends with status 2 in chromapm's own words,
///  and the record shows those words rather than the sentence about an old version.
/// Why:
///  Status 2 is also chromapm's answer to a plan with a wrong field,
///  measured with chromapm 0.3.0-alpha.27 on 2026-12-31:
///  `chromapm: <folder>/chromapm.plan.jsonc: $.bogus is not a known field; the known fields are $schema, schemaVersion, tools, environment`,
///  exit 2;
///  the stand-in below is that sentence with the folder left out,
///  and says so where it stands.
///  Only a status 2 whose words name an unknown option is an old chromapm.
#[test]
fn a_new_worktrees_record_with_a_plan_chromapm_refuses_shows_chromapms_own_words() {
    let scene: Scene = scene("relink-job-new-worktree-bad-plan");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    // Stand-in for the measured chromapm sentence above (a capture shortened to its deciding words):
    // chromapm refuses a wrong plan field with status 2 and its own sentence, not with an unknown option.
    let record: PathBuf = recording_chromapm(
        &scene,
        2,
        "chromapm: chromapm.plan.jsonc: $.bogus is not a known field; the known fields are $schema, schemaVersion, tools, environment",
    );
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Failed(reason) = &verdict else {
        panic!("a refused plan fails the record once: {verdict:?}");
    };
    assert!(
        reason.contains("$.bogus is not a known field"),
        "chromapm's own words reach the record: {reason}"
    );
    assert!(
        !reason.contains("too old to answer install --background"),
        "a refused plan is not an old chromapm: {reason}"
    );
    let lines: Vec<String> = std::fs::read_to_string(record.as_path())
        .expect("chromapm recorded its start")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 1, "chromapm is tried once: {lines:?}");
    remove(scene.root.as_path());
}

/// What:
///  The new worktree's install hands chromapm the add's search path.
/// Why:
///  Chromapm's background worker starts pnpm from its own process's `PATH`,
///  and the service is a resident process of another session whose path may hold another pnpm.
#[test]
fn a_new_worktrees_install_gives_chromapm_the_adds_search_path() {
    let scene: Scene = scene("relink-job-new-worktree-path");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    executable(
        scene.bin.join("chromapm").as_path(),
        recording_tool(&scene, "chromapm", 0).as_bytes(),
    );
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    assert_eq!(verdict, Verdict::Done, "{verdict:?}");
    assert_eq!(
        paths(&scene).trim(),
        scene.bin.to_str().expect("utf8"),
        "chromapm ran with the service's path instead of the add's"
    );
    remove(scene.root.as_path());
}

/// What:
///  A failing chromapm gives its own reason in one notice naming the chromapm command.
/// Why:
///  The person reads why the folder was not repaired and which command repairs it,
///  and the record fails once without another try.
#[test]
fn a_new_worktrees_record_with_a_failing_chromapm_tells_the_person_once() {
    let scene: Scene = scene("relink-job-new-worktree-fails");
    let source: PathBuf = scene.root.join("source-checkout");
    std::fs::create_dir_all(source.as_path()).expect("the source folder");
    let record: PathBuf = recording_chromapm(&scene, 1, "the lock and the plan disagree");
    let item: WorkItem = new_worktree_item(&scene, source.as_path());
    let verdict: Verdict = relink(&scene, &item);
    let Verdict::Failed(reason) = &verdict else {
        panic!("a failing chromapm fails the record once: {verdict:?}");
    };
    assert!(
        reason.contains("the lock and the plan disagree"),
        "{reason}"
    );
    let lines: Vec<String> = std::fs::read_to_string(record.as_path())
        .expect("chromapm recorded its start")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        lines.len(),
        1,
        "a failing chromapm is tried once: {lines:?}"
    );
    let notices: Vec<String> =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_notice::take_notices(
            scene.common.join("worktrees/topic").as_path(),
        );
    assert_eq!(notices.len(), 1, "{notices:?}");
    assert!(
        notices[0].contains("pants --no-pantsd run //:chromapm.install"),
        "the notice names the wrapper's chromapm command: {}",
        notices[0]
    );
    remove(scene.root.as_path());
}
