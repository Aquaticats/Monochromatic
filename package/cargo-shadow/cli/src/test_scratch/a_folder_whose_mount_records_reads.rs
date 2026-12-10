//! What:
//! Whether the mount a fixture folder sits on records that one of its files was read,
//! and the re-execution that puts that folder on a tmpfs where the host's own mount records none.
//! Why:
//! The age rule removes a build unit once nothing read it for the bar,
//! and it reads that from the access times the mount keeps:
//! under `noatime` no read is recorded at all,
//! so the rule judges nothing there and a control of its branches would pass without reaching one.
//! The tests make their fixtures in `test-scratch` beside the test executable (`src/test_scratch.rs`),
//! which is on this machine's home dataset,
//! and this machine's home dataset is mounted `noatime`:
//! `findmnt --target "$HOME" --output FSTYPE,OPTIONS` answers `zfs rw,noatime,xattr,posixacl,casesensitive`
//! (measured 2026-12-10,
//! issue 6738).
//! A tmpfs records the read of a file,
//! so this file asks the folder whether its mount already records them,
//! and only where it does not starts the same test binary again for the same test
//! inside a user and mount namespace of its own,
//! with a tmpfs mounted at that folder
//! (`in_a_private_mount_namespace.rs` owns that re-execution).
//! That mount lives only inside the namespace:
//! no other namespace sees it,
//! nothing on the host is mounted,
//! and the fixture stays the run's own rather than `/tmp` or `/dev/shm`,
//! whose backing device and quota this suite does not choose.
//! Gotcha:
//! Where this host lets no unprivileged user namespace,
//! the control panics with this package's own line for a test that did not run
//! (`cargo-shadow tests: not run [<name>]: ...`,
//! which the `test` task reads),
//! so no run counts it as one that passed.

/// What:
/// `this_process_is_the_inner_half` and `start_the_same_test_inside_a_namespace` are the re-execution this file needs
/// and the questions around it,
/// which `in_a_private_mount_namespace.rs` owns.
/// Why:
/// The control of a name this file system refuses needs the same re-execution,
/// so it stands in one file and each control differs only in what it mounts and why.
use super::in_a_private_mount_namespace::{
    start_the_same_test_inside_a_namespace,
    this_process_is_the_inner_half,
};
/// What:
/// `CStr` is borrowed C text:
/// bytes that end with one zero byte,
/// which the kernel reads.
/// The siblings a reader might expect are `CString` (the owned one) and `&str` (text with no trailing zero).
/// Why:
/// The mount takes its options as this type,
/// and this file gives it none.
use std::ffi::CStr;
/// What:
/// `Path` is a borrowed file-system path.
/// The sibling a reader might expect is `PathBuf`,
/// which owns the text behind a path.
/// Why:
/// The fixture folder is lent to this file and never kept past the call,
/// so borrowing it is enough.
use std::path::Path;

/// What:
/// `ReadRecording` says whether a mount records that a file was read,
/// and its two variants are `Recorded` and `NotRecorded`.
/// Why:
/// This file answers the same question the age rule asks,
/// with the same reading of the mount table,
/// so its answer cannot disagree with the rule's.
use crate::lean_age_record::ReadRecording;

/// What:
/// The variable the outer half sets for the child it starts,
/// so the re-executed test knows which half of itself it is.
/// Why:
/// One name serves this fixture,
/// and the child is started with `--exact` for exactly one test,
/// so no other test of the same binary ever reads it;
/// the kernel's own user-id mapping is asked too before anything is mounted.
const INSIDE_VARIABLE: &str = "CARGO_SHADOW_FIXTURE_FOLDER_RECORDING_READS";

/// What:
/// The phrase this file gives the re-execution as the reason a namespace is needed,
/// which its failure lines carry.
/// Why:
/// The reason is the host's mount recording no access time,
/// and the reader of a log needs to know what the mount was for.
const WHY: &str = "a tmpfs at the fixture's build folder, because the mount there records no access time (`noatime`) and the age rule would judge nothing";

/// What:
/// `fn mount_a_tmpfs(folder: &Path)` mounts one tmpfs at `folder`,
/// with the options the kernel gives a tmpfs nobody sized.
/// Why:
/// It is called only inside the namespace a control was re-executed in,
/// where this process may mount,
/// and the mount lives in that namespace alone;
/// a tmpfs records the read of a file,
/// which is the one property the fixture needs of it.
/// Gotcha:
/// `None::<&CStr>` is the mount's options argument:
/// the kernel reads that argument as C text,
/// and this mount asks for the default options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountATmpfs(folder: string): void; // throws when the mount is refused
/// ```
fn mount_a_tmpfs(folder: &Path) {
    // What: `rustix::mount::mount` is the kernel's `mount`: the file-system type, the folder it goes on, the same type
    //  again, its flags, and its options.
    // Why: it is the safe wrapper this crate already depends on, so no raw pointer is written here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted = mount('tmpfs', folder, 'tmpfs', [], null);
    // ```
    let mounted: Result<(), rustix::io::Errno> = rustix::mount::mount(
        "tmpfs",
        folder,
        "tmpfs",
        rustix::mount::MountFlags::empty(),
        None::<&CStr>,
    );
    // What: `assert!` stops the run unless its condition holds, and `mounted.is_ok()` is that condition.
    // Why: a tmpfs this host refused would leave the folder on the mount that records nothing, and the control would fail
    //  later for a reason that reads as a defect of the age rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mounted.ok) throw new Error(`a tmpfs is mounted at ${folder}: ${mounted.error}`);
    // ```
    assert!(
        mounted.is_ok(),
        "a tmpfs is mounted at the fixture folder {}: {:?}",
        folder.display(),
        mounted.err()
    );
}

/// What:
/// `pub(crate) fn in_a_folder_whose_mount_records_reads(folder: &Path) -> bool` says whether the caller may go on to read
/// `folder` as a folder on a mount that records reads,
/// starting the same test inside a namespace of its own and mounting a tmpfs at `folder` when it may not.
/// `false` means this run is the outer half and the inner one has already run and passed.
/// Why:
/// `false` is returned only once the inner half passed,
/// because a control that passed without running would claim coverage it does not have;
/// a host with no unprivileged user namespace panics here with this package's line for a test that did not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inAFolderWhoseMountRecordsReads(folder: string): boolean;
/// ```
pub(crate) fn in_a_folder_whose_mount_records_reads(folder: &Path) -> bool {
    // What: this process is the half the outer one started, inside a namespace of its own.
    // Why: only there may a tmpfs be mounted, and only there does this file mount one.
    if this_process_is_the_inner_half(INSIDE_VARIABLE) {
        mount_a_tmpfs(folder);
        // What: `recording_of` is the same reading of `/proc/self/mountinfo` the age rule makes, and `.expect` panics with
        //  its message when no mount holds the folder at all.
        // Why: the mount this file just made has to be the mount the rule reads, which is what the two assertions below say.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [mount, recording] = recordingOf(folder) ?? crash('a mount holds the fixture folder');
        // ```
        let (mount, recording) = crate::lean_age_record::recording_of(folder)
            .expect("a mount holds the folder the tmpfs was mounted at");
        // What: `assert_eq!` stops the run unless both values are equal, and names them when they are not.
        // Why: a mount the kernel placed somewhere else would leave the fixture's files on the host's own mount.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertEqual(mount, folder, 'the tmpfs is the mount the fixture folder sits on');
        // ```
        assert_eq!(
            mount.as_path(),
            folder,
            "the tmpfs mounted at the fixture folder is not the mount that holds it"
        );
        // What: the second `assert_eq!` is the claim this whole file exists for: the mount records the read of a file.
        // Why: under a mount that records none the age rule judges nothing, and the control that called this file would
        //  prove nothing about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // assertEqual(recording, 'recorded', 'the tmpfs records the read of a file');
        // ```
        assert_eq!(
            recording,
            ReadRecording::Recorded,
            "the tmpfs mounted at the fixture folder records no read, so the age rule would judge nothing here"
        );
        // What: `eprintln!` writes one line to this process's standard error.
        // Why: the evidence that the control ran on a mount this file made is the mount's own path, which a passing run
        //  hides unless the harness is asked for it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`the fixture folder ${folder} sits on a tmpfs this test mounted, which records reads, and no other namespace sees it`);
        // ```
        eprintln!(
            "the fixture folder {} sits on a tmpfs this test mounted at it, which records reads, and no other namespace sees it",
            folder.display()
        );
        // What: `true` is the answer "read the fixture here".
        // Why: inside the namespace the folder records reads now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
    // What: `recording_of` is asked of this process's own mounts, and its answer is an `Option` of the mount and the
    //  recording.
    // Why: a folder whose mount records reads needs no namespace at all, so most hosts pay nothing for this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = recordingOf(folder);
    // ```
    let found: Option<(std::path::PathBuf, ReadRecording)> =
        crate::lean_age_record::recording_of(folder);
    // What: `if let Some((_mount, ReadRecording::Recorded)) = found` destructures the present variant and tests whether its
    //  recording is `Recorded`, running the block only then.
    // Why: a folder whose mount already records reads needs no namespace, so most hosts pay nothing for this file.
    if let Some((_mount, ReadRecording::Recorded)) = found {
        return true;
    }
    start_the_same_test_inside_a_namespace(INSIDE_VARIABLE, WHY);
    // What: `false` is the answer "the inner half ran this control".
    // Why: this half must not read the fixture too, or the control would run twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}
