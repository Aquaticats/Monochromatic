//! Installation checks on real filesystem trees:
//! preflight,
//! batching,
//! modes and rollback on failure.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_leaves::PARALLEL_INSTALL_MIN_LEAVES;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_recorder::InstallRecorder;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::collect_entry_manifest;

/// A recorder that counts its calls and can fail one call on demand.
#[derive(Debug, Default)]
struct CountingRecorder {
    /// Sizes of each intent batch.
    intents: Vec<usize>,
    /// Sizes of each creation batch.
    creations: Vec<usize>,
    /// Creation call number that fails,
    /// counted from one.
    fail_creation_call: Option<usize>,
    /// Creation call number that first rewrites a path in place,
    /// then fails.
    tamper: Option<(usize, PathBuf)>,
}

impl InstallRecorder for CountingRecorder {
    /// Counts one intent batch.
    fn record_intents(
        &mut self,
        relative_paths: &[Vec<u8>],
    ) -> Result<(), WorktreeCopyError> {
        self.intents.push(relative_paths.len());
        return Ok(());
    }

    /// Counts one creation batch and fails the chosen call.
    fn record_creations(
        &mut self,
        entries: &[InstalledPath],
    ) -> Result<(), WorktreeCopyError> {
        self.creations.push(entries.len());
        if let Some((_, path)) = self
            .tamper
            .as_ref()
            .filter(|(call, _)| return *call == self.creations.len())
        {
            {
                // Replacing the file gives it a new identity, as an editor's save or a foreign write would.
                std::fs::remove_file(path).expect("detach the hard link");
                std::fs::write(path, b"tampered").expect("tamper");
                return Err(WorktreeCopyError(String::from(
                    "recorder refused the batch",
                )));
            }
        }
        if self.fail_creation_call == Some(self.creations.len()) {
            return Err(WorktreeCopyError(String::from(
                "recorder refused the batch",
            )));
        }
        return Ok(());
    }
}

/// A stage directory holding one tree,
/// with its manifest.
fn stage_tree(root: &Path) -> (PathBuf, Vec<WorktreeCopyEntry>) {
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("cache/deep")).expect("stage tree");
    std::fs::write(stage.join("cache/deep/data"), b"payload").expect("data");
    std::fs::write(stage.join("cache/top"), b"top").expect("top");
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage.as_path(), &[b"cache".to_vec()], &[]).expect("manifest");
    return (stage, entries);
}

/// Every existing entry must be identical;
/// absent entries are reported in manifest order.
#[test]
fn preflight_accepts_identical_entries_and_lists_absent_ones() {
    let root: PathBuf = fixture("install-preflight");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(destination.join("cache")).expect("cache");
    std::fs::write(destination.join("cache/top"), b"top").expect("identical");
    let absent: BTreeSet<Vec<u8>> = preflight_destination(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
    )
    .expect("preflight")
    .absent;
    assert_eq!(
        absent,
        BTreeSet::from([b"cache/deep".to_vec(), b"cache/deep/data".to_vec()])
    );
    remove(root.as_path());
}

/// A differing entry stops the installation,
/// names the entry and the destination,
/// and is never overwritten.
#[test]
fn preflight_refuses_differing_entries_without_overwriting() {
    let root: PathBuf = fixture("install-preflight-differs");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(destination.join("cache")).expect("cache");
    std::fs::write(destination.join("cache/top"), b"other").expect("differs");
    let failure: WorktreeCopyError = preflight_destination(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
    )
    .expect_err("differs");
    assert_eq!(
        failure.0,
        format!(
            "monochromatic-git-policy-cli: ignored-state copy would overwrite differing destination entry \"cache/top\" in {}.",
            quote(destination.to_string_lossy().as_ref())
        )
    );
    assert_eq!(
        std::fs::read(destination.join("cache/top")).expect("kept"),
        b"other"
    );
    remove(root.as_path());
}

/// A directory this transaction claimed is accepted whatever its contents,
/// so an interrupted run can resume.
#[test]
fn claimed_directory_is_accepted_for_resumption() {
    let root: PathBuf = fixture("install-preflight-claimed");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(destination.join("cache/deep")).expect("claimed");
    let claimed: BTreeSet<Vec<u8>> = BTreeSet::from([b"cache".to_vec()]);
    let absent: BTreeSet<Vec<u8>> = preflight_destination(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &claimed,
            moment: None,
            keep_existing_differences: false,
        },
    )
    .expect("claimed")
    .absent;
    assert_eq!(
        absent,
        BTreeSet::from([b"cache/deep/data".to_vec(), b"cache/top".to_vec()])
    );
    remove(root.as_path());
}

/// A complete installation copies content,
/// links and modes,
/// and reports the selected entries it created.
#[cfg(unix)]
#[test]
fn installation_copies_every_entry_and_applies_modes() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("install-happy");
    let (stage, _entries) = stage_tree(root.as_path());
    std::os::unix::fs::symlink("deep/data", stage.join("cache/link")).expect("link");
    std::fs::set_permissions(
        stage.join("cache/top"),
        std::fs::Permissions::from_mode(0o751),
    )
    .expect("mode");
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage.as_path(), &[b"cache".to_vec()], &[]).expect("manifest");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    let mut recorder: CountingRecorder = CountingRecorder::default();
    let installed: Installed = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect("installed");
    assert_eq!(installed.copied, entries.len());
    assert!(
        installed.kept.is_empty(),
        "nothing wrote into this destination, so the copy kept nothing"
    );
    assert_eq!(
        std::fs::read(destination.join("cache/deep/data")).expect("data"),
        b"payload"
    );
    assert_eq!(
        std::fs::read_link(destination.join("cache/link")).expect("link"),
        PathBuf::from("deep/data")
    );
    assert_eq!(
        std::fs::metadata(destination.join("cache/top"))
            .expect("top")
            .permissions()
            .mode()
            & 0o777,
        0o751
    );
    remove(root.as_path());
}

/// What:
///  How far apart a control places a claim and the entries around it.
/// Why:
///  A filesystem may keep its moments to a coarse step,
///  so the two instants a control compares are a minute apart and no rounding can make one look like the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOMENTS_APART = 60_000;
/// ```
const MOMENTS_APART_MILLIS: u64 = 60_000;

/// What:
///  Sets the moment a file was last written.
/// Why:
///  Whether the worktree wrote an entry before or after its copy was claimed is read from these moments,
///  and no control can race a real program against a claim,
///  so the control writes the moments itself.
/// Gotcha:
///  This changes the file's own moment and never its bytes,
///  so the entry stays exactly what the worktree holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeFileAt = (path, moment) => utimesSync(path, { atime: moment, mtime: moment });
/// ```
fn write_file_at(
    path: &Path,
    moment: std::time::SystemTime,
) {
    let held: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the file to place in time");
    held.set_modified(moment).expect("the moment");
}

/// What:
///  An entry something wrote in a worktree after its copy claimed the stage,
///  where the copy finishes,
///  the program's bytes stay,
///  and the answer names the entry the copy kept.
/// Why:
///  This is the state issue 6339's second comment recorded:
/// a build wrote `.cache/cargo-shadow/...` in a worktree whose ignored-state copy was still owed,
/// and from then on the copy could never finish,
/// and the worktree stayed named as one whose ignored files are missing.
/// The question that comment left open is whether the copy could skip such an entry,
/// and this control answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = now - MOMENTS_APART; write('cache/top', 'the build\'s own'); writeFileAt('cache/top', now); const installed = installSnapshot({claimMoment: claim}); expect(read('cache/top')).toEqual('the build\'s own'); expect(installed.kept).toEqual(['cache/top']);
/// ```
#[test]
fn an_entry_written_after_the_claim_is_kept_and_the_install_goes_on() {
    let root: PathBuf = fixture("install-kept-after-the-claim");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(destination.join("cache")).expect("cache");
    let written: PathBuf = destination.join("cache/top");
    std::fs::write(written.as_path(), b"the build's own").expect("the program's file");
    // The claim is a minute old and the program's file was written after it, so the copy keeps it.
    let claim: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_millis(MOMENTS_APART_MILLIS);
    write_file_at(written.as_path(), std::time::SystemTime::now());
    let preflight: Preflight = preflight_destination(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: Some(claim),
            keep_existing_differences: false,
        },
    )
    .expect("preflight");
    assert_eq!(
        preflight.kept,
        vec![b"cache/top".to_vec()],
        "the preflight names the entry the worktree wrote after the claim"
    );
    let mut recorder: CountingRecorder = CountingRecorder::default();
    let installed: Installed = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: Some(claim),
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect("the copy finishes");
    assert_eq!(
        installed.kept,
        vec![b"cache/top".to_vec()],
        "the answer names the entry it kept"
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("kept"),
        b"the build's own",
        "the stage's bytes are never written over the program's"
    );
    assert_eq!(
        std::fs::read(destination.join("cache/deep/data")).expect("the rest of the copy"),
        b"payload",
        "every entry the destination lacked is installed"
    );
    remove(root.as_path());
}

/// What:
///  An entry the worktree held before its copy was claimed still stops the copy,
///  and the program's bytes stay.
/// Why:
///  The state an add found is not the state a program wrote while the copy ran:
/// an entry written before the claim is a file nobody can prove the worktree wrote,
/// so the copy stops before its first write and names it,
/// exactly as it did before this change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = now; write('cache/top', 'held before'); writeFileAt('cache/top', claim - MOMENTS_APART); expect(() => installSnapshot({claimMoment: claim})).toThrow('would overwrite differing destination entry');
/// ```
#[test]
fn an_entry_written_before_the_claim_still_stops_the_install() {
    let root: PathBuf = fixture("install-still-stops-before-the-claim");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(destination.join("cache")).expect("cache");
    let written: PathBuf = destination.join("cache/top");
    std::fs::write(written.as_path(), b"held before the copy").expect("the entry");
    let claim: std::time::SystemTime = std::time::SystemTime::now();
    write_file_at(
        written.as_path(),
        claim - std::time::Duration::from_millis(MOMENTS_APART_MILLIS),
    );
    let mut recorder: CountingRecorder = CountingRecorder::default();
    let failure: WorktreeCopyError = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: Some(claim),
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect_err("an entry written before the claim stops the copy");
    assert!(
        failure
            .0
            .contains("would overwrite differing destination entry \"cache/top\""),
        "{}",
        failure.0
    );
    assert_eq!(
        std::fs::read(written.as_path()).expect("kept"),
        b"held before the copy",
        "the differing entry is never overwritten"
    );
    assert!(
        !destination.join("cache/deep").exists(),
        "nothing of the copy was written"
    );
    remove(root.as_path());
}

/// What:
///  A copy nothing wrote into finishes with the claim's moment as it did without one,
///  and keeps nothing.
/// Why:
///  The moment decides only what stands at a path the stage also holds,
/// so a destination that holds nothing of the copy's entries is filled whole whoever the copy's claim is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installed = installSnapshot({claimMoment: now - MOMENTS_APART}); expect(installed.copied).toEqual(entries.length); expect(installed.kept).toEqual([]);
/// ```
#[test]
fn a_copy_with_no_writer_finishes_whole_with_the_claim_moment_given() {
    let root: PathBuf = fixture("install-no-writer");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    let claim: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_millis(MOMENTS_APART_MILLIS);
    let mut recorder: CountingRecorder = CountingRecorder::default();
    let installed: Installed = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: Some(claim),
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect("installed");
    assert_eq!(installed.copied, entries.len());
    assert!(
        installed.kept.is_empty(),
        "nothing wrote into this destination, so the copy kept nothing"
    );
    assert_eq!(
        std::fs::read(destination.join("cache/top")).expect("top"),
        b"top"
    );
    remove(root.as_path());
}

/// Full batches of files that the batching control installs,
/// plus one file more so the last batch is a short one.
const FULL_BATCHES_OF_FILES: usize = 2;

/// The install's slices are jobs of the process's blocking pool:
/// a slice asks for the one place of the process's bound before its files are created,
/// which a slice on a thread of its own never does.
/// The bound is made once for the whole process and is never resized,
/// so a hold that comes after another test's blocking job decides nothing,
/// and this body runs in a child of its own
/// (`foundation/blocking_jobs_within_the_budget.rs`,
/// issue 6477).
#[test]
fn the_install_slices_take_places_of_the_processs_bound() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_install_slices_take_places_of_the_processs_bound",
        || {
            use std::sync::atomic::{
                AtomicBool,
                Ordering,
            };
            use std::sync::mpsc::RecvTimeoutError;
            let (given_back, wanted): (
                std::sync::Arc<AtomicBool>,
                std::sync::mpsc::Receiver<bool>,
            ) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place();
            let root: PathBuf = fixture("install-the-bound");
            let stage: PathBuf = root.join("stage");
            std::fs::create_dir_all(stage.join("cache")).expect("stage tree");
            for index in 0..monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::PARALLEL_BREAK_EVEN_ENTRIES + 40 {
                std::fs::write(stage.join(format!("cache/file-{index:05}")), b"payload")
                    .expect("file");
            }
            let entries: Vec<WorktreeCopyEntry> =
                collect_entry_manifest(stage.as_path(), &[b"cache".to_vec()], &[])
                    .expect("manifest");
            let destination: PathBuf = root.join("destination");
            std::fs::create_dir(destination.as_path()).expect("destination");
            let mut recorder: CountingRecorder = CountingRecorder::default();
            install_snapshot(
                stage.as_path(),
                destination.as_path(),
                &entries,
                DestinationClaim {
                    intended: &BTreeSet::new(),
                    moment: None,
                    keep_existing_differences: false,
                },
                &[],
                &mut recorder,
                &CopyCeiling::unbounded(),
            )
            .expect("installed");
            // The holder gives its place back when a job of the work asks for one, so this answer is the proof that the
            //  install's slices reached the process's bound instead of starting at once.
            match wanted.recv_timeout(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE) {
                Ok(true) => {}
                Ok(false) => panic!(
                    "the job that holds the only place saw no ask, so no slice of the install took a place of the process's bound"
                ),
                Err(RecvTimeoutError::Timeout) => panic!(
                    "no slice of the install asked for a place of the process's bound within the patience, so the slices did not run as jobs of the blocking pool"
                ),
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("the job that holds the only place ended without answering")
                }
            }
            assert!(
                given_back.load(Ordering::SeqCst),
                "the place of the process's bound was never given back to a slice of the install"
            );
            remove(root.as_path());
        },
    );
}

/// Selected paths are claimed and settled in batches of at most the batch size,
/// so the record count grows by batch,
/// not by entry.
///  The tree holds more entries than the batch size several times over:
/// a tree that fits in one batch cannot tell batching from its absence,
/// which is how this control once stopped noticing the removal of the split after the batch size grew.
#[cfg(unix)]
#[test]
fn records_grow_by_batch_not_by_entry() {
    let root: PathBuf = fixture("install-batches");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("many")).expect("many");
    let file_count: usize = INSTALL_BATCH_ENTRIES * FULL_BATCHES_OF_FILES + 1;
    for index in 0..file_count {
        std::fs::write(stage.join(format!("many/file-{index:05}")), b"x").expect("file");
    }
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage.as_path(), &[b"many".to_vec()], &[]).expect("manifest");
    assert!(
        entries.len() > INSTALL_BATCH_ENTRIES * FULL_BATCHES_OF_FILES,
        "the tree must span several batches or the control cannot see a missing split"
    );
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    let mut recorder: CountingRecorder = CountingRecorder::default();
    install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect("installed");
    // The batches split the manifest at the batch size, one record per batch.
    let mut expected: Vec<usize> = Vec::new();
    let mut remaining: usize = entries.len();
    while remaining > 0 {
        let batch: usize = remaining.min(INSTALL_BATCH_ENTRIES);
        expected.push(batch);
        remaining -= batch;
    }
    assert!(
        expected.len() > FULL_BATCHES_OF_FILES,
        "several batches: {expected:?}"
    );
    assert_eq!(recorder.intents, expected);
    assert_eq!(recorder.creations, expected);
    // The batch is past the parallel threshold, so several workers created its files; every one arrived, intact.
    for index in 0..file_count {
        assert_eq!(
            std::fs::read(destination.join(format!("many/file-{index:05}")))
                .expect("installed file"),
            b"x"
        );
    }
    remove(root.as_path());
}

/// A recorder failure after a parallel batch rolls back every file the workers created,
/// none left behind.
#[cfg(unix)]
#[test]
fn a_failed_parallel_batch_rolls_back_every_file_its_workers_created() {
    let root: PathBuf = fixture("install-parallel-rollback");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("many")).expect("many");
    for index in 0..1_100 {
        std::fs::write(stage.join(format!("many/file-{index:04}")), b"x").expect("file");
    }
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage.as_path(), &[b"many".to_vec()], &[]).expect("manifest");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    let mut recorder: CountingRecorder = CountingRecorder {
        fail_creation_call: Some(1),
        ..CountingRecorder::default()
    };
    install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect_err("the recorder fails after the batch was created");
    assert!(
        std::fs::read_dir(destination.as_path())
            .expect("destination")
            .next()
            .is_none(),
        "rollback left the destination as it was"
    );
    remove(root.as_path());
}

/// A recorder failure after creation rolls back every path this installation created and keeps the destination's own entries.
#[cfg(unix)]
#[test]
fn failed_installation_rolls_back_its_own_paths() {
    let root: PathBuf = fixture("install-rollback");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    std::fs::write(destination.join("user-file"), b"mine").expect("user file");
    let mut recorder: CountingRecorder = CountingRecorder {
        fail_creation_call: Some(1),
        ..CountingRecorder::default()
    };
    let failure: WorktreeCopyError = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect_err("recorder failure");
    assert_eq!(
        failure.0,
        format!(
            "monochromatic-git-policy-cli: ignored-state installation failed for {}. Cause: recorder refused the batch",
            quote(destination.to_string_lossy().as_ref())
        )
    );
    assert!(!destination.join("cache").exists());
    assert_eq!(
        std::fs::read(destination.join("user-file")).expect("kept"),
        b"mine"
    );
    remove(root.as_path());
}

/// A path replaced after its creation is kept by rollback,
/// and the failure names it.
#[cfg(unix)]
#[test]
fn retained_paths_are_named_in_the_failure() {
    let root: PathBuf = fixture("install-retained");
    let (stage, entries) = stage_tree(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    let edited: PathBuf = destination.join("cache/top");
    let mut recorder: CountingRecorder = CountingRecorder {
        tamper: Some((1, edited.clone())),
        ..CountingRecorder::default()
    };
    let failure: WorktreeCopyError = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        &entries,
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
        &[],
        &mut recorder,
        &CopyCeiling::unbounded(),
    )
    .expect_err("tampered");
    assert_eq!(
        failure.0,
        format!(
            "monochromatic-git-policy-cli: ignored-state installation failed for {}. Rollback retained: \"cache/top: filesystem identity changed\", \"cache: Directory not empty (os error 39)\". Cause: recorder refused the batch",
            quote(destination.to_string_lossy().as_ref())
        )
    );
    assert_eq!(std::fs::read(edited).expect("kept"), b"tampered");
    remove(root.as_path());
}

/// An install goes parallel from the measured break-even number of leaves and not before.
#[test]
fn the_install_threshold_is_the_measured_break_even() {
    assert_eq!(
        PARALLEL_INSTALL_MIN_LEAVES,
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::PARALLEL_BREAK_EVEN_ENTRIES
    );
}

/// Where the system starts no thread the install workers' slices are installed in turn,
/// with the same rollback.
/// The body runs in a child that is refused every thread.
#[cfg(unix)]
#[test]
fn a_parallel_install_where_no_thread_can_start_is_made_in_turn() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_parallel_install_where_no_thread_can_start_is_made_in_turn",
        || {
            a_failed_parallel_batch_rolls_back_every_file_its_workers_created();
        },
    );
}

/// What:
///  A recorder that,
///  after the first creation batch,
///  takes the directory the copy fills away and makes another one at that path,
///  as a removal of the worktree and a writer that makes its own directories do.
/// Why:
///  This is the window issue 6298 is about:
///  the copy installed one batch into the worktree,
///  the removal took the worktree,
///  and a write whose own directories were made again stands where the next batch would land.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReplacingRecorder { recordCreations() { if (first) { rmSync(root, {recursive: true}); mkdirSync(root); } } }
/// ```
#[derive(Debug, Default)]
struct ReplacingRecorder {
    /// How many creation batches were recorded so far.
    creations: usize,
    /// The directory the copy fills.
    root: Option<PathBuf>,
}

impl InstallRecorder for ReplacingRecorder {
    fn record_intents(
        &mut self,
        _relative_paths: &[Vec<u8>],
    ) -> Result<(), WorktreeCopyError> {
        return Ok(());
    }

    fn record_creations(
        &mut self,
        _entries: &[InstalledPath],
    ) -> Result<(), WorktreeCopyError> {
        self.creations += 1;
        if self.creations == 1 {
            let root: PathBuf = self.root.clone().expect("a destination");
            std::fs::remove_dir_all(root.as_path()).expect("the worktree a removal took");
            std::fs::create_dir(root.as_path()).expect("the directory a writer made again");
        }
        return Ok(());
    }
}

/// What:
///  A stage of more than one batch of entries,
///  so an installation has a second batch to write.
/// Why:
///  The proof is made before every batch,
///  and a copy of one batch never meets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const manyEntryStage = (root) => { for (let n = 0; n <= INSTALL_BATCH_ENTRIES; n++) write(`${root}/stage/many/f${n}`, 'bytes'); return manifest(root); };
/// ```
fn many_entry_stage(root: &Path) -> (PathBuf, Vec<WorktreeCopyEntry>) {
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("many")).expect("the stage tree");
    for number in 0..=INSTALL_BATCH_ENTRIES {
        std::fs::write(stage.join(format!("many/f{number}")), b"payload").expect("an entry");
    }
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(stage.as_path(), &[b"many".to_vec()], &[]).expect("manifest");
    return (stage, entries);
}

/// What:
///  A copy whose worktree is taken away between two of its batches writes nothing into the directory
///  that stands at that path,
///  and says that the directory is no longer the worktree it was made for.
/// Why:
///  The copy is the writer of issue 6298's first sighting:
///  it recreates the directories it writes with,
///  so a batch written after the removal puts the folder back.
///  A write of this program must not reach a directory that is not the worktree it was made for,
///  and a rollback must not remove names it made in the directory that is gone.
#[test]
fn a_batch_after_the_worktree_is_taken_writes_nothing_into_the_directory_that_stands_there() {
    let root: PathBuf = fixture("install-worktree-taken");
    let (stage, entries) = many_entry_stage(root.as_path());
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir(destination.as_path()).expect("destination");
    let recorder: ReplacingRecorder = ReplacingRecorder {
        creations: 0,
        root: Some(destination.clone()),
    };
    let mut recording: ReplacingRecorder = recorder;
    let failure: WorktreeCopyError = install_snapshot(
        stage.as_path(),
        destination.as_path(),
        entries.as_slice(),
        DestinationClaim {
            intended: &BTreeSet::new(),
            moment: None,
            keep_existing_differences: false,
        },
        &[],
        &mut recording,
        &CopyCeiling::unbounded(),
    )
    .expect_err("the second batch has no worktree to be written into");
    assert!(
        failure
            .0
            .contains("no longer the worktree this copy was made for"),
        "the failure says the directory is not the worktree the copy was made for: {}",
        failure.0
    );
    assert_eq!(
        std::fs::read_dir(destination.as_path())
            .expect("the directory that stands there")
            .count(),
        0,
        "nothing of the copy was written into the directory that stands at the path"
    );
    remove(root.as_path());
}
