//! What:
//!  The controls of the read every removal makes before an unmount turn's first mount call:
//!  the scan file the wrapper's own reader accepts,
//!  a scan that fell short and refuses nothing,
//!  a turn that refuses and still files the scan,
//!  a namespace whose tasks could not be weighed,
//!  a locked namespace the design refuses with its fourth sentence,
//!  and the two answers an ordinary removal gets:
//!  the same file and no refusal where the scan named no holder,
//!  and a refusal that names every holder where it named one.
//! Why:
//!  Every read of this file is the kernel's or a fixture's,
//!  and a control states the two seams rather than entering a real mount namespace,
//!  so nothing here needs root and nothing here mounts or unmounts anything.
//!  The scan is one of the crate's own over a fixture `/proc` tree,
//!  because the file the wrapper reads must be the text that scan writes,
//!  parsed back by the reader beside this file's writer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const preflight = new ThePreflightTheUnmountTurnMakes({ procRoot, scanFile, inside, namespaces });
//! expect(preflight.beforeTheFirstMountCall(slot)).toBeUndefined();
//! expect(scanFile.readTheScanFile(dataset, nonce).incompleteReads).toBe(1);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use super::ThePreflightTheUnmountTurnMakes;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::STARTED_FIELD;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_reads_inside_a_holder_namespace::{
    ARefusedNamespaceRead,
    TheChildThatEntersAHolderNamespace,
    TheReadsInsideAHolderNamespace,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
    TaskHolds,
    WhyTheTaskWasNotRead,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::{
    ThePreflightBeforeTheBind,
    TheSlotTheBindIsAbout,
};
use std::path::{
    Path,
    PathBuf,
};

/// The dataset every control scans for.
const SOURCE: &str = "zpcachyos/nosnap/clones/one";

/// The path the clone stands at in this command's own namespace.
const SLOT: &ControlHome = &ControlHome::named("user", "Monochromatic/.claude/worktrees/one");

/// The nonce every fixture scan answers under,
/// which is also the force word the request carries.
const NONCE: &str = "00112233445566778899aabbccddeeff";

/// The mount the clone has at its slot in this command's own namespace,
/// which no fixture mount table holds.
const MOUNT_ID: u64 = 41;
/// The mount in the other process's fixture namespace.
const PRIVATE_COPY: u32 = 77;
/// The task whose thread folder supplies that namespace's table.
const HOLDER_PID: &str = "4242";

/// The namespace every stated holder is in.
const A_NAMESPACE: &str = "mnt:[4026532001]";

/// One table row for a mount of the dataset at `mount_point`,
/// showing the dataset's own root.
fn mount_line(
    mount_id: u32,
    mount_point: &str,
) -> String {
    return format!("{mount_id} 30 0:32 / {mount_point} ro,nosuid,nodev - zfs {SOURCE} ro\n");
}

/// One fixture thread of one task,
/// in one namespace,
/// with the mount table it answers when one is given,
/// and with no namespace link at all when the namespace is nothing.
fn thread(
    proc: &Path,
    pid: &str,
    namespace: Option<&str>,
    table: Option<&str>,
) {
    let folder: PathBuf = proc.join(pid).join("task").join(pid);
    std::fs::create_dir_all(folder.as_path()).expect("the fixture thread folder is made");
    std::os::unix::fs::symlink("/", folder.join("root")).expect("the fixture root link is made");
    if let Some(identity) = namespace {
        std::fs::create_dir_all(folder.join("ns")).expect("the fixture ns folder is made");
        std::os::unix::fs::symlink(identity, folder.join("ns/mnt"))
            .expect("the namespace link is made");
    }
    if let Some(text) = table {
        std::fs::write(folder.join("mountinfo"), text).expect("the fixture table is written");
    }
}

/// A fixture `/proc` root with one thread that holds the clone in another namespace.
fn proc_with_one_holder(root: &Path) -> PathBuf {
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc.as_path()).expect("the fixture proc root is made");
    thread(
        proc.as_path(),
        HOLDER_PID,
        Some(A_NAMESPACE),
        Some(mount_line(PRIVATE_COPY, SLOT).as_str()),
    );
    // The kernel's own record of that task, which the weighing reads before it names the kind.
    std::fs::write(proc.join(HOLDER_PID).join("stat"), stat_line("worker"))
        .expect("the fixture process record is written");
    return proc;
}

/// The kernel's own record of one task,
/// which is the text `read_process_record` reads.
fn stat_line(command: &str) -> String {
    let mut fields: Vec<String> = vec![String::from("S")];
    fields.push(String::from("1"));
    fields.push(String::from("777"));
    fields.push(String::from("777"));
    for _filler in 0..(STARTED_FIELD - 4) {
        fields.push(String::from("0"));
    }
    fields.push(String::from("987"));
    return format!("4242 ({command}) {}\n", fields.join(" "));
}

/// What:
///  One holder namespace's mount table and the row at the slot,
///  stated rather than entered.
/// Why:
///  Entering a real mount namespace needs a forked child and a descriptor no control has,
///  so the release answers this seam with `run_in` and a control states the table it wants the preflight to judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedNamespaceTable { theTableIn(holder) { return [this.table, this.atTheSlot]; } }
/// ```
struct AStatedNamespaceTable {
    /// The table the namespace answers,
    /// or the refusal it gives instead.
    answer: Result<(String, Option<u32>), ARefusedNamespaceRead>,
}

impl TheReadsInsideAHolderNamespace for AStatedNamespaceTable {
    fn the_table_in(
        &self,
        _holder: &NamespaceHolder,
        _slot: &Path,
    ) -> Result<(String, Option<u32>), ARefusedNamespaceRead> {
        return match &self.answer {
            Ok(read) => Ok(read.clone()),
            Err(refused) => Err(ARefusedNamespaceRead {
                at: refused.at.clone(),
                errno: refused.errno,
                said: refused.said.clone(),
            }),
        };
    }
}

/// What:
///  One holder namespace's tasks,
///  stated rather than read.
/// Why:
///  The weighing reads a task's record,
///  its namespace,
///  what it holds and whether the kernel locked the namespace,
///  and only a real mount can make a task hold a clone;
///  so a control states the four answers of the one namespace it planted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AStatedHolderNamespace { theProcessesOf() { return this.tasks; } isLocked() { return this.locked; } }
/// ```
struct AStatedHolderNamespace {
    /// The tasks of the namespace,
    /// as `/proc` keeps them.
    tasks: Vec<PathBuf>,
    /// What one task's own reads show about the clone.
    holds: TaskHolds,
    /// Whether the kernel locked every mount of the namespace.
    locked: bool,
}

impl AHolderNamespacesTasks for AStatedHolderNamespace {
    fn the_processes_of(
        &self,
        _namespace: &str,
    ) -> Result<Vec<PathBuf>, String> {
        return Ok(self.tasks.clone());
    }

    fn why_this_task_holds(
        &self,
        _task: &Path,
        _mount_points: &[PathBuf],
    ) -> TaskHolds {
        return self.holds.clone();
    }

    fn the_namespace_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(String::from(A_NAMESPACE));
    }

    fn the_control_group_line_of(
        &self,
        _task: &Path,
    ) -> Result<String, WhyTheTaskWasNotRead> {
        return Ok(String::from(
            "0::/user.slice/user-1000.slice/session-1.scope",
        ));
    }

    fn is_locked(
        &self,
        _task: &Path,
    ) -> bool {
        return self.locked;
    }
}

/// The account every fixture scan folder belongs to,
/// which the reader proves.
fn this_account() -> u32 {
    // SAFETY: `geteuid` reads this process's own credentials and cannot fail.
    let ours: u32 = unsafe { libc::geteuid() };
    return ours;
}

/// What:
///  The slot this read is about,
///  with the dataset and the nonce every fixture uses,
///  under the count its removal carries.
struct AQuestion {
    /// The dataset's canonical GUID.
    dataset: DatasetGuid,
    /// The request's nonce.
    nonce: RequestNonce,
    /// Whether the clone's own force property names that nonce.
    forced: bool,
}

impl AQuestion {
    /// The question a forced removal asks.
    fn one() -> AQuestion {
        return AQuestion {
            dataset: DatasetGuid::parse("42").expect("the fixture GUID is canonical"),
            nonce: RequestNonce::parse(NONCE).expect("the fixture nonce is one"),
            forced: true,
        };
    }

    /// The question an ordinary removal asks:
    /// the same dataset and nonce,
    /// and no force word behind it.
    fn ordinary() -> AQuestion {
        return AQuestion {
            forced: false,
            ..AQuestion::one()
        };
    }

    /// The slot a preflight is asked about.
    fn at(&self) -> TheSlotTheBindIsAbout<'_> {
        return TheSlotTheBindIsAbout {
            slot_path: Path::new(SLOT),
            dataset: self.dataset,
            dataset_name: SOURCE,
            nonce: &self.nonce,
            forced: self.forced,
            mount_id: MOUNT_ID,
        };
    }
}

/// Give one fixture process Podman's own pause marker in both folders a reader checks.
fn mark_as_podmans_idle_pause(
    proc: &Path,
    pid: &str,
) {
    let marker: &[u8] = b"_PODMAN_PAUSE=1\0";
    let process: PathBuf = proc.join(pid);
    let thread: PathBuf = process.join("task").join(pid);
    std::fs::write(process.join("environ"), marker)
        .expect("the fixture process environment is written");
    std::fs::write(thread.join("environ"), marker)
        .expect("the fixture thread environment is written");
}

/// One fixture scan folder,
/// owned by this account.
fn a_scan_folder(root: &Path) -> ScanFile {
    return ScanFile::at(root.join("results"), this_account());
}

/// What:
///  A forced removal files the scan file the wrapper's own reader accepts,
///  bound to the dataset and the nonce it was made for.
/// Why:
///  The wrapper names what root found from that file and refuses a destroy without it,
///  so the text root writes must be the text that reader parses,
///  under the name that reader derives,
///  root-owned `0644` in a `0755` folder.
#[test]
fn a_forced_removal_files_the_scan_file_its_wrappers_reader_accepts() {
    let root: PathBuf = fixture("preflight-files-the-scan");
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc.as_path()).expect("the fixture proc root is made");
    let question: AQuestion = AQuestion::one();
    let scan_file: ScanFile = a_scan_folder(root.as_path());
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file,
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: Vec::new(),
            holds: TaskHolds::DoesNotHold,
            locked: false,
        }),
    };
    assert!(
        preflight
            .before_the_first_mount_call(&question.at())
            .is_none(),
        "a machine with no holder namespace refuses nothing"
    );
    let reader: ScanFile = a_scan_folder(root.as_path());
    let scan = reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the wrapper's own reader accepts what root wrote");
    assert!(scan.is_clear(), "the fixture holds no mount of the clone");
    let path: PathBuf = reader.folder().join(reader.entry_name(question.dataset));
    let facts: std::fs::Metadata = std::fs::metadata(path.as_path()).expect("the file is there");
    use std::os::unix::fs::MetadataExt;
    assert_eq!(
        facts.uid(),
        this_account(),
        "the file belongs to the writer"
    );
    assert_eq!(facts.mode() & 0o7777, 0o644, "the file carries 0644");
}

/// What:
///  A scan that fell short refuses nothing and the turn goes on,
///  and the file it files names the read it could not finish.
/// Why:
///  The owner's answer of 2026-12-01:
///  no unfinished read stops a two-force removal,
///  the removal ends the holders it saw and goes on,
///  and the report prints how many reads were unfinished.
///  A run that let a scan's own gap refuse would stop a removal the owner decided must not stop.
#[test]
fn a_scan_that_fell_short_refuses_nothing_and_is_reported() {
    let root: PathBuf = fixture("preflight-scan-fell-short");
    let proc: PathBuf = root.join("proc");
    // What: a namespace whose own mount table is no file at all, which is one unfinished read of the scan.
    // Why:  a thread whose namespace link has gone is a task that ended and is skipped without a word, and a
    //       namespace whose table this process cannot read is exactly the unfinished read the owner's answer
    //       reports and refuses nothing for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await fs.mkdir(`${proc}/5151/task/5151/ns`, { recursive: true });
    // await fs.symlink('mnt:[9]', `${proc}/5151/task/5151/ns/mnt`);
    // await fs.mkdir(`${proc}/5151/task/5151/mountinfo`);
    // ```
    let blind: PathBuf = proc.join("5151").join("task").join("5151");
    std::fs::create_dir_all(blind.join("ns").as_path()).expect("the fixture ns folder is made");
    std::os::unix::fs::symlink("mnt:[9]", blind.join("ns/mnt"))
        .expect("the namespace link is made");
    std::fs::create_dir_all(blind.join("mountinfo").as_path())
        .expect("the fixture table is a folder, which no reader reads");
    let question: AQuestion = AQuestion::one();
    let scan_file: ScanFile = a_scan_folder(root.as_path());
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file,
        inside: Some(&AStatedNamespaceTable {
            answer: Ok((mount_line(77, SLOT), Some(77))),
        }),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join("4242")],
            holds: TaskHolds::Holds(HowItHolds::WorkingDirectory),
            locked: false,
        }),
    };
    assert!(
        preflight
            .before_the_first_mount_call(&question.at())
            .is_none(),
        "a scan's own unfinished read refuses nothing"
    );
    let reader: ScanFile = a_scan_folder(root.as_path());
    let scan = reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the scan file stands after a scan that fell short");
    assert!(
        scan.incomplete_reads() > 0,
        "the file names the read the scan could not finish: {:?}",
        scan.incomplete
    );
    assert!(
        scan.holders.is_empty(),
        "the unfinished read alone names no holder"
    );

    // Keep the unreadable namespace and add a real holder to the same scan.
    assert_eq!(proc_with_one_holder(root.as_path()), proc);
    let second: AQuestion = AQuestion::one();
    let answer = preflight.before_the_first_mount_call(&second.at());
    assert!(
        matches!(&answer, Some(UnmountOutcome::Refused { step, .. }) if step == "holder-held"),
        "the visible mount stops the handler despite the incomplete scan: {answer:?}"
    );
    let both = reader
        .read_the_scan_file(second.dataset, &second.nonce)
        .expect("the scan file is updated when there is also a holder");
    assert!(both.incomplete_reads() > 0);
    assert!(
        both.holders
            .iter()
            .any(|holder| return holder.namespace == A_NAMESPACE)
    );
}

/// What:
///  A turn the preflight refused still filed the scan,
///  and the refusal names the design's word and prints its sentence.
/// Why:
///  The file is published where the scan ran and before the preflight,
///  so a person reads what root found beside the receipt that says the removal refused,
///  and the clone is still at its slot because nothing was bound or moved.
#[test]
fn a_turn_the_preflight_refused_still_files_the_scan() {
    let root: PathBuf = fixture("preflight-refuses-and-files");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    let question: AQuestion = AQuestion::one();
    let scan_file: ScanFile = a_scan_folder(root.as_path());
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file,
        inside: Some(&AStatedNamespaceTable {
            answer: Err(ARefusedNamespaceRead {
                at: String::from("/proc/4242/ns/mnt"),
                errno: Some(libc::EPERM),
                said: String::from("setns into the mount namespace answered errno 1"),
            }),
        }),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join("4242")],
            holds: TaskHolds::Holds(HowItHolds::WorkingDirectory),
            locked: false,
        }),
    };
    let refused: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("a namespace this build may not enter refuses the removal");
    let UnmountOutcome::Refused {
        step,
        said,
        ..
    } = refused
    else {
        panic!("a refused turn answers with its refusal: {refused:?}");
    };
    assert_eq!(
        step, "holder-blind",
        "the design's word for a read it cannot make"
    );
    for part in [
        "was asked to end the holders and could not",
        A_NAMESPACE,
        "Nothing was changed and nothing was ended",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
    let reader: ScanFile = a_scan_folder(root.as_path());
    reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the scan file stands after a refusal");
}

/// What:
///  A namespace whose tasks could not be weighed refuses with the design's third
///  sentence and the word for a holder the removal could not end.
/// Why:
///  The removal ends a process only where a read shows it holds the clone,
///  so a read the weighing cannot make stops it before anything is bound,
///  and a person reads the same sentence a holder the act could not end gives.
#[test]
fn a_namespace_whose_tasks_could_not_be_weighed_refuses() {
    let root: PathBuf = fixture("preflight-weighing-refuses");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    let question: AQuestion = AQuestion::one();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&AStatedNamespaceTable {
            answer: Ok((mount_line(77, SLOT), Some(77))),
        }),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join("4242")],
            holds: TaskHolds::Unreadable(String::from("a fixture's refusing read")),
            locked: false,
        }),
    };
    let refused: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("a task this read cannot weigh refuses the removal");
    let UnmountOutcome::Refused {
        step,
        said,
        ..
    } = refused
    else {
        panic!("a refused turn answers with its refusal: {refused:?}");
    };
    assert_eq!(step, "holder-unendable");
    for part in [
        "was asked to end the holders and could not",
        "a fixture's refusing read",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
}

/// What:
///  A locked namespace whose tasks the read proved none of refuses with the design's fourth sentence.
/// Why:
///  The kernel locked every mount such a namespace received,
///  so no unmount reaches the copy and its tasks are the one thing that frees it;
///  a namespace with none of them has no way out,
///  and the design refuses it here,
///  before any signal.
#[test]
fn a_locked_namespace_with_no_proved_task_refuses_with_the_fourth_sentence() {
    let root: PathBuf = fixture("preflight-locked-namespace");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    let question: AQuestion = AQuestion::one();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&AStatedNamespaceTable {
            answer: Ok((mount_line(77, SLOT), Some(77))),
        }),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: Vec::new(),
            holds: TaskHolds::DoesNotHold,
            locked: true,
        }),
    };
    let refused: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("a locked namespace with no task to end refuses the removal");
    let UnmountOutcome::Refused {
        step,
        said,
        ..
    } = refused
    else {
        panic!("a refused turn answers with its refusal: {refused:?}");
    };
    assert_eq!(
        step, "holder-locked",
        "the design's word for a locked holder"
    );
    for part in [
        "one of the holders has a user namespace of its own",
        A_NAMESPACE,
        "the endability read proved no task of it that this act may end",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
}

/// What:
///  An ordinary removal files the same scan file the wrapper's own reader
///  accepts and goes on when the scan named no holder.
/// Why:
///  The owner answered on 2026-12-07 that root reads every holder namespace at every removal,
///  so the file the removal's report reads,
///  `doctor` reads,
///  and the destroy that refuses a missing file asks for is filed for a removal carrying no force word too,
///  under the nonce that removal asked with.
#[test]
fn an_ordinary_removal_files_the_scan_and_goes_on() {
    let root: PathBuf = fixture("preflight-ordinary-files-the-scan");
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc.as_path()).expect("the fixture proc root is made");
    let question: AQuestion = AQuestion::ordinary();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: Vec::new(),
            holds: TaskHolds::DoesNotHold,
            locked: false,
        }),
    };
    assert!(
        preflight
            .before_the_first_mount_call(&question.at())
            .is_none(),
        "a machine with no holder namespace refuses an ordinary removal nothing"
    );
    let reader: ScanFile = a_scan_folder(root.as_path());
    let scan = reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the wrapper's own reader accepts what the turn wrote");
    assert!(
        scan.holders.is_empty(),
        "the fixture holds no mount of the clone in another namespace"
    );
    let path: PathBuf = reader.folder().join(reader.entry_name(question.dataset));
    let facts: std::fs::Metadata = std::fs::metadata(path.as_path()).expect("the file is there");
    use std::os::unix::fs::MetadataExt;
    assert_eq!(
        facts.uid(),
        this_account(),
        "the file belongs to the writer"
    );
    assert_eq!(facts.mode() & 0o7777, 0o644, "the file carries 0644");
}

/// What:
///  An ordinary removal goes on past a namespace whose copy follows the host's unmount.
/// Why:
///  A clone mounted under a shared parent carries `shared:` or `master:` in the follower namespace,
///  and the real-pool trial showed the host's unmount at the slot takes that copy away,
///  so the namespace is not a holder the removal must stop for.
#[test]
fn a_copy_that_follows_the_host_unmount_does_not_refuse_the_removal() {
    let root: PathBuf = fixture("preflight-following-copy");
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc.as_path()).expect("the fixture proc root is made");
    let table: String =
        format!("{PRIVATE_COPY} 30 0:32 / {SLOT} ro,nosuid,nodev shared:9 - zfs {SOURCE} ro\n");
    thread(
        proc.as_path(),
        HOLDER_PID,
        Some(A_NAMESPACE),
        Some(table.as_str()),
    );
    std::fs::write(proc.join(HOLDER_PID).join("stat"), stat_line("worker"))
        .expect("the fixture process record is written");
    let question: AQuestion = AQuestion::ordinary();
    let stated = AStatedNamespaceTable {
        answer: Ok((table, None)),
    };
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&stated),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join(HOLDER_PID)],
            holds: TaskHolds::DoesNotHold,
            locked: false,
        }),
    };
    assert!(
        preflight
            .before_the_first_mount_call(&question.at())
            .is_none(),
        "a copy that follows the host's unmount refuses nothing"
    );
    let reader: ScanFile = a_scan_folder(root.as_path());
    let filed = reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the filtered scan is readable");
    assert!(
        filed.holders.is_empty(),
        "the scan file published for the unmount names no following copy as a holder"
    );
}

/// What:
///  An ordinary removal stops before its first mount call at a holder the scan named,
///  with the word for a holder a removal that ends none meets and a sentence
///  that names every holder and both ways forward.
/// Why:
///  Ending a holder or taking its namespace's copy out happens only under two forces,
///  so an ordinary removal that met a holder would otherwise destroy a clone a namespace still keeps,
///  which is the state the owner's answer of 2026-12-07 stops before the first mount call.
#[test]
fn an_ordinary_removal_refuses_a_holder_the_scan_named() {
    let root: PathBuf = fixture("preflight-ordinary-refuses");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    let question: AQuestion = AQuestion::ordinary();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join("4242")],
            holds: TaskHolds::Holds(HowItHolds::WorkingDirectory),
            locked: false,
        }),
    };
    let refused: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("a holder the scan named refuses an ordinary removal");
    let UnmountOutcome::Refused {
        step,
        said,
        ..
    } = refused
    else {
        panic!("a refused turn answers with its refusal: {refused:?}");
    };
    assert_eq!(
        step, "holder-held",
        "the word for a holder a removal that ends none meets"
    );
    for part in [
        "stopped before it changed anything",
        A_NAMESPACE,
        SLOT,
        "mount 77",
        "4242",
        "fewer than two forces were given",
        "Nothing was changed and nothing was ended",
        "git worktree remove --force --force",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
    let reader: ScanFile = a_scan_folder(root.as_path());
    reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the scan file stands after an ordinary removal's refusal");
}

/// An idle process in another account can keep a mount without an open file,
/// a working directory in the clone or a task the user can signal.
/// A readable table and a successful plan must not let that mount through.
#[test]
fn two_forces_stop_at_a_private_copy_even_if_the_task_holds_no_path() {
    let root: PathBuf = fixture("preflight-idle-private-copy");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    let question: AQuestion = AQuestion::one();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&AStatedNamespaceTable {
            answer: Ok((mount_line(PRIVATE_COPY, SLOT), Some(PRIVATE_COPY))),
        }),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join(HOLDER_PID)],
            holds: TaskHolds::DoesNotHold,
            locked: false,
        }),
    };
    let answer: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("the idle holder still has its private mount");
    let UnmountOutcome::Refused {
        step,
        said,
        ..
    } = answer
    else {
        panic!("the clone must stay mounted at its slot: {answer:?}");
    };
    assert_eq!(step, "holder-held");
    for part in [A_NAMESPACE, SLOT, HOLDER_PID, "two forces", "still mounted"] {
        assert!(said.contains(part), "missing {part:?} in {said}");
    }
    assert!(!said.contains("fewer than two forces"), "{said}");
    let scan = a_scan_folder(root.as_path())
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("even the forced refusal identifies the holder for the client");
    assert!(
        scan.holders
            .iter()
            .any(|holder| return holder.namespace == A_NAMESPACE)
    );
}

/// What:
///  An ordinary removal goes on past Podman's idle pause process when it only holds a copy of the mount,
///  and the scan filed under its unmount request names no holder that did not stop it.
/// Why:
///  The pause process uses no file or folder of the clone,
///  so it cancels no removal without force;
///  the wrapper verifies the root scan before each delete,
///  so a mount-only holder the handler did not stop for must not be filed there,
///  and the fresh scan after the unmount owes the clone's destruction instead.
#[test]
fn an_ordinary_removal_goes_on_past_podmans_idle_pause_process_that_only_holds_a_copy() {
    let root: PathBuf = fixture("preflight-ordinary-podman-pause");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    mark_as_podmans_idle_pause(proc.as_path(), HOLDER_PID);
    let question: AQuestion = AQuestion::ordinary();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join(HOLDER_PID)],
            holds: TaskHolds::DoesNotHold,
            locked: true,
        }),
    };
    assert!(
        preflight
            .before_the_first_mount_call(&question.at())
            .is_none(),
        "a holder that only has a copy of the mount does not stop an ordinary removal"
    );
    let reader: ScanFile = a_scan_folder(root.as_path());
    let scan = reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the scan file stands for the wrapper's check before a delete");
    assert!(
        scan.holders.is_empty(),
        "the scan filed for the unmount names no holder that did not stop the removal"
    );
}

/// What:
///  A two-force removal refuses Podman's idle pause process without ending or signalling it.
/// Why:
///  No removal may signal that process,
///  and the same refusal names it and the command a person runs,
///  with the state a preflight leaves.
#[test]
fn a_two_force_removal_refuses_podmans_idle_pause_process_without_signalling_it() {
    let root: PathBuf = fixture("preflight-forced-podman-pause");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    mark_as_podmans_idle_pause(proc.as_path(), HOLDER_PID);
    let question: AQuestion = AQuestion::one();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&AStatedNamespaceTable {
            answer: Ok((mount_line(PRIVATE_COPY, SLOT), Some(PRIVATE_COPY))),
        }),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join(HOLDER_PID)],
            holds: TaskHolds::DoesNotHold,
            locked: true,
        }),
    };
    let refused: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("Podman's idle pause process refuses even a two-force removal");
    let UnmountOutcome::Refused {
        step,
        said,
        ..
    } = refused
    else {
        panic!("a refused turn answers with its refusal: {refused:?}");
    };
    assert_eq!(step, "holder-unendable");
    for part in [
        "Podman's idle pause process",
        "process 4242",
        A_NAMESPACE,
        "mount 77",
        "stops and signals no process",
        "podman system migrate",
        "Nothing was changed and nothing was ended",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
}

/// What:
///  A second process in the pause process's namespace or a container in its own namespace keeps the refusal the scan gave before.
/// Why:
///  A namespace with a running container or any process beside the idle one is never treated as Podman's idle holder alone,
///  so its refusal keeps the generic holder sentence with the two-force line and names no Podman command.
#[test]
fn a_container_or_another_process_keeps_the_holder_refusal_as_today() {
    let root: PathBuf = fixture("preflight-podman-pause-with-other-process");
    let proc: PathBuf = proc_with_one_holder(root.as_path());
    mark_as_podmans_idle_pause(proc.as_path(), HOLDER_PID);
    thread(
        proc.as_path(),
        "4343",
        Some(A_NAMESPACE),
        Some(mount_line(PRIVATE_COPY, SLOT).as_str()),
    );
    let question: AQuestion = AQuestion::ordinary();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join(HOLDER_PID), proc.join("4343")],
            holds: TaskHolds::Holds(HowItHolds::WorkingDirectory),
            locked: true,
        }),
    };
    let refused: UnmountOutcome = preflight
        .before_the_first_mount_call(&question.at())
        .expect("another process beside the idle one still refuses the removal");
    let UnmountOutcome::Refused {
        said,
        ..
    } = refused
    else {
        panic!("a refused turn answers with its refusal: {refused:?}");
    };
    for part in [
        "a mount namespace keeps a copy of the clone",
        "fewer than two forces were given",
        "git worktree remove --force --force",
    ] {
        assert!(said.contains(part), "the sentence says {part}: {said}");
    }
    for part in ["Podman's idle pause process", "podman system migrate"] {
        assert!(
            !said.contains(part),
            "another holder is not named as Podman's pause: {said}"
        );
    }

    let container_root: PathBuf = fixture("preflight-podman-pause-with-container");
    let container_proc: PathBuf = proc_with_one_holder(container_root.as_path());
    mark_as_podmans_idle_pause(container_proc.as_path(), HOLDER_PID);
    let container_namespace: &str = "mnt:[4026532002]";
    thread(
        container_proc.as_path(),
        "4343",
        Some(container_namespace),
        Some(mount_line(PRIVATE_COPY + 1, SLOT).as_str()),
    );
    let container_question: AQuestion = AQuestion::ordinary();
    let container_preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: container_proc.clone(),
        scan_file: a_scan_folder(container_root.as_path()),
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![container_proc.join(HOLDER_PID), container_proc.join("4343")],
            holds: TaskHolds::Holds(HowItHolds::WorkingDirectory),
            locked: true,
        }),
    };
    let container_refused: UnmountOutcome = container_preflight
        .before_the_first_mount_call(&container_question.at())
        .expect("a running container's namespace still refuses the removal");
    let UnmountOutcome::Refused {
        said: container_said,
        ..
    } = container_refused
    else {
        panic!("a refused turn answers with its refusal: {container_refused:?}");
    };
    for part in [
        container_namespace,
        "4343",
        "fewer than two forces were given",
        "git worktree remove --force --force",
    ] {
        assert!(
            container_said.contains(part),
            "the sentence says {part}: {container_said}"
        );
    }
    for part in ["Podman's idle pause process", "podman system migrate"] {
        assert!(
            !container_said.contains(part),
            "a container is not named as Podman's pause: {container_said}"
        );
    }
}

/// What:
///  A busy unmount files a fresh scan naming a process of the handler's own namespace
///  whose working directory is under the clone.
/// Why:
///  The preflight scan looks only at other mount namespaces,
///  so a holder standing in the clone in the handler's own namespace was named by nobody;
///  the busy unmount files this scan for the wrapper's rollback report.
#[test]
fn a_busy_unmount_files_own_namespace_path_holders() {
    let root: PathBuf = fixture("preflight-busy-unmount-own-holder");
    let proc: PathBuf = root.join("proc");
    let namespace: String = std::fs::read_link("/proc/self/ns/mnt")
        .expect("this process's mount namespace link reads")
        .to_string_lossy()
        .into_owned();
    let thread_folder: PathBuf = proc.join(HOLDER_PID).join("task").join(HOLDER_PID);
    std::fs::create_dir_all(thread_folder.join("ns").as_path())
        .expect("the fixture namespace folder is made");
    std::os::unix::fs::symlink(namespace.as_str(), thread_folder.join("ns/mnt"))
        .expect("the fixture namespace link is made");
    std::os::unix::fs::symlink("/", thread_folder.join("root"))
        .expect("the fixture root link is made");
    std::fs::write(
        thread_folder.join("mountinfo"),
        mount_line(41, SLOT).as_str(),
    )
    .expect("the fixture mount table is written");
    let process: PathBuf = proc.join(HOLDER_PID);
    std::fs::create_dir_all(process.join("fd").as_path())
        .expect("the fixture descriptors folder is made");
    std::os::unix::fs::symlink(SLOT, process.join("cwd"))
        .expect("the fixture working directory link is made");
    std::os::unix::fs::symlink("/", process.join("root"))
        .expect("the fixture process root link is made");
    std::fs::write(process.join("maps"), "").expect("the fixture mappings are written");
    let question: AQuestion = AQuestion::ordinary();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&TheChildThatEntersAHolderNamespace),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: Vec::new(),
            holds: TaskHolds::DoesNotHold,
            locked: false,
        }),
    };
    assert!(
        preflight
            .before_the_first_mount_call(&question.at())
            .is_none(),
        "an ordinary removal still leaves its busy unmount to the kernel"
    );
    preflight.after_a_busy_unmount(&question.at());
    let reader: ScanFile = a_scan_folder(root.as_path());
    let scan = reader
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the busy unmount's scan file reads back");
    assert_eq!(scan.own_mounts.len(), 1, "the clone's own mount is named");
    assert_eq!(scan.holders.len(), 1, "one holder of the own namespace");
    let holder = &scan.holders[0];
    assert_eq!(holder.namespace, namespace);
    assert_eq!(
        holder.task,
        proc.join(HOLDER_PID).join("task").join(HOLDER_PID)
    );
    assert_eq!(holder.mounts[0].mount_point, PathBuf::from(SLOT));
    assert_eq!(holder.mounts[0].mount_id, MOUNT_ID);
}

/// Each holder namespace's table as its own representative thread states it.
struct TheTableOfEachHoldersThread;

impl TheReadsInsideAHolderNamespace for TheTableOfEachHoldersThread {
    fn the_table_in(
        &self,
        holder: &NamespaceHolder,
        _slot: &Path,
    ) -> Result<(String, Option<u32>), ARefusedNamespaceRead> {
        let table: String = std::fs::read_to_string(holder.task.join("mountinfo"))
            .expect("the fixture thread's table reads");
        return Ok((table, None));
    }
}

/// One fixture process of one namespace whose thread answers `table`
/// and whose one open descriptor names `open`.
fn process_with_an_open_folder(
    proc: &Path,
    pid: &str,
    namespace: &str,
    table: &str,
    open: &str,
) {
    thread(proc, pid, Some(namespace), Some(table));
    let process: PathBuf = proc.join(pid);
    std::fs::create_dir_all(process.join("ns")).expect("the fixture ns folder is made");
    std::fs::create_dir_all(process.join("fd")).expect("the fixture descriptors are made");
    std::os::unix::fs::symlink(namespace, process.join("ns/mnt"))
        .expect("the namespace link is made");
    for link in ["cwd", "root", "exe"] {
        std::os::unix::fs::symlink("/", process.join(link)).expect("the fixture link is made");
    }
    std::os::unix::fs::symlink("/", proc.join(pid).join("task").join(pid).join("cwd"))
        .expect("the fixture thread's folder is made");
    std::os::unix::fs::symlink(open, process.join("fd/3")).expect("the descriptor is made");
    std::fs::write(process.join("maps"), "").expect("the fixture mappings are written");
    std::fs::write(process.join("stat"), stat_line("worker"))
        .expect("the fixture process record is written");
}

/// What:
///  A refusal before the first mount call files,
///  beside each namespace,
///  the process that stands in the clone.
/// Why:
///  The task the scan read a namespace through is its representative and often not the user,
///  and root reads what the removal's own command may not (issue 7256).
///  A user behind a copy that follows the host is filed too,
///  and an idle follower is not.
#[test]
fn a_refusal_before_the_first_mount_call_files_the_processes_that_use_the_clone() {
    let root: PathBuf = fixture("preflight-files-the-users");
    let proc: PathBuf = root.join("proc");
    std::fs::create_dir_all(proc.as_path()).expect("the fixture proc root is made");
    let private: String = mount_line(PRIVATE_COPY, SLOT);
    let follows: String =
        format!("{PRIVATE_COPY} 30 0:32 / {SLOT} ro,nosuid,nodev shared:9 - zfs {SOURCE} ro\n");
    let inside_the_clone: String = format!("{SLOT}/folder");
    // The representative of the private namespace holds nothing open, and another process of it does.
    process_with_an_open_folder(&proc, HOLDER_PID, A_NAMESPACE, &private, "/");
    process_with_an_open_folder(&proc, "4300", A_NAMESPACE, &private, &inside_the_clone);
    process_with_an_open_folder(
        &proc,
        "5000",
        "mnt:[4026532002]",
        &follows,
        &inside_the_clone,
    );
    process_with_an_open_folder(&proc, "6000", "mnt:[4026532003]", &follows, "/");
    let question: AQuestion = AQuestion::ordinary();
    let preflight = ThePreflightTheUnmountTurnMakes {
        proc_root: proc.clone(),
        scan_file: a_scan_folder(root.as_path()),
        inside: Some(&TheTableOfEachHoldersThread),
        namespaces: Some(&AStatedHolderNamespace {
            tasks: vec![proc.join("4300")],
            holds: TaskHolds::Holds(HowItHolds::OpenFile),
            locked: false,
        }),
    };
    preflight
        .before_the_first_mount_call(&question.at())
        .expect("the private copy's user refuses the removal");
    let filed = a_scan_folder(root.as_path())
        .read_the_scan_file(question.dataset, &question.nonce)
        .expect("the refusal's scan file reads back");
    let tasks: Vec<PathBuf> = filed
        .holders
        .iter()
        .map(|holder| return holder.task.clone())
        .collect();
    for user in ["4300", "5000"] {
        assert!(
            tasks.contains(&proc.join(user).join("task").join(user)),
            "process {user} is filed: {tasks:?}"
        );
    }
    assert!(
        !filed
            .holders
            .iter()
            .any(|holder| return holder.namespace == "mnt:[4026532003]"),
        "an idle follower is not filed: {tasks:?}"
    );
}
