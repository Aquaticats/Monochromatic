//! Controls of the last look a removal takes at the name it removed:
//! a writer of this program that puts the folder back after the destroy,
//! the removal that takes it again,
//! the folder that stays because this removal may not touch it,
//! and the records the words name a writer by.

use super::*;
use crate::test_support::{
    age,
    fixture,
    git,
    git_context,
    remove,
    repository,
};
use crate::worktree_command_facts::RemovePlan;
use crate::worktree_removal_holds_the_worktree::Held;
use crate::worktree_remove_operations::RemoveOperations;
use crate::worktree_remove_outcome::RemoveOutcome;
use crate::worktree_remove_request_and_last_look::RemoveRequest;
use crate::worktree_remove_when_every_condition_holds::remove_with;
use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A stand-in for the kernel of one removal,
///  with one action that runs after the destroy removed the folder.
/// Why:
///  A program of this wrapper writing into a worktree after its add returned is what puts the
///  folder back,
///  and a control cannot time a real writer against a real destroy;
///  this action stands where that write lands,
///  so the folder comes back at every run of the
///  control instead of twice in eight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stand = { subvolumes: [worktree], afterDestroy: () => writer() };
/// ```
struct Stand {
    /// The directories the stand-in calls subvolume roots.
    subvolumes: Vec<PathBuf>,
    /// Runs once,
    /// after the destroy removed the directory.
    after_destroy: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl RemoveOperations for Stand {
    fn is_subvolume_root(
        &self,
        path: &Path,
    ) -> bool {
        return self.subvolumes.iter().any(|known: &PathBuf| {
            return known == path;
        });
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn check_clean(
        &self,
        request: &RemoveRequest<'_>,
        admin: &Path,
        _common_dir: &Path,
    ) -> Result<(), String> {
        let own_common_dir: &Path = admin.parent().and_then(Path::parent).ok_or_else(|| {
            return String::from("no common directory");
        })?;
        // The proof's source is not this control's subject: the store is what matters here.
        return match crate::worktree_clean::check_clean(
            request.context,
            request.plan.target.as_path(),
            admin,
            own_common_dir,
        ) {
            Ok(_clean) => Ok(()),
            Err(refusal) => Err(refusal.reason),
        };
    }

    fn destroy(
        &self,
        held: &Held,
    ) -> Result<(), String> {
        std::fs::remove_dir_all(
            crate::fs_beneath::handle_path(&held.parent).join(held.name.as_os_str()),
        )
        .map_err(|error: std::io::Error| {
            return error.to_string();
        })?;
        // The write that puts the folder back lands here, in the moment the destroy returned.
        if let Some(action) = self.after_destroy.borrow_mut().take() {
            action();
        }
        return Ok(());
    }
}

/// A repository with one tracked file.
fn repository_with_file(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    return repo;
}

/// A linked worktree at `directory`,
/// provably clean,
/// and its real path.
fn clean_worktree(
    repo: &Path,
    directory: &Path,
    branch: &str,
) -> PathBuf {
    git(
        repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            directory.to_str().expect("UTF-8"),
        ],
    );
    let canonical: PathBuf = std::fs::canonicalize(directory).expect("canonical");
    age(canonical.join("tracked.txt").as_path());
    git(canonical.as_path(), &["update-index", "--refresh"]);
    return canonical;
}

/// A plan that names `target` by `operand`,
/// forced,
/// so the proof of cleanliness does not decide the control.
fn forced_plan_named(
    target: &Path,
    operand: &str,
) -> RemovePlan {
    return RemovePlan {
        target: target.to_path_buf(),
        operand: OsString::from(operand),
        force: true,
    };
}

/// Run the removal of `plan` in the repository `repo` on the stand-in.
fn run(
    stand: &Stand,
    repo: &Path,
    plan: &RemovePlan,
) -> RemoveOutcome {
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    return remove_with(
        stand,
        &RemoveRequest {
            context: &git_context(),
            plan,
            common_dir: common_dir.as_path(),
            last_look: None,
        },
    );
}

/// What:
///  The tree a writer of this program leaves when it writes into a worktree whose own directories
///  are made again:
///  `node_modules/.pnpm-store/v11/files`,
///  the shape the report of 2026-11-13 left behind.
/// Why:
///  A real install writes this with its own directories made for it,
///  so this is what a control has
///  to leave at the name to stand where that write lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const write = (folder: string) => { fs.mkdirSync(join(folder, 'node_modules/.pnpm-store/v11/files'), { recursive: true }); fs.writeFileSync(join(folder, 'node_modules/.pnpm-store/v11/files/blob'), 'bytes'); };
/// ```
fn a_writer_puts_the_folder_back(folder: &Path) {
    let store: PathBuf = folder.join("node_modules/.pnpm-store/v11/files");
    std::fs::create_dir_all(store.as_path()).expect("the directories a writer makes for itself");
    std::fs::write(store.join("blob"), b"the bytes an install was writing\n").expect("a file");
}

/// What:
///  A removal whose destroy is followed by a writer that makes the folder again ends with the
///  folder gone,
///  and with nothing the writer left.
/// Why:
///  This is the promise of issue 6298:
///  a removal that reports success reports a folder that is gone.
///  The writer stands where the real one lands,
///  after the destroy,
///  so the folder comes back at every
///  run of this control instead of twice in eight.
#[test]
fn a_folder_a_writer_puts_back_after_the_destroy_is_taken_again_and_the_removal_finishes() {
    let root: PathBuf = fixture("folder-left-writer");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let written: PathBuf = worktree.clone();
    let stand: Stand = Stand {
        subvolumes: vec![worktree.clone()],
        after_destroy: RefCell::new(Some(Box::new(move || {
            a_writer_puts_the_folder_back(written.as_path());
        }))),
    };
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &forced_plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        matches!(
            outcome,
            RemoveOutcome::Removed | RemoveOutcome::DestroyedInPlace
        ),
        "the removal reports success, so the folder must be gone: {outcome:?}"
    );
    assert!(
        !worktree.exists(),
        "nothing the writer left stands at the name the removal freed"
    );
    remove(root.as_path());
}

/// What:
///  A folder that stands at the name after a removal and that this removal may not take makes the
///  removal answer `Incomplete`,
///  with the folder,
///  what stands there,
///  and the command that ends it.
/// Why:
///  A removal that cannot finish says so,
///  and the one line names the folder and the command;
///  a removal that reported success here would leave a person looking for a worktree that is gone
///  beside a folder only the registration names,
///  which no longer stands.
#[test]
fn a_folder_that_stays_makes_the_removal_answer_with_the_line_that_names_it() {
    let root: PathBuf = fixture("folder-left-report");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    // A link at the name is what this walk refuses, so the folder stays and the words have to say
    // what met the removal there.
    let target: PathBuf = worktree.clone();
    let stand: Stand = Stand {
        subvolumes: vec![worktree.clone()],
        after_destroy: RefCell::new(Some(Box::new(move || {
            std::os::unix::fs::symlink(target.join("elsewhere"), target.as_path())
                .expect("a link at the name the removal freed");
        }))),
    };
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &forced_plan_named(worktree.as_path(), "../wt"),
    );
    let report: String = match outcome {
        RemoveOutcome::Incomplete(report) => report,
        other => panic!("a folder that stays is not a finished removal: {other:?}"),
    };
    assert!(
        report.contains(worktree.to_str().expect("UTF-8")),
        "the line names the folder: {report}"
    );
    assert!(
        report.contains("rm --recursive --"),
        "the line names the command that ends it: {report}"
    );
    assert!(
        report.contains("git worktree remove` cannot take this folder"),
        "the line says the removal cannot take it again: {report}"
    );
    let _removed = std::fs::remove_file(worktree.as_path());
    remove(root.as_path());
}

/// What:
///  The line names the folder,
///  what the folder holds,
///  the record of the writer this program keeps,
///  what met the removal when it tried again,
///  and the command that ends the state.
/// Why:
///  A person told only that "something" is writing into a folder cannot decide whether to wait or
///  to end it,
///  and a folder of thousands of entries has to stay one line;
///  this is the whole of the line the promise of issue 6298 asks for,
///  read from the words alone.
#[test]
fn the_words_name_the_folder_what_it_holds_the_writer_the_meeting_and_the_command() {
    let folder: PathBuf = PathBuf::from("/home/someone/worktrees/one");
    let record: PathBuf =
        PathBuf::from("/repo/.git/monochromatic-git-policy-cli/work/pending/relink-abc");
    let names: Vec<String> = vec![
        String::from("node_modules"),
        String::from(".git"),
        String::from("src"),
    ];
    let report: String = crate::worktree_remove_reports::a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        true,
        Some(AWriterOfOurs {
            record: record.clone(),
            what: "the package state of this worktree, which is still to be relinked",
            ends: "that command ends on its own",
        }),
        Some("worktrees/one is not a directory this removal may remove"),
    );
    assert!(
        report.contains(folder.to_str().expect("UTF-8")),
        "the line names the folder: {report}"
    );
    assert!(
        report.contains("node_modules, .git, src and more"),
        "the line names what the folder holds and says there is more: {report}"
    );
    assert!(
        report.contains("package state of this worktree"),
        "the line names what wrote there: {report}"
    );
    assert!(
        report.contains(record.to_str().expect("UTF-8")),
        "the line names the record of that write: {report}"
    );
    assert!(
        report.contains("Taking it again stopped at: worktrees/one is not a directory"),
        "the line says what met the removal: {report}"
    );
    assert!(
        report.contains("rm --recursive -- /home/someone/worktrees/one"),
        "the line names the command that ends it: {report}"
    );
    assert!(
        report.contains("git worktree remove` cannot take this folder"),
        "the line says the removal cannot take it again: {report}"
    );
    // A writer this program keeps no record of is said to be unknown, never guessed at.
    let unknown: String = crate::worktree_remove_reports::a_folder_that_came_back_report(
        folder.as_path(),
        names.as_slice(),
        false,
        None,
        None,
    );
    assert!(
        unknown.contains("no record of this program names it any more"),
        "the line says what it does not know: {unknown}"
    );
    assert!(
        !unknown.contains("and more"),
        "a folder of three entries says there is no more: {unknown}"
    );
}

/// What:
///  The records of a repository name a relink still queued for a worktree,
///  and name nothing for a worktree the queue does not hold.
/// Why:
///  The relink is the writer the report of 2026-11-13 names:
///  its tool is `pnpm install` in the new
///  worktree,
///  and a write whose own directories are made again leaves
///  `node_modules/.pnpm-store/v11` behind.
///  The words are only worth reading if they name that record,
///  so the reader is proved against a
///  real queue.
#[test]
fn the_queue_names_the_relink_of_a_worktree_the_removal_is_about() {
    let root: PathBuf = fixture("folder-left-queue");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let work: PathBuf = common_dir.join(crate::work_item::WORK_DIRECTORY);
    let pending: PathBuf = work.join(crate::work_item::PENDING);
    crate::private_storage::create_private_directory_all(pending.as_path()).expect("the queue");
    let item: crate::work_item::WorkItem = crate::work_item::WorkItem {
        kind: crate::work_item::WorkKind::Relink,
        repository: worktree.clone(),
        git_dir: common_dir.clone(),
        branch_ref: String::from("relink"),
        oid: String::from("0123456789012345678901234567890123456789"),
        parent: String::from("{}"),
        created: String::from("2026-11-30T00:00:00-05:00"),
        tries: 0,
        transport: false,
    };
    let record: PathBuf = pending.join(item.id());
    crate::private_storage::write_private_file_unsynced(record.as_path(), item.encode().as_bytes())
        .expect("a queued relink");
    let records: TheRecordsPresent<'_> = TheRecordsPresent {
        common_dir: common_dir.as_path(),
    };
    let found: AWriterOfOurs = records
        .writer_for(worktree.as_path())
        .expect("the queue names the relink of this worktree");
    assert_eq!(found.record, record, "the words name the record itself");
    assert!(
        found.what.contains("package state"),
        "the words say what is written: {}",
        found.what
    );
    assert_eq!(
        records.writer_for(root.join("another").as_path()),
        None,
        "a worktree the queue does not hold has no writer named for it"
    );
    remove(root.as_path());
}

/// How many looks one measurement takes its median and its slowest from.
/// Why:
/// The two arms below time between one and two microseconds of work,
/// so a median and a slowest mean something only over enough of them,
/// and the crate's earlier measurements of a few hundred calls are the number this follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_COST_SAMPLES = 200;
/// ```
const LOOK_COST_SAMPLES: usize = 200;

/// The percentile `p` of the sorted times,
/// in microseconds.
fn percentile_of_looks(
    times: &mut [f64],
    p: f64,
) -> f64 {
    times.sort_by(|a, b| {
        return a.partial_cmp(b).expect("numbers");
    });
    return times[((times.len() as f64 - 1.0) * p) as usize];
}

/// Measurement,
/// not a control:
/// what a look costs where nothing stands at the name,
/// and where the folder a writer puts back stands at it.
/// Why:
/// The doc beside `LOOKS` says a look waits for nothing and holds no command up,
/// which is a claim about a run and not about the source,
/// so the two arms measure it:
/// the first is the one `statx` that answers a name nothing holds,
/// which is the look every removal takes,
/// and the second is a look that finds the folder a writer of this program leaves
/// and pays the one walk of it.
/// Run it by name with `--run-ignored all --no-capture`;
/// it prints the two medians and the two slowest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const times = []; for (i of range(LOOK_COST_SAMPLES)) { t0 = hrtime(); if (await look()) break; times.push(hrtime() - t0) } console.log(percentile(times, 0.5), percentile(times, 1))
/// ```
#[test]
#[ignore = "a measurement for the value's doc, not a control"]
fn measure_what_a_look_costs_where_nothing_stands_and_where_the_folder_does() {
    let root: PathBuf = fixture("look-cost");
    let holder: PathBuf = root.join("holder");
    std::fs::create_dir(holder.as_path()).expect("the folder a removal holds");
    let parent: std::fs::File =
        std::fs::File::open(holder.as_path()).expect("the held parent");
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("a common directory nothing names");
    let records: TheRecordsPresent<'_> = TheRecordsPresent {
        common_dir: common.as_path(),
    };
    let name: OsString = OsString::from("gone");
    let mut empty: Vec<f64> = Vec::with_capacity(LOOK_COST_SAMPLES);
    for _sample in 0..LOOK_COST_SAMPLES {
        let began: std::time::Instant = std::time::Instant::now();
        let left: Option<String> = the_folder_a_look_finds(
            &parent,
            holder.as_path(),
            name.as_os_str(),
            &records,
        );
        empty.push(began.elapsed().as_secs_f64() * 1_000_000.0);
        assert!(left.is_none(), "a name nothing holds is free: {left:?}");
    }
    let mut standing: Vec<f64> = Vec::with_capacity(LOOK_COST_SAMPLES);
    for _sample in 0..LOOK_COST_SAMPLES {
        a_writer_puts_the_folder_back(holder.join(name.as_os_str()).as_path());
        let began: std::time::Instant = std::time::Instant::now();
        let left: Option<String> = the_folder_a_look_finds(
            &parent,
            holder.as_path(),
            name.as_os_str(),
            &records,
        );
        standing.push(began.elapsed().as_secs_f64() * 1_000_000.0);
        assert!(left.is_none(), "the folder a writer left is taken: {left:?}");
    }
    eprintln!(
        "MEASURE a look at a name nothing holds n={} p50={:.3} us max={:.3} us",
        empty.len(),
        percentile_of_looks(empty.as_mut_slice(), 0.5),
        percentile_of_looks(empty.as_mut_slice(), 1.0)
    );
    eprintln!(
        "MEASURE a look that takes the folder a writer left n={} p50={:.3} us max={:.3} us",
        standing.len(),
        percentile_of_looks(standing.as_mut_slice(), 0.5),
        percentile_of_looks(standing.as_mut_slice(), 1.0)
    );
    remove(root.as_path());
}
