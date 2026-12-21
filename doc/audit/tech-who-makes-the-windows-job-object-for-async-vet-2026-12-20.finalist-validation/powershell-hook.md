# Finalist validation: the PowerShell hook making the Windows job object

Unapproved and non-final.
This is one finalist's evidence record for
[`tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md`](../tech-who-makes-the-windows-job-object-for-async-vet-2026-12-20.md).
It recommends nothing and scores nothing.
Only the project declares work complete (rule `SGO`).

## Report metadata

- Candidate:
  the project's own PowerShell hook that makes the Win32 job object through `Add-Type`,
  as recorded in
  [`repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md`](../../planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md).
  No upstream repository,
  upstream test suite or CI exists for this candidate.
- Governing skill:
  [`.agents/skills/choosing-technology/SKILL.md`](../../../.agents/skills/choosing-technology/SKILL.md)
  at commit `9524be5311bee11b7bde87592be71d759f64db14`,
  SHA-256 `2ef488429a6e61b3f714e3298532c70a847d4f9fed780f19b3059adabb36c0df`.
- Required design:
  [`async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md`](../../planning/async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md),
  section `When a prompt starts and ends`.
- Started:
  2026-12-20T20:08:40-05:00.
- Last updated:
  2026-12-20T20:38:00-05:00.
- What was done and checked:
  the execution manifest was written before the first guest command;
  the prototype's PowerShell and its Win32 calls were read;
  one local `mvm` Windows guest was created,
  set up,
  used for nine consumer-boundary runs three each for pipe close,
  normal PowerShell exit and external PowerShell kill,
  and destroyed;
  validation results are recorded under section `Runs and observations`.
- What is open:
  the Enter key handler paths and per-prompt job lifecycle were not exercised;
  scoring and recommendation,
  which this record does not do.

## Execution manifest

Written 2026-12-20T20:10:00-05:00 before the first guest command.

### Candidate and source pin

- Candidate:
  the project's own PowerShell hook making the Win32 job object through `Add-Type` C# P/Invoke declarations,
  pinned to the repository working tree at commit `ca12374411fce729287da6229435dfb0ab1661f0`
  and to the prototype record
  `doc/planning/bash-prompt-to-replace-starship-evidence/repaint-of-a-prompt-in-powershell-on-windows-2026-12-20.md`
  at SHA-256 `ae7fe4e4b358b768842a899fdb961931a8900a6f1f8f6be1a7d8e0220ae0a97c`.
- Candidate source ranges read and embedded verbatim in the guest session script:
  the `Add-Type` C# `PrototypeJob` class at lines 1471 to 1564,
  the `Process.Start` and `AssignProcessToJobObject` sequence at lines 1594 to 1596,
  and the `TerminateJobObject` and `CloseHandle` sequence at lines 1688 to 1692.
- Upstream tests and CI:
  none exist.
  The candidate has no upstream repository and no upstream suite;
  the prototype record is its only source and evidence.
  There is therefore no upstream CI-equivalent task to run,
  and that omission is recorded here with its reason.
- Guest tools,
  pinned by URL,
  size and SHA-256 before download:
  - PowerShell 7.7.1:
    `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.zip`,
    115465936 bytes,
    SHA-256 `8f4c3878c8da9a5a599c23294fd585ab3c4269a4ec140cf18b7904cdca132a48`;
  - PowerShell release hash file:
    `https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/hashes.sha256`,
    4708 bytes,
    SHA-256 `cafacbe60686c8cec1b024ca160050fe2441bcb8163aa16d65e10697d8eb0966`;
  - MinGit 2.56.1.2:
    `https://github.com/git-for-windows/git/releases/download/v2.56.1.windows.2/MinGit-2.56.1.2-64-bit.zip`,
    52686313 bytes,
    SHA-256 `e9a9cad9be796c049d2bf709aadb728d85615011675b8e0c67548bda66f30d28`.
  The sizes and digests came from `gh api` release metadata read before this manifest was written.

### Files inspected to establish the command tree

- The prototype record:
  lines 1 to 180,
  990 to 1310,
  and 1440 to 1720.
- The vet report whole,
  with its cited lines and evidence.
- The accepted design sections `When a prompt starts and ends`,
  `Each shell`,
  `How it is built` and `Not decided`.
- `package/mvm/cli/README.md`,
  `package/mvm/cli/src/template-windows.ts`,
  `package/mvm/cli/src/exec-shell.ts`,
  `package/mvm/cli/src/guest-exec.ts`,
  `package/mvm/cli/src/create.ts`,
  `package/mvm/cli/src/domain-xml-builders.ts`,
  and `package/mvm/cli/src/assert-a-local-name-is-free.ts`,
  to establish the guest create,
  exec,
  push and destroy boundary.
- Microsoft Learn pages consulted for the observation and job APIs:
  `Job Objects`,
  `IsProcessInJob`,
  `QueryInformationJobObject` and `AssignProcessToJobObject`.
- There is no build script,
  no lifecycle script,
  no source archive and no generated code in the candidate:
  the candidate is the embedded C# and PowerShell text.

### Exact top-level commands

Host commands,
all in `~/Monochromatic` through this repository's launcher,
each in a `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no` scope sized `CPUQuota=150%`,
`MemoryMax=3G`,
`TasksMax=1024` and `IOWeight=1`,
under the step deadline recorded beside it:

- `./node_modules/.bin/launcher exec -- mvm --backend libvirt create --image windows --vcpus 2 --memory 6 --screen off valjob-pwsh-hook-1`
  (deadline 15 min for the template boot);
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt list`
  (to confirm the guest exists,
  and again after destroy);
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt push valjob-pwsh-hook-1 <host path> <guest path>`
  for the small harness scripts;
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt exec valjob-pwsh-hook-1 "<powershell command>"`
  for setup,
  for each run and for reading logs back;
- `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy valjob-pwsh-hook-1`
  (deadline 5 min),
  never `destroy --all`,
  `update` or `remove-template`.

Guest commands,
run through `mvm exec`:

- `& 'C:\valjob\scripts\setup.ps1'`:
  creates `C:\valjob`,
  downloads the three guest tool files with `curl.exe`,
  verifies each with `Get-FileHash`,
  expands PowerShell into `C:\valjob\pwsh` and MinGit into `C:\valjob\git`,
  creates the throwaway repository `C:\valjob\repo` with its submodule `C:\valjob\subrepo` using `git init`,
  `git add`,
  `git commit` and `git -c protocol.file.allow=always submodule add file:///C:/valjob/subrepo sub`,
  runs plain `git status --porcelain=v2` once as a smoke check,
  records tool versions,
  and adds an in-guest Windows Firewall outbound block rule for the run phase.
- For each ending and repetition:
  `& 'C:\valjob\pwsh\pwsh.exe' -NoLogo -NoProfile -File 'C:\valjob\scripts\drive-ending.ps1' -Case '<ending>' -Run '<n>'`.
- Reading results back from `C:\valjob\runs\<case>-<n>` and `C:\valjob\logs`.

### Commands the runs can reach

- `Add-Type` compiles the embedded C# classes in the guest with PowerShell's bundled compiler.
  The candidate class calls `kernel32.dll` `CreateJobObject`,
  `SetInformationJobObject`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and `CloseHandle`.
  Observation-only C# classes call `QueryInformationJobObject` with
  information class 3 (`JobObjectBasicProcessIdList`) and `IsProcessInJob` with a null job handle;
  they are labelled observation code in the guest scripts and are not part of the candidate.
- `pwsh.exe` runs the stand-in worker script,
  the child script and the long-running grandchild script.
- .NET `System.Diagnostics.Process` starts the worker,
  child,
  grandchild and git;
  `System.IO.Pipes.NamedPipeServerStream` and `NamedPipeClientStream` carry the design's pipe.
- MinGit `git.exe` runs plain `git status --porcelain=v2` in the throwaway
  repository and may start its own child git processes for the submodule.
- PowerShell cmdlets and .NET calls used by the harness:
  `Start-Process`,
  `Stop-Process`,
  `Get-Process`,
  `Get-CimInstance Win32_Process`,
  `Get-FileHash`,
  `Expand-Archive`,
  `New-Item`,
  `Get-Content`,
  `Start-Sleep`,
  `ConvertTo-Json`,
  `ConvertFrom-Json`,
  `WriteAllText`,
  `AppendAllText`.
- No package manager,
  no build script,
  no registry access and no network call in the candidate or harness run phase.

### Expected reads, writes, subprocesses, network endpoints and outputs

- Reads:
  guest `C:\valjob\pwsh`,
  `C:\valjob\git`,
  `C:\valjob\repo`,
  `C:\valjob\subrepo` and `C:\valjob\scripts`;
  the host checkout for reading this repository's docs and mvm source;
  no host home directory is mounted in the guest except the per-VM mvm shared folder at `Z:\`,
  which the scripts do not use.
- Writes:
  guest `C:\valjob\downloads`,
  `C:\valjob\pwsh`,
  `C:\valjob\git`,
  `C:\valjob\repo`,
  `C:\valjob\subrepo`,
  `C:\valjob\runs\<run>`,
  `C:\valjob\logs`;
  host scratch `~/temp/agent/validate-windows-job-object-powershell-hook-1-scratch`
  and its `keep/` folder for logs and measurements;
  the one evidence file in this repository.
- Subprocesses:
  session `pwsh` starts worker `pwsh`;
  worker starts child `pwsh` and plain `git status --porcelain=v2`;
  child starts grandchild `pwsh`;
  setup starts `curl.exe`,
  `Expand-Archive`,
  `pwsh --version` and `git --version`;
  the driver starts the session and observes processes;
  the driver kills tracked leftovers by recorded PID when an ending does not end them.
- Network endpoints:
  guest downloads only during setup from `github.com` and `release-assets.githubusercontent.com` over HTTPS;
  the outbound block rule follows the downloads inside the guest;
  no inbound access is requested;
  host `gh api` metadata reads against `api.github.com` were read-only and preceded this manifest.
- Outputs:
  per-run `result.json`,
  session,
  worker and child logs,
  process snapshots with first and last seen times,
  job PID membership and end-time tables;
  those needed as evidence are copied into the host scratch `keep/` folder and summarized in this file.

### VM image and isolation

- Backend and boundary:
  this repository's `mvm --backend libvirt`,
  as the task requires,
  one guest named `valjob-pwsh-hook-1`,
  2 vCPUs,
  6 GiB of memory,
  `--screen off`,
  the default 40G disk,
  and the default `user` network device (QEMU SLIRP,
  outbound only),
  needed for the guest's own tool downloads.
- Image:
  the local mvm Windows template `~/.cache/mvm/images/template-windows.qcow2`,
  7471824896 bytes,
  mtime 2026-12-18 20:14 local,
  baked from Windows Server 2025 Standard Evaluation,
  Windows NT 10.0.26100.0 (verified inside the guest).
  The SHA-256 of the 7.4 GiB template was not computed;
  recorded as a deviation.
- Credentials and environment:
  no ambient credentials passed to the guest;
  the guest uses its own Administrator profile and the throwaway `C:\valjob`;
  no host home or repository mount;
  no host environment printed;
  host Git is run only as plain `git`;
  no third-party code runs on this host and nothing is installed here.
- Resource and wall-clock ceilings:
  host scopes sized as stated above;
  guest scripts bound readiness at 45 s,
  each observation window at 12 s,
  and cleanup at 10 s;
  host mvm commands have the step deadlines stated above.
- Deviations from the skill's isolation defaults:
  memory is 6 GiB and CPUs are 2 because the task requires a Windows guest of
  that size;
  the guest keeps its user-mode network device after the download phase but gets
  an in-guest outbound block rule for the runs,
  and the harness performs no network I/O;
  a failed rule is recorded and the scripts still make no network call;
  the VM template digest is not computed;
  no container is used because a local Windows guest is required.

### Amendment 1: host session daemon failure and private daemon

Written 2026-12-20T20:12:00-05:00 after the first `mvm create` attempt failed
before any candidate code ran.

- Attempt:
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt create
  --image windows --vcpus 2 --memory 6 --screen off valjob-pwsh-hook-1` in the capped scope,
  at 2026-12-21T01:09:39Z.
  It exited 1:
  `virsh ... start mvm-valjob-pwsh-hook-1` reported `Failed to connect to '.../fs0-fs.sock': Connection refused`.
  The whole output is kept at `keep/failures/mvm-create-1-stdout.txt` and `keep/failures/mvm-create-1-stderr.txt`,
  and the virtiofsd log at `keep/failures/mvm-valjob-pwsh-hook-1-fs0-virtiofsd.log`,
  written once.
- Diagnosis:
  the virtiofsd log held
  `sandbox: couldn't setup id mappings: write to uid map failed: newuidmap: write to uid_map failed: Operation not permitted`.
  Measured on the host:
  the shared `mvm-libvirt-session.service` has `MainPID=0`
  and mvm answered through a leftover `virtqemud` process
  (pid 3604598) started by another run's scope whose `/proc/3604598/uid_map` is
  `1000 1000 1` instead of the host mapping,
  so `newuidmap` cannot map the subordinate uid range.
  This run does not stop another run's process or the shared unit.
- Failed guest cleanup:
  the partial domain and folder left by the failed create were removed with
  `./node_modules/.bin/launcher exec -- mvm --backend libvirt destroy valjob-pwsh-hook-1`,
  exit 0.
- Workaround:
  this run starts its own `/usr/bin/virtqemud --timeout=10800` as
  transient user service `valjob-pwsh-hook-1-virtqemud` in `agent-work.slice`,
  with `CPUQuota=200%`,
  `MemoryMax=8G`,
  `TasksMax=1024`,
  `IOWeight=1`,
  `RuntimeMaxSec=10800`,
  and `XDG_RUNTIME_DIR` set to the run scratch root
  (short enough for libvirt's unix socket paths).
  Every mvm command then runs with `DBUS_SESSION_BUS_ADDRESS` unset and
  `XDG_RUNTIME_DIR` set to the same run scratch root,
  so mvm uses that private daemon and contacts no shared session daemon or session bus.
  A first try with a `run` subfolder failed because libvirt's
  `virtqemud-admin-sock` path exceeded the unix socket limit;
  the scratch root itself is used instead.
  The service and its guest are stopped and removed before this run ends.

### Amendment 2: private daemon configuration that lets a guest boot

Written 2026-12-20T20:18:00-05:00 after three more `mvm create` attempts failed
before any candidate code ran.
Each failure's guest was destroyed by name through `mvm` before the next attempt,
and each output is kept once under `keep/failures/`.

- Attempt 2 at 2026-12-21T01:11:44Z failed:
  `Failed to connect socket to '.../virtlogd-sock': No such file or directory`,
  because the private runtime dir had no `virtlogd`.
  Starting a private `virtlogd` in the scratch runtime dir failed:
  `Failed to open pid file '.../libvirt/virtlogd.pid': Permission denied`,
  while the AppArmor profile of `virtlogd` (`virtlogd (enforce)`) allows its pid file under `/run/user/1000`.
  The log is `keep/failures/mvm-create-2-stderr.txt`.
- Attempt 3 at 2026-12-21T01:13:35Z used a `qemu.conf` with `stdio_handler = "file"` under the scratch config dir,
  so no `virtlogd` is needed,
  and failed on libvirt's unix socket path length:
  `UNIX socket path '.../libvirt/qemu/run/channel/1-mvm-valjob-pwsh-hook/org.qemu.guest_agent.0' too long`.
  The log is `keep/failures/mvm-create-3-stderr.txt`.
- Attempt 4 at 2026-12-21T01:14:24Z used the shorter runtime dir
  `/run/user/1000/valjob-pwsh-hook-1` but kept the config under the scratch path
  and failed:
  `UNIX socket path '.../config/libvirt/qemu/lib/.../monitor.sock' too long`.
  The log is `keep/failures/mvm-create-4-stderr.txt`.
- Attempt 5 at 2026-12-21T01:14:55Z succeeded with the private daemon unit configured as follows,
  and every later `mvm` command uses the same two environment variables with `DBUS_SESSION_BUS_ADDRESS` unset:
  - `XDG_RUNTIME_DIR=/run/user/1000/valjob-pwsh-hook-1`,
    a run-named directory the unit creates with `RuntimeDirectory` and mode 0700;
  - `XDG_CONFIG_HOME=/run/user/1000/valjob-pwsh-hook-1/config`,
    holding `libvirt/qemu.conf` with `stdio_handler = "file"` created by the unit itself;
  - `valjob-pwsh-hook-1-virtqemud.service` in `agent-work.slice` with `CPUQuota=200%`,
    `MemoryMax=8G`,
    `TasksMax=1024`,
    `IOWeight=1`,
    `RuntimeMaxSec=10800`,
    running `/usr/bin/virtqemud --timeout=10800`.
  The host scratch root,
    config and run files are kept only as scratch;
  no lasting file depends on them.
- The created guest is `valjob-pwsh-hook-1`,
  2 vCPUs and 6 GiB,
  created in 49 s.

### Success, failure, cleanup and stop conditions

- Success:
  each ending runs in a fresh PowerShell session and fresh job,
  several times each;
  every process the run started is listed with PID,
  parent and command line,
  and which survived,
  and how long each other took to end relative to the ending,
  is recorded;
  no undeclared command,
  write,
  network endpoint or native boundary is reached.
- Failure:
  any process that outlives an ending,
  any missing expected process or failed check,
  and any undeclared execution is recorded with its diagnosis.
- Cleanup:
  the driver terminates tracked leftovers by PIDs it recorded itself;
  the guest is destroyed by name with `mvm --backend libvirt destroy valjob-pwsh-hook-1`
  and checked gone with `mvm --backend libvirt list`;
  no host process started by the run is left;
  deletions happen only inside the run scratch folder with literal paths.
- Stop:
  if execution reveals an undeclared command,
  write,
  network endpoint or native boundary,
  stop,
  update this manifest,
  inspect the new path,
  and continue only after inspection;
  the guest is destroyed even on a stop.

## Runs and observations

### Guest and tools

- One guest,
  `valjob-pwsh-hook-1`,
  created 2026-12-21T01:14:55Z through
  `mvm --backend libvirt create --image windows --vcpus 2 --memory 6 --screen off`,
  took 49 s to create and boot.
- Guest OS measured inside it:
  `Microsoft Windows Server 2025 Standard Evaluation`,
  version `10.0.26100`,
  build `26100`.
- Tools downloaded inside the guest during setup and hash-checked:
  PowerShell `7.7.1`,
  PSReadLine `2.4.5`,
  .NET `11.0.1`,
  MinGit `2.56.1.windows.2`.
  The three downloaded files matched their pinned SHA-256 values;
  `keep/setup-out-2.txt` records the values and the OS line.
- Candidate source:
  the `Add-Type` C# `PrototypeJob` class and the `Process.Start`,
  `AssignProcessToJobObject`,
  `TerminateJobObject` and `CloseHandle` calls were copied from the prototype
  record with the class name changed to `SessionJob` and no other change.
  The session script held one named pipe server,
  created the job with `CreateKillOnClose`,
  started the worker as a .NET `Process`,
  and assigned `$proc.Handle` immediately after `Start`.
  No upstream test suite or CI exists for this candidate,
  so there was no upstream CI-equivalent path to run.
- Observation-only C# was compiled in the guest scripts separately from the candidate class:
  `QueryInformationJobObject` with `JobObjectBasicProcessIdList` (class 3) and `IsProcessInJob` with a NULL job handle,
  used only to record job membership.

### Consumer boundary set up in the guest

- A named pipe carried the shell-held pipe:
  the session held the server write end and the worker held the client read end.
  This differs from an inherited anonymous pipe in handle-passing detail;
  both close the read side when the write side closes.
  The named pipe was used so the worker needed no custom handle inheritance.
- The stand-in worker was `worker.ps1` started by the session as a .NET `Process`.
  It connected to the pipe,
  started plain `C:\valjob\git\cmd\git.exe status --porcelain=v2` in `C:\valjob\repo` without waiting for it,
  started a child `pwsh` that started a long-running grandchild `pwsh`,
  then blocked reading the pipe and exited when the pipe closed.
- The throwaway repository `C:\valjob\repo` had a real submodule `sub` cloned from `file:///C:/valjob/subrepo`.
  To keep plain `git status --porcelain=v2` running through each ending,
  both the superproject and the submodule working tree held many untracked root files,
  and the submodule held a dirty 2 GiB tracked file `big2.bin`.
  A plain `git status --porcelain=v2` measured 8774 ms in setup with this repository
  (setup runs measured from 690 ms to 9007 ms as the fixture grew;
  the final value was 8774 ms).
  Git ran through the MinGit wrapper `C:\valjob\git\cmd\git.exe`,
  then its `mingw64` git child,
  then a submodule `git status` child,
  all three visible and in the job.
- Each run used a fresh session process and fresh job;
  the driver polled recorded PIDs every 25 ms,
  took Win32 process snapshots every 120 to 250 ms,
  and recorded each process's first seen and gone times.
  A pipe-close observation window was 1.5 s;
  exit and kill windows were 15 s,
  and they ended as soon as every tracked process was gone.
- Every process the runs started is listed in `Every process of each run`.
  Windows console hosts (`conhost.exe`) for the run's processes are included;
  they are created by Windows as children of those processes.

### Job membership before each ending

Every run took two job PID-list snapshots before the ending.
All listed job members reported `IsProcessInJob(..., NULL) = true` in both snapshots in every run.
The session process itself is not in the job;
its own conhost is outside the job too.
In every run the job held the worker `pwsh`,
its conhost,
the child `pwsh` and its conhost,
the grandchild `pwsh` and its conhost,
and all three git processes:
the MinGit wrapper,
its `mingw64` child,
and the submodule status child.
Job member counts in the first snapshot were:

- exit-1:
  PIDs `4776, 2804, 1220, 4424, 5024, 3820, 1232, 3456, 4284, 928`;
- exit-2:
  PIDs `5672, 5756, 3012, 4108, 3340, 2284, 6104, 5216, 2204`;
- exit-3:
  PIDs `4720, 3504, 5656, 1904, 2256, 1436, 3228, 2760, 4160, 1488`;
- kill-1:
  PIDs `1032, 4480, 3480, 3840, 3120, 548, 2160, 1544`;
- kill-2:
  PIDs `2008, 3920, 1328, 3772, 5604, 2884, 6000, 3616, 4008, 1232`;
- kill-3:
  PIDs `480, 928, 1756, 5816, 5672, 2772, 5988, 2684, 3936`;
- pipe-1:
  PIDs `1936, 6008, 2248, 4196, 1832, 1592, 2384, 5060, 2400`;
- pipe-2:
  PIDs `3688, 2264, 4288, 5680, 5504, 4752, 5096, 4796, 5620`;
- pipe-3:
  PIDs `1236, 5736, 3288, 320, 4676, 1696, 892, 4860, 3008`.

The smaller counts are console hosts Windows created after the snapshot.
All three git processes were in the job in both snapshots of every run.

### Ending: close the pipe

Run command,
for `pipe` and run number 1 through 3:
`pwsh -NoLogo -NoProfile -File C:\valjob\scripts\drive-ending.ps1`
with `-Case pipe -Run <n> -Root C:\valjob -Repo C:\valjob\repo`
and the guest tool paths.

What happened in all three runs:

- The session closed the named pipe server end and stayed alive through the 1.5 s observation window.
- The worker `pwsh` and its conhost ended within 121 to 247 ms of the pipe close
  (pipe-1:
  247 ms,
  pipe-2:
  170 ms,
  pipe-3:
  121 ms).
  The worker's own log records the pipe read returning 0 and worker exit.
- The child `pwsh`,
  the grandchild `pwsh`,
  the MinGit git wrapper,
  its `mingw64` git child,
  the submodule git child and their conhosts,
  and the session and its conhost,
  all survived the ending for the whole window.
  The driver stopped them by recorded PID at 1.509 to 1.573 s.
- In pipe-1 two conhosts (PIDs 2248 and 2400) were recorded as alive at the window end,
  but their `Stop-Process` returned `Cannot find a process with the process
  identifier ...` because their owning pwsh processes were stopped first.
  They did not outlive the driver's cleanup.

Diagnosis from these runs:
closing the pipe ends the worker,
which watches the pipe,
but not its group.
The only job handle is held by the session that created the job;
the worker has no job handle,
and closing the pipe closes no job handle while the session stays alive.
With `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` the job ends only when its last handle
closes or somebody calls `TerminateJobObject`.
So the pipe-close ending alone does not end the worker's children or Git and its children for this candidate;
the hook would have to close its job in every prompt-ending path,
and the design's sentence that the worker ends its group when it sees the pipe
closed has no mechanism on the hook-owned job.
The worker's child,
grandchild and the Git tree outlived the ending until the driver's cleanup in all three runs.

### Ending: PowerShell session exits normally

Run command with `-Case exit -Run 1` through `3`.

What happened in all three runs:

- The session process exited normally on its own after writing its action time.
- Every process the run started had ended 124 to 164 ms after the action:
  exit-1 at 141 ms,
  exit-2 at 164 ms,
  exit-3 at 124 ms.
  No process survived.
  This includes the session,
  the worker,
  the child,
  the grandchild,
  the three git processes,
  and all conhosts.

Diagnosis from these runs:
Windows closed the session process's job handle when the session exited;
`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` then terminated every process in the job
and their child jobs,
which matches the documented close-last-handle behaviour.

### Ending: PowerShell process is killed from outside

Run command with `-Case kill -Run 1` through `3`.
The driver waited for the session log to record the signal,
then called `Stop-Process -Id <session PID> -Force` from the driver process.

What happened in all three runs:

- The session process ended 4 to 7 ms after the `Stop-Process` call
  (kill-1 7 ms,
  kill-2 4 ms,
  kill-3 5 ms).
- Every other process the run started ended 93 to 199 ms after that call:
  kill-1 at 118 ms,
  kill-2 at 93 ms,
  kill-3 at 199 ms.
  No process survived.
  This includes all three git processes including the submodule child,
  the worker,
  child,
  grandchild,
  and all conhosts.

Diagnosis from these runs:
when the session is killed the kernel closes all its handles,
including the last job object handle;
with kill-on-close set the job then ends all associated processes and child jobs within 200 ms.

### Every process of each run

End times are from the ending action:
pipe close,
session exit time,
or `Stop-Process` call time.
`SURVIVED` means the process was still alive at the 1.5 s observation end in
the pipe runs and was then stopped by the driver at the time shown.

#### exit-1

- pid 928,
  conhost of grandchild pwsh:
  ended 141 ms after the exit.
- pid 1220,
  git wrapper `cmd\git.exe`:
  ended 141 ms after the exit.
- pid 1232,
  git child `mingw64 git.exe`:
  ended 141 ms after the exit.
- pid 2804,
  conhost of worker pwsh:
  ended 141 ms after the exit.
- pid 3456,
  git submodule child:
  ended 141 ms after the exit.
- pid 3820,
  conhost of child pwsh:
  ended 141 ms after the exit.
- pid 4284,
  grandchild pwsh:
  ended 141 ms after the exit.
- pid 4424,
  conhost of git wrapper:
  ended 141 ms after the exit.
- pid 4684,
  conhost of session PowerShell 7:
  ended 141 ms after the exit.
- pid 4776,
  worker pwsh:
  ended 141 ms after the exit.
- pid 5024,
  child pwsh:
  ended 141 ms after the exit.
- pid 5348,
  session PowerShell 7:
  ended 141 ms after the exit.

#### exit-2

- pid 2204,
  conhost of grandchild pwsh:
  ended 164 ms after the exit.
- pid 2284,
  git child `mingw64 git.exe`:
  ended 164 ms after the exit.
- pid 2296,
  session PowerShell 7:
  ended 164 ms after the exit.
- pid 3012,
  conhost of git wrapper:
  ended 164 ms after the exit.
- pid 3340,
  conhost of child pwsh:
  ended 164 ms after the exit.
- pid 3380,
  conhost of worker pwsh:
  ended 164 ms after the exit.
- pid 4108,
  child pwsh:
  ended 164 ms after the exit.
- pid 5216,
  grandchild pwsh:
  ended 164 ms after the exit.
- pid 5672,
  worker pwsh:
  ended 164 ms after the exit.
- pid 5756,
  git wrapper `cmd\git.exe`:
  ended 164 ms after the exit.
- pid 6068,
  conhost of session PowerShell 7:
  ended 164 ms after the exit.
- pid 6104,
  git submodule child:
  ended 164 ms after the exit.

#### exit-3

- pid 1436,
  conhost of child pwsh:
  ended 124 ms after the exit.
- pid 1488,
  conhost of grandchild pwsh:
  ended 124 ms after the exit.
- pid 1864,
  session PowerShell 7:
  ended 124 ms after the exit.
- pid 1904,
  conhost of git wrapper:
  ended 124 ms after the exit.
- pid 2256,
  child pwsh:
  ended 124 ms after the exit.
- pid 2760,
  git submodule child:
  ended 124 ms after the exit.
- pid 3228,
  git child `mingw64 git.exe`:
  ended 124 ms after the exit.
- pid 3504,
  conhost of worker pwsh:
  ended 124 ms after the exit.
- pid 4160,
  grandchild pwsh:
  ended 124 ms after the exit.
- pid 4720,
  worker pwsh:
  ended 124 ms after the exit.
- pid 4824,
  conhost of session PowerShell 7:
  ended 124 ms after the exit.
- pid 5656,
  git wrapper `cmd\git.exe`:
  ended 124 ms after the exit.

#### kill-1

- pid 548,
  git child `mingw64 git.exe`:
  ended 118 ms after the kill call.
- pid 1032,
  worker pwsh:
  ended 118 ms after the kill call.
- pid 1544,
  pwsh grandchild,
  command line unreadable,
  parent is the child:
  ended 118 ms.
- pid 1576,
  conhost of session PowerShell 7:
  ended 118 ms after the kill call.
- pid 2160,
  git submodule child:
  ended 118 ms after the kill call.
- pid 3120,
  conhost of child pwsh:
  ended 118 ms after the kill call.
- pid 3124,
  conhost of grandchild pwsh:
  ended 118 ms after the kill call.
- pid 3252,
  session PowerShell 7:
  ended 7 ms after the kill call.
- pid 3480,
  conhost of git wrapper:
  ended 118 ms after the kill call.
- pid 3840,
  child pwsh:
  ended 118 ms after the kill call.
- pid 4308,
  conhost of worker pwsh:
  ended 118 ms after the kill call.
- pid 4480,
  git wrapper `cmd\git.exe`:
  ended 118 ms after the kill call.

#### kill-2

- pid 1232,
  conhost of grandchild pwsh:
  ended 93 ms after the kill call.
- pid 1328,
  git wrapper `cmd\git.exe`:
  ended 93 ms after the kill call.
- pid 2008,
  worker pwsh:
  ended 93 ms after the kill call.
- pid 2884,
  conhost of child pwsh:
  ended 93 ms after the kill call.
- pid 3012,
  session PowerShell 7:
  ended 4 ms after the kill call.
- pid 3616,
  git submodule child:
  ended 93 ms after the kill call.
- pid 3772,
  conhost of git wrapper:
  ended 93 ms after the kill call.
- pid 3920,
  conhost of worker pwsh:
  ended 93 ms after the kill call.
- pid 4008,
  grandchild pwsh:
  ended 93 ms after the kill call.
- pid 5212,
  conhost of session PowerShell 7:
  ended 93 ms after the kill call.
- pid 5604,
  child pwsh:
  ended 93 ms after the kill call.
- pid 6000,
  git child `mingw64 git.exe`:
  ended 93 ms after the kill call.

#### kill-3

- pid 480,
  worker pwsh:
  ended 199 ms after the kill call.
- pid 928,
  git wrapper `cmd\git.exe`:
  ended 199 ms after the kill call.
- pid 1756,
  conhost of git wrapper:
  ended 199 ms after the kill call.
- pid 2384,
  conhost of session PowerShell 7:
  ended 199 ms after the kill call.
- pid 2684,
  grandchild pwsh:
  ended 199 ms after the kill call.
- pid 2772,
  git child `mingw64 git.exe`:
  ended 199 ms after the kill call.
- pid 3464,
  conhost of worker pwsh:
  ended 199 ms after the kill call.
- pid 3736,
  session PowerShell 7:
  ended 5 ms after the kill call.
- pid 3936,
  conhost of grandchild pwsh:
  ended 199 ms after the kill call.
- pid 5672,
  conhost of child pwsh:
  ended 199 ms after the kill call.
- pid 5816,
  child pwsh:
  ended 199 ms after the kill call.
- pid 5988,
  git submodule child:
  ended 199 ms after the kill call.

#### pipe-1

- pid 1592,
  git child `mingw64 git.exe`:
  SURVIVED the window;
  driver stop at 1512 ms.
- pid 1832,
  conhost of child pwsh:
  SURVIVED the window;
  driver stop at 1512 ms.
- pid 1936,
  worker pwsh:
  ended 247 ms after the pipe close.
- pid 2028,
  conhost of worker pwsh:
  ended 247 ms after the pipe close.
- pid 2248,
  conhost of git wrapper:
  SURVIVED;
  stopped with parent at 1526 ms (PID not found).
- pid 2384,
  git submodule child:
  SURVIVED the window;
  driver stop at 1513 ms.
- pid 2400,
  conhost of grandchild pwsh:
  SURVIVED;
  stopped with parent at 1573 ms (PID not found).
- pid 2764,
  session PowerShell 7:
  SURVIVED the window;
  driver stop at 1512 ms.
- pid 4196,
  child pwsh:
  SURVIVED the window;
  driver stop at 1512 ms.
- pid 5060,
  grandchild pwsh:
  SURVIVED the window;
  driver stop at 1509 ms.
- pid 5768,
  conhost of session PowerShell 7:
  SURVIVED the window;
  driver stop at 1513 ms.
- pid 6008,
  git wrapper `cmd\git.exe`:
  SURVIVED the window;
  driver stop at 1513 ms.

#### pipe-2

- pid 2116,
  session PowerShell 7:
  SURVIVED the window;
  driver stop at 1516 ms.
- pid 2264,
  git wrapper `cmd\git.exe`:
  SURVIVED the window;
  driver stop at 1517 ms.
- pid 3688,
  worker pwsh:
  ended 170 ms after the pipe close.
- pid 4288,
  conhost of git wrapper:
  SURVIVED the window;
  driver stop at 1517 ms.
- pid 4720,
  conhost of worker pwsh:
  ended 170 ms after the pipe close.
- pid 4752,
  git child `mingw64 git.exe`:
  SURVIVED the window;
  driver stop at 1516 ms.
- pid 4796,
  grandchild pwsh:
  SURVIVED the window;
  driver stop at 1509 ms.
- pid 5016,
  conhost of session PowerShell 7:
  SURVIVED the window;
  driver stop at 1517 ms.
- pid 5096,
  git submodule child:
  SURVIVED the window;
  driver stop at 1516 ms.
- pid 5504,
  conhost of child pwsh:
  SURVIVED the window;
  driver stop at 1515 ms.
- pid 5620,
  conhost of grandchild pwsh:
  SURVIVED the window;
  driver stop at 1515 ms.
- pid 5680,
  child pwsh:
  SURVIVED the window;
  driver stop at 1517 ms.

#### pipe-3

- pid 320,
  child pwsh:
  SURVIVED the window;
  driver stop at 1519 ms.
- pid 892,
  git submodule child:
  SURVIVED the window;
  driver stop at 1525 ms.
- pid 916,
  conhost of worker pwsh:
  ended 121 ms after the pipe close.
- pid 956,
  session PowerShell 7:
  SURVIVED the window;
  driver stop at 1524 ms.
- pid 1236,
  worker pwsh:
  ended 121 ms after the pipe close.
- pid 1696,
  git child `mingw64 git.exe`:
  SURVIVED the window;
  driver stop at 1522 ms.
- pid 3008,
  conhost of grandchild pwsh:
  SURVIVED the window;
  driver stop at 1524 ms.
- pid 3288,
  conhost of git wrapper:
  SURVIVED the window;
  driver stop at 1523 ms.
- pid 4676,
  conhost of child pwsh:
  SURVIVED the window;
  driver stop at 1525 ms.
- pid 4860,
  grandchild pwsh:
  SURVIVED the window;
  driver stop at 1523 ms.
- pid 5012,
  conhost of session PowerShell 7:
  SURVIVED the window;
  driver stop at 1522 ms.
- pid 5736,
  git wrapper `cmd\git.exe`:
  SURVIVED the window;
  driver stop at 1524 ms.

### Exits of processes after an ending

- No process outlived the exit ending in exit-1,
  exit-2 or exit-3.
- No process outlived the kill ending in kill-1,
  kill-2 or kill-3.
- In pipe-1,
  pipe-2 and pipe-3 the worker and its conhost ended themselves;
  the child,
  grandchild,
  git wrapper,
  git child,
  submodule git child,
  their conhosts,
  and the session and its conhost outlived the pipe close until the driver stopped them after the 1.5 s window.
  Those survivors are the recorded outcome of the pipe-close ending.

## Failures and diagnoses

- Host shared session daemon attempt 1 at 2026-12-21T01:09:39Z:
  `mvm create` failed with `Failed to connect ... fs0-fs.sock: Connection refused`
  because the shared `virtqemud` left by another run had a restricted uid map and
  `newuidmap` answered `Operation not permitted`.
  The failed guest was destroyed through `mvm`.
  Logs:
  `keep/failures/mvm-create-1-*.txt` and `keep/failures/mvm-valjob-pwsh-hook-1-fs0-virtiofsd.log`.
- Host private daemon attempts 2 to 4:
  missing private `virtlogd`,
  then AppArmor refused `virtlogd`'s pid file outside `/run/user/1000`,
  then two libvirt unix socket paths exceeded the socket path limit.
  Each failed guest was destroyed through `mvm`.
  Logs:
  `keep/failures/mvm-create-2-*.txt` to `mvm-create-4-*.txt`.
  Fix:
  private `virtqemud` with runtime dir `/run/user/1000/valjob-pwsh-hook-1`,
  `qemu.conf` with `stdio_handler = "file"` inside that runtime dir,
  and all `mvm` commands using that runtime dir and it as `XDG_CONFIG_HOME`.
  Guest attempt 5 succeeded and later ran every validation.
- Guest setup copy failure:
  the first push put files under the shared root with literal backslash and colon names,
  and `Copy-Item Z:\*.ps1` answered `The given path's format is not supported`.
  Copying each file by literal name worked.
  Log:
  `keep/setup-out.txt`.
- Fixture tuning failures:
  a first fixture with one untracked directory per repository gave
  `git status` only 98 ms because Git collapses a wholly untracked directory;
  moving the files to repository roots gave 690 ms;
  growing them to many files per tree gave 5035 ms and then 2061 ms warm;
  adding a dirty 2 GiB tracked file in the submodule gave the final 8774 ms.
  Logs:
  `keep/setup-out-2.txt` to `keep/setup-out-7.txt`.
- Driver loop bug before the final runs:
  a bare `DNow -lt ...` condition in PowerShell parsed `DNow` as a command rather than a value,
  so the first pipe trial waited the whole 20 s session lifetime instead of the 1.5 s window.
  Rewriting the condition as `((DNow) -lt ...)` fixed it.
  The first trial is kept as `keep/trial-pipe-1*.txt` and is not a final run.
- Kill-run driver bug:
  the first kill runs recorded no action time because the kill path had no action-time file;
  their `killCallStartMs` and `goneAtMs` were still present.
  The driver was corrected to use `killCallStartMs` as the action time and
  kill-1 to kill-3 were rerun with fresh run folders.
- Cleanup-only `Stop-Process` errors in pipe-1:
  two conhost processes exited when their parent was stopped before their own turn;
  this is recorded in pipe-1 above and they did not survive cleanup.

## Limits and what was not done

- Windows Server 2025 x64 with PowerShell 7.7.1,
  PSReadLine 2.4.5,
  .NET 11.0.1 and MinGit 2.56.1.2 only;
  no other Windows version or PowerShell version was probed.
- The pipe was a named pipe the session held,
  not an anonymous inherited pipe;
  closure semantics match at the pipe boundary but handle inheritance was not exercised.
- The Enter key handler,
  incomplete Enter,
  empty Enter,
  Ctrl+C at the prompt,
  per-prompt job creation and the start-to-assignment race were not exercised.
  The worker was always assigned before it started children in these runs
  because the worker process needed about a second to start its script;
  no child escaped the job in any run.
- Process discovery used CIM snapshots every 120 to 250 ms and PID polling every 25 ms;
  a process shorter than one snapshot interval could be missed.
  All expected roles,
  including the three git processes and Windows conhosts,
  were present in every run's records.
- The template image SHA-256 was not computed;
  the deviation is recorded in Amendment 1.
- No upstream test suite,
  CI job,
  fuzz target or mutation target exists for this project-owned hook candidate;
  no upstream command was omitted or left unrun.
- No second reviewer checked this evidence record,
  and no scoring or recommendation is made.

## Cleanup and what the evidence rests on

- Guest `valjob-pwsh-hook-1` was destroyed by name with
  `mvm --backend libvirt destroy valjob-pwsh-hook-1` at 2026-12-21T01:37:15Z,
  exit 0;
  a following `mvm --backend libvirt list` printed `no VMs found`.
  Logs:
  `keep/destroy-out.txt` and `keep/list-after-destroy.txt`.
- The private unit `valjob-pwsh-hook-1-virtqemud` was stopped and reported `inactive`;
  its runtime directory `/run/user/1000/valjob-pwsh-hook-1` is gone;
  no host process or scope of this run remains.
- No other run's guest,
  daemon or scope was stopped or changed.
- Candidate calls and job membership rest on the actual guest invocations recorded here;
  no message or timing here is a stand-in;
  the only stand-in is the worker,
  child,
  grandchild and pipe fixture written for this validation.
- Kept evidence in the run scratch:
  `keep/final-runs/<case>-<run>/` holds `result.json`,
  `session.log`,
  `worker.log`,
  `child.log`,
  `grandchild.log`,
  `driver.log` and `job-membership.json` for each of the nine runs;
  `keep/final-runs-summary.txt` holds the derived per-process summary;
  `keep/setup-out-*.txt` holds setup output and tool hashes;
  `keep/destroy-out.txt` and `keep/list-after-destroy.txt` hold cleanup output;
  `keep/failures/` holds the failed host create attempts;
  `keep/trial-*` holds the pre-final harness trials.
- Who wrote and checked:
  this Pi run wrote and checked this file;
  no second agent or vendor reviewer checked it.
  This file is unapproved and non-final;
  only the project declares completion (rule `SGO`).
- Recommendation:
  none.
  Score:
  not applicable.
