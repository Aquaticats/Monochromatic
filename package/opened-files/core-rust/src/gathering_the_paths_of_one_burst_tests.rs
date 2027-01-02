//! Controls for the quiet window that combines one burst's paths.

/// What:
///     `super::*` brings `Gather` from `gathering_the_paths_of_one_burst.rs` into this test file.
/// Why:
///     The controls drive the real gather that the Windows server drives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Gather } from './gathering_the_paths_of_one_burst.ts';
/// ```
use super::*;
/// Imports the crate's hang limit.
/// What:
///     `A_HANG` is how long a test waits for something that has to come.
/// Why:
///     A listener that is never woken would otherwise wait for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from 'monochromatic_waiting_in_tests';
/// ```
use monochromatic_waiting_in_tests::A_HANG;
/// Imports the one-batch channel and its receiver.
/// What:
///     `mpsc::channel` carries the delivered batch from the listening thread to the test.
/// Why:
///     The test reads the delivered paths under the hang limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [sender, receiver] = messageChannel<[string[], boolean]>();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};
/// Imports the shared flag and its condition variable.
/// What:
///     `Arc` counts owners of one flag across threads;
///     `Mutex` guards the flag;
///     `Condvar` wakes a thread that waits on that flag,
///     the plain-Rust sibling of an operating system event.
/// Why:
///     The listener thread waits like the server does:
///     for the next connection,
///     the quit or the gather.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no condition variable; a listener awaits an EventEmitter instead.
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Imports the thread start for the listening thread.
/// What:
///     `thread::spawn` runs the listener on its own thread,
///     the sibling of the main thread that pushes the paths.
/// Why:
///     The push happens while the listener is blocked in its wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A worker thread that waits while the main thread pushes.
/// ```
use std::thread;

/// What:
///     `TestWake` is the listener's wake in the control:
///     it sets the guarded flag and wakes the condition variable that stands for the listener's wait.
/// Why:
///     The gather wakes the listener through this trait object,
///     the Linux stand-in for the Windows event the server waits on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestWake implements ListenerWake { wake() { flag.value = true; condvar.notifyAll(); } }
/// ```
struct TestWake {
    /// The guarded flag and condition variable the waiting listener sleeps on.
    flag: Arc<(Mutex<bool>, Condvar)>,
}

impl ListenerWake for TestWake {
    /// What:
    ///     `wake` sets the guarded flag and wakes every thread on the condition variable.
    /// Why:
    ///     The listener's wait ends here the way the Windows wait ends on the gather's event.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wake(): void { lock(flag).value = true; condvar.notifyAll(); }
    /// ```
    fn wake(&self) {
        // What:     `(flag_lock, condvar)` are the flag and condition variable this wake signals.
        // Why:      The listener waits on exactly these two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [flagLock, condvar] = this.flag;
        // ```
        let (flag_lock, condvar) = &*self.flag;
        *flag_lock.lock().expect("the wake flag lock is healthy") = true;
        condvar.notify_all();
    }
}

/// One later start's paths are delivered after their quiet time although no later start connects after them.
#[test]
fn one_later_start_is_delivered_after_its_quiet_time_without_another_start() {
    // What:     `wake_flag` holds whether a worker woke the listener and the condition variable that wakes it.
    // Why:      The listener waits on it for the connection or the gather, as the server waits on its events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wakeFlag = { woken: false, signal: new EventEmitter() };
    // ```
    let wake_flag: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    // What:     `wake` is the gather's listener wake, built on that flag and condition variable.
    // Why:      A push signals it and the listening thread's wait ends on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wake: ListenerWake = new TestWake(wakeFlag);
    // ```
    let wake: Arc<dyn ListenerWake> = Arc::new(TestWake {
        flag: Arc::clone(&wake_flag),
    });
    // What:     `gather` is the one gather both threads use.
    // Why:      The listening thread waits on it and the worker adds paths to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gather = new Gather([], false, wake);
    // ```
    let gather: Arc<Mutex<Gather>> = Arc::new(Mutex::new(Gather::new(Vec::new(), false, wake)));
    // What:     `(sender, receiver)` is the channel carrying the delivered batch.
    // Why:      The test reads what the owner would have received.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = messageChannel();
    // ```
    let (sender, receiver): (
        mpsc::Sender<(Vec<PathBuf>, bool)>,
        Receiver<(Vec<PathBuf>, bool)>,
    ) = mpsc::channel();
    // What:     `waiter_gather` is the listening thread's shared owner of the gather.
    // Why:      The test keeps its own owner to push into the same gather.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiterGather = gather;
    // ```
    let waiter_gather: Arc<Mutex<Gather>> = Arc::clone(&gather);
    // What:     `waiter_flag` is the listening thread's shared owner of the wake flag.
    // Why:      The worker's wake and the listener's wait must meet on one condition variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiterFlag = wakeFlag;
    // ```
    let waiter_flag: Arc<(Mutex<bool>, Condvar)> = Arc::clone(&wake_flag);
    // What:     `waiter` is the listening thread.
    // Why:      It blocks in the wait the way the Windows listener blocks in its own wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiter = worker(() => { ... });
    // ```
    let waiter = thread::spawn(move || {
        // What:     `(flag_lock, condvar)` are this thread's flag and condition variable.
        // Why:      The wait below sleeps on them until a worker wakes it or the due time passes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [flagLock, condvar] = waiterFlag;
        // ```
        let (flag_lock, condvar) = &*waiter_flag;
        // What:     `loop` turns once per wait, like the server's accept loop.
        // Why:      A wake, a timeout or a delivered batch each end one turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:     Clears the wake flag before looking at the gather.
            // Why:      A wake after this clear sets the flag again and is not lost.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // woken = false;
            // ```
            *flag_lock.lock().expect("the wake flag lock is healthy") = false;
            // What:     `(due, deadline)` is the batch that is due now and when the next one falls due.
            // Why:      Both are read under one lock so a push cannot slip between them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [due, deadline] = [gather.takeIfDue(), gather.deadline()];
            // ```
            let (due, deadline): (Option<(Vec<PathBuf>, bool)>, Option<Instant>) = {
                // What:     `gathered` is the locked gather for these two reads.
                // Why:      The lock is given back before the wait so the worker can push.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const gathered = gather;
                // ```
                let mut gathered = waiter_gather.lock().expect("the gather lock is healthy");
                (gathered.take_if_due(), gathered.deadline())
            };
            // What:     `if let Some(batch) = due` delivers a due batch and ends the listener.
            // Why:      The test reads this batch as what the owner would receive.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (due) { sender.send(due); return; }
            // ```
            if let Some(batch) = due {
                let _ = sender.send(batch);
                return;
            }
            // What:     `woken` is the guarded wake flag while the thread waits.
            // Why:      Holding the flag lock across the wait keeps a wake from slipping past.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const woken = lock(flagLock);
            // ```
            let woken = flag_lock.lock().expect("the wake flag lock is healthy");
            // What:     `if *woken` repeats the turn when a push woke the thread below.
            // Why:      The gather then holds a new deadline that the wait did not count on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (woken.value) continue;
            // ```
            if *woken {
                continue;
            }
            // What:     `match deadline` waits with the due time or with no time limit.
            // Why:      A gathered burst wakes at its due time,
            //           and an empty gather waits only for a connection, a quit or a worker's push.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (deadline) condvar.waitTimeout(woken, deadline - now); else condvar.wait(woken);
            // ```
            match deadline {
                Some(at) => {
                    // What:     `left` is how long until the burst falls due.
                    // Why:      The wait ends then and the next turn delivers the batch.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const left = deadline - performance.now();
                    // ```
                    let left: Duration = at.saturating_duration_since(Instant::now());
                    drop(
                        condvar
                            .wait_timeout(woken, left)
                            .expect("the wake flag lock is healthy"),
                    );
                }
                None => {
                    drop(condvar.wait(woken).expect("the wake flag lock is healthy"));
                }
            }
        }
    });
    // What:     `song` is the one later start's path.
    // Why:      It must arrive as the delivered batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const song = 'C:\\Music\\one.flac';
    // ```
    let song: PathBuf = PathBuf::from("C:\\Music\\one.flac");
    // What:     `push` adds the only later start's path to the burst.
    // Why:      No later start connects after it, so only the gather's own wake can end the listener's wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // gather.push([song], false);
    // ```
    gather
        .lock()
        .expect("the gather lock is healthy")
        .push(vec![song.clone()], false);
    // What:     `delivered` is the batch the listening thread hands back.
    // Why:      Its path proves the burst was delivered after its quiet time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delivered = await receiver.receive(A_HANG);
    // ```
    let delivered: (Vec<PathBuf>, bool) = receiver
        .recv_timeout(A_HANG)
        .expect("the owner receives the only later start's paths");
    assert_eq!(delivered, (vec![song], false));
    waiter.join().expect("the waiting thread ends");
}
