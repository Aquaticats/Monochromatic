//! Controls of the text a wait and a failure give the address of a service:
//! a path a person can look at,
//! an abstract name that is said to be a name,
//! the descriptor the service manager passed in,
//! and the one taker of a stale address whose claim the others leave alone.

use super::super::service_server_socket_address::{
    Bind,
    address_text,
};
use super::super::service_server_socket_who_listens::{
    AddressHolder,
    address_holder,
    listener_state,
    listener_state_of,
};
use super::*;
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead;
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

/// The longest this control waits for anything of its own.
/// Why a named window:
///  the control's own wait is for a state its first taker reaches in a few instructions,
/// and this window is what keeps a taker that never reaches it from holding the suite.
const PATIENCE: Duration = Duration::from_secs(60);

/// What:
///  Every kind of address is named in words a person can act on,
/// and an address that is no path never claims to be one.
/// Why:
///   The notice and the failure that end a wait name the address,
/// which is the one fact that tells two worktrees' services apart;
/// an abstract name has no file to look at,
/// so naming it as a path would send the person to a file that does not exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(addressText({ path: '/run/user/1000/x.sock' })).toBe('/run/user/1000/x.sock');
/// ```
#[test]
fn every_kind_of_address_is_named_in_words_a_person_can_act_on() {
    let socket: PathBuf = PathBuf::from(
        "/run/user/1000/monochromatic-git-policy-cli/0123456789abcdef0123456789abcdef.sock",
    );
    assert_eq!(
        address_text(&Bind::Path(socket.clone())),
        socket.display().to_string(),
        "a path is the path"
    );
    let name: String = String::from("monochromatic-git-policy-cli-0123");
    assert_eq!(
        address_text(&Bind::Abstract(name.clone())),
        format!("the name {name}"),
        "an abstract name is said to be a name and never a path"
    );
    assert_eq!(
        address_text(&Bind::Inherited),
        String::from("the one this service was started with"),
        "the descriptor the service manager passed in names no address of its own"
    );
}

/// What:
///  One of two servers that meet the same stale socket takes the address over,
///  and the other leaves that address alone.
/// Why:
///  The review of `76a08c9fac` reproduced two live services for one worktree:
///  the takeover was probe,
///  unlink,
///  bind,
///  and two servers that both probed the same stale socket both unlinked and bound,
///  the second unlink removing the first's live socket.
///  The hold point here is inside the takeover,
///  between the claim and the unlink,
///  which is the window a tracer was needed to hold open before;
///  nothing about it is timing.
#[test]
fn one_taker_of_a_stale_address_wins_and_the_other_leaves_the_winner_alone() {
    // What: A folder of this control's own, short enough for a socket address.
    // Why:  A socket address holds 107 bytes of path, so a fixture under the build directory could not name one.
    let root: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent(
        "bind-one-winner",
        usize::MAX,
    );
    // The address the two takers meet at.
    let path: PathBuf = root.join("3f9a.sock");
    // What: A socket a killed service left, bound once and given up.
    // Why:  A refused socket file is the state a service killed at any instruction leaves behind.
    drop(UnixListener::bind(path.as_path()).expect("a socket a service left"));

    // What: A channel the first taker tells this control it stands inside the takeover through, and one the
    //       control releases it on.
    // Why:  The second taker must run its whole takeover while the first holds the claim, and a channel is what
    //       lets the control wait for that state, bounded, rather than for a guess about timing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [told, heard] = channel(); const [letGo, waitHere] = channel();
    // ```
    let (told, heard) = std::sync::mpsc::channel::<()>();
    let (let_go, wait_here) = std::sync::mpsc::channel::<()>();
    // The address the first taker is handed, which it owns because the thread outlives this scope.
    let first_path: PathBuf = path.clone();
    // What: The first taker, a thread whose body is one bind at the seam.
    // Why:  The control's own thread cannot stand inside the seam it must let another taker act beside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = startThread(() => bindPathSeamed(path, () => { told.send(); waitHere.recv(); }));
    // ```
    let first = std::thread::spawn(move || {
        return bind_path_seamed(first_path.as_path(), &mut move || {
            // Tell this control the first taker stands inside its takeover.
            let _told = told.send(());
            // Wait until the second taker has run its whole takeover.
            let _released = wait_here.recv();
        });
    });
    // What: Wait for the first taker to stand inside its takeover, refused and claimed.
    // Why:  A first taker that failed before its seam would never send, and the control must fail at its own bound
    //       rather than hold the suite for a state that is not coming.
    heard
        .recv_timeout(PATIENCE)
        .expect("the first taker stands inside its takeover");
    // What: The second taker's whole takeover, run while the first holds the claim.
    // Why:  Its answer is what the control is about: it must take nothing over.
    let second: std::io::Result<UnixListener> = bind_path(path.as_path());
    // Let the first taker finish its own takeover.
    let _go = let_go.send(());
    // The address the first taker bound, once its thread ended.
    let winner: UnixListener = first
        .join()
        .expect("the first taker ends")
        .expect("the first taker takes the address over");

    // What: The refusal the second taker got, or a panic saying it bound an address another was taking over.
    // Why:  Both takers binding is the defect this control holds.
    let second_error: std::io::Error =
        second.expect_err("the second taker must not bind an address another is taking over");
    assert_eq!(
        second_error.kind(),
        std::io::ErrorKind::AddrInUse,
        "the second taker leaves the address as it is: {second_error}"
    );
    // What: What the winner bound is what the path names: a connection at the address reaches the winner's own
    //       listener, so nothing unlinked its file after it bound and no second socket stands there.
    // Why:  Two live services for one worktree is what the review reproduced, and the address answering at the
    //       winner is what says there is one.
    assert!(
        path.exists(),
        "the address's file is there after the takeover"
    );
    // A connection at the address, which the winner must accept.
    let _reaches: UnixStream =
        UnixStream::connect(path.as_path()).expect("and it answers at the address");
    // What: The connection the winner accepted, which is the one made at the address just above.
    // Why:  Accepting it is what proves the path names the winner's own socket rather than another one.
    let (at_the_address, _) = winner
        .accept()
        .expect("the connection at the address reaches the winner's own listener");
    // Let the accepted connection go, as its own scope ends.
    drop(at_the_address);
}

/// What:
///  A takeover of a stale address leaves no claim file behind.
/// Why:
///  The claim is the kernel's lock on a file beside the address,
///  made for the three system calls of a takeover and for nothing else;
///  a file that stayed was a file the wrapper left in a runtime directory it served for good,
///  which the review of `55f236a0a8`,
///  finding 3,
///  names.
#[test]
fn a_takeover_of_a_stale_address_leaves_no_claim_file() {
    // A folder of this control's own, short enough for a socket address.
    let root: std::path::PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::runtime_directory_folders::runtime_directory_parent(
            "bind-claim-gone",
            usize::MAX,
        );
    // The address this control takes over.
    let path: std::path::PathBuf = root.join("3f9a.sock");
    // What: The claim's own file beside the address, which is the file a takeover makes for its three calls.
    // Why:  The control asks the claim's own answer for the name rather than spelling the ending itself.
    let claim: std::path::PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_takeover_claim::path(path.as_path());
    // A socket a killed service left, bound once and given up.
    drop(UnixListener::bind(path.as_path()).expect("a socket a killed service left"));
    // The listener this takeover bound.
    let taken: UnixListener = bind_path(path.as_path()).expect("a refused socket is taken over");
    assert!(
        !claim.exists(),
        "the claim file goes with the takeover that made it: {}",
        claim.display()
    );
    // Let the listener go, as its own scope ends.
    drop(taken);
}

/// The bound a control gives the retry loop,
/// short enough that the control spins for a moment only.
const BOUND_FOR_THE_CONTROL: Duration = Duration::from_millis(30);

/// One abstract name of a control's own in this process.
fn control_name(label: &str) -> String {
    return format!("cli-git-bind-test-{}-{label}", std::process::id());
}

/// What:
///  A listening socket whose process is alive is left alone at once.
/// Why:
///  Two starts together must leave one serving and the other refused as today;
///  a retry only belongs to an address whose listener process is dead.
#[test]
fn a_living_services_address_is_left_alone_at_once() {
    let address: Bind = Bind::Abstract(control_name("living"));
    let _held: UnixListener = bind(&address).expect("the living service's listener");
    let refused: std::io::Error = bind_within(
        &address,
        BOUND_FOR_THE_CONTROL,
        &mut |_pause| panic!("a living service's address must not be retried"),
        &mut address_holder,
    )
    .expect_err("a second bind leaves a living service's address alone");
    assert_eq!(refused.kind(), std::io::ErrorKind::AddrInUse);
}

/// What:
///  A start whose leftover holder never lets the address go ends at the bound with the bind's own refusal.
/// Why:
///  The wait must end rather than hold a start for ever;
///  this control reaches that end with the holder said to be dead on every look.
#[test]
fn a_leftover_holder_that_never_lets_go_reaches_the_bound() {
    let address: Bind = Bind::Abstract(control_name("bound"));
    let _held: UnixListener = bind(&address).expect("the leftover holder's listener");
    let began: std::time::Instant = std::time::Instant::now();
    let mut pauses: Vec<Duration> = Vec::new();
    let refused: std::io::Error = bind_within(
        &address,
        BOUND_FOR_THE_CONTROL,
        &mut |pause| pauses.push(pause),
        &mut |_address| return AddressHolder::Gone,
    )
    .expect_err("the bound ends the retry loop");
    assert_eq!(refused.kind(), std::io::ErrorKind::AddrInUse);
    assert!(!pauses.is_empty(), "the start tried the address again");
    assert!(
        began.elapsed() >= BOUND_FOR_THE_CONTROL,
        "the start waited until its bound"
    );
}

/// What:
///  Two starts together leave one serving and the other refused at once;
///  neither pauses.
/// Why:
///  This is the ordinary two-commands race the new retry must not turn into two waiting starts.
#[test]
fn two_starts_together_leave_one_serving_and_the_other_refused_at_once() {
    let address: Bind = Bind::Abstract(control_name("together"));
    let barrier: std::sync::Arc<std::sync::Barrier> =
        std::sync::Arc::new(std::sync::Barrier::new(2));
    let pauses: std::sync::Arc<std::sync::atomic::AtomicUsize> =
        std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let mut threads: Vec<std::thread::JoinHandle<std::io::Result<UnixListener>>> = Vec::new();
    for _ in 0..2 {
        let start_name: String = match &address {
            Bind::Abstract(name) => name.clone(),
            _ => unreachable!("the control's address is a name"),
        };
        let gate: std::sync::Arc<std::sync::Barrier> = barrier.clone();
        let counter: std::sync::Arc<std::sync::atomic::AtomicUsize> = pauses.clone();
        threads.push(std::thread::spawn(move || {
            let start_address: Bind = Bind::Abstract(start_name);
            let _held: std::sync::BarrierWaitResult = std::sync::Barrier::wait(&gate);
            return bind_within(
                &start_address,
                BOUND_FOR_THE_CONTROL,
                &mut |_pause| {
                    let _ = counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                },
                &mut address_holder,
            );
        }));
    }
    let mut served: usize = 0;
    let mut refused: usize = 0;
    let mut listeners: Vec<UnixListener> = Vec::new();
    for thread in threads {
        match thread.join().expect("the start thread") {
            Ok(listener) => {
                served += 1;
                listeners.push(listener);
            }
            Err(error) => {
                assert_eq!(error.kind(), std::io::ErrorKind::AddrInUse);
                refused += 1;
            }
        }
    }
    assert_eq!(served, 1, "one start serves");
    assert_eq!(refused, 1, "the other start is refused");
    assert_eq!(
        pauses.load(std::sync::atomic::Ordering::SeqCst),
        0,
        "the refused start leaves the living service alone at once"
    );
    drop(listeners);
}

/// What:
///  Only a connection taken by a living listener or by one that cannot be told counts as another command's start.
/// Why:
///  A failed connect must go on to the start as before,
///  and a leftover child whose process is gone leaves the address to a new service.
#[test]
fn only_a_taken_connection_by_living_or_untold_counts_as_another_command() {
    assert!(AddressHolder::Living.counts_as_another_command());
    assert!(AddressHolder::Untold.counts_as_another_command());
    assert!(!AddressHolder::Gone.counts_as_another_command());
    assert!(!AddressHolder::Nobody.counts_as_another_command());
    assert!(!AddressHolder::Unknown.counts_as_another_command());
}

/// What:
///  A look that could not judge the address leaves the bind's refusal alone without retrying.
/// Why:
///  A failed connect judges nothing and must not turn into a retry or a second service;
///  `bind_within` leaves an address it cannot judge as it did before.
#[test]
fn an_unknown_holder_leaves_the_bind_refusal_alone_at_once() {
    let address: Bind = Bind::Abstract(control_name("unknown-once"));
    let _held: UnixListener = bind(&address).expect("the holder's listener");
    let refused: std::io::Error = bind_within(
        &address,
        BOUND_FOR_THE_CONTROL,
        &mut |_pause| panic!("an address it cannot judge must not be retried"),
        &mut |_address| return AddressHolder::Unknown,
    )
    .expect_err("an unknown holder leaves the refusal alone");
    assert_eq!(refused.kind(), std::io::ErrorKind::AddrInUse);
}

/// What:
///  A look that answers `Nobody` after a refused bind lets the start try again and bind when the address frees.
/// Why:
///  The child can reach its exec between the failed bind and the look;
///  that look must not end the start although the address is free now.
#[test]
fn a_look_of_nobody_after_a_refused_bind_tries_again_and_binds() {
    let address: Bind = Bind::Abstract(control_name("nobody-once"));
    let mut held: Option<UnixListener> = Some(bind(&address).expect("the holder's listener"));
    let mut looks: usize = 0;
    let mut pauses: Vec<Duration> = Vec::new();
    let bound: UnixListener = bind_within(
        &address,
        BOUND_FOR_THE_CONTROL,
        &mut |pause| {
            pauses.push(pause);
            drop(held.take());
        },
        &mut |_address| {
            looks += 1;
            return AddressHolder::Nobody;
        },
    )
    .expect("the start binds once nobody listens");
    assert_eq!(looks, 1, "one look answered nobody");
    assert_eq!(pauses.len(), 1, "the start tried again once");
    drop(bound);
}

/// What:
///  A process number of zero or less is `Unknown`,
///  never `Gone`;
///  the other process records keep their names.
/// Why:
///  The kernel writes zero for a listener in another process namespace,
///  which is a holder that cannot be told,
///  and telling it apart from a dead process is the pure decision this control pins.
#[test]
fn a_process_number_of_zero_or_less_is_unknown_not_gone() {
    use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember;
    assert_eq!(
        listener_state_of(0, MemberRead::Gone),
        AddressHolder::Untold
    );
    assert_eq!(
        listener_state_of(-7, MemberRead::Gone),
        AddressHolder::Untold
    );
    assert_eq!(
        listener_state_of(
            17,
            MemberRead::Found {
                member: TreeMember {
                    pid: 17,
                    started: 1,
                },
                parent: 1,
            },
        ),
        AddressHolder::Living
    );
    assert_eq!(listener_state_of(17, MemberRead::Gone), AddressHolder::Gone);
    assert_eq!(
        listener_state_of(17, MemberRead::Unreadable),
        AddressHolder::Untold
    );
}

/// What:
///  A zombie listener answers signal zero yet is told as gone.
/// Why:
///  A killed service nobody has reaped still has a process number that answers signal zero;
///  the tree's `/proc/<pid>/stat` reader tells the zombie and this state is `Gone`.
#[test]
fn a_zombie_listener_is_gone_not_living() {
    let mut command: std::process::Command = std::process::Command::new("/bin/true");
    let child: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("the child starts");
    let pid: i32 = i32::try_from(child.id()).expect("a process number");
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let stat: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap_or_default();
        let zombie: bool = stat
            .rfind(')')
            .and_then(|close| return stat.get(close + 2..))
            .is_some_and(|after| return after.starts_with("Z "));
        if zombie {
            break;
        }
        assert!(
            began.elapsed() < PATIENCE,
            "the child becomes a zombie within {PATIENCE:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    // SAFETY: signal zero only asks whether this process number still exists.
    let zero: libc::c_int = unsafe { libc::kill(pid, 0) };
    assert_eq!(zero, 0, "a zombie still answers signal zero");
    assert_eq!(listener_state(pid), AddressHolder::Gone);
    let _waited: std::io::Result<std::process::ExitStatus> = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        child,
        PATIENCE,
    );
}
