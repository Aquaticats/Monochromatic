//! Holds the named Windows mutex that setup and removal check before touching the player's files.

/// Import the Windows handle type and the call that closes it when the guard drops.
/// What:
///     `CloseHandle` releases a kernel object handle,
///     and `HANDLE` is the raw pointer wrapper the `windows` crate uses for one.
///     Siblings include file and event handles,
/// all the same pointer wrapper.
/// Why:
///     The guard closes its mutex handle when `main` returns,
///     so the running player holds the name only while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct equivalent: the runtime closes handles at process exit.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};

/// Import the call that creates or opens the named mutex.
/// What:
///     `CreateMutexW` creates a named mutex,
/// or opens the existing one of that name,
///     and returns its handle.
/// Why:
///     Setup and the uninstaller check for a mutex with this name through Inno Setup's `AppMutex`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // kernel.createMutex("Monochromatic.MusicPlayer.Running")
/// ```
use windows::Win32::System::Threading::CreateMutexW;

/// Import the wide-string pointer type and its owning helper.
/// What:
///     `PCWSTR` is a pointer to NUL-terminated UTF-16 text,
///     and `HSTRING` owns a UTF-16 copy that keeps its pointer alive for the call.
///     The sibling `PCSTR` is the 8-bit Windows text pointer.
/// Why:
///     `CreateMutexW` takes a `PCWSTR`;
///     using `HSTRING` avoids writing the NUL terminator by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const name = new WideString("Monochromatic.MusicPlayer.Running");
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `pub struct HeldSetupMutex` owns the open handle of the setup mutex.
///     Its sibling is a bare `HANDLE`,
///     which would never close the handle when dropped.
/// Why:
///     Keeping the handle in a guard lets `main` hold the mutex while the player runs
///     and release it when `main` returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldSetupMutex { readonly handle: number; }
/// ```
pub struct HeldSetupMutex {
    /// What:
    ///     `handle: HANDLE` is the open mutex handle returned by `CreateMutexW`.
    ///     Its sibling `isize` is the bare integer form.
    /// Why:
    ///     `Drop` needs the handle to close it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // private handle: number;
    /// ```
    handle: HANDLE,
}

/// What:
///     `impl Drop for HeldSetupMutex` runs `CloseHandle` when the guard leaves `main`.
/// Why:
///     The system closes handles at process exit anyway,
///     and closing at the end of `main` releases the mutex as soon as the player stops serving a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The process exit closes the handle; there is no Dispose.
/// ```
impl Drop for HeldSetupMutex {
    /// What:
    ///     `fn drop(&mut self)` closes the mutex handle held in `self.handle`.
    /// Why:
    ///     The mutex must disappear when the player has finished.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // no direct equivalent
    /// ```
    fn drop(&mut self) {
        // What:     `CloseHandle(self.handle)` closes the kernel handle; its `Result` is checked
        //           with `if let Err(error)` so a failure is logged rather than silently discarded.
        // Why:      Process exit closes it even if this fails, but logging keeps a surprise visible.
        // Gotcha:   `CloseHandle` is `unsafe` because the handle must be one this process owns and
        //           has not closed already; the guard's owner does not clone the handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { closeHandle(handle); } catch (error) { log.debug({ error }); }
        // ```
        if let Err(error) = unsafe { CloseHandle(self.handle) } {
            tracing::debug!(%error, "closing the setup mutex handle failed");
        }
    }
}

/// What:
///     `pub fn hold() -> Option<HeldSetupMutex>` creates or opens the named setup mutex and keeps it
///     open in the returned guard,
///     or returns `None` when Windows refuses.
///     `Option<HeldSetupMutex>` is either a guard or nothing,
///     the sibling of a `Result` that would carry the error type.
/// Why:
///     Setup and the uninstaller ask the person to close a running player when this mutex exists,
///     so the player holds it from startup until it returns from `main`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hold(): HeldSetupMutex | undefined {
///   try { return new HeldSetupMutex(createMutex(WINDOWS_SETUP_MUTEX)); }
///   catch (error) { log.warn({ error }); return undefined; }
/// }
/// ```
pub fn hold() -> Option<HeldSetupMutex> {
    // What:     `HSTRING::from(crate::identity::WINDOWS_SETUP_MUTEX)` copies the name into a
    //           UTF-16 buffer with a NUL terminator; `PCWSTR(buffer.as_ptr())` lends its pointer
    //           to the Win32 call.
    // Why:      `CreateMutexW` takes UTF-16 text and does not keep the pointer after returning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = new WideString(WINDOWS_SETUP_MUTEX);
    // ```
    let wide = HSTRING::from(crate::identity::WINDOWS_SETUP_MUTEX);
    // What:     `CreateMutexW(None, false, PCWSTR(wide.as_ptr()))` creates or opens the named
    //           mutex with default security and asks for no initial ownership.
    //           `None` means no security attributes; `false` leaves ownership free so any later start
    //           can still open the same name.
    // Why:      Inno Setup's `AppMutex` checks whether a mutex of this name exists, not who owns it.
    // Gotcha:   The call is `unsafe` because it passes a raw pointer; `HSTRING` keeps the buffer
    //           alive across the call. A second player opening the same name gets another handle to
    //           the same object, which is intended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createMutexW(null, false, PCWSTR(wide.ptr));
    // ```
    let created = unsafe { CreateMutexW(
        None,
        false,
        PCWSTR(wide.as_ptr()),
    ) };
    // What:     `match created` takes the handle from `Ok` and wraps it in `Some(HeldSetupMutex { handle })`,
    //           or logs the error from `Err` and returns `None`.
    // Why:      A mutex failure must not stop the player from starting, but a wrapper hides nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (created.ok) return new HeldSetupMutex(created.value);
    // log.warn({ error: created.error }); return undefined;
    // ```
    return match created {
        Ok(handle) => Some(HeldSetupMutex {
            handle,
        }),
        Err(error) => {
            tracing::warn!(%error, "the setup mutex could not be opened; setup will not see this player");
            None
        }
    };
}

/// What:
///     `#[cfg(test)] #[path = "windows_setup_mutex_tests.rs"] mod tests;` declares the sidecar tests.
/// Why:
///     The tests check the guard creates and releases the named mutex on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./windows_setup_mutex.unit.test";
/// ```
#[cfg(test)]
#[path = "windows_setup_mutex_tests.rs"]
mod tests;
