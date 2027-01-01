# Trial: a fresh virtual Mac for each GitHub job

Written by Claude,
2027-01-01T15:58:00-05:00,
a trial record with a prototype,
unapproved and non-final.
Who decided,
did and checked:
the owner asked for a trial of each way on 2027-01-01 and said "I suggest to prototype each option.
Even when a vendor says something works,
we can't just take them at their word."
Claude ran the trial on 2027-01-01,
and checked each document link in `agent-browser` before writing it here.
What is open:
sections 4 and 5 were still being run when this revision was written,
and the open questions at the end.
This trial answers way B of [jobs of GitHub on the Mac through mvm](github-jobs-on-the-mac-through-mvm.md):
a small launcher here polls GitHub for a queued job,
mints a just-in-time runner configuration for it,
makes a fresh macOS guest with `mvm --backend utm`,
starts GitHub's runner in it,
and ends the guest after the job.
The prototype is a shell script in the run's scratch folder,
not a package.

Masking:
every address,
token,
GitHub account name and host name below is replaced by a placeholder,
as the trial brief requires.

## Versions and what ran

- The private trial repository is `<owner>/mac-job-ways-trial`,
  branch `main`,
  and its workflow `job-on-a-mac` takes input `runner-label`.
- This computer's `gh` is version `2.108.0 (2026-12-16)`,
  and its sign-in has admin on the trial repository.
- `mvm` is package version `0.0.470` from this worktree,
  run as `mvm --backend utm` or through Pants.
- UTM on `<the Mac>` is version `5.0.9`.
- `<the Mac>` is arm64 macOS `27.2.1`,
  build `26B131`,
  8 processors,
  16 GiB (`17179869184` bytes),
  `kern.hv_support: 1`,
  `/Volumes/MacData` 3.6 TiB with 359 GiB used and 3.3 TiB available.
  It runs Xcode `27.0` (`27A266a`,
  SDK `27.0`,
  3.5 GiB in `/Applications/Xcode.app`) and Command Line Tools 1.3 GiB in `/Library/Developer/CommandLineTools`.
- The fresh guest is macOS `27.3.1`,
  build `26C91`,
  arm64,
  4 vCPUs,
  3 GiB (`3221225472` bytes),
  disk 55 GiB with 28 GiB available before the job.
  It has no developer directory,
  no `node`,
  `npm`,
  `cargo`,
  `rustc` or `brew`,
  and `/usr/bin/cc`,
  `clang`,
  `git`,
  `curl`,
  `python3`,
  `hdiutil` exist.
- GitHub's runner is `actions-runner-osx-arm64-2.339.1.tar.gz`,
  87,173,018 bytes,
  from the release URL GitHub's runner-download list gave.
  That list on 2027-01-01 named version `2.338.2` for osx arm64,
  while the download I fetched was `2.339.1`.

## 1. Seeing a queued job, and what polling costs

I started the workflow with a label no runner has:

```sh
gh workflow run job-on-a-mac.yml --repo <owner>/mac-job-ways-trial \
  -f runner-label=trial-fresh-mac
```

Output:

```text
https://github.com/<owner>/mac-job-ways-trial/actions/runs/53196018301
```

Three seconds later the run list showed it queued:

```sh
gh run list --repo <owner>/mac-job-ways-trial --limit 3 \
  --json databaseId,status,conclusion,createdAt
```

```text
{"databaseId":53196018301,"status":"queued","conclusion":"","createdAt":"2027-01-01T20:35:33Z"}
```

The job API names the labels the job waits for:

```sh
gh api repos/<owner>/mac-job-ways-trial/actions/runs/53196018301/jobs \
  --jq '.jobs[] | {id,status,labels,name}'
```

```text
{"id":164732073762,"status":"queued","labels":["self-hosted","trial-fresh-mac"],"name":"job"}
```

Which call sees it:

- `GET /repos/<owner>/mac-job-ways-trial/actions/runs?status=queued` returned the queued run in `workflow_runs`.
  A run does not print its job's labels in that answer,
  so the prototype calls `GET .../actions/runs/{run_id}/jobs` to read `jobs[].labels`.
- `GET .../actions/jobs?filter=queued` answered `404 Not Found`.
- `GET .../actions/runs/{run_id}` answered status `queued`,
  but again no labels.

Cost of polling:

- GitHub's own documentation says an authenticated user's primary REST limit is 5,000 requests an hour,
  and that `GET /rate_limit` does not count against it
  ([rate limits](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api#about-primary-rate-limits)).
- I read the `x-ratelimit-used` header on each call:
  one `runs?status=queued` call raised it by one,
  one `runs/{id}/jobs` call raised it by one.
  The absolute numbers moved between my calls because other sessions share the same sign-in.
- A poll with no queued run costs one call;
  a poll with a queued run of another label costs one call per queued run.
  At one poll every five seconds that is at most 720 calls an hour,
  every ten seconds 360,
  every minute 60.
  A poll every three seconds would be 1,200 calls an hour,
  and my first script draft polled that fast.
- `GET /rate_limit` said `{"limit":5000,"remaining":4915,"used":85}`
  for the sign-in,
  with the window resetting within the hour.

## 2. The whole chain by hand, with timings

All times below are from this computer's clock,
wrapping each step in `date +%s%3N` and printing the difference,
or from GitHub's `started_at` and `completed_at`.

- Minting the configuration:

  ```sh
  gh api --method POST \
    repos/<owner>/mac-job-ways-trial/actions/runners/generate-jitconfig \
    --input request.json
  ```

  `request.json` held
  `{"name":"macjob-fresh-1","runner_group_id":1,"labels":["self-hosted","trial-fresh-mac"],"work_folder":"_work"}`.
  It answered `201` in 1,321 ms with runner id `4`,
  status `offline`,
  labels `self-hosted` and `trial-fresh-mac`,
  and `encoded_jit_config` 4,097 bytes long.
  GitHub's page for that endpoint documents the same request and a `201`
  ([REST: just-in-time runner](https://docs.github.com/en/rest/actions/self-hosted-runners#create-configuration-for-a-just-in-time-runner-for-a-repository)).

- The machine:
  first I tried 4 GiB and 4 vCPUs:

  ```sh
  pants --no-pantsd run //package/mvm/cli:run -- --backend utm create \
    --image macos --vcpus 4 --memory 4 --delete-after 50m macjob-fresh-1
  ```

  It failed in 4,991 ms:

  ```text
  mvm: host <the Mac> has 7.2 GiB of memory programs could have; a machine asking for 4.0 GiB would take more than half of it, so it is not made
  ```

  `vm_stat` on `<the Mac>` at 15:39 showed free plus inactive plus speculative pages at 7.133 GiB,
  half 3.567 GiB.
  So the half-memory rule refused the 4 GiB default.
  Re-running with `--memory 3` made the machine in 22,957 ms
  and logged:

  ```text
  [info] [2027-01-01T20:41:02.118Z] [mvm] [createMacMachine] the starter runs macos machine <guest id> with a deadline; at 2027-01-01T21:30:44.000Z it stops the guest and removes its folder after 50m
  ```

- Runner fetched inside the guest:
  a single `mvm exec` ran `curl` for
  `https://github.com/actions/runner/releases/download/v2.339.1/actions-runner-osx-arm64-2.339.1.tar.gz`
  and `tar -xzf`;
  23,456 ms.
  The base has no copy:
  `find /Volumes/MacData/mvm-probe-macos/base.utm -name "*actions-runner*"` printed nothing,
  and the guest's `/Volumes` holds only `Macintosh HD -> /`.
  A copy on the Mac's external drive is not inside a fresh guest;
  `mvm push` would be needed to carry it in.
  The host external drive did hold extracts under
  `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/` from the other trials.
- Configuration pushed into the guest:
  `mvm push macjob-fresh-1 jitconfig.txt /Users/mvm/trial/jitconfig` took 4,857 ms through Pants.
  The file went into the guest with mode 600 on this computer;
  no token was printed.
- Runner started:

  ```sh
  mvm exec macjob-fresh-1 \
    'cd $HOME/trial && nohup ./run.sh --jitconfig "$(cat jitconfig)" > runner.log 2>&1 < /dev/null & echo started $!'
  ```

  Took 4,940 ms through Pants and printed `started 801`.
  The runner log in the guest said:

  ```text
  √ Connected to GitHub
  Current runner version: '2.339.1'
  2027-01-01 20:42:35Z: Listening for Jobs
  2027-01-01 20:42:36Z: Running job: job
  2027-01-01 20:43:18Z: Job job completed with result: Succeeded
  √ Removed .credentials
  √ Removed .runner
  Runner listener exit with 0 return code, stop the service, no retry needed.
  ```

- Job taken:
  GitHub's job record says `started_at: 2027-01-01T20:42:36Z`,
  `runner_name: macjob-fresh-1`,
  so from dispatch at 20:35:33Z to job start was 7 min 3 s,
  including all my hand steps and the refused 4 GiB create.
  It took about 5 s from `run.sh` starting to `Running job`.
- Job done:
  `completed_at: 2027-01-01T20:43:18Z`,
  conclusion `success`,
  42 s on the machine.
  Step times from GitHub's job JSON:
  `Set up job` 20:42:37 to 20:42:39,
  `checkout@v6` 20:42:39 to 20:42:45,
  `what the job sees` 20:42:45 to 20:42:46,
  `cache` 20:42:46,
  `cache hit or first fill` 20:42:46,
  `compiler` 20:42:46 (conclusion `success` with `continue-on-error`),
  `disk image` 20:42:46 to 20:43:12,
  `hand the file in` 20:43:12 to 20:43:14,
  `Post cache` 20:43:14 to 20:43:15,
  `Complete job` 20:43:15 to 20:43:17.
  The `compiler` step was green by colour even though `compile-exit 1`;
  its log is what shows the failure.
- Machine gone:
  `mvm --backend utm destroy macjob-fresh-1` took 20,462 ms,
  printed nothing,
  and then `mvm --backend utm list` printed `no VMs found`.
  `ls -d /Volumes/MacData/mvm/macos-macjob-fresh-1*` on `<the Mac>` said `no matches found`,
  and `/Volumes/MacData/mvm/notes` held no note for it.
- At GitHub after the job,
  `gh api repos/<owner>/mac-job-ways-trial/actions/runners` showed our runner `macjob-fresh-1` gone.
  Two runners of other concurrent trials were still listed,
  one online and one offline;
  they were not ours and I did not touch them.
  So a just-in-time runner performs one job and is removed from the runner list without a separate delete call,
  which matches GitHub's statement that it de-registers an ephemeral runner
  after one job
  ([self-hosted runner reference](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#ephemeral-runners-for-autoscaling)).

## 3. What the job could do in the guest

The job's `what the job sees` steps and my own `mvm exec` probes gave:

- The job ran as guest user `mvm` in a launchd `Background` session
  (`launchctl managername` printed `Background`).
  Its home held something,
  `/Volumes` held 1 volume,
  the workspace was empty before checkout,
  and the seed file `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/a-file-the-job-should-not-see`
  was `seed absent`,
  `seed not readable`,
  and that folder was `trial-folder not writable`.
  So the guest saw neither the Mac's files nor its external drive.
- There is no Xcode and no Command Line Tools in the base.
  The `compiler` step's log:
  `xcode-select: error: Unable to get active developer directory`,
  `xcrun: error: unable to lookup item 'SDKVersion'`,
  `xcrun-sdk-version-exit 1`,
  `compile-exit 1`,
  `xcodebuild-exit 1`.
  `cc --version` and `clang --version` print the same
  `xcode-select: note: No developer tools were found, requesting install.`
  `/usr/bin/cc` and `/usr/bin/clang` are shims,
  not a compiler.
  `xcodebuild -version` failed too.
  `node`,
  `npm`,
  `cargo`,
  `rustc` and `brew` were not found.
- What Xcode or Command Line Tools would take:
  the host's Xcode `27.0` is 3.5 GiB and its Command Line Tools 1.3 GiB;
  the guest had 28 GiB free before the job and 24 GiB after it,
  so one fits on the copied 55 GiB disk.
  Apple's App Store page for Xcode 27.3 says the download is 3.2 GB
  and that testing or running apps needs a free Apple Account,
  and it requires macOS 26.6 or later on an M1 or later
  ([Xcode on the App Store](https://apps.apple.com/us/app/xcode/id497799835?mt=12)).
  Apple's page on Command Line Tools says `xcode-select --install` opens a system dialog where a person clicks
  Install and agrees to the Command Line Tools License Agreement,
  and that the Apple Developer download page needs an Apple ID sign-in
  ([installing the command-line tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools)).
  I did not run `xcode-select --install` in the guest,
  because it opens that dialog and the brief says answer no dialog.
  So no Apple account signed in there and no dialog was answered.
- Licence:
  Apple's Xcode and Apple SDKs Agreement says Apple Software is licensed
  "only for execution on an Apple-branded product running macOS",
  allows installing a reasonable number of copies on Apple-branded computers owned or controlled by the licensee,
  and forbids making the software available over a network where multiple computers could run it at the same time
  ([Xcode and Apple SDKs Agreement](https://www.apple.com/legal/sla/docs/xcode.pdf)).
  Apple's macOS licence terms quoted on Apple's developer forum allow up to
  two additional copies in virtual operating system environments on each Apple-branded computer,
  for software development and testing
  ([Apple forum thread](https://developer.apple.com/forums/thread/845455)).
  So the guest being a virtual Mac matters less than the Mac licence limit of two guests;
  whether a job's guest may hold Xcode is a question of baking it into the base,
  since a job cannot sign in or accept a licence dialog on a fresh machine.
- `hdiutil` exists at `/usr/bin/hdiutil`,
  and the `disk image` step created the file:
  `hdiutil: WARNING: 'hdiutil create -volname ...' is deprecated. Please use 'diskutil image create from/blank --volumeName ...' instead.`
  `created: /Users/mvm/trial/_work/mac-job-ways-trial/mac-job-ways-trial/trial.dmg`
  `-rw-r--r--@ 1 mvm staff 17010 Jan 1 12:43 trial.dmg`.
  The step took 26.3 s,
  which is most of the job's 42 s.
- The file handed in:
  `actions/upload-artifact@v6` uploaded `trial-trial-fresh-mac-1.zip`,
  5,583 bytes,
  in 2.7 s.
  `gh run download 53196018301` fetched it to my scratch folder,
  and `file artifact-download/trial-trial-fresh-mac-1/trial.dmg` answered `Apple DMG, version 4`,
  17,010 bytes.
- Cache:
  on the first job `actions/cache@v5` said `Cache not found for input keys: kept-macOS-ARM64`,
  and `Post cache` said `Cache saved with key: kept-macOS-ARM64`.
  On a later fresh machine the same step said `Cache hit for: kept-macOS-ARM64`,
  `Cache restored from key: kept-macOS-ARM64`,
  and `cache-when-present Fri Jan 1 12:42:46 PST 2027`,
  which was the timestamp the first fresh machine wrote.
  The cache is therefore on GitHub,
  not on the fresh machine.
- Home network:
  from inside the guest,
  `route -n get default` gave a gateway,
  `ping -c 1` reached it,
  `nc -z` found port 22 open on the gateway and ports 80,
  443 and 5900 closed,
  `https://github.com` and `https://www.apple.com` answered HTTP 200,
  and `arp -an` listed 3 neighbours.
  The gateway is the Mac's own address under Apple's shared network,
  so a job could reach the Mac's SSH daemon on port 22.
  No address was printed in the logs or here.

## 4. Two jobs served by the prototype script

The script is `serve-jobs.sh` in my scratch folder.
It polls `GET .../actions/runs?status=queued` every five seconds,
reads `GET .../actions/runs/{run_id}/jobs` for the label,
waits until `mvm --backend utm list` says `no VMs found`
(checking every 120 s for at most 40 min),
mints a configuration named `macjob-fresh-s<N>` with `labels: ["self-hosted", <label>]`,
creates the machine with `--image macos --vcpus 4 --memory 3 --delete-after 50m`,
runs `curl` for the runner tarball inside the guest,
pushes the configuration file,
starts `./run.sh --jitconfig "$(cat jitconfig)"` in the guest with `nohup`,
polls the job until `completed`,
and runs `mvm --backend utm destroy`.

A first attempt with label `trial-fresh-two` exposed a fault in the script:
I started two jobs three seconds apart
(runs `53197627315` at 20:49:11 and `53197641445` at 20:49:19),
and the script found the later run,
`53197641445`,
first.
It made runner `macjob-fresh-2-1` for that run,
but GitHub assigned the job of the *other* run,
`53197627315`,
to the runner:
its job record says `runner_name: "macjob-fresh-2-1"`,
`started_at: 2027-01-01T20:56:43Z`,
`completed_at: 2027-01-01T20:57:22Z`,
`conclusion: "success"`.
The script kept polling `53197641445`,
which stayed `queued` with no `runner_name`,
so it never destroyed the machine.
I stopped the script,
destroyed `macjob-fresh-2-1` in 15,663 ms,
and cancelled run `53197641445`,
which then showed `status: "completed", conclusion: "cancelled"`.
This is a fault of the launcher's choice of job,
not of GitHub:
the runner asked only for `self-hosted` and the label,
and either queued job matched.

A second run with label `trial-fresh-seq`,
where I dispatched each job only after the previous machine was gone,
served two jobs in one script run:

- Job 1,
  run `53199094332`:
  dispatched at 16:01:35 local,
  script found it at 16:01:42,
  configuration 828 ms,
  create 18,370 ms (runner `macjob-fresh-s1`,
  deadline 2027-01-01T21:51:46Z),
  runner fetch 18,486 ms,
  configuration push 5,809 ms,
  runner start 2,857 ms.
  GitHub job `started_at` 2027-01-01T21:02:46Z,
  `completed_at` 2027-01-01T21:03:28Z,
  `conclusion: "success"`;
  from dispatch to job start was 71 s.
  The script logged `job-done` 60,609 ms after starting the runner,
  and `destroy` 15,659 ms.
- Job 2,
  run `53199386551`:
  dispatched at 16:04:02 local,
  script found it at 16:04:07,
  configuration 1,681 ms,
  waiting for the empty machine list 10 s,
  create 22,598 ms (runner `macjob-fresh-s2`,
  deadline 2027-01-01T21:54:24Z),
  runner fetch 22,687 ms,
  configuration push 7,474 ms,
  runner start 3,999 ms.
  GitHub job `started_at` 2027-01-01T21:05:25Z,
  `completed_at` 2027-01-01T21:06:08Z,
  `conclusion: "success"`;
  from dispatch to job start was 83 s.
  The script logged `job-done` 52,828 ms and `destroy` 18,558 ms,
  then printed `served 2`.

What was left afterwards:

- At GitHub:
  `gh api .../actions/runners` answered `{"runners":[],"total_count":0}`;
  both runs are `completed` with `success`;
  two artifacts named `trial-trial-fresh-seq-1`
  (5,561 and 5,572 bytes) remain from the two jobs,
  along with the earlier `trial-trial-fresh-mac-1` and `trial-trial-fresh-two-1` artifacts;
  and the cache `kept-macOS-ARM64` (300 bytes for our job) has `last_accessed_at: 2027-01-01T21:05:37.779208Z`.
- On the Mac:
  `mvm --backend utm list` said `no VMs found` once another trial's machine ended;
  `ls -d /Volumes/MacData/mvm/macos-macjob-fresh-s*` said `no matches found`;
  the notes folder held no note for our machines;
  the script wrote no file on the Mac.
  The shared folder `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01`
  was removed during this window by another trial's cleanup;
  I had written nothing into it.

## 5. What goes wrong on purpose

Later tries on 2027-01-01 tried these:

- An unknown label stays queued.
- A job whose machine is gone stays `in progress` for more than two and a half minutes.
- A runner registration that is offline stays.

The lease time of a `--delete-after 50m` guest when the launcher dies was not measured.

## Questions this way leaves open

- Does a job's machine fit when the Mac's owner is not using it?
  With 7.2 GiB available the 4 GiB default was refused by the half-memory rule;
  3 GiB was accepted and ran the job,
  but the owner's work may leave under 8 GiB programs could have at any time,
  which refuses even 4 GiB.
- Can Xcode or Command Line Tools be baked into the base without an Apple account or an answered dialog,
  and what does the licence allow for a transient guest on one Mac?
- Does a job's machine need a GUI or console session?
  This trial ran with no signed-in session and SSH commands answered;
  the job's steps ran in a `Background` launchd session,
  and Xcode itself was not tried.
- What is the lease time of a `--delete-after 50m` guest when the launcher dies,
  and what does GitHub show if a job outlives it?
  The second part is under "What goes wrong on purpose".
- A copy of the runner on the Mac's external drive could be pushed into a fresh guest with `mvm push`;
  this trial always fetched 87 MB from GitHub instead,
  and did not measure the push time.
- The Mac sign-in's primary REST limit is shared by every session using it;
  polling every five seconds is 720 calls an hour at worst,
  which leaves most of 5,000,
  but a faster poll or several launchers would add up.
