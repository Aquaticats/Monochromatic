//! Scheduling priority for the sound output callback thread.
//!  On Windows the thread cpal creates to hand samples to WASAPI asks Windows'
//!  Multimedia Class Scheduler Service (MMCSS) for the "Pro Audio" task once,
//!  on the callback thread itself.
//!  MMCSS gives that thread the High scheduling category Windows reserves for sound work.
//!  When Windows refuses,
//!  one line is logged and the thread keeps the normal priority it had.
//!  Playback never fails because of the request.
//!  On every other system this module does nothing:
//!  macOS gets its real-time render thread from CoreAudio,
//!  and Linux uses PipeWire's own real-time loop.
//!
//! Mental model for a TypeScript reader:
//!  there is no TS equivalent.
//!  This is a request to the operating system's scheduler,
//!  made from the callback thread,
//!  that changes how Windows schedules that one thread while the stream plays.

/// Import the wide-string literal macro.
/// What:
///     `w!` turns a Rust string literal into a `PCWSTR`,
///     a pointer to NUL-terminated UTF-16 text that Windows APIs take.
///     Its sibling is a `PCSTR` 8-bit pointer,
/// which `...W` functions do not take.
/// Why:
///     `AvSetMmThreadCharacteristicsW` takes the MMCSS task name as `PCWSTR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taskName = "Pro Audio"; // encoded as UTF-16 for the Win32 call
/// ```
#[cfg(windows)]
use windows::core::w;
/// Import the raw Windows handle type.
/// What:
///     `HANDLE` wraps a pointer Windows hands out for a kernel object;
///     this one names the MMCSS task the thread joined.
///     Its sibling `isize` is the bare integer form.
/// Why:
///     `AvRevertMmThreadCharacteristics` needs the exact handle `AvSetMmThreadCharacteristicsW` returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // opaque native handle, kept until the task is released
/// ```
#[cfg(windows)]
use windows::Win32::Foundation::HANDLE;
/// Import the two Win32 calls that join and leave an MMCSS task.
/// What:
///     `AvSetMmThreadCharacteristicsW` associates the calling thread with a named MMCSS task,
///     and `AvRevertMmThreadCharacteristics` ends that association on the same thread.
///     Their sibling `AvSetMmThreadPriority` only adjusts priority inside a task already joined.
/// Why:
///     `AvSetMmThreadCharacteristicsW` is the documented way for a sound thread to get MMCSS scheduling,
///     and `AvRevertMmThreadCharacteristics` is required at the end of the task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Windows only: avrt.dll's AvSetMmThreadCharacteristicsW / AvRevertMmThreadCharacteristics
/// ```
#[cfg(windows)]
use windows::Win32::System::Threading::{
    AvRevertMmThreadCharacteristics,
    AvSetMmThreadCharacteristicsW,
};

/// What:
///     `struct PriorityOutcome` is what the callback thread does with Windows' answer
///     to its request for MMCSS scheduling.
///     `line` is the one log line to write,
///     or `None` when Windows accepted;
///     `held` says whether the thread keeps the MMCSS task.
/// Why:
///     Keeping the decision here lets a test show that a refusal leaves one log line
///     and never stops the song;
///     the callback only carries the decision out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PriorityOutcome = { held: boolean; line?: string };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct PriorityOutcome {
    /// The one line to log when Windows refused,
    /// or none when it accepted.
    pub(crate) line: Option<String>,
    /// Whether Windows held the thread in the task,
    /// so the handle must be kept and later reverted.
    pub(crate) held: bool,
}

/// What:
///     `fn what_the_answer_leaves(answer: Result<(), u32>) -> PriorityOutcome`
///     decides what to do with Windows' answer to the priority request.
///     `Ok(())` means Windows accepted;
///     `Err(code)` carries the unsigned 32-bit
///     Windows error value (`HRESULT`) as the bit pattern of `i32` and `windows_core::HRESULT`'s inner field.
///     `u32` is used here rather than `i32` so the code prints as one unsigned hexadecimal word;
///     `u64` would add unused width.
/// Why:
///     A refusal must leave exactly one log line and ordinary priority while the song plays on;
///     this pure rule is tested without a sound device or Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whatTheAnswerLeaves(answer: { ok: true } | { ok: false; code: number }): PriorityOutcome { ... }
/// ```
pub(crate) fn what_the_answer_leaves(answer: Result<(), u32>) -> PriorityOutcome {
    // What:     `match answer` selects the two variants of `Result`.
    //           `Ok(())` is Windows' acceptance, `Err(code)` its refusal with the numeric error.
    // Why:      Acceptance needs no line; a refusal names the code in its one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.ok) return { held: true };
    // return { held: false, line: `...${answer.code}...` };
    // ```
    return match answer {
        Ok(()) => PriorityOutcome {
            line: None,
            held: true,
        },
        Err(code) => PriorityOutcome {
            line: Some(format!(
                "Windows refused the sound thread's priority (HRESULT {code:#010x}); the sound plays at the normal priority"
            )),
            held: false,
        },
    };
}

/// What:
///     `fn ask_windows_for_sound_scheduling() -> Result<HANDLE, u32>` asks Windows'
///     Multimedia Class Scheduler Service for the "Pro Audio" task on the calling thread.
///     `Err` carries the Windows error value as unsigned 32-bit hexadecimal input for `what_the_answer_leaves`.
/// Why:
///     The sound callback thread names its work to Windows so MMCSS schedules it for audio;
///     the "Pro Audio" task has the High scheduling category Windows reserves for sound work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askWindowsForSoundScheduling(): Handle | number { ... }
/// ```
#[cfg(windows)]
fn ask_windows_for_sound_scheduling() -> Result<HANDLE, u32> {
    // What:     `let mut task_index: u32 = 0;`. MMCSS wants a task index pointer whose input is 0 on the first call.
    //           `u32` is the Windows task index width; siblings `i32` and `usize` would have the wrong signedness or width.
    //           `AvSetMmThreadCharacteristicsW` fills it with the index MMCSS assigned.
    // Why:      The call takes `*mut u32`; a local variable lets us lend its address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let taskIndex = 0;
    // ```
    let mut task_index: u32 = 0;
    // What:     `unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task_index) }`.
    //           Calls avrt.dll from the `windows` crate. `w!("Pro Audio")` is the task name as `PCWSTR`;
    //           `&mut task_index` lends the index storage as a raw pointer.
    //           The crate returns `Result<HANDLE>`, turning a null handle into `Err` carrying `GetLastError`.
    // Why:      This is the request that puts the callback thread under MMCSS for sound work.
    // Gotcha:   The call must run on the thread whose priority is wanted, and the returned handle
    //           must be reverted on that same thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle = avSetMmThreadCharacteristicsW("Pro Audio", taskIndexPtr);
    // ```
    return match unsafe { AvSetMmThreadCharacteristicsW(w!("Pro Audio"), &mut task_index) } {
        // What:     `Ok(handle)` is the successful task handle.
        // Why:      The caller keeps it so the association can be reverted when the stream's thread ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return handle;
        // ```
        Ok(handle) => Ok(handle),
        // What:     `Err(error)` is a Windows error; `error.code().0 as u32` converts the signed
        //           `HRESULT`'s inner `i32` to the unsigned 32-bit bit pattern used for formatting.
        // Why:      The decision function takes a plain number, and the callback logs this code once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return error.code >>> 0;
        // ```
        Err(error) => Err(error.code().0 as u32),
    };
}

/// What:
///     `struct SoundThreadTask` remembers,
///     for one sound stream's callback thread,
///     whether the MMCSS request was made and the task handle Windows returned.
///     On systems without Windows it has no fields and the request is a no-op.
/// Why:
///     Each opened stream gets a fresh callback closure on its own cpal thread,
///     so each new thread asks once and reverts on that thread when cpal drops the closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SoundThreadTask { asked = false; task: Handle | null = null; }
/// ```
pub(crate) struct SoundThreadTask {
    /// Whether this callback thread already asked,
    /// so a refusal is not logged on every callback.
    #[cfg(windows)]
    asked: bool,
    /// The MMCSS task handle while Windows holds the thread,
    /// or `None` before asking or after refusal.
    #[cfg(windows)]
    task: Option<HANDLE>,
}

// SAFETY: the handle is created by the callback thread after the closure reaches cpal's worker thread;
// the closure is never moved again while it runs, and `Drop` reverts it on that same thread.
#[cfg(windows)]
unsafe impl Send for SoundThreadTask {}

/// What:
///     `impl SoundThreadTask` gives the callback thread its one-time request.
/// Why:
///     `output_cpal.rs` creates one before each stream's callback closure and calls it inside that closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SoundThreadTask { static notAsked(): SoundThreadTask; askOnceOnThisThread(): void; }
/// ```
#[cfg(windows)]
impl SoundThreadTask {
    /// What:
    ///     `fn not_asked() -> SoundThreadTask` makes a fresh state that has not asked Windows yet.
    /// Why:
    ///     A newly opened stream's callback thread must make its own request.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function notAsked(): SoundThreadTask { return { asked: false, task: null }; }
    /// ```
    pub(crate) fn not_asked() -> SoundThreadTask {
        // What:     `SoundThreadTask { asked: false, task: None }` is the state before the first callback.
        //           `None` is the "no task handle yet" variant of `Option`.
        // Why:      No request is made until the callback thread runs, because the request names the calling thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new SoundThreadTask();
        // ```
        return SoundThreadTask {
            asked: false,
            task: None,
        };
    }

    /// What:
    ///     `fn ask_once_on_this_thread(&mut self)` asks Windows for MMCSS scheduling the first time it runs,
    ///     logs the one refusal line if Windows refused,
    ///     and does nothing on later calls.
    /// Why:
    ///     The callback runs many times a second,
    ///     but the request belongs to the thread's start and a refusal
    ///     is reported once,
    ///     not every buffer;
    ///     playback goes on in both cases.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askOnceOnThisThread(): void {
    ///   if (this.asked) return;
    ///   this.asked = true;
    ///   const answer = askWindows();
    ///   const outcome = whatTheAnswerLeaves(answer);
    ///   if (outcome.line) log.warn(outcome.line);
    ///   if (outcome.held) this.task = answer.handle;
    /// }
    /// ```
    pub(crate) fn ask_once_on_this_thread(&mut self) {
        // What:     `if self.asked { return; }`. Once this callback thread asked, later callbacks do nothing.
        // Why:      One request per stream thread, as the README states; no repeated log lines or calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.asked) return;
        // ```
        if self.asked {
            return;
        }
        // What:     `self.asked = true;` records that the one request is being made now, so a refusal is not retried.
        // Why:      Keeps the log at one line and the priority at what it had today after a refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.asked = true;
        // ```
        self.asked = true;
        // What:     `let answer = ask_windows_for_sound_scheduling();` calls Windows on this callback thread.
        // Why:      MMCSS associates the calling thread; calling from anywhere else would boost the wrong thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = askWindowsForSoundScheduling();
        // ```
        let answer = ask_windows_for_sound_scheduling();
        // What:     `match answer` produces the plain `Result<(), u32>` the decision rule takes.
        //           `Ok(_)` discards the handle; the handle itself stays in `answer` to be stored below.
        // Why:      The decision rule deals in acceptance or a refusal code, not the raw handle.
        // Gotcha:   `HANDLE` and `u32` are `Copy`, so `answer` can still be matched after this borrow-like use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const outcome = whatTheAnswerLeaves(answer.ok ? { ok: true } : { ok: false, code: answer.error });
        // ```
        let outcome = match answer {
            Ok(_) => what_the_answer_leaves(Ok(())),
            Err(code) => what_the_answer_leaves(Err(code)),
        };
        // What:     `if let Some(line) = outcome.line { tracing::warn!("{line}"); }`.
        //           `Some(line)` is the lone log line of a refusal; `tracing::warn!` writes it at warning level,
        //           one log event, so it stays one line.
        // Why:      The person's log shows why the thread kept ordinary priority, and acceptance logs nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.line !== undefined) logger.warn(outcome.line);
        // ```
        if let Some(line) = outcome.line {
            tracing::warn!("{line}");
        }
        // What:     `if outcome.held { if let Ok(handle) = answer { self.task = Some(handle); } }`.
        //           `Some(handle)` stores the task handle so `Drop` can revert it on this thread;
        //           `if let Ok` unwraps the success variant of `Result`.
        // Why:      Only an accepted request has a task to revert; a refusal leaves the thread at ordinary priority.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (outcome.held && answer.ok) this.task = answer.handle;
        // ```
        if outcome.held {
            if let Ok(handle) = answer {
                self.task = Some(handle);
            }
        }
    }
}

/// What:
///     `Drop for SoundThreadTask` reverts the MMCSS task when cpal drops the callback closure
///     at the end of the stream's thread.
/// Why:
///     Windows requires `AvRevertMmThreadCharacteristics` on the thread that joined the task;
///     cpal moves our callback closure into its audio thread and drops it there when the stream ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // destructor: if a task was joined, call avRevertMmThreadCharacteristics on this thread
/// ```
#[cfg(windows)]
impl Drop for SoundThreadTask {
    /// What:
    ///     `fn drop(&mut self)` leaves the MMCSS task if this thread joined one.
    /// Why:
    ///     A finished stream must not leave its dead thread associated with the task.
    fn drop(&mut self) {
        // What:     `if let Some(handle) = self.task.take()` takes the handle out of `Option`
        //           and replaces it with `None`; `take` needs `&mut self`, which `drop` has.
        // Why:      Only a thread that successfully joined the task has a handle to revert.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const handle = this.task;
        // this.task = null;
        // if (handle) { ... }
        // ```
        if let Some(handle) = self.task.take() {
            // What:     `unsafe { AvRevertMmThreadCharacteristics(handle) }` ends the task association.
            //           The call returns `Result<()>`; `Err(error)` is Windows' failure to revert.
            // Why:      Releasing the task returns the thread to its ordinary priority before it exits.
            // Gotcha:   Windows requires this call on the same thread that called `AvSetMmThreadCharacteristicsW`;
            //           cpal's worker thread runs this `Drop`, which is that thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const result = avRevertMmThreadCharacteristics(handle);
            // ```
            let result = unsafe { AvRevertMmThreadCharacteristics(handle) };
            // What:     `if let Err(error) = result { tracing::warn!(...) }` logs one line when reverting failed.
            // Why:      A failed revert is diagnosable; the thread is ending anyway, so nothing else changes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!result.ok) logger.warn("...");
            // ```
            if let Err(error) = result {
                tracing::warn!(
                    error = %error,
                    "Windows could not release the sound thread's priority task"
                );
            }
        }
    }
}

/// What:
///     `impl SoundThreadTask` on systems without Windows keeps the same two methods as no-ops.
/// Why:
///     `output_cpal.rs` is shared by macOS and Windows;
///     macOS gets real-time scheduling from CoreAudio
///     and needs no request of ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SoundThreadTask { askOnceOnThisThread(): void {} }
/// ```
#[cfg(not(windows))]
impl SoundThreadTask {
    /// What:
    ///     `fn not_asked() -> SoundThreadTask` makes the empty state used on macOS.
    /// Why:
    ///     The shared callback code needs the same constructor on every non-Linux target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function notAsked(): SoundThreadTask { return new SoundThreadTask(); }
    /// ```
    pub(crate) fn not_asked() -> SoundThreadTask {
        // What:     `SoundThreadTask {}` is the empty state of a system with no request to make.
        // Why:      Keeps the callback code identical to Windows without compiling Windows calls here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new SoundThreadTask();
        // ```
        return SoundThreadTask {};
    }

    /// What:
    ///     `fn ask_once_on_this_thread(&mut self)` does nothing on systems without Windows.
    /// Why:
    ///     CoreAudio on macOS already supplies a real-time render thread,
    ///     so there is no request to make.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askOnceOnThisThread(): void {}
    /// ```
    pub(crate) fn ask_once_on_this_thread(&mut self) {
        // No Windows MMCSS here; the operating system's audio engine owns the thread's scheduling.
    }
}

/// Unit tests of `sound_output_thread_priority`,
/// in the sidecar file `sound_output_thread_priority_tests.rs`.
/// Role of the module:
/// scheduling priority for the sound output callback thread.
#[cfg(test)]
#[path = "sound_output_thread_priority_tests.rs"]
mod tests;
