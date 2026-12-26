# cpal 0.18.2 on Windows: opening the default output after an endpoint change fails with RPC_E_CHANGED_MODE

**Written by Claude.**
Diagnosed 2026-12-26 from cpal 0.18.2's source and a Windows Server 2025 guest run of the
desktop player.

## Symptom

After a Windows Audio service restart or a default output change,
a fresh attempt to build a stream on the default output fails for the rest of the process:

```text
audio error: build stream: Error { kind: BackendError, message: Some("Failed to build audio client: Cannot change thread mode after it is set. (os error -2147417850)") }
```

cpal's own test program prints the same failure with a shorter context:

```text
Failed to get audio client: Cannot change thread mode after it is set. (os error -2147417850)
```

`-2147417850` is `0x80010106`,
`RPC_E_CHANGED_MODE`.
Every new thread the player starts for an opening fails the same way;
only ending the process removes the failure.
Devices enumerated from `output_devices()` and opened as a concrete endpoint keep working.

## Root cause

cpal registers its own `IMMNotificationClient` for a stream opened on the default device.
Its `OnDeviceStateChanged` and `OnDeviceRemoved` callbacks ask for the current default endpoint
to see whether a replacement exists.
That call initializes COM with a single-threaded apartment on the Windows thread-pool thread
that delivered the callback.
Windows runs `ActivateAudioInterfaceAsync` on those same shared pool threads,
and in a process that has a multithreaded apartment anywhere,
an activation on a pool thread that cpal turned into an STA fails with `RPC_E_CHANGED_MODE`.

1. `default_output_device()` returns a `Device` whose handle is `DefaultOutput`,
   not a concrete endpoint:
   [device.rs:1310-1313](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L1310-L1313)
   and [device.rs:525-530](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L525-L530).

   ```rust
   // src/host/wasapi/device.rs
   pub fn default_output_device() -> Option<Device> {
       // Detect if a default output device exists before creating a `Device` for it.
       current_default_endpoint(Audio::eRender).map(|_| Device::default_output())
   }
   ```

2. Building a stream on `DefaultOutput` activates the virtual render interface
   `DEVINTERFACE_AUDIO_RENDER` through `ActivateAudioInterfaceAsync`:
   [device.rs:571-578](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L571-L578)
   and [device.rs:390-395](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L390-L395).
   The failure is wrapped as `Failed to build audio client` at
   [device.rs:950-952](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L950-L952).

   ```rust
   // src/host/wasapi/device.rs
   DeviceHandle::DefaultOutput => {
       let path = Com::StringFromIID(&Audio::DEVINTERFACE_AUDIO_RENDER)
           .map_err(Error::from)?;
       let _guard = ComString(path);
       activate_audio_interface_sync(path, activation_timeout).map_err(Error::from)?
   }
   ```

3. For a default-device stream cpal registers `DefaultDeviceMonitor` with
   `RegisterEndpointNotificationCallback`:
   [stream.rs:56-85](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/stream.rs#L56-L85).
   Its `OnDeviceStateChanged` and `OnDeviceRemoved` methods call `get_current_default`:
   [stream.rs:120-162](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/stream.rs#L120-L162)
   and [stream.rs:169-178](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/stream.rs#L169-L178).

   ```rust
   // src/host/wasapi/stream.rs
   if is_unavailable && get_current_default(self.flow).is_none() {
       // ...
   }
   ```

4. `get_current_default` calls `current_default_endpoint`,
   whose first statement calls
   `com::com_initialized()`:
   [device.rs:1151-1162](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L1151-L1162).

   ```rust
   // src/host/wasapi/device.rs
   pub(super) fn current_default_endpoint(flow: Audio::EDataFlow) -> Option<Audio::IMMDevice> {
       // Ensure COM is initialised on this thread — callers include notification callbacks on
       // threads that may not have called CoInitialize themselves.
       com::com_initialized();
   ```

5. `com_initialized()` touches a `thread_local!` whose first use calls
   `CoInitializeEx(None, COINIT_APARTMENTTHREADED)`:
   [com.rs:10-23](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/com.rs#L10-L23).
   The guard runs `CoUninitialize` only when the thread exits:
   [com.rs:43-50](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/com.rs#L43-L50).

   ```rust
   // src/host/com.rs
   thread_local!(static COM_INITIALIZED: ComInitialized = {
       unsafe {
           // ...
           let result = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
   ```

6. The notification callbacks run on threads Windows owns,
   not on the thread that called cpal.
   On a thread-pool thread with no COM yet,
   that `CoInitializeEx` succeeds and makes the pool
   thread an STA.
   Thread-pool threads normally do not exit,
   so the guard never runs,
   and the thread stays an
   STA for the life of the process.
   When the process has any multithreaded apartment,
   `ActivateAudioInterfaceAsync` runs its work
   on those same pool threads,
   and a pool thread that cpal already made an STA returns
   `RPC_E_CHANGED_MODE`.
   The fresh caller thread cpal's stream builder runs on is therefore not the thread that fails:
   the shared pool thread is,
   and it stays poisoned.

## Earlier reading that was wrong

The round 1 record of the desktop player said the retry loop hid the error because the next
attempt landed.
That is wrong:
in the 2026-12-26 guest run,
three service restarts while playing gave the error
on every retry from `02:50:18.156390Z` through `02:50:21.488156Z` on fresh threads,
and the log
ended with the player still without an output.
The error lasts until the process ends,
as cpal's issue reports.

## Verification

- Version under test:
  cpal 0.18.2,
  crates.io checksum `6f02e8d0327b42d3e2e4ab2119af397344eb9fc54a34bf0ddeaa1277af8681f1`,
  source commit [e1612d5d9815](https://github.com/RustAudio/cpal/commit/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7)
  (`v0.18.2`).
- Harness:
  the desktop player in a Windows Server 2025 Standard Evaluation guest (4 vCPUs,
  6 GiB) with two QEMU USB audio cards.
  The guest commands restarted `Audiosrv` with `Restart-Service Audiosrv -Force` or changed the
  default endpoint with the guest's audio tool while the player played or was paused,
  then read the player's log.
- Fails cleanly:
  - default output activation after a service restart while paused or playing:
    `Failed to build audio client: Cannot change thread mode after it is set. (os error -2147417850)`
    on each retry,
    for the rest of the process;
  - default output activation after the default output moved.
- Works cleanly:
  - opening a specific concrete endpoint from `output_devices()`:
    cpal activates `DeviceHandle::Specific(device)` with `device.Activate(...)`,
    not
    `ActivateAudioInterfaceAsync`,
    at
    [device.rs:585-590](https://github.com/RustAudio/cpal/blob/e1612d5d98152f8dc2a62e1b51ef7cbf4f7f26b7/src/host/wasapi/device.rs#L585-L590);
  - cpal's own reproduction in the upstream issue opens the default device before the pool is
    poisoned,
    and fails on every later open;
  - the desktop player after this round's mend opens the concrete default endpoint by its own
    id and plays again after each restart and default change.

## Verified workarounds

Consumer-side,
in `package/music-player/desktop-app`:

- `src/output_cpal_windows.rs:185` resolves the current default render endpoint's own id with
  a fresh `IMMDeviceEnumerator` and returns cpal's concrete `Device` with the same id.
- `src/output_cpal_windows.rs:427` registers our own `IMMNotificationClient` that only sets an
  atomic flag and unparks the engine thread when the render console default moves.
  It never calls COM inside the callback,
  so it does not change any pool thread's apartment.
- `src/output_cpal.rs:962` closes the concrete stream when Windows reports the default moved or
  the stream ends,
  and the keeper opens the new default on its own thread.

Tradeoffs:

- A stream opened on a concrete endpoint does not follow the default by itself;
  our watcher must run and rebuild it.
- If registering our watcher fails,
  `Output::new` refuses the output and the keeper retries.
- The cpal device id must equal the Windows endpoint id;
  an enumeration that cannot be read returns no output rather than falling back to cpal's
  virtual default.

## What does not work

- Retrying cpal's default device after a service restart or default change:
  every fresh attempt fails until the process exits.
- Sleeping 1.5 s on the sound-feeding thread and asking Windows for devices twice a second:
  refused in round 2;
  it blocks the sound path and polls while all is well.
- Matching a device's friendly name against cpal's device id:
  cpal's id is the endpoint id,
  not the friendly name,
  so the default was never found.

## Upstream filing decision

Checked `.out-of-scope/` on 2026-12-26:
no file lists cpal,
WASAPI,
or audio as out of scope.

Duplicate and work-in-progress search on 2026-12-26 (UTC):

- `gh search issues --repo RustAudio/cpal "thread mode"` returned issue #1402,
  open,
  titled
  "WASAPI:
  default-device activation fails with RPC_E_CHANGED_MODE after endpoint-notification
  callbacks put thread-pool threads into an STA".
  Its body already names the same call chain and says specific `IMMDevice`s keep working.
- `gh search issues --repo RustAudio/cpal "RPC_E_CHANGED_MODE"` and
  `"ActivateAudioInterfaceAsync"` returned the same issue #1402.
- `gh search prs --repo RustAudio/cpal "thread mode"` and `"RPC_E_CHANGED_MODE"` found closed
  PRs #348 and #597 (older COM-mode changes).
- `gh search prs --repo RustAudio/cpal "1402"` found open PR #1413,
  "fix(wasapi):
  initialize notification threads as MTA",
  updated 2026-12-20T14:02:58Z,
  whose body says "Closes #1402".
- Recent commits on `src/host/com.rs` and `src/host/wasapi/stream.rs` on the default branch were
  read through `gh api repos/RustAudio/cpal/commits?path=...`.

The 6-constraint check:

1. Upstream's fault:
   yes,
   cpal calls `CoInitializeEx` with STA on Windows-owned callback threads.
2. Upstream can fix it:
   yes,
   open PR #1413 is a prototype.
3. Upstream supports the use case:
   yes,
   default output streams on Windows are a supported host.
4. Upstream welcomes contributions:
   yes,
   `CONTRIBUTING.md` allows AI-assisted work with the same
   quality bar and does not ban it.
5. Likely to fix:
   plausible;
   the issue is open and PR #1413 is open with no maintainer rejection
   read.
6. Minimal upstream prototype:
   not made by us;
   PR #1413 already exists on the same cause.

Nothing to add:
issue #1402 already states that concrete devices keep working,
PR #1413 is open
on the cause,
and this session posts nothing anywhere.
