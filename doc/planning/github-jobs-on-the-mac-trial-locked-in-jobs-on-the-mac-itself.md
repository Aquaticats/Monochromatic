# Trial: locked-in jobs on the Mac itself

Written by Claude,
2027-01-01T17:23:00-05:00,
a trial record with a prototype,
unapproved and non-final.
Who decided,
did and checked:
the owner asked for a trial of each way on 2027-01-01 and asked "What would give us the most amount of parallelism?".
Claude ran the sandbox,
probes and concurrency measurements on the Mac and wrote this page.
Nothing here was accepted or checked by the owner.
The prototype is in the run's scratch folder,
not in a package.
What is open is listed under "Questions this way leaves open".
Masking:
the Mac's host name and account name,
the GitHub owner name and every token are replaced by placeholders.

## Versions and masking

- Mac:
  arm64 macOS 27.2.1,
  build 26B131,
  8 processors,
  16 GiB (`sysctl -n hw.ncpu hw.memsize` printed `8` and `17179869184`).
  Before writes `df -h /Volumes/MacData` printed 3.6 TiB,
  359 GiB used,
  3.3 TiB available;
  `vm_stat` and `sysctl -n vm.swapusage` were checked before each write.
- Xcode 27.0,
  build 27A266a;
  Apple clang 21.0.0 (clang-2100.3.34.2);
  Swift 6.4;
  `rustc` 1.99.0-nightly.
- GitHub's runner:
  `actions-runner-osx-arm64-2.339.1.tar.gz`,
  87,173,018 bytes,
  SHA-256 matching the release asset.
- Trial repository:
  `<owner>/mac-job-ways-trial`,
  workflow `job-on-a-mac` at commit `c108f6fdcb2267d9f2d8993fdea67a43cfdfe840`.
- All trial files on the Mac were below `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/`.
  The seed file beside the runner folders,
  `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/a-file-the-job-should-not-see`,
  held 49 bytes and mode 600.

## 1. Locked in with `/usr/bin/sandbox-exec`

`man sandbox-exec` on this Mac prints `The sandbox-exec command is DEPRECATED`,
and the page points to the App Sandbox instead.
Projects that still rely on it today:

- Bazel's `darwin-sandbox` uses Apple's `sandbox-exec` on macOS
  ([Bazel sandboxing](https://bazel.build/versions/7.7.3/docs/sandboxing)).
- Nix constructs a `sandbox-exec` profile for builds when `sandbox = true` on Darwin
  ([Nix sandbox options](https://releases.nixos.org/nix/nix-2.21.4/manual/command-ref/conf-file.html),
  [NixOS/nix issue 317](https://github.com/NixOS/nix/issues/317)).
- Chromium's macOS sandbox is Seatbelt,
  the mechanism `sandbox-exec` exposes
  ([Chromium Seatbelt code](https://codereview.chromium.org/2869203003)).

### The profile and what it allowed

A profile starting with `(deny default)` ran GitHub's ephemeral runner and every process it started.
The runner was started from SSH as:

```sh
# on <the Mac>, inside the runner folder
env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin \
  HOME="$R/home" TMPDIR="$R/tmp" REAL_HOME="$RH" \
  /usr/bin/sandbox-exec -D OWN="$R" \
  -D XCTMP=/private/var/folders/<hash>/T \
  -f profile-runner.sb ./run.sh
```

`OWN` was the runner's own folder on `/Volumes/MacData`;
`HOME` and `TMPDIR` were subfolders of it.
The profile allowed:

- reads of `/`,
  the literal ancestor directories of `OWN`,
  `/System`,
  `/usr`,
  `/bin`,
  `/sbin`,
  `/private/etc`,
  `/private/var/db`,
  `/Library/Developer`,
  `/Library/Frameworks`,
  `/Library/Apple`,
  `/Library/Application Support`,
  `/Applications/Xcode.app`,
  two literal Xcode preference plists,
  `/dev`,
  `OWN`,
  and `XCTMP`;
- writes only to `OWN`,
  `/dev/null`,
  and `XCTMP`;
- `process-exec`,
  `process-fork`,
  `sysctl-read`,
  `network*`,
  `file-read-metadata`,
  local mach registration,
  and the named mach services `com.apple.system.logger`,
  `com.apple.bsd.dirhelper`,
  `com.apple.trustd.agent`,
  `com.apple.SecurityServer`,
  `com.apple.cfprefsd.agent`,
  `com.apple.dnssd.service`,
  `com.apple.system.notification_center`;
- `(deny appleevent-send)`.

What each part had to be allowed for:

- The runner refused to start with
  `Permission to read the directory contents is required for '.../runner-...' and each directory up the hierarchy. Access to the path '.../mac-job-ways-trial-2027-01-01' is denied.`
  Allowing `file-read-data` on the literal ancestor directories let it start;
  the seed inside the parent directory stayed unreadable (`seed present`,
  `seed not readable`).
- Network and TLS needed the named mach lookups;
  without `com.apple.SecurityServer` the runner logged
  `Runner connect error: The SSL connection could not be established, see inner exception..`
  and stayed offline;
  adding it brought the runner online.
- `checkout`,
  the cache restore,
  the compiler,
  `hdiutil` and upload each worked or failed as recorded below.
- `xcodebuild -version`,
  `xcrun` and `git` wrote `xcrun_db-*` and `ResultBundle_*.xcresult` under
  `/private/var/folders/<hash>/T` even with `TMPDIR` inside `OWN`;
  allowing `XCTMP` for writes removed the errors.
  Without that allowance the same commands still succeeded with `couldn't create cache file` warnings.
- `CLANG_MODULE_CACHE_PATH="$OWN/home/Library/Developer/Clang/ModuleCache"` put clang's module cache inside `OWN`.
  Without it clang tried `/private/var/folders/<hash>/C/clang/ModuleCache/...` and failed with `Operation not permitted`.
- `HOME` inside `OWN` put Xcode's default `~/Library/Developer/Xcode/DerivedData` inside `OWN`;
  no build here made a DerivedData folder,
  so that path was not exercised.

### What the job could reach, sandboxed and as the control

`locked-in-probes` ran twice in the same private repository,
once under label `trial-locked-3` in the sandbox and once under `trial-control-1` without it.
The control recorded counts only:
no secret and no file content was printed.
Evidence is in the kept logs `probes-sandbox-2.log` and `probes-control.log`.

- HOME and TMPDIR:
  sandbox `home-is-own yes`,
  `tmpdir-is-own yes`;
  control `home-is-own no`,
  `tmpdir-is-own no`.
- The owner's home folder entries:
  sandbox `real-home-entries 0`,
  `real-home-ssh-entries 0`,
  `real-home-list-exit 1`;
  control `real-home-entries 83`,
  `real-home-ssh-entries 6`,
  `real-home-list-exit 0`.
- The seed file beside the runner folder:
  sandbox `seed present`,
  `seed not readable`,
  `outside-write no`;
  control `seed present`,
  `seed readable bytes 49`,
  `outside-write yes`.
- The login keychain:
  sandbox `security list-keychains` printed only `"/Library/Keychains/System.keychain"` (41 bytes on stdout,
  exit 0),
  `security dump-keychain` printed 0 bytes on stdout and stderr (exit 0);
  `security list-keychains -d user` printed nothing under the same profile.
  Control `security list-keychains` printed 95 bytes (2 keychain paths),
  `security dump-keychain` printed 61,121 bytes on stdout (exit 0).
  No secret was printed.
- Another process of the user:
  sandbox `ps-user-count 0`,
  `ps-other-count 0`,
  `kill -0` to the other PID exit 1,
  `lldb --batch -p <pid>` exit 1;
  control `ps-user-count 414`,
  `ps-other-count 1`,
  `kill -0` exit 0,
  `lldb --batch -p <pid>` also exit 1 because this is a non-interactive debug session
  (`error: attach failed: this is a non-interactive debug session, cannot get permission to debug processes.`).
  So lldb attach was refused in both arms;
  the control refusal is for its own reason.
- Apple events:
  sandbox `osascript -e 'tell application "Finder" to get name of startup disk'` exit 1,
  0 bytes of output;
  `tell application "Finder" to get name` returned the string `Finder` but
  `count windows` failed with `Can't get application "Finder". (-1728)`.
  Control `osascript -e 'tell application "Finder" to get name of startup disk'` and `count windows`
  both failed with `Finder got an error: AppleEvent timed out. (-1712)`.
  No dialog was answered;
  the control Apple-event part was stopped after those timeouts.
- The clipboard:
  sandbox `pbpaste` exit 1,
  0 bytes,
  `pbcopy` exit 1;
  control `pbpaste` exit 0,
  0 bytes;
  `pbcopy` was not run in the control to avoid overwriting the owner's clipboard.
- `launchctl submit`:
  sandbox exit 1;
  control exit 0,
  and the submitted `/usr/bin/true` job was removed.
- Writing a login item under `~/Library/LaunchAgents`:
  sandbox attempt exit 1;
  control `test -w` exit 0 (writable),
  and the control did not write one.

### The trial job inside the sandbox

Run `53204310248` on `trial-locked-1` ran `job-on-a-mac` under the sandbox.
It was the first sandbox profile,
with broad mach lookup and without the `XCTMP` fix,
and the job succeeded;
run `53207425779` on `trial-locked-4` used the narrower profile.
Every step was read in the log,
not only the colour:

- `checkout`:
  succeeded in both runs.
  In the first run git printed `couldn't create cache file '/var/folders/.../T/xcrun_db-...'` warnings;
  in the narrow profile with `XCTMP` allowed,
  no such warnings appeared.
- `what the job sees`:
  `home-entries 0`,
  `ssh-entry-count 0`,
  `seed present`,
  `seed not readable`,
  `trial-folder not writable`,
  `trial-folder-previous-marker absent`.
  `ls /Volumes` counted 6 because the literal `/Volumes` directory was allowed for the runner path.
- `cache`:
  `Cache hit for: kept-macOS-ARM64`,
  restored 300 bytes,
  then `Post cache` said
  `Cache hit occurred on the primary key kept-macOS-ARM64, not saving cache.` on the second run.
- `compiler`:
  `xcode-select -p` printed `/Applications/Xcode.app/Contents/Developer`;
  `xcrun --show-sdk-version` failed with
  `xcodebuild: error: SDK "/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk" cannot be located.` and
  `xcrun-sdk-version-exit 1` (the same lookup fails without the sandbox on this Mac);
  `cc --version` printed `Apple clang version 21.0.0 (clang-2100.3.34.2)`;
  `cc hello.c -o hello && ./hello` printed `compiled` and `compile-exit 0`;
  `xcodebuild -version` exited 0 and printed `Xcode 27.0` and `Build version 27A266a`.
  In the narrow profile xcodebuild also wrote its error result bundle to `XCTMP`.
- `disk image`:
  failed in both runs with `hdiutil: create failed - Device not configured` (first run) and
  `hdiutil: create failed - Operation not permitted` (narrow profile).
  The step has `continue-on-error`,
  so the step conclusion was `success` while its log held the failure.
  The sandbox denial log showed the missing operations:
  `mach-lookup com.apple.system.hdiejectd.xpc`,
  `system-info vfs.disk-space`,
  `iokit-open-user-client IOHDIXControllerUserClient`,
  `sysctl-write vfs.generic.noremotehang`,
  `ipc-posix-shm-read-data apple.shm.notification_center` and `apple.cfprefs.*`,
  and `file-write-data /dev/dtracehelper`.
  A profile with broad file read,
  mach lookup and network still failed `hdiutil` with `Operation not permitted`,
  so `hdiutil` did not pass inside this sandbox.
- `hand the file in`:
  `No files were found with the provided path: trial.dmg. No artifacts will be uploaded.`
  because `hdiutil` had failed.
  An earlier run without `hdiutil` failing upload succeeded (previous trial page),
  but this sandbox run did not upload a file.

## 2. A user of its own for the jobs

Not tried:
creating a user needs an administrator,
and this trial used no `sudo` and changed no Mac setting.
What it would take:

- An administrator creates a standard user and its home folder from System Settings or with
  `sudo sysadminctl interactive -addUser <jobuser> -fullName "<Job User>" -password -`
  and,
  if remote login is restricted to a group,
  `sudo dseditgroup -o edit -a <jobuser> -t user com.apple.access_ssh`.
  Apple's support page says a standard user is set up by an administrator and can install apps
  and change their own settings but cannot add users or change other users' settings
  ([Set up users, guests, and groups on Mac](https://support.apple.com/guide/mac-help/mtusr001/mac)).
  Apple's archived support article warns that creating users with a root command line process can leave
  authentication problems and recommends authenticating as an administrator,
  `sysadminctl interactive` ([Apple support 101514](https://support.apple.com/en-us/101514)).
- A job starts as that user over SSH without anyone signed in at the screen:
  `ssh <jobuser>@<the Mac> 'cd <job folder> && ./run.sh'`.
  SSH starts a launchd session for that user;
  the trial's GitHub jobs printed `launchctl-managername Background`
  with nobody signing in for the runner.
  The runner needs no GUI session for checkout,
  cache,
  compiler or upload;
  whether it needs one for a signing or GUI test was not tried.
- What is left to read for the job user:
  on this Mac `ls -ld ~` printed `drwxr-x---@ ... <owner> staff ... /Users/<owner>`,
  so other users have no read or traverse permission on the owner's home folder;
  `ls -ld /Volumes/MacData` printed `drwxrwxr-x@ ... <owner> staff ... /Volumes/MacData`,
  so a standard user can traverse and list the external drive (the `@` marks extended attributes or ACLs,
  which were not read in detail).
  The seed file and runner folders below `/Volumes/MacData` therefore need their own ownership and modes
  chosen so the job user cannot read the owner's folders there.

## 3. How many jobs at once

One real build,
no artificial load:
`swiftc -O main.swift -o app` on a single Swift source of 400 small functions and a loop,
in its own folder under the trial root.
Compilers present:
`swiftc` 6.4,
`clang` 21.0.0,
`rustc` 1.99.0-nightly and `cargo`.
The build took 2 seconds per job,
not the 1 to 3 minutes the brief suggested;
therefore these rates measure Swift compiler startup and one small frontend,
not a realistic long build.
The compiler ran `swiftc` as one driver,
one `swift-frontend` child for the single file;
a sample during a build showed `swiftc-pid=29502 threads=6 procs=1`.

Results from `concurrency.sh` (kept as `concurrency.log`),
1,
2,
3 and 4 at once,
twice each,
in turns:

- 1 at once:
  run 1:
  job 2 s,
  total 2 s,
  1,800 jobs/hour;
  run 2:
  job 2 s,
  total 2 s,
  1,800 jobs/hour.
- 2 at once:
  run 1:
  both 2 s,
  total 3 s,
  2,400 jobs/hour;
  run 2:
  both 2 s,
  total 2 s,
  3,600 jobs/hour.
- 3 at once:
  run 1:
  all 2 s,
  total 2 s,
  5,400 jobs/hour;
  run 2:
  all 2 s,
  total 2 s,
  5,400 jobs/hour.
- 4 at once:
  run 1:
  all 2 s,
  total 3 s,
  4,800 jobs/hour;
  run 2:
  all 2 s,
  total 2 s,
  7,200 jobs/hour.

Memory and what a person would notice:
`memory_pressure` stayed `System-wide memory free percentage: 84%` in every sample;
`sysctl vm.swapusage` stayed `total = 2048.00M used = 684.94M free = 1363.06M (encrypted)` in every sample;
`vm_stat` pages free stayed about 54,000 to 61,900 with inactive about 348,900 to 349,700 in every sample;
`top -l 1 -n 0` reported 74.5% to 87.4% idle CPU.
No swapping appeared,
so the run was not stopped.
At these 2-second builds a person at the Mac would not notice;
a real 1 to 3 minute CPU-bound job would use the 8 processors and would be noticeable,
which was not measured here.

## 4. What the other ways can do at most

- Virtual Macs on one Mac:
  Apple's macOS licence permits up to two additional copies or instances of macOS in virtual
  operating system environments on each Apple-branded computer already running macOS,
  for software development,
  testing,
  macOS Server or personal non-commercial use
  ([Apple EULA quoted on Apple's developer forum](https://developer.apple.com/forums/thread/845455),
  [macOS Sequoia EULA](https://www.apple.com/legal/sla/docs/macOSSequoia.pdf)).
  Apple's engineer answered that the limit of two virtual Macs is part of the macOS EULA
  ([Apple forum 729580](https://developer.apple.com/forums/thread/729580)).
  The Mac's `mvm` documentation records the same cap of two macOS machines and says a macOS machine
  takes at most 4 processors and 6 GiB
  ([machines on the Mac](../../package/mvm/cli/doc/machines-on-the-mac.md)).
- GitHub's own Macs for a public repository:
  standard GitHub-hosted runners are free and unlimited on public repositories;
  the arm64 `macos-15` and `macos-latest` runner has 3 M1 cores, 7 GB memory and 14 GB SSD,
  the Intel runner has 4 cores and 14 GB.
  The maximum concurrent macOS jobs is 5 on Free, Pro and Team and 50 on Enterprise,
  shared between standard and larger runners
  ([GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners),
  [Actions limits](https://docs.github.com/en/actions/reference/limits)).
  Pricing for private repositories is $0.062 per minute for the 3-core or 4-core macOS runner,
  $0.077 per minute for the 12-core macOS larger runner and $0.102 per minute for the 5-core M2 Pro arm64
  larger runner; larger runners are not free on public repositories
  ([Actions runner pricing](https://docs.github.com/en/billing/reference/actions-runner-pricing)).
  Our own runs of `macos-15` and `macos-latest` jobs of `Aquaticats/Monochromatic` in the last week:
  the workflow comments record GitHub giving no arm64 Mac in four tries of 15 minutes each on 2026-12-26
  (`.github/workflows/music-player-tests-on-windows-and-mac.yml:25-26`).
  A query of the last week's runs through `gh api` was started but did not finish before this revision
  (the kept file `gh-mac-waits.txt` was not written).
- A macOS machine rented elsewhere:
  Amazon EC2 Mac instances are bare-metal on Dedicated Hosts,
  one Mac instance per host,
  billed per second with a 24-hour minimum allocation period,
  on-demand only,
  no spot or reserved instances;
  AWS says an instance takes about 6 to 20 minutes to become ready
  ([EC2 Mac instances](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-mac-instances.html),
  [EC2 FAQs](https://aws.amazon.com/ec2/faqs/)).
- Building for the Mac on Linux,
  which nobody named:
  we can cross-compile some Rust code on Linux with a third-party macOS SDK,
  but Apple's Xcode and SDK
  licence allows the software only on Apple-branded hardware running macOS
  ([Xcode and Apple SDKs Agreement](https://www.apple.com/legal/sla/docs/xcode.pdf));
  the Mac jobs in `.github/workflows` today are:
  `music-player-tests-on-windows-and-mac.yml` job `macos-arm64` (tests the desktop app and packages the tests),
  `music-player-release.yml` job `build-desktop` matrix leg `macos-arm64` (builds the release binary and packs the `.dmg`),
  and `push-checks.yml` jobs `semantic-bridge-macos` and `fs-id-macos` (host evidence tests).
  None of these can run on Linux under that licence;
  the release binary build is the only part that could
  cross-compile in theory,
  and its disk image,
  tests and host evidence cannot.

## 5. Which mix gives the most jobs at once

The most jobs at once on this Mac comes from one locked-in GitHub runner per job folder under
`/usr/bin/sandbox-exec` (or one standard user of its own),
because the runner itself is cheap
and the sandbox starts in seconds,
while a virtual Mac is capped at two by Apple's licence and each
one takes 4 GiB or more;
GitHub's own Macs give at most 5 concurrent macOS jobs on Free,
Pro and Team
(50 on Enterprise) and are free on a public repository,
and a rented macOS host costs a 24-hour
minimum.
The cost of the locked-in way is one administrator setup for a separate user if the sandbox
is not used,
a hand-written sandbox profile whose exceptions had to be added for Xcode,
TLS and the
runner,
a failed `hdiutil` in this trial,
and the Mac's own 8 processors and 16 GiB shared with its owner;
GitHub's own Macs and a rented Mac cost no local CPU but wait in GitHub's queue or bill at least a day.
Since the task's build was only 2 seconds,
no measured jobs-per-hour rate for a real 1 to 3 minute
build was obtained.

## Questions this way leaves open

- Why did `hdiutil create` fail with `Device not configured` and `Operation not permitted` under the sandbox,
  and which exact file,
  IOKit and system-info allowances would let it pass?
- Does a sandboxed job with a separate standard user read `/Volumes/MacData` with the same permissions as
  the owner's user;
  does `ls -le` show an ACL on `/Volumes/MacData`?
- Does Xcode's DerivedData path actually stay inside the job folder for a real `xcodebuild` project,
  and does signing or a GUI test need a console session?
- Why did control `osascript` time out with `-1712` while sandbox `osascript` returned `-1728`;
  was a consent dialog left waiting on the Mac's screen?
- What is the jobs-per-hour rate for a real 1 to 3 minute build,
  and how many compiler threads does it use?
- How long did `macos-15` and `macos-latest` jobs of `Aquaticats/Monochromatic` wait in the last week?
