# GitHub jobs on the Mac and the Windows computer through this computer's mvm

Written by Claude,
2026-12-31T19:34:34-05:00,
a proposal,
unapproved and non-final.
Who decided,
did and checked:
the owner asked for the Mac way on 2026-12-31,
in the words quoted in "What this is for";
Claude read the files and GitHub's pages named,
checked each link in `agent-browser`,
and ran `monochromatic-lint` on this page;
nothing is chosen.
The same evening one fresh macOS machine ran the desktop player's tests
([the record](mvm-on-the-windows-computer-and-the-mac-evidence.md#desktop-macos-player-tests-in-a-fresh-machine-under-utm-on-the-mac)).
What is open:
the owner questions in "Ranking and questions for the owner",
and the trials left in "What to measure first".

## What this is for

The owner,
on 2026-12-31 at 19:03 (-05:00),
to another session about the Mac file of the music player's next alpha:

> You'll have gh controlling our mac <the Mac's alias> via this machine's mvm soon TM.
> Coordinate well.
> If by the time namespace is exhausted and "soon" is still "soon",
> use gh's mac in the meantime.

The owner also named the Windows computer beside the Mac for jobs that need Windows,
and said `mvm` supports or should support both.
This page answers for both computers wherever the way is the same,
and says where they differ;
the Mac is the example throughout.

What shapes every way:

- The repository is public,
  so anybody can open a pull request
  (`doc/decision/ci-provider.md:358-362`,
  `doc/decision/ci-provider.md:139-145`).
- This computer stands at home behind a VPN and takes no connection from GitHub
  (assumed by Claude,
  not yet said by the owner).
- GitHub's programs may reach neither the account's keys nor its files
  (assumed by Claude,
  not yet said by the owner).
- Other agents use `mvm` and the Mac at the same time
  (assumed by Claude,
  not yet said by the owner).
- The chosen way for rented Linux spot machines is a small job on a GitHub machine calling `mvm`,
  with a sign-in valid for one job
  (`doc/decision/ci-provider.md:504-510`).
  That direction cannot be copied here,
  because a job at GitHub cannot reach the Mac or the Windows computer,
  and only the owner's computer can
  (`doc/decision/ci-provider.md:562-564`).
  So the program that calls `mvm` for these computers has to live on this computer,
  or the machine at home has to call GitHub itself.
- A Mac cannot be rented as spot,
  and Windows can
  (`doc/decision/ci-provider.md:555-556`).

## What the owner answered on 2027-01-01

- How the program signs in:
  an app of its own.
- When jobs may use the Mac:
  whenever memory is free,
  one job at a time.
- Which way a job takes:
  not chosen yet.
  The owner first:
  "I don't really understand?
  And I suspect some of the options might not be possible."
  Then:
  "I suggest to prototype each option.
  Even when a vendor says something works,
  we can't just take them at their word."

So each of the three ways the owner was asked about is run once for real,
in a private repository made for it:
a fresh virtual Mac for each job,
a program of our own that does the job without GitHub's runner,
and GitHub's runner on the Mac itself.
Each trial writes a page `github-jobs-on-the-mac-trial-…` beside this one.
The sentence of this page that a program outside GitHub has no way to hand in files is one of the things to try:
it was read and not tried,
and a release takes files from outside.

## What a job needs, and what is there today

### The Mac job

The example is the `macos-arm64` job of `.github/workflows/music-player-tests-on-windows-and-mac.yml`,
and the `macos-arm64` leg of the desktop matrix of `.github/workflows/music-player-release.yml`.

What it needs:

- A machine running macOS on arm64 with a C compiler and the macOS SDK,
  because the app links Apple frameworks
  (`doc/decision/music-player-releases.md:859-866`).
- Node and the task CLI,
  the Rust nightly pinned in `chromapm.lock.json` installed with rustup,
  `cargo-nextest`,
  and Clippy
  (`.github/actions/music-player-desktop/action.yml:17-35`,
  `.github/actions/music-player-desktop/action.yml:116-160`).
- The GitHub Actions features the job calls:
  `actions/checkout` in the workflow,
  `actions/cache/restore`,
  `actions/cache/save`
  and artifact upload
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:82-84`,
  `.github/actions/music-player-desktop/action.yml:50-52`,
  `.github/actions/music-player-desktop/action.yml:104-106`,
  `.github/actions/music-player-desktop/action.yml:169-171`,
  `.github/actions/music-player-desktop/action.yml:293-297`).
- For the release leg also `hdiutil` and `bundle:macos` to make the `.dmg`
  (`package/monorepo-task/core-exec/src/music-player-desktop-action.ts:71-72`,
  `package/monorepo-task/core-exec/src/music-player-desktop-action-macos.ts:83`,
  `.github/actions/music-player-desktop/action.yml:261-265`).
  Neither Windows nor macOS binaries are signed with a developer identity
  (`.github/workflows/music-player-release.yml:39`).
- The environment of the last known good build,
  a Namespace machine:
  macOS 15.8.5,
  Apple M5 Pro (Virtual),
  6 cores,
  16 GB,
  Xcode 26.3 (clang 17.0.0,
  SDK 26.2),
  rustc nightly-2026-12-26
  (`doc/decision/music-player-releases.md:859-865`).
  The decision there keeps SDK 26.2,
  because the dmg built with SDK 26.2 differs from the one built with SDK 15.5 in linker version and `otool` versions
  (`doc/decision/music-player-releases.md:943-947`,
  `doc/decision/music-player-releases.md:981`).
- Time on that machine:
  the release job 6m40s in total,
  of which the macOS tests 2m44s,
  the release binary 2m51.3 s,
  the disk image 4.6 s
  (`doc/decision/music-player-releases.md:877-895`);
  the tests-only job 3.60 minutes cold and 3.05 warm
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:23-24`),
  and 6.43 minutes with the 18 packages after it
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:38`).
  On GitHub's own `macos-15` the release job's longest of six runs was 18.3 minutes
  (`.github/workflows/music-player-release.yml:370-372`),
  and GitHub gave no arm64 Mac in four tries of 15 minutes on 2026-12-26
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:25-26`).
  A Namespace Mac came from create to job start in 27 to 28 s
  (`doc/decision/music-player-releases.md:867-870`).
- Nobody has measured:
  the job's peak memory,
  its time on fewer than 6 cores or under 16 GB,
  whether the app's tests need a GUI or console session,
  and whether Command Line Tools alone build and package it.

What is on the Mac today:

- The host is arm64 macOS 27.2.1 build `26B131`,
  with `kern.hv_support` 1,
  `/Volumes/MacData` mounted APFS,
  UTM 5.0.9 and vfkit 0.6.1 installed,
  Swift present,
  no automatic login,
  and the login keychain not reachable from SSH
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1312-1318`).
  Rule `HRM` gives it a 16 GiB RAM cap and a fragile internal SSD,
  with heavy writes on `/Volumes/MacData`
  (`AGENTS.md:938-943`).
- Whether Xcode is installed on the host is not recorded anywhere;
  the evidence page says only that Swift was present
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1315`).
- `mvm --backend utm` makes,
  on the Mac,
  Linux machines from a kept Ubuntu 24.04 arm64 base with the repository's dev tools,
  macOS machines from a kept macOS 27.3.1 base,
  and Windows for Arm machines
  (`package/mvm/cli/doc/machines-on-the-mac.md:1-180`).
  A macOS machine takes at most 4 processors and 6 GiB,
  Apple allows at most two macOS machines at once,
  and its base took 25 to 27 GiB of the external drive
  (`package/mvm/cli/doc/machines-on-the-mac.md:45-104`,
  `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1652-1701`).
- A macOS machine copies in a fiftieth of a second and answered create in 20 s,
  with SSH,
  `push`,
  `pull` and `destroy` working
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac.md:603-609`,
  `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1873-1890`).
- A macOS machine starts with the helper `mvm` builds on the Mac,
  and its `--delete-after` deadline is counted on the Mac's own clock
  (`package/mvm/cli/doc/machines-on-the-mac.md:65-76`).
- `mvm --backend utm run-commit` exists for Linux machines only;
  no macOS `run-commit` exists,
  and the macOS guest's operations are create,
  exec,
  push,
  pull,
  list,
  destroy
  (`package/mvm/cli/doc/machines-on-the-mac.md:34-43`,
  `package/mvm/cli/doc/machines-on-the-mac.md:45-104`).
- The host refuses a machine that would take more than half of the memory programs could have
  (`package/mvm/cli/src/backend/hosts/host-machine.ts:74-88`).
  At 2026-12-26T00:09 a 4 GiB macOS machine was refused because 6.6 GiB were programs' share
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1882-1885`),
  and the restore image says 4 GiB is the least a macOS machine takes
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1672-1675`).
  Both measured facts together mean that at 6.6 GiB available no macOS machine fits at all;
  nobody has measured the Mac's available memory while the owner works.
- Nobody has tried Xcode inside a guest,
  running two macOS guests,
  or starting a macOS guest with nobody signed in
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1544-1560`,
  `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1868`,
  `doc/planning/mvm-on-the-windows-computer-and-the-mac.md:836-838`).
- A macOS guest needs a GUI or unlocked login keychain from macOS 15 onward
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1544-1545`).
- Nobody has measured the Mac's available memory,
  its core count,
  or whether its host can reach GitHub;
  the Linux guest on the Mac fetched a commit from GitHub,
  and the macOS guest uses the shared network
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:3007-3010`,
  `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:1671-1674`).
- `mvm` reaches both computers over SSH through aliases in `~/.config/mvm/hosts.jsonc`,
  keeping one connection per host
  (`package/mvm/cli/doc/the-windows-computer-and-the-mac-as-hosts.md:1-20`).
  A restart of a host ends every machine on it,
  and `mvm list` then says so
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac.md:112-118`).
- `mvm --backend auto` asks the Mac for what only it offers and otherwise only when every cloud and this workstation are full
  (`package/mvm/cli/doc/the-windows-computer-and-the-mac-as-hosts.md:25-31`).

### The Windows job

The example is the `windows-x64` job of `.github/workflows/music-player-tests-on-windows-and-mac.yml`,
and the `windows-x64`,
`windows-x64-gnu` and `windows-arm64` legs of the release.

What it needs:

- Windows x64 for `windows-x64` (MSVC) and `windows-x64-gnu`,
  and Windows on Arm for `windows-arm64`
  (`package/monorepo-task/core-exec/src/music-player-release-platforms.ts:145-229`).
- Visual Studio's `link.exe` and the Windows SDK for the MSVC targets;
  the tests job runs only the MSVC x64 target
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:88-92`,
  `doc/decision/windows-dev-tools-leave-msvc-out.md:12-25`).
  The GNU target needs MSYS2's UCRT64 MinGW-w64 `gcc` and GNU `ld`
  (`.github/actions/music-player-desktop/action.yml:58-72`).
- Node and the task CLI,
  the pinned Rust toolchain,
  `cargo-nextest`
  and the same composite action's cache and artifact steps
  (`.github/actions/music-player-desktop/action.yml:17-24`,
  `.github/actions/music-player-desktop/action.yml:204-235`).
- Time:
  the Windows x64 tests job 7.87 minutes on 8 cores and 16 GB,
  8.88 minutes with the 18 packages
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:19-22`,
  `.github/workflows/music-player-tests-on-windows-and-mac.yml:38`),
  14 to 16 minutes on GitHub's `windows-2025`
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:25`);
  the release legs' longest of six runs 44.9 minutes (`windows-2025`) and 26.8 minutes (`windows-11-arm`)
  (`.github/workflows/music-player-release.yml:370-372`).
- Nobody has measured the Windows job's peak memory,
  or its time on the Windows computer's 16 threads.

What is on the Windows computer today:

- A Windows 11 computer with 16 threads and 32 GB
  (`doc/decision/ci-provider.md:562`).
- `mvm --backend hyper-v` makes Windows machines from a Windows Server 2025 Standard Evaluation base
  whose whole make takes about 3 minutes 40 seconds,
  and Linux machines from an Ubuntu base
  (`package/mvm/cli/doc/windows-machines-on-hyper-v.md:3-22`,
  `package/mvm/cli/doc/windows-machines-on-hyper-v.md:96-97`).
  A Windows child of that base takes about 34 s
  (`package/mvm/cli/doc/windows-machines-on-hyper-v.md:190-191`).
- The Windows dev-tools layer installs Rust for the GNU host and the `x86_64-pc-windows-gnu` target,
  Node,
  pnpm,
  Git,
  PowerShell 7,
  WinLibs MinGW-w64 and `cargo-nextest`,
  and leaves Microsoft Build Tools out by decision
  (`package/mvm/cli/doc/the-images-and-how-they-are-baked.md:222-270`,
  `doc/decision/windows-dev-tools-leave-msvc-out.md:12-25`).
  So an `mvm` Windows machine builds the GNU target and cannot build the MSVC targets.
- `mvm --backend hyper-v run-commit` runs a Linux guest or,
  with `--image windows`,
  a fresh Windows child of that base,
  checking out the pushed commit and running one command,
  with a scheduled deadline task on the Windows computer ending the machine even when `mvm` is killed
  (`package/mvm/cli/doc/windows-machines-on-hyper-v.md:210-315`).
  The design's note says a real-computer run of the Windows `run-commit` stayed open on 2026-12-27
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac.md:500-506`).
- A repository job measured on 2026-12-31 took 118 and 146 s whole in a baked Hyper-V Windows machine,
  with the checkout 34.6 and 35.2 s,
  against 274 s in Windows Sandbox with a 180 s checkout
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:299-330`).
- Windows Sandbox is one at a time and starts in the signed-in session
  (`package/mvm/cli/doc/the-windows-computer-and-the-mac-as-hosts.md:104-105`);
  a measurement on 2026-12-31 found `mvm` ended its wait for a command in it after two minutes
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:319-330`).
- The Windows computer has no Windows on Arm machine,
  and its Hyper-V children are x64;
  the only arm64 Windows `mvm` knows is a Windows for Arm guest on the Mac,
  at most 4 processors and 6 GiB
  (`package/mvm/cli/doc/machines-on-the-mac.md:105-171`,
  `package/mvm/cli/doc/windows-machines-on-hyper-v.md:1-20`).
- The same hold and half-of-available-memory rule apply to a Hyper-V host
  (`package/mvm/cli/src/backend/hosts/host-machine.ts:74-88`).
  Nobody has recorded the Windows computer's available memory while its owner works.
- The owner's own Hyper-V machine is present and off there and must never be listed,
  used or ended by `mvm`;
  a host with nobody signed in or a locked desktop was not tried
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:64-73`).

## The ways

Every way on this page answers the same list.
The example job is the music player's macOS tests job on the Mac,
or its Windows x64 tests job on the Windows computer;
where the release leg or the Windows computer differs,
the text says so.
A stranger's pull request means a pull request from a fork of this public repository:
GitHub passes neither secrets nor a write token to such a workflow,
and the `GITHUB_TOKEN` has read-only permissions
([events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflows-in-forked-repositories)).
The owner's setting since 2026-12-26 asks before every run from an external contributor
(`doc/decision/ci-provider.md:139-145`).
GitHub's own guidance says self-hosted runners should almost never be used for public repositories,
because any user can open a pull request and compromise the environment
([secure use reference](https://docs.github.com/en/actions/reference/security/secure-use#hardening-for-self-hosted-runners)).
A restart or power-off of the Mac or the Windows computer ends every machine on it
(`doc/planning/mvm-on-the-windows-computer-and-the-mac.md:112-118`);
the guest's job then fails at its workflow's timeout,
unless the computer comes back before its `mvm` deadline,
while a queued job stays in GitHub's queue up to 24 hours.
Each section's "this computer" paragraph therefore speaks of this computer alone.

### A runner of GitHub's on the computer itself

How,
with the macOS tests job:
GitHub's runner application for macOS arm64 is installed on the Mac,
registered once with a one-hour registration token
([adding self-hosted runners](https://docs.github.com/en/actions/how-tos/manage-runners/self-hosted-runners/add-runners)),
and started by a launch agent in the signed-in session.
The workflow's job names the runner's labels in `runs-on`;
the runner,
which holds an outbound HTTPS connection to GitHub,
takes the job,
checks out with `actions/checkout`,
runs every step of the composite action on the Mac host itself,
and uploads logs and artifacts as on any runner.
On the Windows computer the same works with the Windows x64 runner,
and the jobs it could run are the GNU ones unless Visual Studio Build Tools are installed there too.
The runner software may still be updated automatically
([self-hosted runner reference](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#runner-software-updates-on-self-hosted-runners)).

Keys:
the registration token expires after one hour,
is minted with admin access or a fine-grained token holding Administration write,
and is used once during setup
([REST: registration token](https://docs.github.com/en/rest/actions/self-hosted-runners#create-a-registration-token-for-a-repository)).
Afterwards the computer itself stores the runner's own credential,
which connects as that runner and can accept any job labelled for it;
it cannot change repository settings,
but the jobs it runs receive the workflow's `GITHUB_TOKEN`.
Nothing stays on this computer.

A stranger's pull request:
approving the run starts the fork's workflow file,
whose steps can be changed by the fork,
and the code then runs on the Mac host as the owner's user,
beside the owner's home folder,
`/Volumes/MacData` with `mvm`'s bases and guest SSH keys,
and every other worktree.
Even an approved change from a known contributor runs its build scripts there.

This computer off or restarted:
no effect;
the computer at home pulls its jobs from GitHub by itself.

Busy or hung:
a job waits while the computer has no idle runner,
up to GitHub's 24-hour queue limit,
and a job a runner was given but did not pick up in 60 s is re-queued
([routing precedence](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#routing-precedence-for-self-hosted-runners)).
Once the job runs,
a hang lasts until the workflow's `timeout-minutes` (45 for the tests,
90 for the release).
The Mac's runner knows nothing of `mvm`'s hold or its half-memory rule,
so a job can starve other agents' machines and the owner's work.

At once:
one job per runner process;
registering more allows more,
bounded only by the computer's memory.

Cost:
GitHub bills nothing for self-hosted runners
(`doc/decision/ci-provider.md:359-362`),
electricity is unmeasured,
and the owner's own computer is busy.

What rules it out:
the fork's and the branch's code running on the computer itself with the owner's files and `mvm`'s keys;
the job would follow the host's macOS 27.2.1 and its Xcode,
while the release's last build used macOS 15.8.5,
Xcode 26.3 and SDK 26.2,
which the decision keeps;
and the computer's own memory and CPU are shared with the owner and other agents without `mvm`'s checks.

### A fresh machine of that computer for each job, as a one-job runner

How,
with the macOS tests job:
a small launcher on this computer polls GitHub for a queued job with the job's labels.
For one such job it asks GitHub for a just-in-time runner configuration,
naming that job's labels,
which yields an `encoded_jit_config`
([REST: just-in-time runner for a repository](https://docs.github.com/en/rest/actions/self-hosted-runners#create-configuration-for-a-just-in-time-runner-for-a-repository)).
It then makes a fresh macOS machine with
`mvm --backend utm --host <alias> create <name> --image macos --vcpus 4 --memory 6 --delete-after <time>`
and,
inside it,
starts GitHub's runner with `./run.sh --jitconfig <encoded_jit_config>`
([using just-in-time runners](https://docs.github.com/en/actions/reference/security/secure-use#using-just-in-time-runners)).
GitHub assigns the queued job to that new runner,
which checks out and runs every step of the job unchanged inside the fresh guest,
including cache,
artifacts and logs.
A just-in-time runner performs at most one job before GitHub removes it
([using just-in-time runners](https://docs.github.com/en/actions/reference/security/secure-use#using-just-in-time-runners)),
and the launcher ends the guest with `mvm destroy`,
while the machine's own `--delete-after` deadline ends it if the launcher does not.
On the Windows computer the same runs with a Hyper-V Windows child of the dev-tools base
(`mvm --backend hyper-v create <name> --image windows`,
about 34 s to create),
which carries the GNU toolchain and not MSVC.

Keys:
this computer holds the GitHub sign-in that mints the configuration,
and minting needs admin access to the repository,
or Administration write on a fine-grained token
([REST: just-in-time runner](https://docs.github.com/en/rest/actions/self-hosted-runners#create-configuration-for-a-just-in-time-runner-for-a-repository)):
that key can also change the repository's settings,
which is why the spot-machine way avoided storing it at GitHub
(`doc/decision/ci-provider.md:504-510`).
It stays on this computer and never reaches the Mac,
the Windows computer or the guest.
The guest receives one encoded configuration,
which authenticates that one runner;
GitHub removes the runner after its one job.
A third-party experiment reports that the configuration is inert once the runner entry is gone
and that it adds only the labels passed,
not implicit ones
([clems4ever/github-runner issue 49](https://github.com/clems4ever/github-runner/issues/49)):
neither is in GitHub's documentation,
so the trial in "What to measure first" checks both.
The job inside holds only its workflow's `GITHUB_TOKEN`,
read-only for this workflow.

A stranger's pull request:
the fork's workflow runs in a fresh guest,
so it finds neither the Mac's files and keys nor the owner's keys on this computer,
and it gets no secrets and a read-only token
([events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflows-in-forked-repositories)).
The guest still uses the shared home network,
so the code can reach other devices there,
and the owner's approval setting still gates every external run.
The launcher can refuse refs that are not this repository's,
for example main and branches of this repository.

This computer off or restarted:
nothing launches,
and a queued job waits up to 24 hours and then fails
([routing precedence](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#routing-precedence-for-self-hosted-runners)).
A guest already running keeps running and finishes its job by itself;
the host-side deadline ends a guest whose launcher died,
and a job whose runner disappears mid-job ends at its workflow's timeout.

Busy or hung:
a macOS machine needs 4 GiB at least and at most half of the memory programs could have on the Mac,
so create is refused with the numbers when the Mac is busy;
only one create runs at a time through the host hold,
and Apple allows two macOS machines at once.
If the Mac is unreachable,
create fails within its bound and the job waits in the queue.
If the Mac hangs mid-job,
the deadline runs only when its helper still runs,
else the job ends at its timeout.
On the Windows computer the same hold and memory rule apply to Hyper-V.

At once:
one macOS machine in practice,
because of the Mac's 16 GiB and the half rule;
two at most by Apple's limit.
On the Windows computer as many Windows children as its 32 GB and the hold allow,
one create at a time.

Cost:
nothing from GitHub,
because the job waits as a self-hosted job and consumes no hosted-runner minutes;
electricity is unmeasured;
the wait adds the launcher's poll interval and the machine's create time (20 s measured for a macOS guest).
For comparison,
the Namespace Mac job used 386 units for 6.43 minutes
(`.github/workflows/music-player-tests-on-windows-and-mac.yml:38-40`),
about $0.58 beyond the plan at $0.0015 a unit
(`doc/decision/ci-provider.md:271-290`).

What rules it out:
there is no Xcode in the macOS base,
and nobody has tried installing one in a guest,
nor whether an Apple account and how much disk it needs;
the memory floor may refuse a macOS guest whenever the owner's work leaves under 8 GiB programs may have;
the launcher needs a settings-capable GitHub sign-in on this computer;
the Windows base lacks MSVC,
so the MSVC legs cannot run there,
and the Windows arm64 leg cannot run on the x64 Windows computer;
the release's macOS 15.8.5 and SDK 26.2 must be baked into the base,
or the owner must accept a newer SDK in the shipped dmg.

### A runner of GitHub's on this computer that calls mvm

How,
with the macOS tests job:
this computer is registered as a GitHub runner with a label such as `mvm-mac-driver`,
and the workflow job names that label.
Its steps become one script that calls `mvm` on this computer:
create a macOS guest on the Mac,
bring the checkout in with `mvm push` or let the guest fetch the commit,
run the job's programs inside with `mvm exec`,
pull the result files,
and upload the artifact from this computer.
The Windows computer's job works the same through `--backend hyper-v`.

Keys:
this computer stores its runner credential in the owner's account,
beside the owner's gh sign-in and the SSH key to the Mac,
which the runner's user can already read;
the job also gets its workflow's `GITHUB_TOKEN`.
The Mac and its guest hold no GitHub credential.

A stranger's pull request:
an approved fork run executes on this computer as the owner's user,
where the account's keys,
the gh sign-in,
the repository's checkouts and other agents' worktrees lie.
"What shapes every way" assumes that GitHub's programs must not reach exactly that.

This computer off or restarted:
jobs queue as in way B,
and a restart kills the running job and would leave its guest unless the guest carries `mvm`'s deadline.

Busy or hung:
the job waits on this computer's runner and on `mvm`'s hold and memory rule on the Mac,
all inside the workflow's timeout.

At once:
one job per registered runner;
more runners allow more,
bounded by the Mac's memory and holds.

Cost:
nothing from GitHub;
electricity and this computer's work,
with the same Namespace comparison as way B.

What rules it out:
the fork's code on this computer with the owner's keys;
the job's steps must be rewritten out of the composite action anyway;
and the missing Xcode and SDK pin of way B.

### A program here that asks GitHub for waiting work, and a job that waits for its result

How,
with the macOS tests job:
the workflow job becomes a GitHub-hosted `ubuntu-latest` job that records a request and waits.
Its steps open a check run on the head commit,
with `checks: write` added to its permissions,
and poll it until it completes.
A small program on this computer polls GitHub for such a request,
takes one,
creates a macOS guest with `mvm`,
checks out the head commit inside it,
runs the job's commands directly through `mvm exec` with no GitHub runner in the guest,
writes the conclusion and an excerpt of the log into the check run,
and destroys the guest.
The waiting job prints the excerpt and ends with the conclusion.
The Windows computer's job is the same.

Keys:
this computer holds a token with `checks: write`,
`actions: read` and `contents: read`,
a GitHub App installation token or a fine-grained token,
which cannot change the repository's settings.
The waiting job's own `GITHUB_TOKEN` needs `checks: write`
and its workflow needs `actions: read` to see the requests.
The Mac and its guest hold no GitHub credential;
the guest holds the checkout by itself.

A stranger's pull request:
a fork's run gets a read-only token
([events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflows-in-forked-repositories)),
so its waiting job cannot write a check;
the request never opens,
and no guest is made for a fork unless the program is told to serve fork heads itself.
The owner's approval setting still gates every external run.

This computer off or restarted:
the waiting job polls to its own bound and fails,
wasting its host minutes;
this computer restarts and can take a request that still waits.

Busy or hung:
the same `mvm` limits as way B,
plus the waiting job's own bound and the workflow timeout.

At once:
one guest at a time in practice,
as in way B.

Cost:
nothing from GitHub on a public repository for the hosted wait;
electricity and the same Namespace comparison.

What rules it out:
the job's steps must be rewritten outside GitHub Actions:
the composite action's `uses:` steps,
its cache restoration and its artifact upload do not exist there,
and the REST endpoints for artifacts only list,
get,
delete and download one
([REST: artifacts](https://docs.github.com/en/rest/actions/artifacts#about-artifacts-in-github-actions)),
so logs and files need another channel;
two tokens and a polling wait for the same fresh guest way B already gets.

### An existing autoscaler for macOS virtual machines

Programs that already turn GitHub's job queue into virtual machines:

- Tart and Orchard,
  from the OpenAI and Cirrus Labs organisations,
  run macOS and Linux virtual machines on Apple silicon and orchestrate them across Macs
  ([Tart](https://github.com/openai/tart),
  [Orchard](https://github.com/openai/orchard)).
  A runner built on them watches GitHub's job queue,
  mints a just-in-time configuration and creates an Orchard virtual machine for each job,
  then deletes it
  ([Tuist Runners](https://github.com/tuist/tuist/pull/10264)).
- Tartelet manages ephemeral GitHub Actions runner virtual machines on one Mac from a macOS app
  ([tartelet](https://github.com/framna-dk/tartelet)).
- Cirun's on-premise agent runs on the Mac,
  connects out to Cirun's API,
  starts Lume virtual machines per job and defaults to at most two on macOS;
  it needs the Cirun GitHub App installed
  ([Cirun on premise](https://docs.cirun.io/on-prem)).
- GitHub's own Actions Runner Controller and Runner Scale Set Client do the same demand-to-runner loop on Kubernetes and other infrastructure,
  and the client names support for Linux,
  Windows and macOS
  ([self-hosted runner reference](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#github-actions-runner-scale-set-client)).
- Anka Build Cloud is a commercial macOS virtual machine system beside them
  (met through its GitLab executor and Packer plugin listings,
  not read for this page).

How,
with the macOS tests job:
the runner label in the workflow is the one the autoscaler registers;
the job queues;
the autoscaler sees the demand through GitHub's scale set or its own service,
makes a machine,
registers a one-job runner inside it,
and removes the machine after the job.
Where it differs from way B:
the machine comes from that program's own images and bookkeeping,
usually on the same Mac,
and not through `mvm`.

Keys:
Cirun's agent holds an API token for Cirun on the Mac,
and the Cirun GitHub App must be installed on the repository
([Cirun on premise](https://docs.cirun.io/on-prem));
the Tuist runner mints just-in-time configurations from a GitHub sign-in kept in its server
([Tuist Runners](https://github.com/tuist/tuist/pull/10264)).
The rest were not read for this page,
so their keys are unmeasured here.

A stranger's pull request:
the same exposure as any one-job runner on a public repository;
the guest confines it,
the guest's shared network does not,
and the approval setting gates it.

This computer off or restarted:
no effect when the autoscaler runs on the Mac;
a Cirun or Orchard controller outside would be that service's availability.

Busy or hung:
the autoscaler knows its own limits,
not `mvm`'s hold,
half-memory check,
notes and deadlines,
so it and other agents' `mvm` work compete for the same 16 GiB without seeing each other.

At once:
the autoscaler's own cap;
Cirun defaults to two on macOS
([Cirun on premise](https://docs.cirun.io/on-prem)).

Cost:
the programs are free or paid services not priced here;
the Mac's electricity and the owner's computer time are the same.

What rules it out:
the owner chose "UTM plus ours" on 2026-12-25 and did not choose Tart or Lume
(`doc/decision/owner-answers-of-2026-12-25-on-the-windows-computer-and-the-mac-as-hosts-of-mvm.md:49-66`);
a second owner of machines on the Mac beside `mvm`,
invisible to `mvm list`,
its memory check and its deadlines;
and none was examined for the Windows computer.

### A tunnel from GitHub's job into this computer's mvm

How,
with the macOS tests job:
a program on this computer keeps an outbound connection to a public relay or a rented small machine;
the GitHub-hosted job connects to that relay with a secret and issues `mvm` commands,
making the Mac guest and running the work exactly as the chosen spot-machine way calls `mvm`.
A repository secret can hold the relay's password;
forks cannot read it
([events that trigger workflows](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflows-in-forked-repositories)).

Keys:
the relay secret sits in repository secrets and is readable to every job on main and on this repository's branches;
the relay sees the traffic and is reachable from anywhere.

A stranger's pull request:
the fork's job cannot read the secret,
so it cannot use the tunnel;
an approved same-repository branch job can,
and then holds the secret.

This computer off or restarted:
the tunnel goes down and the job fails rather than waits;
on restart the tunnel comes back.

Busy or hung:
as way B,
plus the tunnel's own failure.

At once:
as way B.

Cost:
a relay or tunnel service and its upkeep,
not priced here,
beside the Mac's costs.

What rules it out:
this computer takes no connection from GitHub and stands behind the VPN;
a public endpoint in front of this computer's `mvm` needs a host and network change the owner must authorise,
widens what the internet can reach,
and is the one way that copies the spot-machine shape at that price.

### What already runs today, and the owner's fallback

- `mvm --backend utm run-commit` runs one command in a fresh Ubuntu 24.04 arm64 machine on the Mac,
  in a checkout of a pushed commit;
  with the dev-tools base the measured setup was 118 to 129 s,
  of which the checkout about 106 to 118 s,
  and 164.79 s with the checkout 151.47 s on a base without dev tools
  (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:2967-3022`,
  `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md:3124-3166`).
  It serves arm64 Linux jobs and cannot serve the macOS job.
- `mvm --backend hyper-v run-commit` does the same for a Linux x64 guest,
  and with `--image windows` for a fresh Windows child of the dev-tools base
  (`package/mvm/cli/doc/windows-machines-on-hyper-v.md:210-315`).
  That Windows child builds the GNU target and not MSVC,
  so it serves the `windows-x64-gnu` leg and not `windows-x64` or `windows-arm64`.
- The owner named GitHub's own Mac as the fallback while Namespace is short:
  its release job's longest of six successful runs was 18.3 minutes,
  and on 2026-12-26 it gave no arm64 Mac in four tries of 15 minutes
  (`.github/workflows/music-player-release.yml:370-372`,
  `.github/workflows/music-player-tests-on-windows-and-mac.yml:25-26`).
  It does not go through `mvm`.

## Ranking and questions for the owner

Ranking:
B (a fresh machine of that computer for each job,
as a one-job runner) > D (a program here that asks GitHub for waiting work,
and a job that waits for its result) >
A (a runner of GitHub's on the computer itself) > C (a runner of GitHub's on this computer that calls `mvm`) >
E (an existing autoscaler for macOS virtual machines) > F (a tunnel from GitHub's job into this computer's `mvm`).

- B over D:
  B leaves the job's steps untouched,
  so the composite action,
  its caches,
  its logs and its artifacts work as they do now;
  D must rewrite every step outside GitHub Actions and has no REST way to upload a workflow artifact.
- D over A:
  D runs inside a fresh `mvm` guest,
  so the computer's files and keys stay out of reach and the base pins macOS and Xcode;
  A runs the build on the computer itself with the owner's user,
  bypassing `mvm`'s memory rule,
  and follows the host's macOS 27.2.1 and its Xcode.
- A over C:
  A at least keeps the job on the Mac,
  while C gives an approved branch's or fork's code this computer's account,
  its keys and its checkouts;
  A rewrites nothing and C rewrites every step.
- C over E:
  C uses the `mvm` and the Mac access that exist;
  E installs another owner of machines on the Mac,
  which Tart and Lume were not chosen to be on 2026-12-25,
  and which knows nothing of `mvm`'s holds,
  notes and keys.
- E over F:
  E stays behind the home network;
  F publishes a way from the internet into this computer's `mvm`.

The owner answered two of the three questions on 2027-01-01,
and asked for a trial of each way before the third
([their words](#what-the-owner-answered-on-2027-01-01)).

What the first draft of this page asked beside them is settled for now,
each the narrower choice,
which the owner can widen:

- Somebody else's pull request runs on neither computer;
  only branches of this repository do.
  Chosen by Claude.
- The Windows machines take the GNU jobs only,
  because [the dev tools leave MSVC out](../decision/windows-dev-tools-leave-msvc-out.md).
- No job starts on either computer while this computer is off.
  It follows from the recommended way,
  and the question to the owner says so.
- The Mac takes these jobs first,
  and GitHub's Mac is the way out,
  as the owner's words in "What this is for" say.
- Which SDK the release's disk image needs is left for later:
  the tests do not depend on it.

## What to measure first

Each trial is small and decides one question.
The first two are done for the desktop app's tests:
a fresh machine with Apple's Command Line Tools,
Node,
Rust and CMake passed them with 3 GiB,
no Apple account was asked for,
and the numbers are in
[the record](mvm-on-the-windows-computer-and-the-mac-evidence.md#desktop-macos-player-tests-in-a-fresh-machine-under-utm-on-the-mac).
Full Xcode and making the disk image were not tried.
The others have not been run.

1.  Does a macOS guest have what the job needs?
    Make one `mvm --backend utm` macOS machine at 4 processors and 4 GiB,
    and print `sw_vers`,
    `xcode-select --print-path`,
    `xcrun --show-sdk-version`,
    `xcodebuild -version` and whether `hdiutil` and a compiler answer.
    Then try installing Command Line Tools and Xcode and record the time,
    the disk on `/Volumes/MacData` and whether an Apple account was asked for.
    Decides whether any macOS job can run in a guest and whether SDK 26.2 can be had.
2.  Does the job fit the Mac's memory and how long does it take?
    Run the desktop app's macOS tests inside a fresh guest at the largest size the half rule allows,
    recording whether create succeeds,
    the highest processors and any out-of-memory line in `mvm`'s run report,
    and the wall time against the Namespace 6-core,
    16 GB measurement of 2m44s.
    Decides whether the 16 GiB Mac can hold the job beside the owner's work.
3.  Does the one-job sign-in path work end to end?
    On a throwaway branch,
    name the launcher's label in the macOS tests job,
    mint one just-in-time configuration by hand with the owner's `gh` token,
    create a guest,
    start the runner with `--jitconfig`,
    and record the wait from queued to job start,
    whether the job is assigned with only the labels passed,
    whether the registration is gone after the job,
    and whether a fine-grained token with only Administration write can mint it.
    Decides way B against GitHub as it is and the least privilege for the sign-in.
4.  What does a failure look like?
    Interrupt the launcher and destroy the guest mid-job,
    and separately let a guest sit past its `--delete-after`;
    record what GitHub reports for the job and when,
    what `mvm list` and `mvm leftovers` show,
    and that the next create of the same name clears what was left.
    Decides whether stale notes or jobs need a hand.
5.  Does a macOS guest start with nobody signed in?
    Create one while the Mac's console is at the login window or locked,
    and record whether create and `mvm exec` answer.
    Decides whether the Mac must stay signed in for jobs to run.
6.  What does a Windows job need and take in a Hyper-V child?
    Run the Windows x64 GNU tests step of the music-player action inside a fresh `--image windows` child of the dev-tools base,
    recording create,
    checkout and test time and peak memory,
    and confirming that the MSVC target fails for want of `link.exe`.
    Decides whether the Windows computer takes the GNU leg and confirms MSVC stays on GitHub's machines.
7.  Does the Windows computer hold two guests and refuse a third as the Mac does?
    Make one Windows child,
    ask for a second,
    and record the memory the host reports and the refusal line when the half rule binds,
    while another agent's guest stands if one exists.
    Decides concurrency on the Windows computer.
