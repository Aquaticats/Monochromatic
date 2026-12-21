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
- What was done and checked:
  the execution manifest was written before the first guest command;
  validation results are recorded under section `Runs and observations`.
- What is open:
  the Windows guest runs recorded under section `Runs and observations`;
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
