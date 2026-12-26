# `wfwc-svc` refuses to start from GitHub's Windows runner `D:\` root

## Symptom

The Windows speed test of `wfwc-svc` starts the built service with `run`
from the checkout's `target\debug` folder on `D:\`.
On GitHub's `windows-latest` runner the first start stopped before answering its first `ReadState` question.
GitHub run `51877754347` failed with:

```text
# GitHub run 51877754347, cargo nextest output (cut off at the right)
thread 'a_service_answer_costs_little_beside_an_empty_rust_program' (3956) panicked at tests\how_fast_the_wfwc_service_answers.rs:642:21:
the service ended with exit code: 1 before answering: Error: "refusing to run from D:\\: an ordinary account can replace or re-permission a folder above it"
```

The message names `D:\`,
the drive root above the checkout,
not the service executable or its package folder.

## Root cause

`wfwc-svc run` reaches the common runtime start in
`package/windows-firewall/service-app/src/win/runtime_start.rs:122-131`:

```rust
# package/windows-firewall/service-app/src/win/runtime_start.rs:122-131
pub fn run_runtime(
    event_sender: Sender<RuntimeEvent>,
    event_receiver: Receiver<RuntimeEvent>,
    ready: Option<Sender<()>>,
) -> Result<(), String> {
    acl::ensure_data_folder()?;
    acl::check_data_folder()?;
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    acl::check_program_folder_safe(exe.as_path())?;
```

`check_program_folder_safe` walks every ancestor folder above the program folder.
For each ancestor it reads the DACL through `windows-access-rust`
and asks `ancestor_folder_is_safe` whether an ordinary account could replace that ancestor
(`package/windows-firewall/service-app/src/win/acl.rs:346-368`):

```rust
# package/windows-firewall/service-app/src/win/acl.rs:365-368
        let report: DaclReport = inspect_dacl(path.as_path())?;
        if !ancestor_folder_is_safe(&report) {
            return Err(text::refusing_ancestor_replacement(path_text.as_str()));
        }
```

The shared decision in `package/windows-firewall/windows-access-rust/src/folder_rights.rs:575-585`
refuses an ancestor whose owner is not trusted
or whose DACL grants a direct non-trusted replacement right:

```rust
# package/windows-firewall/windows-access-rust/src/folder_rights.rs:575-585
pub fn ancestor_folder_is_safe(rights: &FolderRights) -> bool {
    return rights.owner_trusted
        && !rights.foreign_unknown_ace
        && !rights.ancestor_foreign_replacer;
}
```

The hosted runner's `D:\` root DACL lets an ordinary account re-permission the root,
so the ancestor check refuses it.
The service's check is deliberate:
the service runs with raised rights and must not run from a folder another account can replace.

The built programs are compiled under the checkout on `D:\`.
The checkout path is `D:\a\Monochromatic\Monochromatic`,
so both the service and any program started beside it sit under that same refused root.

## Verification

The runner was GitHub's `windows-latest` on 2026-12-26.
The test that failed is `package/windows-firewall/service-app/tests/how_fast_the_wfwc_service_answers.rs`.

Run `51877754347` failed on the refusal line quoted under "Symptom".
The test was then changed to copy the built service and the built empty control program
into a temporary folder under `C:\Program Files`,
where Windows owns the ancestors and Program Files with trusted accounts.
The folder and both copied programs receive an Administrators owner and a protected DACL in
`apply_admin_sddl` (`package/windows-firewall/service-app/tests/how_fast_the_wfwc_service_answers.rs:599`)
and `SafeProgramFolder::new` (`package/windows-firewall/service-app/tests/how_fast_the_wfwc_service_answers.rs:687`).
The test removes the folder in `SafeProgramFolder::drop`
(`package/windows-firewall/service-app/tests/how_fast_the_wfwc_service_answers.rs:722`) after the last turn.

Run `51879793218` started the copied service successfully from that folder
and printed its speed measurements on the same runner:

```text
# GitHub run 51879793218, cargo nextest output
package/windows-firewall/service-app: Summary [  15.285s] 314 tests run: 314 passed, 1 skipped
```

The test passed and left no service,
rule or process running.

## Verified workarounds

Copy the built service and the control program into a temporary folder under `C:\Program Files`,
set the folder owner to Builtin Administrators (`S-1-5-32-544`),
apply a protected DACL that lets only SYSTEM and Administrators write it and lets Users read and execute,
and apply the same trusted owner and DACL to both copied programs.
Remove the temporary folder after the test ends.

The tradeoff is that both timed programs run from `C:\Program Files` rather than the checkout's `target` folder,
and the test needs the runner's raised administrator token to create and secure that folder.
Both the subject and the control move together,
so the ratio between their processor cycles stays on the same footing.
The service never installs itself or a Windows service in this test,
and its empty stored state creates no firewall rule.

## What does not work

- Starting the built `wfwc-svc.exe` directly from `target\debug` under `D:\`.
  The service refuses `D:\` before it opens its pipe.
- Widening `D:\` permissions to make the ancestor check pass.
  That would weaken the runner and hide the check that protects an installed service on an ordinary PC.
- Disabling the program-folder check in the service for the test.
  The check is part of what a service start does and must stay in the measured path.

## Upstream filing decision

Nothing to add upstream.
GitHub's hosted Windows runner permission layout is its own environment,
and `wfwc-svc` refuses an unsafe ancestor by design.
The test-side trusted copy solves the test without weakening the service.
No upstream search or filing was made.
