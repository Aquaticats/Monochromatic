//! Controls of the claim on one address's takeover:
//! one process holds it and another is told so,
//! a claim file whose holder is gone blocks nobody and is taken over,
//! the file exists only while a takeover does,
//! and the claim is never taken by waiting.

use super::*;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest a control here waits for the claim to answer.
/// Why a named window:
///  a claim is taken without waiting,
/// so an answer that waited for its holder would never come,
/// and this window is what keeps such a wait from holding the whole suite rather than failing one control.
const ANSWERED_AT_ONCE: Duration = Duration::from_secs(2);

/// What:
///  A folder of this control's own,
///  under a place short enough for a socket address.
/// Why:
///  A socket address holds 107 bytes of path,
///  so a fixture that stood under the build directory could not name an address at all,
///  and the folder is the test thread's own so its files go when the control ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = aFolderOfThisThreadsOwn('claim-held'); // ~/temp/agent/claim-held3f9a1c
/// ```
fn folder(name: &str) -> PathBuf {
    // What: The thread's own runtime directory, named for this control and handed to the thread's cleanup.
    // Why:  Every control here takes one, so two controls never share a folder and none is left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return runtimeDirectoryParent(name, Infinity);
    // ```
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent(name, usize::MAX);
}

/// What:
///  The address whose takeover is claimed here,
///  in a folder of this test's own.
/// Why:
///  The claim is taken on a file beside one address's file,
///  so every control names the address it is about and never a path shared with another control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const address = root + '/3f9a.sock';
/// ```
fn an_address(root: &Path) -> PathBuf {
    // What: The address's file in this control's folder, under a name no other control uses.
    // Why:  The claim's file name is built from this one, so a name of the control's own keeps two controls'
    //       claim files apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joinPath(root, '3f9a.sock');
    // ```
    return root.join("3f9a.sock");
}

/// What:
///  One process holds the claim on an address and a second is told that another process has it,
///  and the claim is free again once the holder is done,
///  with no claim file left behind.
/// Why:
///   Two servers that both probe the same stale socket both unlink and bind unless the takeover is one process's at a time,
///  and the second unlink removes the first's live socket (the review of `76a08c9fac`,
///  finding 3).
///  A claim file that stayed was a file the wrapper left in a runtime directory it served for good (the review of `55f236a0a8`,
///  finding 3):
///  the claim's own holder removes it as its takeover ends.
#[test]
fn one_process_holds_the_claim_and_a_second_is_told_another_process_has_it() {
    let root: PathBuf = folder("claim-held");
    let address: PathBuf = an_address(root.as_path());
    // What: The claim this control holds, or a panic saying nothing else held it.
    // Why:  A second value of this type is what proves one process is told another has the claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = claim(address); if (first.kind !== 'held') throw new Error('nothing held this claim');
    // ```
    let first: AddressTakeoverClaim = match claim(address.as_path()).expect("the claim is made") {
        Claim::Held(held) => held,
        Claim::AnotherProcessTakesOver => {
            panic!("nothing held this claim, so the first process takes it")
        }
    };
    assert_eq!(
        path(address.as_path()),
        root.join("3f9a.sock.taking-over"),
        "the file is named for the address it claims"
    );
    assert!(
        path(address.as_path()).exists(),
        "the claim is on a file beside the address while it is held"
    );
    assert!(
        matches!(
            claim(address.as_path()).expect("the claim is asked for"),
            Claim::AnotherProcessTakesOver
        ),
        "the second process is told the claim is another's"
    );
    // What: Let the first claim go, which removes its file and gives the kernel's claim back.
    // Why:  A claim is free once its holder is done, and the file goes with it.
    drop(first);
    assert!(
        !path(address.as_path()).exists(),
        "the claim file goes with the takeover that made it: {}",
        path(address.as_path()).display()
    );
    assert!(
        matches!(
            claim(address.as_path()).expect("the claim is asked for again"),
            Claim::Held(_)
        ),
        "and the claim is free once its holder is done"
    );
}

/// What:
///  A claim file whose holder is gone blocks nothing and is taken over,
///  and the takeover that took it over removes it.
/// Why:
///   A service killed inside its takeover leaves the file;
///  a claim that had to be reasoned about (a text,
///  an owner,
///  a birth identity) would be one more thing to get wrong,
///  and the kernel's own claim has no stale state at all.
#[test]
fn a_claim_file_whose_holder_is_gone_blocks_nothing_and_is_taken_over() {
    let root: PathBuf = folder("claim-stale");
    let address: PathBuf = an_address(root.as_path());
    // What: A claim file a killed taker left, written empty because nothing is ever read from a claim.
    // Why:  The file exists and no process holds its lock, which is the state a kill at any instruction leaves.
    std::fs::write(path(address.as_path()), b"").expect("a claim file a killed holder left");
    // What: The claim this takeover took over, or a panic saying the file blocked it.
    // Why:  A file nobody holds is not a claim, and the takeover must go through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = claim(address); if (taken.kind !== 'held') throw new Error('a file nobody holds is no claim');
    // ```
    let Claim::Held(taken) = claim(address.as_path()).expect("the claim is made") else {
        panic!("a file nobody holds is no claim");
    };
    // What: Let the takeover's claim go, which is what removes the file it took over.
    // Why:  The file a killed taker left must not outlive the takeover that took it.
    drop(taken);
    assert!(
        !path(address.as_path()).exists(),
        "the takeover that took the file over removes it"
    );
}

/// What:
///  A claim file that is another claim's is never removed by this one.
/// Why:
///   Two claims on one address is the defect the file exists for;
///  a path that names another file is another claim's,
///  and this one removes nothing.
#[test]
fn a_claim_file_that_became_another_claims_is_not_removed() {
    let root: PathBuf = folder("claim-another");
    let address: PathBuf = an_address(root.as_path());
    // The claim this control holds, which another claim's file then stands beside.
    let Claim::Held(taken) = claim(address.as_path()).expect("the claim is made") else {
        panic!("nothing held this claim")
    };
    // What: The path this claim's file is held at.
    // Why:  The control takes this claim's file away and puts another command's file there.
    let theirs: PathBuf = path(address.as_path());
    // What: Take this claim's file away while the claim is still held, as a command that unlinked it by its inode
    //       would.
    // Why:  The claim's own value can no longer remove a file at this path, and that is the state a second command
    //       creates its own claim file in.
    std::fs::remove_file(theirs.as_path()).expect("this claim's file goes");
    // What: Another command's claim file, at the same path.
    // Why:  This claim is not that file's, so it must leave it where it is.
    std::fs::write(theirs.as_path(), b"").expect("another command's claim file");
    // Let this claim end, which must leave the other command's file alone.
    drop(taken);
    assert!(
        theirs.exists(),
        "the other claim's file is left where it is"
    );
}

/// What:
///  A claim is asked for and never waited for:
///  a process that finds it held answers at once.
/// Why:
///   A command may not wait on a lock.
///  The holder is taking the address over in three system calls,
///  and this process's caller has its own wait for the service's greeting.
#[test]
fn a_claim_that_is_held_is_answered_at_once() {
    let root: PathBuf = folder("claim-no-wait");
    let address: PathBuf = an_address(root.as_path());
    // The claim this control holds for the whole of its own body.
    let _held: AddressTakeoverClaim = match claim(address.as_path()).expect("the claim is made") {
        Claim::Held(held) => held,
        Claim::AnotherProcessTakesOver => panic!("nothing held this claim"),
    };
    // The instant the second claim is asked for, which is what the window below is measured from.
    let began: Instant = Instant::now();
    // The answer a second claim gets while the first is held.
    let second: Claim = claim(address.as_path()).expect("the claim is asked for");
    // How long the second claim took to answer.
    let took: Duration = began.elapsed();
    assert!(
        matches!(second, Claim::AnotherProcessTakesOver),
        "another process's claim is an answer"
    );
    assert!(
        took < ANSWERED_AT_ONCE,
        "it is answered without waiting: {took:?}"
    );
}

/// What:
///  A claim of an address whose folder is not there is an error,
///  and never a claim taken on something else.
/// Why:
///   The caller then leaves the address as it is:
///  a takeover that could not be claimed is no takeover.
#[test]
fn a_claim_in_a_folder_that_is_not_there_is_an_error() {
    let root: PathBuf = folder("claim-missing");
    // What: An address one folder below this control's own, which nothing made.
    // Why:  A claim file that cannot be made is the state a service's start meets when its runtime directory went.
    let address: PathBuf = root.join("not-there").join("3f9a.sock");
    assert!(
        claim(address.as_path()).is_err(),
        "no claim file can be made beside an address whose folder is not there"
    );
}

/// What:
///  A claim is of the file the path names once the lock is held:
///  a command that opened a file another command then unlinked,
///  and locked it after that command's claim ended,
///  is told another process has the claim,
///  never that it holds one on a file no path names.
/// Why:
///   The lock says which file a process holds and never that the file is the address's claim:
///  the holder that ends unlinks the file by its inode,
///  and the next command creates another at the path.
///  Two claims on one address,
///  one of them on a dead file,
///  is the defect the claim exists for (the review of `77f5d525e3`,
///  finding 2).
#[test]
fn a_claim_is_of_the_file_the_path_names_when_the_lock_is_held() {
    let root: PathBuf = folder("claim-opened-before-the-unlink");
    let address: PathBuf = an_address(root.as_path());
    // The path this control's first claim file is held at.
    let claim_path: PathBuf = path(address.as_path());
    // What: The taker that was there first, which holds the file the second taker opens.
    // Why:  The second taker must open a file that this claim then unlinks, which is the stretch the control holds
    //       open.
    let Claim::Held(first) = claim(address.as_path()).expect("the claim is made") else {
        panic!("nothing held this claim")
    };
    // What: A channel the second taker tells this control the file is open through, and one this control holds it
    //       at until it has taken the path away.
    // Why:  The seam exists to hold that stretch open, so the second taker must not lock before this control acted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [itOpened, opened] = channel(); const [letGo, waitHere] = channel();
    // ```
    let (told, heard) = std::sync::mpsc::channel::<()>();
    let (let_go, wait_here) = std::sync::mpsc::channel::<()>();
    // The address the second taker is handed, which it owns because the thread outlives this scope.
    let second_address: PathBuf = address.clone();
    // What: The second taker, a thread whose whole body is one seam call.
    // Why:  The second claim must happen beside this control's own claim on another thread, and the control's own
    //       thread cannot wait inside the seam it is releasing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = startThread(() => claimSeamed(address, () => { itOpened.send(); waitHere.recv(); }));
    // ```
    let second = std::thread::spawn(move || {
        return claim_seamed(second_address.as_path(), &mut move || {
            // Tell this control the file is open, before the lock is taken.
            let _told = told.send(());
            // Wait until this control has taken the path away and made its own claim file there.
            let _released = wait_here.recv();
        });
    });
    // Wait for the second taker to open the file.
    heard.recv().expect("the second taker opened the file");
    // What: End the first claim, which unlinks its file by its inode.
    // Why:  The file the second taker opened stops being the address's claim here, which is the state the control is
    //       about.
    drop(first);
    assert!(
        !claim_path.exists(),
        "the first taker's file goes with its claim"
    );
    // What: A third taker's claim, made at the path now that the first taker's file is gone.
    // Why:  That file is what the second taker must not hold a claim on, and must not remove.
    let Claim::Held(third) = claim(address.as_path()).expect("the claim is made") else {
        panic!("nothing held this claim")
    };
    // Let the second taker take its lock.
    let _let_go = let_go.send(());
    // What: The answer the second taker gave, once its thread ended.
    // Why:  Its answer is what the control is about, and its thread cannot outlive the control's own release.
    let second_claim: Claim = second
        .join()
        .expect("the second taker ends")
        .expect("the second taker answers");
    // Whether the second taker believes it holds a claim.
    let second_holds: bool = matches!(second_claim, Claim::Held(_));
    assert!(
        !second_holds,
        "the second taker holds no claim on a file the path no longer names"
    );
    assert!(
        claim_path.exists(),
        "and it removed nothing of the third taker's file: {}",
        claim_path.display()
    );
    // Let the third taker's claim go, as every claim does.
    drop(third);
    assert!(
        !claim_path.exists(),
        "the third taker's file goes when its claim ends"
    );
}

/// What:
///  A claim whose recorded birth time differs does not remove the file at its path,
///  though device and inode agree.
/// Why:
///  A file that took the claim file's path after it went can hold the same inode number;
///  the birth time is what tells them apart where the filesystem reports one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(claimPath, ''); const claim = { file, path: claimPath, identity: { ...identityOf(file), birth: [1, 0] } }; drop(claim); expect(exists(claimPath)).toBe(true);
/// ```
#[test]
fn a_claim_whose_recorded_birth_time_differs_removes_nothing() {
    let root: PathBuf = folder("claim-birth-differs");
    let address: PathBuf = an_address(root.as_path());
    let claim_path: PathBuf = path(address.as_path());
    std::fs::write(claim_path.as_path(), b"").expect("a claim file");
    let file: std::fs::File =
        std::fs::File::open(claim_path.as_path()).expect("the claim file opens");
    let mut recorded = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(&file)
        .expect("the claim file's identity");
    recorded.birth = Some(match recorded.birth {
        Some((seconds, nanos)) => (seconds + 1, nanos),
        None => (1, 0),
    });
    let claim = AddressTakeoverClaim {
        file,
        path: claim_path.clone(),
        identity: recorded,
    };
    drop(claim);
    assert!(
        claim_path.exists(),
        "a file whose birth time is not the recorded one is left where it is"
    );
}

/// What:
///  A claim on a file the path still names is held,
///  so the check only refuses a file that went.
/// Why:
///   The ordinary takeover is two opens of one file (a killed taker's,
///  which nobody holds),
///  and it must still be claimed.
#[test]
fn a_claim_on_a_file_that_did_not_go_is_held() {
    let root: PathBuf = folder("claim-file-that-stayed");
    let address: PathBuf = an_address(root.as_path());
    // A claim file a killed taker left, which this takeover opens rather than creates.
    std::fs::write(path(address.as_path()), b"").expect("a claim file a killed taker left");
    // The claim this takeover takes on that file.
    let Claim::Held(taken) = claim(address.as_path()).expect("the claim is made") else {
        panic!("a file nobody holds is a claim")
    };
    // Let the claim go, which removes the file it took over.
    drop(taken);
    assert!(
        !path(address.as_path()).exists(),
        "and the takeover that took it over removes it"
    );
}
