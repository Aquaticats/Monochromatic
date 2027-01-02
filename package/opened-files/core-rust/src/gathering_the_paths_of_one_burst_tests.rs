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
/// Imports the shared state and its condition variable.
/// What:
///     `Arc` counts owners of one state across threads;
///     `Mutex` guards the state;
///     `Condvar` wakes a thread that waits on it,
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
///     `WaitState` is what the control's condition variable guards:
///     whether a worker woke the listener,
///     and whether the listener has entered its wait.
/// Why:
///     The test pushes only once the listener is seated in its wait,
///     so the push meets a waiting listener as a worker's push meets the served pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitState = { woken: boolean; waiting: boolean };
/// ```
struct WaitState {
    /// Whether a worker woke the listener.
    woken: bool,
    /// Whether the listener has entered its wait.
    waiting: bool,
}

/// What:
///     `TestWake` is the listener's wake in the control:
///     it marks the shared state woken and wakes the condition variable that stands for the listener's wait.
/// Why:
///     The gather wakes the listener through this trait object,
///     the Linux stand-in for the Windows event the server waits on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestWake implements ListenerWake { wake() { lock(state).woken = true; condvar.notifyAll(); } }
/// ```
struct TestWake {
    /// The shared state and condition variable the waiting listener sleeps on.
    state: Arc<(Mutex<WaitState>, Condvar)>,
}

/// What:
///     `impl ListenerWake for TestWake` makes the control's condition variable the wake the gather signals.
/// Why:
///     The control needs the wake the gather gives without the Windows event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class TestWake implements ListenerWake
/// ```
impl ListenerWake for TestWake {
    /// What:
    ///     `wake` marks the state woken and wakes every thread on the condition variable.
    /// Why:
    ///     The listener's wait ends here the way the Windows wait ends on the gather's event.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wake(): void { lock(state).woken = true; condvar.notifyAll(); }
    /// ```
    fn wake(&self) {
        // What:     `(state_lock, condvar)` are the state and condition variable this wake signals.
        // Why:      The listener waits on exactly these two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [stateLock, condvar] = this.state;
        // ```
        let (state_lock, condvar) = &*self.state;
        state_lock
            .lock()
            .expect("the wait state lock is healthy")
            .woken = true;
        condvar.notify_all();
    }
}

/// One later start's paths are delivered after their quiet time although no later start connects after them.
#[test]
fn one_later_start_is_delivered_after_its_quiet_time_without_another_start() {
    // What:     `wait_state` holds the wake and waiting marks and the condition variable that wakes the listener.
    // Why:      The listener waits on it for the connection or the gather, as the server waits on its events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitState = { state: { woken: false, waiting: false }, signal: new EventEmitter() };
    // ```
    let wait_state: Arc<(Mutex<WaitState>, Condvar)> = Arc::new((
        Mutex::new(WaitState {
            woken: false,
            waiting: false,
        }),
        Condvar::new(),
    ));
    // What:     `wake` is the gather's listener wake, built on that state and condition variable.
    // Why:      A push signals it and the listening thread's wait ends on it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wake: ListenerWake = new TestWake(waitState);
    // ```
    let wake: Arc<dyn ListenerWake> = Arc::new(TestWake {
        state: Arc::clone(&wait_state),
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
    // What:     `listener_gather` is the listening thread's shared owner of the gather.
    // Why:      The test keeps its own owner to push into the same gather.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listenerGather = gather;
    // ```
    let listener_gather: Arc<Mutex<Gather>> = Arc::clone(&gather);
    // What:     `listener_state` is the listening thread's shared owner of the wait state.
    // Why:      The worker's wake and the listener's wait must meet on one condition variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listenerState = waitState;
    // ```
    let listener_state: Arc<(Mutex<WaitState>, Condvar)> = Arc::clone(&wait_state);
    // What:     `waiter` is the listening thread.
    // Why:      It blocks in the wait the way the Windows listener blocks in its own wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waiter = worker(() => { ... });
    // ```
    let waiter = thread::spawn(move || {
        // What:     `(state_lock, condvar)` are this thread's wait state and condition variable.
        // Why:      The wait below sleeps on them until a worker wakes it or the due time passes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [stateLock, condvar] = listenerState;
        // ```
        let (state_lock, condvar) = &*listener_state;
        // What:     `loop` turns once per wait, like the server's accept loop.
        // Why:      A wake, a timeout or a delivered batch each end one turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What:     Clears the woken mark before looking at the gather.
            // Why:      A wake after this clear marks it again and is not lost.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.woken = false;
            // ```
            state_lock
                .lock()
                .expect("the wait state lock is healthy")
                .woken = false;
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
                let mut gathered = listener_gather.lock().expect("the gather lock is healthy");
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
            // What:     `state` is the guarded wait state while the thread waits.
            // Why:      Holding its lock across the wait keeps a wake from slipping past.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const state = lock(stateLock);
            // ```
            let mut state = state_lock.lock().expect("the wait state lock is healthy");
            // What:     `if state.woken` repeats the turn when a push woke the thread.
            // Why:      The gather then holds a new deadline that the wait did not count on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (state.woken) continue;
            // ```
            if state.woken {
                continue;
            }
            // What:     Marks the listener as seated in its wait and wakes the test's look for it.
            // Why:      The test pushes only after this mark, as a later start reaches a waiting server.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.waiting = true; condvar.notifyAll();
            // ```
            state.waiting = true;
            condvar.notify_all();
            // What:     `match deadline` waits with the due time or with no time limit.
            // Why:      A gathered burst wakes at its due time,
            //           and an empty gather waits only for a connection, a quit or a worker's push.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (deadline) condvar.waitTimeout(state, deadline - now); else condvar.wait(state);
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
                    // What:     `after` is the wait state when the due time passes.
                    // Why:      The waiting mark is cleared as the listener leaves its wait.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const after = condvar.waitTimeout(state, left);
                    // ```
                    let mut after = condvar
                        .wait_timeout(state, left)
                        .expect("the wait state lock is healthy")
                        .0;
                    after.waiting = false;
                }
                None => {
                    // What:     `after` is the wait state when a worker wakes the listener.
                    // Why:      The waiting mark is cleared as the listener leaves its wait.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const after = condvar.wait(state);
                    // ```
                    let mut after = condvar.wait(state).expect("the wait state lock is healthy");
                    after.waiting = false;
                }
            }
        }
    });
    // What:     Waits until the listener is seated in its wait.
    // Why:      A push before the listener looked would be found without any wake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await condvar.waitUntil(state => state.waiting);
    // ```
    {
        // What:     `(state_lock, condvar)` are the test's wait state and condition variable.
        // Why:      The listener's waiting mark is read under the same lock it sets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [stateLock, condvar] = waitState;
        // ```
        let (state_lock, condvar) = &*wait_state;
        // What:     `state` is the wait state once the listener waits.
        // Why:      Its mark proves the push meets a waiting listener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = await condvar.waitTimeoutWhile(stateLock, A_HANG, s => !s.waiting);
        // ```
        let state = condvar
            .wait_timeout_while(
                state_lock.lock().expect("the wait state lock is healthy"),
                A_HANG,
                |state| return !state.waiting,
            )
            .expect("the wait state lock is healthy")
            .0;
        assert!(
            state.waiting,
            "the listener is seated in its wait before the paths are pushed"
        );
    }
    // What:     `song` is the one later start's path.
    // Why:      It must arrive as the delivered batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const song = 'C:\\Music\\one.flac';
    // ```
    let song: PathBuf = PathBuf::from("C:\\Music\\one.flac");
    // What:     `pushed_at` is the moment just before the only later start's path is added.
    // Why:      The delivered batch must come no sooner than the quiet time after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pushedAt = performance.now();
    // ```
    let pushed_at: Instant = Instant::now();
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
    // What:     `took` is how long after the push the batch arrived.
    // Why:      The quiet window must pass before the batch is delivered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const took = performance.now() - pushedAt;
    // ```
    let took: Duration = pushed_at.elapsed();
    assert_eq!(delivered, (vec![song], false));
    assert!(
        took >= GATHER_QUIET,
        "the batch arrives no sooner than the quiet time after the push"
    );
    waiter.join().expect("the waiting thread ends");
}
