//! Windows-only reads and notifications for the cpal output:
//! the default endpoint's own id,
//! the active endpoints' ids,
//! the Windows Audio service's process id,
//! and Windows' own notice when the default output changes.
// Clippy reads the implement macro's generated bindings at the span of its interface token
// and reports the same token as shadowed by itself; the macro owns those names.
// See doc/troubleshooting/windows-core-implement-clippy-shadow-reuse.md.
#![allow(clippy::shadow_reuse)]

/// What:
///     `Arc` shares the "default moved" flag with Windows' notification callback.
///     `AtomicBool` is read by the engine's thread and written from a Windows thread.
/// Why:
///     The callback runs on a thread Windows owns and only sets a flag and wakes the engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const changed = { value: false }; // shared with the callback
/// ```
use std::sync::Arc;
/// What:
///     `AtomicBool` and `Ordering` are the atomics the callback uses.
/// Why:
///     Two threads touch the flag without a lock.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// What:
///     `Thread` is the engine thread's wake handle.
/// Why:
///     Windows' notification callback wakes the engine with `unpark`.
use std::thread::Thread;

/// What:
///     The raw Win32 calls for services,
///     devices,
///     COM and the audio notification interface.
/// Why:
///     cpal opens the default output through a virtual endpoint whose activation fails after
///     the Windows Audio cache is rebuilt (`Cannot change thread mode after it is set`);
///     reading the concrete default endpoint and its changes needs these calls directly.
use windows::Win32::Foundation::{
    PROPERTYKEY,
    RPC_E_CHANGED_MODE,
};
/// What:
///     `use windows::Win32::Media::Audio::{...};` imports the COM audio endpoint interface:
///     `IMMDevice` is one endpoint whose `GetId` returns its id;
///     `IMMDeviceEnumerator` lists endpoints and reads the current default;
///     `MMDeviceEnumerator` is the class id of the standard enumerator;
///     `IMMNotificationClient` and `IMMNotificationClient_Impl` are the COM callback
///     interface and the trait the `implement` macro generates for it;
///     `EDataFlow` and `ERole` type the callback's flow and role arguments;
///     `eRender` and `eConsole` are the playback flow and console role constants;
///     `DEVICE_STATE_ACTIVE` selects only active endpoints.
/// Why:
///     The player opens the concrete default render endpoint by id and lists active output
///     ids,
///     and it implements the notification callback that sees the default move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///     IMMDevice,
///     IMMDeviceEnumerator,
///     IMMNotificationClient,
///     MMDeviceEnumerator,
///     eRender,
///     eConsole,
///     DEVICE_STATE_ACTIVE,
/// } from "windows-media-audio";
/// ```
use windows::Win32::Media::Audio::{
    DEVICE_STATE_ACTIVE,
    EDataFlow,
    ERole,
    IMMDevice,
    IMMDeviceEnumerator,
    IMMNotificationClient,
    IMMNotificationClient_Impl,
    MMDeviceEnumerator,
    eConsole,
    eRender,
};
/// What:
///     `use windows::Win32::System::Com::{...};` imports the COM bootstrap calls:
///     `CoInitializeEx` puts the calling thread into an apartment and `CoUninitialize` leaves it;
///     `COINIT_APARTMENTTHREADED` is the single-threaded apartment mode;
///     `CoCreateInstance` builds a COM object by class id and `CLSCTX_ALL` accepts any server;
///     `CoTaskMemFree` frees a string Windows allocated.
/// Why:
///     Reading the default endpoint,
///     enumerating endpoints and building the notification client
///     each run inside `with_com`,
///     and `endpoint_id` frees the id that Windows returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///     CoCreateInstance,
///     CoInitializeEx,
///     CoUninitialize,
///     CoTaskMemFree,
///     CLSCTX_ALL,
///     COINIT_APARTMENTTHREADED,
/// } from "windows-com";
/// ```
use windows::Win32::System::Com::{
    CLSCTX_ALL,
    COINIT_APARTMENTTHREADED,
    CoCreateInstance,
    CoInitializeEx,
    CoTaskMemFree,
    CoUninitialize,
};
/// What:
///     `use windows::Win32::System::Services::{...};` imports the service manager calls:
///     `OpenSCManagerW` opens the service control manager,
///     `OpenServiceW` opens the named
///     service,
///     `QueryServiceStatusEx` reads its state and pid,
///     and `CloseServiceHandle` closes
///     either handle;
///     `SC_MANAGER_CONNECT` and `SERVICE_QUERY_STATUS` name the access needed;
///     `SC_STATUS_PROCESS_INFO` selects the status struct that includes the pid;
///     `SERVICE_STATUS_PROCESS` is that struct and `SERVICE_RUNNING` is the running state.
/// Why:
///     `audio_service` reads whether the Windows Audio service runs and its process id,
///     so a
///     restarted service is told from the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///     OpenSCManagerW,
///     OpenServiceW,
///     QueryServiceStatusEx,
///     CloseServiceHandle,
///     SC_MANAGER_CONNECT,
///     SERVICE_QUERY_STATUS,
///     SC_STATUS_PROCESS_INFO,
///     SERVICE_RUNNING,
///     SERVICE_STATUS_PROCESS,
/// } from "windows-services";
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    OpenSCManagerW,
    OpenServiceW,
    QueryServiceStatusEx,
    SC_MANAGER_CONNECT,
    SC_STATUS_PROCESS_INFO,
    SERVICE_QUERY_STATUS,
    SERVICE_RUNNING,
    SERVICE_STATUS_PROCESS,
};
/// What:
///     `PCWSTR` is a pointer to null-terminated UTF-16 text,
///     and `w!` is the macro that turns a
///     literal into that UTF-16 text at compile time.
/// Why:
///     `OnDefaultDeviceChanged` takes the device id as `PCWSTR`,
///     and `audio_service` passes the
///     service name `w!("Audiosrv")` to `OpenServiceW`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PCWSTR is a wide-string pointer; w!("Audiosrv") is a compile-time wide literal
/// ```
use windows::core::{
    PCWSTR,
    w,
};

/// What:
///     cpal's device and host traits,
///     for enumerating concrete output devices and reading one's id.
/// Why:
///     The default endpoint is opened through its own cpal device,
///     not cpal's virtual default.
use cpal::traits::{
    DeviceTrait,
    HostTrait,
};

/// The audio service's state and default-change rule as judging sees them.
use super::{
    AudioService,
    default_output_changed,
};

/// What:
///     Reads one endpoint's own id and frees the string Windows allocated.
/// Why:
///     Both the opened endpoint and the active list are compared by this same id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endpointId(device: IMMDevice): string | undefined
/// ```
fn endpoint_id(device: &IMMDevice) -> Option<String> {
    unsafe {
        let raw = device.GetId().ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.as_ptr().cast()));
        return text;
    }
}

/// What:
///     Reads the current default render endpoint's own id from a fresh enumerator.
/// Why:
///     The endpoint's id is lasting;
///     opening the concrete endpoint by this id avoids cpal's virtual default activation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentDefaultId(enumerator: IMMDeviceEnumerator): string | undefined
/// ```
fn current_default_id(enumerator: &IMMDeviceEnumerator) -> Option<String> {
    unsafe {
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        return endpoint_id(&device);
    }
}

/// What:
///     Initializes COM on this thread as a single-threaded apartment and runs the closure.
/// Why:
///     The apis need COM on the calling thread;
///     a thread another library already put in another apartment is left as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withCom<T>(work: () => T | undefined): T | undefined
/// ```
fn with_com<T>(work: impl FnOnce() -> Option<T>) -> Option<T> {
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if started.is_err() && started != RPC_E_CHANGED_MODE {
            return None;
        }
        let outcome = work();
        if started.is_ok() {
            CoUninitialize();
        }
        return outcome;
    }
}

/// What:
///     Builds a fresh device enumerator and runs the closure with it.
/// Why:
///     A fresh enumerator sees the endpoints after the audio service started again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withEnumerator<T>(work: (enumerator: IMMDeviceEnumerator) => T | undefined): T | undefined
/// ```
fn with_enumerator<T>(work: impl FnOnce(&IMMDeviceEnumerator) -> Option<T>) -> Option<T> {
    return with_com(|| unsafe {
        let enumerator: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        return work(&enumerator);
    });
}

/// What:
///     Opens the endpoint that is the default now by its own id.
/// Why:
///     cpal's default device stands for a virtual endpoint whose activation fails with
///     `Cannot change thread mode after it is set` after the Windows Audio service restarted
///     or the default moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultOutputDevice(host: cpal.Host): cpal.Device | undefined
/// ```
pub(super) fn default_output_device(host: &cpal::Host) -> Option<cpal::Device> {
    let wanted = with_enumerator(current_default_id)?;
    let devices = host.output_devices().ok()?;
    for device in devices {
        let matches = device
            .id()
            .ok()
            .is_some_and(|id| return id.id() == wanted.as_str());
        if matches {
            return Some(device);
        }
    }
    return None;
}

/// What:
///     Reads the own ids of all active output endpoints now.
/// Why:
///     A device is gone when this list no longer holds the id the stream was opened on;
///     an unreadable list is `None`,
///     unknown,
///     and pauses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputIds(): string[] | undefined
/// ```
pub(super) fn output_ids() -> Option<Vec<String>> {
    return with_enumerator(|enumerator| unsafe {
        let collection = enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .ok()?;
        let count = collection.GetCount().ok()?;
        let mut ids = Vec::with_capacity(count as usize);
        for index in 0..count {
            let Ok(device) = collection.Item(index) else {
                continue;
            };
            if let Some(id) = endpoint_id(&device) {
                ids.push(id);
            }
        }
        return Some(ids);
    });
}

/// What:
///     Reads the Windows Audio service's state and process id.
/// Why:
///     A service that restarted has another process id,
///     and a stopped service has none,
///     so a device gone then was not pulled out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audioService(): AudioService | undefined
/// ```
pub(super) fn audio_service() -> Option<AudioService> {
    unsafe {
        let manager = OpenSCManagerW(None, None, SC_MANAGER_CONNECT).ok()?;
        let service = OpenServiceW(manager, w!("Audiosrv"), SERVICE_QUERY_STATUS).ok();
        let outcome = match service {
            Some(opened) => {
                let mut status = SERVICE_STATUS_PROCESS::default();
                let mut needed: u32 = 0;
                let bytes = std::slice::from_raw_parts_mut(
                    (&mut status as *mut SERVICE_STATUS_PROCESS).cast::<u8>(),
                    std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
                );
                let read =
                    QueryServiceStatusEx(opened, SC_STATUS_PROCESS_INFO, Some(bytes), &mut needed);
                let _ = CloseServiceHandle(opened);
                match read {
                    Ok(()) => {
                        let state = if status.dwCurrentState == SERVICE_RUNNING {
                            AudioService::Running(status.dwProcessId)
                        } else {
                            AudioService::NotRunning
                        };
                        Some(state)
                    }
                    Err(_) => None,
                }
            }
            None => None,
        };
        let _ = CloseServiceHandle(manager);
        return outcome;
    }
}

/// The COM object Windows calls when an output endpoint's state changes.
///
/// What:
///     `DefaultChanged` holds the flag and the engine thread handle the callback touches.
/// Why:
///     A concrete endpoint stream does not follow the default output by itself;
///     Windows' default-change notice makes the player rebuild its stream on the new default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DefaultChanged implements IMMNotificationClient {
///   constructor(changed: { value: boolean }, worker: WorkerRef) {}
/// }
/// ```
#[windows::core::implement(windows::Win32::Media::Audio::IMMNotificationClient)]
struct DefaultChanged {
    /// Set when the default render output moved.
    changed: Arc<AtomicBool>,
    /// Wakes the engine thread to look at the output.
    worker: Thread,
}

/// What:
///     The `IMMNotificationClient` methods Windows calls:
///     only a default-output move does anything;
///     the rest are silent.
/// Why:
///     A callback must not block or call COM itself,
///     so it sets a flag and unparks the engine.
impl IMMNotificationClient_Impl for DefaultChanged_Impl {
    /// What:
    ///     Notes a move of the console role's output and wakes the engine.
    /// Why:
    ///     A stream opened on a concrete endpoint keeps playing on the old device,
    ///     so this notice is how a later default change moves the sound.
    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        role: ERole,
        _device_id: &PCWSTR,
    ) -> windows::core::Result<()> {
        if default_output_changed(flow == eRender, role == eConsole) {
            self.changed.store(true, Ordering::Release);
            self.worker.unpark();
        }
        return Ok(());
    }

    /// What:
    ///     Ignores a device's state change.
    /// Why:
    ///     A stream on the opened device gets its own error callback when that device goes.
    fn OnDeviceStateChanged(
        &self,
        _device_id: &PCWSTR,
        _state: windows::Win32::Media::Audio::DEVICE_STATE,
    ) -> windows::core::Result<()> {
        return Ok(());
    }

    /// What:
    ///     Ignores a device being added.
    /// Why:
    ///     Only the default output matters to the open stream.
    fn OnDeviceAdded(
        &self,
        _device_id: &PCWSTR,
    ) -> windows::core::Result<()> {
        return Ok(());
    }

    /// What:
    ///     Ignores a device being removed.
    /// Why:
    ///     The open device's stream error reports its own loss.
    fn OnDeviceRemoved(
        &self,
        _device_id: &PCWSTR,
    ) -> windows::core::Result<()> {
        return Ok(());
    }

    /// What:
    ///     Ignores a property change on a device.
    /// Why:
    ///     Friendly names and properties do not move the sound.
    fn OnPropertyValueChanged(
        &self,
        _device_id: &PCWSTR,
        _key: &PROPERTYKEY,
    ) -> windows::core::Result<()> {
        return Ok(());
    }
}

/// What:
///     A registered Windows notification callback for default-output changes.
///     It unregisters the callback when dropped.
/// Why:
///     The player learns of a default change from Windows' own notification,
///     never by asking again and again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DefaultWatch {
///   constructor(enumerator: IMMDeviceEnumerator, client: IMMNotificationClient) {}
/// }
/// ```
pub(super) struct DefaultWatch {
    /// The enumerator the callback was registered with.
    enumerator: IMMDeviceEnumerator,
    /// The registered callback.
    client: IMMNotificationClient,
}

/// What:
///     Marks the watch safe to move between threads.
/// Why:
///     The callback is agile and only touches atomics and a thread handle;
///     the enumerator is used only to unregister in `Drop`,
///     after COM is initialized on that thread.
unsafe impl Send for DefaultWatch {}

/// What:
///     Unregisters the callback so Windows no longer calls it after the output is gone.
/// Why:
///     A later default change must not wake a closed output or touch a freed flag.
impl Drop for DefaultWatch {
    /// What:
    ///     Initializes COM on this thread and unregisters the callback.
    /// Why:
    ///     `Drop` may run on the closing thread,
    ///     which has not initialized COM yet.
    fn drop(&mut self) {
        unsafe {
            let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(&self.client);
            if started.is_ok() {
                CoUninitialize();
            }
        }
    }
}

/// What:
///     Registers a callback that wakes `worker` and sets `changed` when the default output moves.
/// Why:
///     A stream opened on a concrete endpoint does not follow the default by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function watchDefault(worker: WorkerRef, changed: { value: boolean }): DefaultWatch | undefined
/// ```
pub(super) fn watch_default(
    worker: Thread,
    changed: Arc<AtomicBool>,
) -> Option<DefaultWatch> {
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        if started.is_err() && started != RPC_E_CHANGED_MODE {
            return None;
        }
        let watch = (|| -> Option<DefaultWatch> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let client: IMMNotificationClient = DefaultChanged {
                changed,
                worker,
            }
            .into();
            enumerator
                .RegisterEndpointNotificationCallback(&client)
                .ok()?;
            return Some(DefaultWatch {
                enumerator,
                client,
            });
        })();
        if watch.is_none() && started.is_ok() {
            CoUninitialize();
        }
        return watch;
    }
}
