# The `windows` crate makes the job object the worker holds

Not final and not approved.
The owner chose `windows` on 2026-12-21;
this record states the adoption boundary and change plan for that choice.
It changes no product code,
dependency,
configuration or build.
Only the project declares work complete (rule `SGO`).

## Status

- Adoption decided:
  2026-12-21 by the owner's answer in
  [owner answers][owner-answers],
  section `How the owner tries async-prompt, and the two libraries it builds on`.
- Lifecycle phase:
  `Adopted`,
  from the governing skill's section `Adoption boundary`.
- What was done and checked:
  read the governing skill,
  the [vet report][vet-report],
  its [finalist validation record for `windows`][windows-validation],
  and the owner's answer;
  recorded the adopted revision,
  checksum,
  constraints,
  frozen weights,
  ranking,
  rejected alternatives,
  integration boundary,
  migration,
  exit and rollback,
  and revisit triggers;
  updated the vet report's section `Status and lifecycle phase`.
- What is open:
  the Windows worker implementation and PowerShell pipe implementation;
  real interactive PSReadLine prompt validation;
  nested outer job hosts,
  console close events and the start-to-assignment window;
  the transitive license closure;
  a second review by another session;
  the package README and handover still describe the library choice as open or only recommended.

## Adopted candidate and version

- Candidate:
  `windows` `0.101.0`,
  Microsoft's typed Win32 bindings,
  source repository `microsoft/windows-rs`.
- Revision:
  tag `101`,
  commit `ac9f713f12ba61f08ad93636c7b5d602988b8320`,
  commit date 2026-11-30T12:02:41-06:00.
- Crates.io record:
  checksum `fa86febe1d5f623619e56067e9c6f84c368cf94f9f36df738875a0dc5affd752`,
  published 2026-11-30T18:04:55Z,
  license `MIT OR Apache-2.0`.
- Source archive checked in validation:
  tag `101` archive SHA-256
  `772c374c8f0874a76ea6d7705c7cfa3018bda571c689584ff1b2b997f2b7f8c0`.
- Direct dependencies at tag `101`:
  `windows-collections`,
  `windows-core`,
  `windows-future`,
  `windows-numerics`,
  `windows-reference` and `windows-time`,
  all local Microsoft workspace crates at `0.101.0`,
  plus the default `windows-core/proc-macros` feature.
- Transitive local crates at tag `101`:
  `windows-result`,
  `windows-strings`,
  `windows-link`,
  `windows-implement`,
  `windows-interface` and `windows-threading`.
- Catalog position:
  `rust-catalog.toml` already holds `windows = ">=0.101.0"`,
  which `0.101.0` meets without a floor conflict.
- Lock position:
  `package/async-prompt/cli/Cargo.lock` holds `windows-sys` `0.101.0` and `windows-sys` `0.61.2`,
  but holds no `windows` `0.101.0` entry yet.

## Adoption date and authorizing answer

The owner chose on 2026-12-21,
in the question offering "windows (Recommended)",
"windows-sys" and "win-custody",
described in [owner answers][owner-answers],
section `How the owner tries async-prompt, and the two libraries it builds on`:

"windows (Recommended)"

The option's text was:

"Microsoft's typed Win32 bindings.
Pros:
already in the repo's Rust catalog;
returns typed errors;
actively maintained,
with Windows CI;
passed every validation test.
Cons:
about 1.9 million generated lines and six direct dependencies (only Windows builds would compile them);
we still write the create,
assign and close calls ourselves.
It scores first once catalog fit is weighted 3 or more."

The question ranked `windows`,
then `windows-sys`,
then `win-custody`,
and said the vet had a source for only two of its seven weights.
This choice is the separate action request the skill's section `Adoption boundary` waits for.
It also keeps the owner's earlier 2026-12-21 choice
in [owner answers][owner-answers],
section `The worker holds its own job object on Windows`,
that the worker creates the job and assigns itself before starting children.

## Linked vet report and governing skill

- Vet report:
  [doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md][vet-report].
- Finalist validation record:
  [the `windows` validation record][windows-validation].
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`][skill],
  commit `9524be5311bee11b7bde87592be71d759f64db14`,
  dated 2026-12-15T09:50:59-05:00,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Compatibility fingerprint of the vet report:
  `309ac701816422cdeadaebf1a9cfaabfceff42f2833c752706e4c946dc0f49b1`.
- Report status:
  the vet report recommended `win-custody` as its non-final scored result,
  then suspended that recommendation because weights without a source could flip the winner;
  the owner's choice resolved that suspended preference in favor of `windows`,
  and the report's lifecycle phase is now `Adopted`.

## Hard constraints

Hard constraints carried from the vet report:

- H1:
  the worker and every descendant,
  `git` and its children included,
  end when the prompt ends and when the PowerShell host exits or is killed.
- H2:
  the worker and every process it starts are one job object that ends its processes when closed,
  on Windows x86-64.
- H3:
  the job does not need a process number stored by the shell,
  does not change `$!`,
  the background-job count or job control,
  and does not keep a process between prompts.
- H4:
  the source is inspectable,
  the license is compatible with `LGPL-3.0-or-later`,
  and any prebuilt artifact maps to source.
- H5:
  follows the accepted design's prompt cycle:
  one worker per prompt started by the PowerShell hook with asynchronous result output,
  and any extra process or shell change the design does not have is stated for the owner
  before adoption.
- Worker self-assignment constraint of 2026-12-21:
  the worker creates the job and assigns itself before starting children;
  candidates that can only contain children they start exit.

## Frozen weights

The vet report's criteria and weights were frozen before candidate ratings
and apply to every candidate in its ledger.
Hard gates remain outside arithmetic and cannot be offset by points.

- C1:
  Job membership and end at prompt end,
  weight 5.
- C2:
  PowerShell host exit or kill,
  weight 5.
- C3:
  Changes required in the shell hook and the program,
  weight 4.
- C4:
  Fit to the accepted design,
  weight 4.
- C5:
  Dependency surface,
  provenance and source size,
  weight 4.
- C6:
  License and repository dependency policy,
  weight 3.
- C7:
  Upstream tests,
  CI and maintenance,
  weight 3.

Maximum points:
`5 * 4 + 5 * 4 + 4 * 4 + 4 * 4 + 4 * 4 + 3 * 4 + 3 * 4 = 112`.
The full assessment is in the vet report's section `Weighted scoring`.

## Complete ranking and choice

The scored order put `win-custody` first.
The scored order,
from [vet report][vet-report],
section `Complete ranking and adjacent reasons`:

1.  `win-custody` `0.1.7`:
    97/112 = 86.6.
2.  `windows-sys` `0.101.0`:
    93/112 = 83.0.
3.  `windows` `0.101.0`:
    92/112 = 82.1.
4.  `win32job` `2.1.0`:
    91/112 = 81.3.
5.  `shep-tree` `0.25.2`:
    90/112 = 80.4.
6.  `winbelt-core` `0.4.0`:
    82.5/112 = 73.7,
    with C7 low-signal range 81 to 84 earned and 72.3 to 75.0 normalized.
7.  `prick-exec` `2026.1213.0`:
    80/112 = 71.4.
8.  `cosca` `0.11.0`:
    78/112 = 69.6.
9.  `adk-sandbox` `3.0.0`:
    75/112 = 67.0.
10. `firehazard` `0.0.0-2022-09-10`:
    73/112 = 65.2.

Adjacent reasons from the vet report:

- `win-custody` over `windows-sys`:
  both share C1,
  C2 and C4;
  `win-custody` gains two C3 steps from safe current-process assignment,
  while `windows-sys` gains one C5 step from its already-locked single dependency.
- `windows-sys` over `windows`:
  `windows-sys` gains two C5 steps from its much smaller generated and dependency surface,
  while `windows` gains one C3 step for typed wrappers and one C6 step for its catalog entry.
- `windows` over `win32job`:
  `windows` gains two C6 steps from catalog fit,
  while `win32job` gains one C3 step for its safe helper and `windows` loses one C5 step.
- `win32job` over `shep-tree`:
  `win32job` gains one C3 step from its built-in `assign_current_process`,
  while `shep-tree` gains one C6 step from its cleaner catalog position.
- `shep-tree` over `winbelt-core`:
  `shep-tree` gains one C5 step,
  one C6 step and 1.5 C7 steps from its cleaner dependency surface and tested job behavior,
  while `winbelt-core` gains one C3 step from `assign_pid`.
- `winbelt-core` over `prick-exec`:
  `winbelt-core` gains one C3 step from `assign_pid`,
  while `prick-exec` gains 0.5 C7 steps from its active tested workspace.
- `prick-exec` over `cosca`:
  `prick-exec` gains one C3 step and one C5 step from its small job module,
  while `cosca` gains two C7 steps from stronger job integration tests and Windows CI.
- `cosca` over `adk-sandbox`:
  `cosca` gains one C7 step from its stronger job-object tests and Windows test breadth.
- `adk-sandbox` over `firehazard`:
  `firehazard` gains one C5 step from its smaller source tree,
  while `adk-sandbox` gains two C7 steps from current tests,
  Windows CI and active maintenance.

**The owner's choice,
not the arithmetic,
decided.**
The scored order put `win-custody` first and `windows` third,
and the owner chose `windows` on 2026-12-21 against that suspended order.
The option named `windows`'s typed Win32 bindings,
typed errors,
existing catalog fit,
active maintenance with Windows CI,
passed validation,
and its 1.9 million generated lines and six direct dependencies;
it also said `windows` scores first once catalog fit is weighted 3 or more.
This record applies that choice without changing the frozen weights or the vet report's arithmetic.

## Rejected alternatives

Rejected ranked finalists,
with their scores and the vet report's reasons:

- `win-custody` `0.1.7`:
  scored first at 86.6,
  with safe `assign_current_process`,
  kill-on-close limit,
  no extra process,
  one direct dependency matching existing lock versions,
  and strong job and launch tests on Windows CI;
  rejected by the owner's choice because its source carries wider custody APIs,
  its job handle is leaked after self-assignment,
  its project is young with zero issue tracker activity,
  and it lacks catalog entries.
- `windows-sys` `0.101.0`:
  scored second at 83.0,
  with the smallest dependency surface,
  one crate already in the lock,
  direct Win32 declarations,
  and active official maintenance and Windows CI;
  rejected because its raw unsafe FFI,
  manual `BOOL` and structure handling,
  and missing upstream job-object test weigh more than catalog fit for the owner.
  It remains the named fallback for exit and rollback.
- `win32job` `2.1.0`:
  scored fourth at 81.3,
  with a tiny readable safe wrapper,
  built-in `assign_current_process`,
  passing published and tag tests,
  and responsive light maintenance;
  rejected because its `windows` 0.62 dependency sits below the catalog floor,
  `thiserror` is missing from the catalog,
  and it has no safe terminate wrapper or grandchild kill test.
- `shep-tree` `0.25.2`:
  scored fifth at 80.4,
  with a small hand-written crate,
  kill-on-close job tests,
  any-live-handle assignment,
  and a clean disabled-default dependency surface;
  rejected because it has no current-process handle helper,
  missing catalog entries,
  leaky upstream test cleanup,
  and one-maintainer maintenance.
- `winbelt-core` `0.4.0`:
  scored sixth at 73.7,
  with a simple safe `assign_pid` API,
  explicit terminate and drop close,
  and a passing Windows CI;
  rejected because it has no upstream job-object tests,
  several direct dependencies and broad `windows` features,
  two catalog floor conflicts,
  and a one-day-old project with empty trackers.
- `prick-exec` `2026.1213.0`:
  scored seventh at 71.4,
  with a public kill-on-close job module,
  866 passing tests and Windows CI;
  rejected because unsafe `Job::assign` needs an external handle,
  `run` would add a supervisor,
  same-author `prick-core` and several dependencies lack catalog entries,
  and no direct job kill-on-close tree test exists.
- `cosca` `0.11.0`:
  scored eighth at 69.6,
  with the strongest job-object integration tests and Windows CI;
  rejected because it has 223,146 lines of crate source,
  many missing catalog entries,
  undocumented self-assignment that contradicts its suspended-child sequence,
  a need for an external current-process handle,
  and many open issues with one maintainer.
- `adk-sandbox` `3.0.0`:
  scored ninth at 67.0,
  with Windows job tree tests,
  active daily maintenance,
  Apache-2.0 source,
  and an in-process `JobObject`;
  rejected because it is 21,941 lines with unconditional `tokio` and `adk-core`,
  lacks a current-process handle helper,
  has many dependencies absent from the catalog,
  and has maintainer concentration with review-depth concerns.
- `firehazard` `0.0.0-2022-09-10`:
  scored tenth at 65.2,
  with low-level job wrappers and no supervisor;
  rejected because it is dormant,
  has no job tree tests,
  is a 2022 prerelease,
  carries a build script and old `winapi` 0.3,
  and all dependencies are absent from the catalog.

Earlier finalists rejected by the owner's 2026-12-21 self-assignment constraint:

- `PowerShell hook makes the job object`:
  the decision requires the worker itself to create and assign the job,
  reading as ruling out the hook route and the .NET libraries it loads.
- `process-wrap` `11.1.0`,
  `command-group` `5.0.1` and `processkit` `3.3.4`:
  they wrap a spawned child and cannot assign the caller itself,
  so they need a supervisor or launcher process the design does not have.

New candidates rejected because they cannot assign their own process:

- `a3s-sandbox` `0.3.0`,
  `active-rpc-process-tree`,
  `agent-supervisor`,
  `aster-forge-process`,
  `bonsai-windows-process` `0.1.12`,
  `cageforge` `0.15.0`,
  `cargo-gamma-process` `0.9.3`,
  `child-tree` `0.2.5`,
  `cocoon-sandbox`,
  `confinery-sandbox` `0.1.1`,
  `crabpot-windows` `0.11.0`,
  `job-limits` `0.1.0`,
  `leptoskit_plugin_shell`,
  `mcp-reaper-core`,
  `memcordon-platform` `0.5.8-rc.31`,
  `mxc-sdk` `1.3.0`,
  `nanosandbox` `0.4.0`,
  `ovid-native-process`,
  `process-tree-guard`,
  `procstream` `0.9.0`,
  `sandboxrs-windows` `0.1.1`,
  `sunaba` `0.1.2`,
  `sysprims-timeout` `0.7.0`,
  `tauri-kit-sidecar`,
  `tokio-process-tools`,
  `verirun-platform` `0.4.0`,
  `warrantor` `1.0.0`,
  `weavatrix-lsp-client`,
  `windows-spawn` `0.1.0` and
  `with-limits` `0.2.0`.

.NET libraries rejected under the same decision:

- `child-process-guard` `1.5.0`,
  `fs-processes`,
  `job-list-dotnet`,
  `jobobject-net`,
  `jobobject-sharp` `1.1.0`,
  `managed-sandbox`,
  `restricted-process-net` `2.0.0` and
  `windows-job-api` `7.1.0`.

Category mismatches rejected after category screening:

- `go-bindings-win32`,
  `go-winjob`,
  `jobobject-wrapper`,
  `lp-box`,
  `miniature`,
  `opencode-job-shell`,
  `proc-safe`,
  `processconcierge`,
  `tg123-jobobject`,
  `vsoft-process`,
  `win-safesubprocess`,
  `wincage` and
  `pueue`.

Candidates rejected earlier or at screening:

- `kill_tree` `0.2.4`:
  walks the process table and calls `TerminateProcess`,
  creates no job object,
  and cannot end the worker and descendants when the host is killed.
- Hits failing H4 because no licence was found:
  `clopnaz/jobber`,
  `ForNeVeR/jobo`,
  `shayne/go-winpeg`,
  `pierrecoll/createjobobject`,
  `dsh-win-jobd`,
  `agtop` and
  `tcf`.
- Hits failing H4 because of license terms:
  `aretw0/lifecycle`,
  `aretw0/procio`,
  `cuenv-services`,
  `tirith-core`,
  `wht_corulix_process_win32` (AGPL),
  `runmat-process-host` (Business Source License 1.1) and
  `python_memory_limit` (CC-BY-SA-4.0).
- Hits with unavailable required source:
  `aphrody-proc`,
  `subc-jobobject`,
  `cellos-host-windows` and
  `bukowa/w32die`.
- Hits failing H1 or H2:
  `swarmsandbox` (placeholder with no job object),
  `win-nice` and
  `process-governor` (jobs without kill-on-close).
- Standalone applications,
  CLIs and internal components rejected on category mismatch:
  `jobexec`,
  `standby`,
  `jobrun`,
  `lipan-pty`,
  `conmux`,
  `simee`,
  `task-supervisor`,
  `confinery-core`,
  `testguard`,
  `cli-stream`,
  `running-process`,
  `winutil`,
  `rightkit` crate family,
  `tman`,
  `oxmgr`,
  `headroom`,
  `goldshtn/jobrun`,
  `petrroll/jobexec`,
  `processmaster` and
  `runa`;
  `standby`,
  `oxmgr` and
  `tman` make job objects for their own app lifetime but are not components for the design.
- Applications,
  editor or agent components and internal platform components rejected on category mismatch:
  `navigera`,
  `atrium`,
  `nbspec`,
  `electron-job-addon`,
  `agent-execution`,
  `stdiobus`,
  `claude-code-structured-concurrency`,
  `13upto200/zombie-killer-tray`,
  `13upto200/safe-start-for-codex`,
  `srelens`,
  `fastctx`,
  `hiroute`,
  `iokaio/airk`,
  `Cloudgeni-ai/opengeni`,
  `chicodev11/Monolab`,
  `higress-group/HiRoute`,
  `Devolutions/devolutions-gateway`,
  `Justar96/bake`,
  `aubepkg/aube`,
  `pixelash459/discord-audio-bridge`,
  `ainem-m/TotalSegmentatorWrapperForWin` and
  `AayushhMishraa/rewind`.
- Hits whose Windows path has no job object with kill-on-close,
  or only kills by process group,
  PID,
  `TerminateProcess` or `taskkill`:
  `proclease`,
  `terminator`,
  `process-guard-rs`,
  `windows-kill`,
  `androidforge-process`,
  `crosswin`,
  `rust-subprocess`,
  `libsmol-reaper`,
  `rskit`,
  `matrix-host`,
  `lean-rs-host`,
  `rivium`,
  `calcifer`,
  `winpty-rs`,
  `termtrace`,
  `symworx`,
  `supervisor-rs`,
  `horust`,
  `cw-supervise`,
  `fission-command-process`,
  `jig-owned-process`,
  `agent-run-supervisor`,
  `proc-guard`,
  `harper-process-guard`,
  `browserguard`,
  `with_drop`,
  `heimdall-process-hardening`,
  `LittleForker`,
  `Maki-Daisuke/resurrector`,
  `pie527645-cloud/child-proc-guard`,
  `procage`,
  `runbound`,
  `aetheria`,
  `beejmaxx-agent-supervisor`,
  `win-supervisor`,
  `chebum-supervisor`,
  `Kikobeats/kill-process-group`,
  `KamelotWalker/quiet-kill-tree`,
  `happyx94/reap-tree`,
  `SHOTBOTik/win-proc-guard`,
  `Chokqu/trexec` and
  `zeta-process`.
- Wrappers delegating job ownership to another candidate:
  `crumbkit-process`,
  `qubit-command`,
  `tola-subprocess`,
  `offspring`,
  `omnia-sandbox`,
  `snp-proc`,
  `crowsi-process-adapter` and
  `sysprims-pty`.
- `hcsshim` internal `jobobject`:
  a Go internal package other modules cannot import.

The vet report's sections `Newly discovered hits screened out`
and `Registry query hits not entered` hold each candidate's evidence.

## Integration boundary

- Package boundary:
  `windows` is a Windows-only dependency of `package/async-prompt/cli`.
  Declare it under a target-gated dependency so Linux builds compile none of its
  six direct dependencies or generated projections,
  matching the owner's option text that only Windows builds would compile them.
- Features:
  the job-object path uses `Win32_Foundation`,
  `Win32_Security`,
  `Win32_System_JobObjects` and `Win32_System_Threading`.
- Generated surface:
  the whole `windows` crate is 687 files and 1,875,887 generated lines,
  of which `Win32/System/JobObjects/mod.rs` is 809 lines;
  there is no upstream job-object test in the validation guest.
- Calls the project writes itself:
  `CreateJobObjectW(None, PCWSTR::null())`;
  `SetInformationJobObject` with `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`
  and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`;
  `AssignProcessToJobObject(job, GetCurrentProcess())` before starting any child;
  `CloseHandle(job)` when the liveness pipe closes.
  The typed wrappers return `windows_core::Result`.
- Worker boundary:
  the Windows worker creates and holds the job object,
  assigns its own process to it before starting `git status` and tool-version children,
  watches the design's liveness pipe,
  and closes the job handle at prompt end or when the pipe reports the host gone.
  Kill-on-close then terminates the worker and every descendant in the job.
- Hook boundary:
  the PowerShell hook starts the worker as a .NET `Process`,
  reads its standard output with `BeginOutputReadLine()` and `Register-ObjectEvent`,
  and holds the pipe's other end for that prompt;
  closing the pipe at prompt end,
  command start or shell exit ends the worker.
  The hook creates no job object and stores no process number.
- Process topology:
  the job path is synchronous and in-process,
  adds no supervisor process,
  changes no shell job control,
  and matches the worker-self-assignment constraint.
- Known implementation choices still open:
  how the PowerShell hook creates and holds the pipe on Windows,
  and whether the worker's pipe watcher is the only prompt-end path on Windows
  or the shell also closes something job-related.

## Migration

- Current state:
  the PowerShell hook on Windows leaves a plain prompt because the job-object owner
  was not chosen
  (`package/async-prompt/cli/src/hook_for_pwsh/hook_for_pwsh.ps1`),
  and the package README still says the library is being chosen.
  The accepted design now names `windows`
  ([plan][plan],
  section `How it is built`).
  The earlier prototype made one job in the PowerShell hook with `Add-Type` P/Invoke,
  used one session worker,
  and closed the job in an Enter handler;
  it did not cover a pipe,
  one worker per prompt,
  Ctrl+C at the prompt or the start-to-assignment window,
  so it is superseded and not migrated.
- Dependency change:
  add `windows` at the catalog floor `>=0.101.0` under the Windows target dependency,
  with the four job-object features,
  then regenerate `package/async-prompt/cli/Cargo.lock` with Cargo
  and inspect the diff;
  never hand-edit the lockfile.
  The Rust catalog already holds `windows = ">=0.101.0"`,
  so no catalog entry or version-floor conflict is added;
  run the normal `file-enforcer` sync when the manifest changes.
- Worker change:
  add the Windows job module that creates the job,
  sets kill-on-close,
  assigns the worker itself before any child starts,
  and closes the handle at pipe close;
  keep Linux process-group behavior unchanged.
- Hook change:
  replace the Windows plain-prompt branch with the design's worker start,
  asynchronous output read,
  and pipe hold and close at prompt end,
  command start and shell exit;
  keep the Linux PowerShell behavior unchanged.
- Validation change:
  exercise the real worker and hook in a Windows guest,
  including a real interactive PSReadLine prompt cycle,
  nested outer job hosts,
  console close events,
  the start-to-assignment window,
  and Git alive at job close.
- Data migration:
  none.
  Job objects are per prompt,
  the worker keeps no inter-prompt process,
  and no configuration,
  results-folder or shell state changes shape.

## Exit and rollback

- Exit:
  remove the `windows` dependency and its features,
  regenerate the lockfile,
  and replace the Windows job module with another owner.
  The hook's pipe protocol and the worker lifecycle are independent of the crate,
  so the fallback is local to the job module.
- Named fallbacks:
  `windows-sys` `0.101.0`,
  already in `package/async-prompt/cli/Cargo.lock`,
  with direct Win32 declarations and no catalog entry yet;
  or `win-custody` `0.1.7`,
  scored first by the vet,
  with safe self-assignment but missing catalog entries and `file-enforcer` sync.
  Both passed finalist validation and need their own adoption choice before use.
- Rollback of a shipped version:
  revert the Windows job module to the plain-prompt branch and ship the normal release,
  or restore the previous dependency and module state;
  Linux behavior and every stored file are unaffected,
  and no user data migration is needed.
- License and provenance on exit:
  `windows` is `MIT OR Apache-2.0`,
  compatible with `LGPL-3.0-or-later`,
  and pinned to tag `101` and crates.io checksum
  `fa86febe1d5f623619e56067e9c6f84c368cf94f9f36df738875a0dc5affd752`.

## Revisit triggers

- The owner changes priority or weights,
  especially C5 dependency surface or C6 catalog fit;
  the option text notes catalog fit at 3 or more puts `windows` first.
- The Rust catalog floor for `windows` changes,
  or `windows` needs a version,
  feature or dependency outside the catalog,
  or breaks the repository MSRV or Windows toolchain.
- `windows` shows a Windows CI failure,
  job-object API break,
  maintenance decline,
  release gap or abandonment.
- A validated job-object crate supplies safe self-assignment with a smaller source
  and dependency surface,
  or `windows-sys` or `win-custody` gains the catalog entries and evidence that change their standing.
- Real interactive PSReadLine prompt validation,
  nested outer job host testing,
  console close events or the start-to-assignment window finds a gap in `windows`.
- Windows build time or the 1,875,887-line generated tree becomes a measured cost.
- A transitive license closure audit finds a conflict with `LGPL-3.0-or-later`.
- Any revisit starts from the vet report and its validation records,
  not from an automatic rerun of the suspended arithmetic.

[owner-answers]:
  ../../../../doc/decision/owner-answers-of-2026-12-20-a-bash-prompt-side-work-to-pi-and-public-reproduction-repositories.md
[vet-report]:
  ../../../../doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md
[windows-validation]:
  ../../../../doc/audit/tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.finalist-validation/windows.md
[plan]:
  ../../../../doc/planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[skill]:
  ../../../../.agents/skills/choosing-technology/SKILL.md
