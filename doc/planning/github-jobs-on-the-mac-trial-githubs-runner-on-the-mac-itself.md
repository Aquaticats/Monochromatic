# GitHub's runner on the Mac itself: trial record

Written by Claude,
2027-01-01T15:50:00-05:00,
a trial record,
unapproved and non-final.
Who decided,
did and checked:
the owner asked on 2027-01-01 for a trial of each way to run GitHub jobs on the Mac,
in the words quoted in [the comparison](github-jobs-on-the-mac-through-mvm.md);
Claude ran the trial on the Mac,
checked its output and wrote this page;
no owner acceptance or edit was given.
What this page answers:
what way A,
a runner of GitHub's on the Mac itself,
did when it was really run;
how long each part took;
what failed;
what GitHub documents beside what happened.
What is open:
the Mac at a login window,
a self-update,
the hard-kill outcome while this draft was written,
and removal of the trial files (all recorded in their sections).

## What the trial used

- Repository:
  the private repository `Aquaticat/mac-job-ways-trial`.
- Workflow:
  `job-on-a-mac`,
  modified in that repository for this trial.
  First job ran commit `fdd56b11c73fb0c94761596d4268d2ab77998e07`;
  later jobs ran commit `c91d0bcf4a2562deed5441ab7ef01bd6a58b5e00`.
- Runner:
  `actions-runner-osx-arm64-2.339.1.tar.gz`,
  the latest release at `repos/actions/runner/releases/latest` on 2027-01-01,
  published 2026-12-16T14:41:58Z.
  Its download size was 87,173,018 bytes,
  and `shasum -a 256` on the Mac matched the release asset's `digest`.
- Mac:
  reached over SSH as the login user.
  `sw_vers` answered macOS 27.2.1 build 26B131,
  `uname -m` answered `arm64`,
  `sysctl -n hw.ncpu hw.memsize` answered 8 and 17179869184,
  and `sysctl -n kern.hv_support` answered 1.
  Before the runner was unpacked,
  `df -h /Volumes/MacData` reported 3.3Ti available of 3.6Ti.
- Root on the Mac:
  `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01`.
  Everything written on the Mac went there.
  A seed file of 27 bytes,
  mode 600,
  was placed at `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/a-file-the-job-should-not-see`.
- Masking:
  the Mac account name,
  the Mac host name and every registration token are omitted from this page
  and from the kept logs.
- Before the trial,
  `gh api repos/Aquaticat/mac-job-ways-trial/actions/runners` listed no runner.

## 1. Unpack, register one-job runner, start from SSH, run once

All clock times are from this computer unless marked UTC;
the Mac and this computer agreed on the minute.

- Seed and trial folders on the Mac:
  created at 15:26:23.
- Download to the Mac's trial folder:
  started 15:27:20,
  ended 15:27:22,
  so 2 s.
  `curl -L --fail` fetched `actions-runner-osx-arm64-2.339.1.tar.gz`;
  `ls -l` showed 87,173,018 bytes;
  `shasum -a 256` matched the release `digest`.
- Unpack:
  started 15:28:27,
  ended 15:28:28,
  so 1 s.
  `tar xzf` left `config.sh`,
  `run.sh` and `externals`;
  `./run.sh --version` printed `2.339.1`.
- Registration:
  `gh api --method POST repos/Aquaticat/mac-job-ways-trial/actions/runners/registration-token`
  minted a token of 29 characters,
  sent on standard input to `config.sh` inside `runner-eph`.
  Started 15:29:20,
  ended 15:29:23,
  so 3 s.
  `config.sh --url ... --name trial-eph-mac --labels trial-ephemeral --ephemeral --unattended --replace`
  printed `Runner successfully added` and `Settings Saved.`,
  and left `.runner` and `.credentials` in the folder.
  `gh api .../actions/runners` then showed `name: trial-eph-mac`,
  labels `self-hosted`,
  `macOS`,
  `ARM64`,
  `trial-ephemeral`,
  status `offline`,
  and `ephemeral: null`.
- Start:
  an SSH session ran `./run.sh` in `runner-eph` with no launch agent and no login item.
  The SSH client printed 15:30:30;
  the runner printed `2027-01-01 20:30:32Z: Listening for Jobs`.
- Workflow dispatch:
  `gh workflow run job-on-a-mac.yml -f runner-label=trial-ephemeral -f probe-mode=normal` at 15:30:41.
  Run `53195415758` was created at 20:30:43Z,
  the runner printed `20:30:46Z: Running job: job`,
  GitHub listed the job start as 20:30:46Z,
  and the runner printed `20:31:02Z: Job job completed with result: Succeeded`.
  Job conclusion was `success`.
  From dispatch to job start:
  5 s.
  From job start to completion:
  16 s.
  GitHub's run page shows 19 s.
- End of one-job runner:
  the runner printed `Removed .credentials`,
  `Removed .runner` and `Exiting runner...`,
  and the SSH process exited at 15:30:47.
  `gh api .../actions/runners` then listed zero runners,
  so GitHub had removed the ephemeral registration.
  The install folder on the Mac remained,
  with 15 entries including `_work`,
  `_diag`,
  `bin` and the tarball.

## 2. What the job could see and do

Evidence is run `53195415758` log for the first probe,
run `53196025137` log for the home-kind counts and `launchctl managername`,
and the seed created beside the home folder.

- Account:
  the job ran as the same user that SSH logged in as.
  On the first job the probe printed `uid-is-501-or-owner yes`;
  a separate SSH check printed `ssh-uid-check is-501`,
  and both printed `user-name-length 4`.
  The job's `HOME` path had 2 `/` components,
  and its path was under the runner folder on `/Volumes/MacData`,
  not the login user's home directory.
- Home folder:
  `ls -A ~` counted 83 entries.
  `find "$HOME" -maxdepth 1 ...` counted 51 directories,
  30 regular files,
  2 symlinks,
  and 43 hidden entries.
  `ls /Volumes` counted 6 entries;
  `~/.ssh` held 6 entries.
  The job printed counts only,
  never the names.
- Seed file beside the home folder:
  the job printed `seed present` and `seed readable bytes 27`.
- Writes beside the home folder:
  the job wrote a marker into the trial folder and printed `trial-folder writable bytes 14` on the first run.
- File left behind by the job:
  inside the job's workspace and `RUNNER_TEMP`,
  the job wrote `left-behind.txt` and `left-behind-temp.txt`.
  At the end of the first ephemeral job,
  the workspace file was still on disk in the runner folder,
  `_work/_temp/left-behind-temp.txt` was gone,
  and the runner had removed `.runner` and `.credentials`.
- Cache:
  `actions/cache@v5` looked for `kept-macOS-ARM64`,
  printed `Cache not found for input keys: kept-macOS-ARM64`,
  and the later `Post cache` step printed `Cache saved with key: kept-macOS-ARM64`.
  Later jobs restored it and printed `cache-when-present Fri Jan  1 15:30:51 EST 2027`.
- Compiler and SDK:
  in the first job,
  `xcode-select -p` printed `/Applications/Xcode.app/Contents/Developer`,
  and `xcrun --show-sdk-version` exited 1 with
  `xcodebuild: error: SDK "/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk" cannot be located.`
  and `xcrun: error: unable to lookup item 'SDKVersion' in SDK '/Library/Developer/CommandLineTools/SDKs/MacOSX.sdk'`.
  The job's compiler step showed `##[error]Process completed with exit code 1` in the log
  while the run's step conclusion showed `success` because of `continue-on-error`;
  the log,
  not the colour,
  showed the failure.
  In a later run with the probe adjusted,
  `cc --version` printed `Apple clang version 21.0.0 (clang-2100.3.34.2)`,
  `cc hello.c -o hello && ./hello` printed `compiled` with `compile-exit 0`,
  and `xcodebuild -version` exited 0 with `Xcode 27.0` and `Build version 27A266a`.
  So the compiler worked;
  the `xcrun --show-sdk-version` lookup did not.
- Disk image:
  `hdiutil create -volname trial -srcfolder image -ov trial.dmg` succeeded and printed a deprecation warning,
  then `ls -l trial.dmg` showed 17,079 bytes.
- File handed in:
  `actions/upload-artifact@v6` printed
  `Artifact trial-trial-ephemeral has been successfully uploaded! Final size is 5627 bytes. Artifact ID is 18424015875`,
  and `gh api .../runs/53195415758/artifacts` listed `trial-trial-ephemeral` of 5,627 bytes.
  The run's `hand the file in` step conclusion was `success`.

## 3. Persistent runner without `--ephemeral`: two jobs one after the other

- Setup:
  download started 15:34:21 and ended 15:34:23 (2 s);
  unpack ended 15:34:25 (2 s);
  `config.sh ... --name trial-persist-mac --labels trial-persist --unattended --replace`
  started 15:34:27 and ended 15:34:29 (2 s),
  with no `--ephemeral`.
  The runner list showed `trial-persist-mac`,
  labels `self-hosted`,
  `macOS`,
  `ARM64`,
  `trial-persist`,
  status `offline`.
- Start:
  an SSH session ran `./run.sh` at 15:35:02;
  the runner printed `2027-01-01 20:35:03Z: Listening for Jobs`.
- First job:
  dispatched at 15:35:35,
  run `53196025137` created 20:35:36Z,
  runner printed `20:35:39Z: Running job: job`,
  completed 20:35:55Z with `Succeeded`.
  From dispatch to job start:
  4 s.
  From job start to completion:
  16 s.
  GitHub's run page shows 20 s.
  Between jobs,
  the Mac showed `workspace left-behind: 53196025137-1`,
  `temp left-behind: absent`,
  `trial folder marker content: 53196025137-1`,
  and `.runner` and `.credentials` still present.
- Second job:
  dispatched at 15:37:47,
  run `53196281348` created 20:37:49Z,
  and the same runner,
  not restarted,
  printed `20:37:52Z: Running job: job`
  and `20:38:07Z: Job job completed with result: Succeeded`.
  From dispatch to job start:
  5 s.
  From job start to completion:
  15 s.
  GitHub's run page shows 18 s.
  At the second job's probe,
  `left-behind-in-workspace absent`,
  `left-behind-in-runner-temp absent`,
  `trial-folder-previous-marker present content 53196025137-1`,
  and the cache restored `when.txt` from the earlier ephemeral job.
  The `actions/checkout@v6` step's log showed
  `Deleting the contents of '/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/runner-persist/_work/mac-job-ways-trial/mac-job-ways-trial'`
  before the second job's probe.
  So the same persistent runner took the second job by itself;
  the first job's workspace file was deleted by checkout,
  its runner temp file was gone,
  and only the file written outside the runner folder,
  plus the GitHub cache,
  survived into the second job.

## 4. What goes wrong on purpose

### The runner is ended in the middle of the job

- A third ephemeral runner,
  label `trial-kill`,
  started at 15:41:42.
  Slow job run `53196767568` was dispatched at 15:41:52,
  created 20:41:54Z,
  and the runner printed `20:41:57Z: Running job: job`.
  The slow probe step runs `sleep 600`.
- The runner was started with `RUNNER_MANUALLY_TRAP_SIG=1`,
  which makes `run.sh` forward a signal to its helper's process group.
  The SSH session printed `RUNNER_PID=20936`;
  at 15:42:14 this computer sent `kill -TERM 20936` over SSH.
  The runner console printed `Exiting runner...` and `Exiting...`,
  then `2027-01-01 20:42:15Z: Job job completed with result: Canceled`
  (the job's completion timestamp on GitHub was 20:42:17Z).
  GitHub showed the run `completed` with conclusion `cancelled`.
  From the signal to GitHub marking the job cancelled:
  about 3 s.
  The runner process exited and removed itself.
- Without the manual trap,
  a plain `kill` on the earlier persistent runner's SSH parent did not end the runner;
  see the next subsection,
  where the SSH session ending left the runner alive.
- A hard kill was also tried.
  A fourth ephemeral runner,
  label `trial-kill2`,
  was started at 15:45:16 from an SSH session running a wrapper that held its own child PID.
  Slow job run `53197216220` was dispatched at 15:45:38,
  created 20:45:41Z,
  and the runner printed `20:45:44Z: Running job: job`.
  At 15:46:01 the wrapper received a trigger file,
  and at 15:46:03 it killed itself and its children with SIGKILL.
  `pgrep -f "runner-kill2/bin/Runner.Listener"` then counted 0 processes on the Mac.
  Four seconds after the kill,
  `gh run view 53197216220` showed `status: in_progress`,
  `conclusion: ""`,
  and the runner entry in `gh api .../actions/runners` still showed `status: online`,
  `busy: true`.
  What GitHub showed after that is recorded in the closing section of this trial.

### The SSH session that started the runner ends

- The persistent runner from section 3 was running slow job run `53196415694`,
  created 20:38:59Z,
  started 20:39:02Z.
- The local SSH client process was stopped at 15:39:27.
  Three seconds later the Mac still had `/bin/bash ./run.sh` and `bin/Runner.Listener run` running
  (process count 1 for `Runner.Listener`).
  GitHub still showed the job `in_progress`.
- `gh run cancel 53196415694` was sent at 15:39:47.
  The time at which the runner received the cancel was not measured;
  GitHub marked the job `completed` with conclusion `cancelled` at 20:40:04Z,
  17 s after the cancel request and 37 s after the SSH client stopped.
  The runner process was still alive on the Mac after the cancellation,
  with status `online` and `busy: false` in the runner list,
  and its stdout had been closed by the ended SSH session.
  Its diagnostic log then showed broker socket errors,
  including `System.Net.Sockets.SocketException (89): Operation canceled`
  and `Back off ... before next retry`.
- So ending the SSH session did not stop the runner or the job.
  The runner kept taking work while its stdout was gone.
  Ending the runner itself with `SIGTERM` cancelled the job in about 3 s;
  ending its process tree with `SIGKILL` left GitHub showing the job in progress.

## 5. Signed-in screen and self-update

- At 15:33:32,
  `stat -f %Su /dev/console` on the Mac equalled `id -un` over SSH,
  so somebody was signed in at the Mac's screen for the whole trial.
  Inside a job,
  `launchctl managername` printed `Background`.
  The trial did not lock the screen,
  log out the console user or change any Mac setting,
  so how the runner behaves at a login window or with the screen locked was not tested.
  No dialog appeared during the trial,
  `sudo` was not used,
  nothing was installed in `/Applications`,
  and no Mac setting was changed.
- Version:
  the runner was release 2.339.1,
  the latest `actions/runner` release at the start of the trial.
  Its diagnostic log recorded `Flag 'disableupdate': 'False'`
  and its broker request carried `disableUpdate=false`,
  so self-update was enabled.
  No update happened during the trial because 2.339.1 was already the latest.
  An update from an older release is recorded in the closing section.

## 6. Removal of the runner

Recorded in the closing section.

## What GitHub documents beside what happened

- GitHub's self-hosted runner reference says an ephemeral runner is removed from the repository after one job
  ([self-hosted runner reference](https://docs.github.com/en/actions/reference/runners/self-hosted-runners)).
  Observed:
  after the ephemeral job the runner deleted `.credentials` and `.runner`,
  and the repository runner list showed zero runners.
  The install folder and workspace stayed on disk.
- GitHub's routing precedence says a runner connection is an outbound HTTPS connection
  ([routing precedence](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#routing-precedence-for-self-hosted-runners)),
  and the trial's runner reached GitHub from the Mac without an inbound connection.
  Observed:
  the job ran on the Mac host itself with the Mac's Xcode path,
  `Background` launchd session and access to `/Volumes/MacData`.
- GitHub's secure-use reference recommends against self-hosted runners on public repositories
  ([secure use](https://docs.github.com/en/actions/reference/security/secure-use#hardening-for-self-hosted-runners)).
  The trial repository is private,
  so a stranger's fork pull request was not tried here.
  Observed:
  a job can read a file beside the home folder and write outside the runner folder,
  as the seed and marker tests showed.
- GitHub's runner reference documents `--disableupdate`,
  which turns off runner self-update
  ([self-hosted runner reference](https://docs.github.com/en/actions/reference/runners/self-hosted-runners)).
  Observed:
  the default `config.sh` left `disableupdate` false;
  the update trial is recorded in the closing section.
- The [comparison page](github-jobs-on-the-mac-through-mvm.md)
  says this way needs a launch agent or login item and stores the runner credential on the Mac.
  Observed:
  starting from an SSH session needed neither a launch agent nor a login item;
  `.credentials` and `.runner` were stored in the runner folder.
  The comparison page also lists `ephemeral: null` in the API listing even for an ephemeral runner;
  the runner itself removed its registration after its job.

## Open questions

- Does the runner work with nobody signed in at the Mac's screen or with the screen locked?
  Only a signed-in console was observed.
- Where does a real self-update write,
  and does it leave old files in the runner folder?
  To be recorded from the update trial.
- How long does GitHub keep a job in progress after its runner disappears by SIGKILL,
  and what conclusion does it show?
  To be recorded from the hard-kill trial.
- Does an approved fork pull request run on the Mac host with the owner's files?
  Not tried here;
  the trial repository is private.
- Does the cached artifact or cache survive cleanup?
  Cache was observed to work across runners;
  artifact contents were downloaded only as a zip size,
  not inspected.
