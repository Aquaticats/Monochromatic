//! The thread that owns GIO's application monitor in a GLib main context of its own,
//! its quiet time,
//! and the event it sends the reading thread when GIO tells of a change.

/// Values shared between threads and a channel between them.
/// What:
///     `Arc` shares one value between threads and frees it after the last one drops it;
///     its siblings `Rc` and `Box` are for one thread only.
///     `AtomicBool` is a bool one thread changes while others read it without a lock;
///     its siblings are `AtomicUsize` and `AtomicU64`.
///     `Ordering::AcqRel` says reads and writes before a change stay before it.
///     `mpsc` is a channel of many senders and one receiver.
/// Why:
///     The monitor thread shares the pending flag and sends one event to the reading thread's channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Atomics and locks, plus a channel: `new BroadcastChannel('changes')`.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
    mpsc,
};

/// Starting a named thread.
/// What:
///     `thread::Builder` names a thread and reports why one could not start.
///     Its sibling `thread::spawn` starts an unnamed thread and panics when one cannot start.
/// Why:
///     The monitor thread is named `app info monitor` and its start failure is reported to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// A length of time.
/// What:
///     `Duration` is a span with its unit in the type;
///     its siblings include `Instant`,
///     a moment on a forward-only clock.
/// Why:
///     GIO's quiet time before the reading thread asks GIO again is one duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `500` milliseconds.
/// ```
use std::time::Duration;

/// The reason a change wakes the reading thread.
/// What:
///     A sibling file of this program holding `ChangeToRead`,
///     whose `RegisteredApplications` variant says GIO emptied its application list.
/// Why:
///     The monitor's quiet timer sends that event to the reading thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type ChangeToRead } from './changes_waking_the_browser_list_reading_thread_on_linux.ts';
/// ```
use crate::changes_waking_the_browser_list_reading_thread::ChangeToRead;

/// What:
///     How long GIO's change waits before the reading thread asks GIO again.
///     It is the same half second as the folder watcher's quiet time
///     (`package/debounced-folder-watch/core-rust/src/watch.rs`,
///     `DEBOUNCE_MS`).
/// Why:
///     GIO's monitors for several folders can fire for one burst of desktop changes;
///     waiting lets one reading see all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUIET_AFTER_GIO_CHANGE = Duration.fromMillis(500);
/// ```
const QUIET_AFTER_GIO_CHANGE: Duration = Duration::from_millis(500);

/// What:
///     Starts a thread that owns GIO's application monitor
///     in a GLib main context of its own and sends an event when GIO tells of a change.
///     Answers once the monitor stands,
///     or why it could not be started.
/// Why:
///     `g_app_info_monitor_get` takes the current thread-default main context,
///     and its `changed` signal is dispatched only where that context runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startGioMonitor(changeSender: Channel<ChangeToRead>): void;
/// ```
pub(crate) fn start_gio_monitor(change_sender: mpsc::Sender<ChangeToRead>) -> Result<(), String> {
    let (ready_sender, ready) = mpsc::channel::<Result<(), String>>();
    // What:     `thread::Builder::new().spawn(closure)` starts the monitor thread.
    // Why:      The GLib main loop must run on a thread that owns its context.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Worker(() => { const context = new GMainContext(); context.withThreadDefault(() => { ... }); });
    // ```
    let spawned = thread::Builder::new()
        .name("app info monitor".into())
        .spawn(move || {
            // What:     `gio::glib::MainContext::new()` creates a context this thread alone owns.
            // Why:      The server's main thread runs Slint's event loop, not a GLib main loop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const context = new GLib.MainContext();
            // ```
            let context = gio::glib::MainContext::new();
            // What:     `.with_thread_default(|| { ... })` makes `context` the thread-default context
            //           while the closure runs.
            // Why:      `AppInfoMonitor::get` binds the monitor to the current thread-default context.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // context.withThreadDefault(() => { ... });
            // ```
            let outcome = context.with_thread_default(|| {
                // What:     `gio::AppInfoMonitor::get()` makes GIO's monitor in this thread's context.
                // Why:      GIO fires it when it empties its application list.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const monitor = Gio.AppInfoMonitor.get();
                // ```
                let monitor = gio::AppInfoMonitor::get();
                // What:     `pending` is set while one quiet timer runs for GIO's burst.
                // Why:      A second GIO signal before the timer fires joins the same reading.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const pending = { value: false };
                // ```
                let pending = Arc::new(AtomicBool::new(false));
                let callback_context = context.clone();
                // What:     `.connect_changed(move |_| { ... })` connects a signal handler that outlives this call.
                // Why:      Each firing starts one quiet timer whose end sends one event to the reading thread;
                //           the handler and monitor stay alive while the main loop runs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const handler = monitor.connect('changed', () => {
                //   if (pending.value) return;
                //   pending.value = true;
                //   setTimeout(() => { pending.value = false; changeSender.send('registered-applications'); }, 500);
                // });
                // ```
                let _handler = monitor.connect_changed(move |_monitor| {
                    if pending.swap(true, Ordering::AcqRel) {
                        return;
                    }
                    let pending_for_timeout = Arc::clone(&pending);
                    let sender_for_timeout = change_sender.clone();
                    // What:     `timeout_source_new(...).attach(Some(&callback_context))` arms a timer on the monitor's
                    //           own GLib context.
                    // Why:      The timer must run in the same main loop that runs the monitor.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const source = GLib.timeoutSourceNew(500); source.attach(callbackContext);
                    // ```
                    let quiet_timer = gio::glib::timeout_source_new(
                        QUIET_AFTER_GIO_CHANGE,
                        Some("app info monitor quiet time"),
                        gio::glib::Priority::DEFAULT,
                        move || {
                            pending_for_timeout.store(false, Ordering::Release);
                            let _sent =
                                sender_for_timeout.send(ChangeToRead::RegisteredApplications);
                            return gio::glib::ControlFlow::Break;
                        },
                    );
                    let _attached = quiet_timer.attach(Some(&callback_context));
                });
                // What:     `MainLoop::new(Some(&context), false)` makes a main loop over `context`.
                // Why:      The monitor's signal source runs only while that loop iterates.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const mainLoop = new GLib.MainLoop(context, false);
                // ```
                let main_loop = gio::glib::MainLoop::new(Some(&context), false);
                // Tell the starting thread that the monitor stands.
                let _sent = ready_sender.send(Ok(()));
                main_loop.run();
            });
            if let Err(context_error) = outcome {
                // `.to_string()` copies GLib's error text into owned text.
                let _sent = ready_sender.send(Err(context_error.to_string()));
            }
        });
    if let Err(spawn_error) = spawned {
        return Err(format!("no monitor thread could be started: {spawn_error}"));
    }
    return match ready.recv() {
        Ok(result) => result,
        Err(_) => Err("the monitor thread ended before it started".to_owned()),
    };
}
