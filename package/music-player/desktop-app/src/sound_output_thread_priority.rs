//! Scheduling priority for the Windows sound output callback thread.
//!  On Windows the thread cpal creates to hand samples to WASAPI asks Windows'
//!  Multimedia Class Scheduler Service (MMCSS) for the "Pro Audio" task once,
//!  on the callback thread itself.
//!  MMCSS gives that thread the High scheduling category Windows reserves for sound work.
//!  When Windows refuses,
//!  one line is logged and the thread keeps the normal priority it had.
//!  Playback never fails because of the request.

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

/// What:
///     `fn refusal_line(code: u32) -> String` makes the one log line for a refusal by Windows.
///     `code` is the unsigned 32-bit Windows error value (`HRESULT`);
///     `u32` lets it print as one unsigned hexadecimal word,
///     and `u64` would add unused width.
/// Why:
///     A refusal must leave exactly one log line naming the code and saying the sound keeps ordinary priority;
///     keeping the text separate lets a test check it without a sound device or Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusalLine(code: number): string {
///   return `Windows refused the sound thread's priority (HRESULT ${toHex(code)}); the sound plays at the normal priority`;
/// }
/// ```
fn refusal_line(code: u32) -> String {
    // What:     `format!(...)` builds the text with `{code:#010x}` as a zero-padded `0x` hexadecimal word.
    // Why:      The one line names the HRESULT and tells the reader the song still plays at normal priority.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Windows refused ... ${hex} ... normal priority`;
    // ```
    return format!(
        "Windows refused the sound thread's priority (HRESULT {code:#010x}); the sound plays at the normal priority"
    );
}

/// What:
///     `fn ask_windows_for_sound_scheduling() -> Result<HANDLE, u32>` asks Windows'
///     Multimedia Class Scheduler Service for the "Pro Audio" task on the calling thread.
///     `Err` carries the Windows error value as unsigned 32-bit hexadecimal input for `refusal_line`.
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
/// Why:
///     Each opened stream gets a fresh callback closure on its own cpal thread,
///     so each new thread asks once and reverts on that thread when cpal drops the closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SoundThreadTask { asked = false; task: Handle | null = null; }
/// ```
#[cfg(windows)]
pub(crate) struct SoundThreadTask {
    /// Whether this callback thread already asked,
    /// so a refusal is not logged on every callback.
    asked: bool,
    /// The MMCSS task handle while Windows holds the thread,
    /// or `None` before asking or after refusal.
    task: Option<HANDLE>,
}

/// What:
///     `unsafe impl Send for SoundThreadTask {}` promises the compiler that this value may move to another thread,
///     which it does not assume for a type that holds a raw Windows handle.
/// Why:
///     cpal takes the callback closure on the engine's thread and moves it into the thread it makes for the sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: a TypeScript value never changes threads
/// ```
// SAFETY: when the closure moves it holds no handle yet; the handle is created by the callback thread itself,
// the closure is never moved again while it runs, and `Drop` reverts it on that same thread.
#[cfg(windows)]
unsafe impl Send for SoundThreadTask {}

/// What:
///     `impl SoundThreadTask` gives the callback thread its one-time request.
/// Why:
///     `output_cpal.rs` creates one before each Windows stream's callback closure and calls it inside that closure.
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
    ///   if (answer.ok) this.task = answer.handle;
    ///   else log.warn(refusalLine(answer.code));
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
        // What:     `match ask_windows_for_sound_scheduling()` turns the two answers into actions here:
        //           `Ok(handle)` keeps the task handle, `Err(code)` logs the one refusal line.
        // Why:      The match is the whole decision; acceptance and refusal both let playback continue.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = askWindowsForSoundScheduling();
        // if (answer.ok) this.task = answer.handle;
        // else log.warn(refusalLine(answer.code));
        // ```
        match ask_windows_for_sound_scheduling() {
            // What:     `Ok(handle)` stores the task handle so `Drop` can revert it on this thread.
            // Why:      Only an accepted request has a task to revert; a refusal leaves the thread at ordinary priority.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.task = answer.handle;
            // ```
            Ok(handle) => self.task = Some(handle),
            // What:     `Err(code)` formats the refusal line with `refusal_line` and writes it once at warning level.
            //           `tracing::warn!` writes one log event, so it stays one line.
            // Why:      The person's log shows why the thread kept ordinary priority.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // log.warn(refusalLine(answer.code));
            // ```
            Err(code) => {
                let line = refusal_line(code);
                tracing::warn!("{line}");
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

/// Unit tests of the refusal line,
/// in the sidecar file `sound_output_thread_priority_tests.rs`.
/// Role of the module:
/// scheduling priority for the Windows sound output callback thread.
#[cfg(test)]
#[path = "sound_output_thread_priority_tests.rs"]
mod tests;
