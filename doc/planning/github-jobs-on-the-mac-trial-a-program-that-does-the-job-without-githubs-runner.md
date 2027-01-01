# Trial: a program of our own that does a Mac job without GitHub's runner

Written by Claude,
2027-01-01T16:12:35-05:00,
a trial record,
unapproved and non-final.
Who decided:
the owner asked on 2027-01-01 to prototype each way,
saying "I suggest to prototype each option.
Even when a vendor says something works,
we can't just take them at their word."
No owner acceptance or rejection of this record exists.
What was done and checked:
the private trial repository `<owner>/mac-job-ways-trial` was used to ask for work several ways,
run a macOS guest on the Mac with `mvm --backend utm`,
run the commands of `.github/workflows/job-on-a-mac.yml`,
and try commit statuses,
check runs,
artifacts,
a draft release,
and an external cache.
`monochromatic-lint` was run on this page;
the trial scripts stayed outside the repository.
What is open:
the items under "Open questions" and "What was not checked".
Names of the Mac host and account,
the GitHub account and addresses are masked as `<the Mac>`,
`<owner>`,
`<guest home>`,
`<home>` and `<machine>`.

## What was tried, and the clock

All commands ran on this computer or through it;
nothing of GitHub's ran on the Mac.
The computer's `mvm` was version 0.0.470,
`gh` 2.108.0,
Node v26.15.1,
Git 2.98.0,
`monochromatic-lint` 0.5.2-alpha.38 and `agent-browser` 0.45.1.
The Mac host reported macOS 27.2.1 build 26B131,
arm64,
and `/Volumes/MacData` with 3.3 TiB free;
`vm_stat` gave 7.13 to 9.27 GiB available at moments named below.
The guest reported macOS 27.3.1 build 26C91,
arm64,
`sysctl -n hw.ncpu hw.memsize` gave `2` and `4294967296`,
`launchctl managername` gave `Background`,
and `xcode-select -p` exited 2 with no developer directory.
The GitHub job `job-on-a-mac` was read at commit `cb8f5554a04c28f422cb98cf952b2b70e0dd9854`.

Times are from the system clock and from the scripts' own start and end readings.
The whole way was run once successfully in the commit-only mode,
and once in the waiting-job mode,
where the machine and its steps ran and the final result was failure because of a script bug described under "What went wrong".

## How the work was asked for

### A job on GitHub's own machine that waits

A workflow `way-d-request.yml` was added to the trial repository.
It runs on `ubuntu-latest`,
creates a commit status with context `way-d-mac-<token>` and state `pending`,
and polls the commit status until its state leaves `pending`,
printing the state,
description and `target_url`,
then exits 0 only for `success`.
On its first run the job failed after about 17 seconds with:
`gh: Resource not accessible by integration (HTTP 403)`,
because the workflow had only `contents: read`.
After adding `statuses: write`,
run 53197338682 took 45 seconds:
it started at 20:46:44,
its job ran from 20:46:47 to 20:47:32,
and a status answer posted at 20:47:24 made it exit 0.
The run's timing endpoint gave `run_duration_ms: 49000` and
`billable.UBUNTU.total_ms: 0` for its one job;
GitHub's billing page says standard GitHub-hosted runners are free in public repositories
and consume included compute usage in private repositories,
while self-hosted runners are free.
A full waiting run 53199194534 started at 21:02:25,
waited through two other trials' machines,
started its job at 21:02:28 and ended at 21:09:20,
6 minutes 52 seconds,
because the answer arrived at 21:09:20.
A person sees the waiting job's log in the Actions run,
and sees the pending,
success or failure status on the commit page.

### No job at all, only a commit

A script `way-d-watch-commit.ts` polled `commits/main` every 5 seconds.
On 2027-01-01 the commit `09146ce5` was pushed at 21:10:15,
the watcher detected it at 21:10:21.807,
about 7 seconds later,
posted a `pending` status at 21:10:22,
and finished the result at 21:11:52.
The whole way from detection to result took about 90 seconds.
No Actions run or job existed for this way;
only GitHub API calls were made.
A person sees the status context `way-d-commit` on the commit page,
with its description and a Details link to the commit comment holding the log.
A second status context `mvm-mac-commit-watch` was posted from the sign-in,
because a check run was refused outside a workflow run,
with description `detected a new commit in about 10 s` and state `success`.
The cost at GitHub for asking is no runner minutes;
the watcher made one API request each 5 seconds
and the result used one commit comment and status updates.
The commit-only mode therefore avoids GitHub's hosted minutes and the job's wait,
but a new commit is needed to ask for work,
and a person sees no job log,
only the status and what its `target_url` names.

## Telling GitHub the result

### Commit status with the sign-in of `gh`

With the sign-in of `gh`,
`POST repos/<owner>/mac-job-ways-trial/statuses/<sha>`
accepted state `pending`,
then `success` or `failure`,
with context `way-d-commit` or `way-d-mac-<token>`,
a description and a `target_url`.
GitHub documents that a status can carry a state,
description and `target_url`,
that the description should be the high level summary and `target_url` the build output,
and that the combined status shows one latest status per context.
The successful trial commit reported:
`{"state":"success","statuses":[{"context":"way-d-commit","description":"success: required steps passed","state":"success","target_url":"https://github.com/<owner>/mac-job-ways-trial/commit/09146ce55b2dfc20cfa767b3a696253d24d65c37#commitcomment-218227020"}]}`.
A commit comment held the full step log and its URL was used as `target_url`.
This is where a person reads the log in this way:
the status description is short,
and the commit page links the details to the comment.
The waiting job polled the combined status and printed its description and `target_url`,
so the same comment URL appeared in the Actions log.

### Check run, and the refusal

`POST repos/<owner>/mac-job-ways-trial/check-runs` with the `gh` sign-in answered 403:
`{"message":"You must authenticate via a GitHub App.","documentation_url":"https://docs.github.com/rest/checks/runs#create-a-check-run","status":"403"}`.
A workflow step with `permissions: checks: write` and `GH_TOKEN: ${{ github.token }}`
did create a check run named `way-d-check-probe`,
and the list showed `"app":"github-actions"` and `"conclusion":"success"`.
Trying to update that existing check run with the `gh` sign-in also answered 403,
with documentation URL `.../checks/runs#update-a-check-run`.
GitHub's checks documentation says:
"Write permission for the REST API to interact with checks is only available to GitHub Apps.
OAuth apps and authenticated users can view check runs and check suites,
but they are not able to create them."
So a check run needs a GitHub App installation with Checks write;
the `gh` sign-in alone was refused twice.
If an app existed,
a person would read the log in the check run's output title,
summary and text;
the probe's GET showed `output.title`,
`output.summary` and `output.text`,
with `null` text when only a summary was given.

## Handing in a file from outside a job

The earlier planning page said GitHub offers no way to hand in a file from outside a job.
That was tried three ways.

### REST artifact endpoints

`GET repos/<owner>/mac-job-ways-trial/actions/artifacts` returned an artifact list,
and `GET .../actions/artifacts/18424015875` returned its metadata.
`POST .../actions/artifacts` with `name` and `size_in_bytes` answered 404,
`POST .../actions/artifacts/uploads` answered 404,
and `PUT .../actions/artifacts/18424015875` answered 404.
GitHub's artifacts documentation says the REST API can
"download,
delete,
and retrieve information about workflow artifacts";
no upload endpoint was listed or found.
The REST route cannot hand in a file from outside a job.

### Calls the `upload-artifact` action uses

The trial's workflow uses `actions/upload-artifact@v6`,
tag commit `b7c566a772e6b6bfb58ed0dc250532a479d7789f`,
package version 6.0.0.
Its shipped `dist/upload/index.js` reads:
`process.env['ACTIONS_RUNTIME_TOKEN']` (line 2916),
`process.env['ACTIONS_RESULTS_URL']` (line 2923),
decodes the run and job backend IDs from the runtime token's `Actions.Results` scope (around line 3152),
constructs `/twirp/${service}/${method}` (line 2779),
calls `CreateArtifact`,
uploads a zip through `BlobClient` to the signed upload URL,
and calls `FinalizeArtifact`.
Running the action's own `dist/upload/index.js` on this computer outside a job,
with its input variables and a probe file,
printed:
`::error::Unable to get the ACTIONS_RUNTIME_TOKEN env variable`,
exit 1.
With a made-up token shaped like a JWT it printed:
`::error::Unable to get the ACTIONS_RESULTS_URL env variable`,
exit 1.
A `CreateArtifact` POST to the trial repository's Twirp path with the `gh` sign-in answered 404.
Those two variables are supplied only inside a GitHub job;
outside a job this route has no token and no results URL,
so it cannot hand in a file.
It is not a way around the runner either,
because the job that gives the token is already running GitHub's runner.

### Draft release and `gh release upload`

A draft release in the private trial repository worked.
With the probe file earlier:
`gh release create way-d-probe-2027-01-01 --draft --target main ...` printed a release URL,
`gh release upload way-d-probe-2027-01-01 probe-file.txt` exited 0,
a download had the same SHA-256,
and `gh release delete ... --yes` removed it and left no tags.
In the successful commit-only run the real `trial.dmg` (17010 bytes) was uploaded:
`gh release create ... --draft` took 0.573 s,
`gh release upload` took 1.742 s,
`gh release view --json isDraft,tagName,assets` took 0.755 s and showed
`"isDraft":true`,
`"name":"trial.dmg"`,
`"size":17010`,
`"digest":"sha256:9fb0d849b029c6450b750bb350e43d436cdb0b3bca8c8f79635f10a3b79db5d7"`,
and `gh release delete ... --yes` took 1.195 s.
`--cleanup-tag` on that untagged draft failed earlier with
`HTTP 422: Reference does not exist ... git/refs/tags/way-d-trial-<machine>`,
because a draft release has no tag reference;
without `--cleanup-tag` the release disappeared and `gh api .../releases` returned `[]`.
For this repository's release,
whose files are attached to a release anyway,
release assets are the natural channel:
the release job comments say immutable releases require all assets in one `gh release create`
(`.github/workflows/music-player-release.yml:894` and `:956`),
and GitHub's release page recommends creating a draft,
attaching all assets,
and then publishing when immutable releases are enabled.
A program of our own could attach a built file to a draft release with `gh release upload`
or make one `gh release create` call,
but this repository's workflow still passes files between jobs with
`actions/upload-artifact` and `actions/download-artifact`
(`.github/actions/music-player-desktop/action.yml:294`,
`.github/workflows/music-player-release.yml:350`,
`:403`,
`:485`,
`:532`,
`:944`,
`:951`),
so those job-to-job handoffs would also need a replacement.

## Cache

`actions/cache` does not exist outside a GitHub job.
What took its place in the trial was a folder on the Mac's external drive below
`/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/way-d-cache`,
reached with `ssh <the Mac>` and copied into or out of the guest with `mvm push` and `mvm pull`.
In the first whole-way run the guest printed `no cache yet`,
created `kept/when.txt`,
made a 176 byte tar of `kept`,
pulled it with `mvm pull` in 5.136 s,
and wrote it to the Mac external drive in 0.221 s.
In the second whole-way run the script fetched the tar from the Mac in 0.199 s,
pushed it into the fresh guest in 1.435 s,
extracted it in 1.216 s,
and the step printed `cache-when-present Fri Jan  1 13:08:02 PST 2027`.
A separate 1 MiB probe pushed to a guest took 1.107 s
and writing it to the Mac external drive took 0.250 s.
The real macOS test cache in the workflow is described there as 401 MB
(`.github/workflows/music-player-tests-on-windows-and-mac.yml:36`);
that full cache was not transferred in this trial.
An image with the tools in it would avoid restoring tools per job,
but the kept macOS base has no command line developer tools:
the compiler step printed `xcrun-sdk-version-exit 1`,
`compile-exit 1`,
`xcodebuild-exit 1`,
and `xcode-select: error: Unable to get active developer directory`.
Building a new base image was not tried;
the cache key in the workflow also names `runner.os`,
`runner.arch`,
the runner label,
`RUSTUP_TOOLCHAIN` and `hashFiles(...)`
(`.github/actions/music-player-desktop/action.yml:112`),
values a GitHub runner normally supplies without the action.

## The whole way once, each step timed

The script `way-d-run.ts` ran the same commands as `job-on-a-mac` in a fresh macOS guest:
`mvm --backend utm create <machine> --image macos --delete-after 50m`,
push the commit tarball,
extract it,
run `what the job sees`,
the cache step,
`leave a file behind`,
`compiler`,
`disk image`,
pull `trial.dmg`,
upload it to a draft release,
delete the release,
destroy the machine,
post a commit comment and commit status.
It timed each step with `Date.now()` and recorded start and end times.
The successful commit-only run times in seconds were:
fetch commit tarball 0.655,
push tarball 6.568,
extract 2.781,
what the job sees 2.764,
cache fetch 0.199,
cache push 1.435,
cache extract 1.216,
cache step 2.339,
cache tar 1.131,
cache pull 2.91,
cache store 0.212,
leave a file behind 1.189,
compiler 0.905,
disk image 18.49,
pull trial.dmg 1.417,
draft release create 0.573,
upload 1.742,
view 0.755,
delete release 1.195,
destroy machine 12.722,
list after destroy 1.7,
log comment 0.775,
commit status 0.633.
The machine create took 20.363 s and `mvm list before create` 1.142 s.
The first whole-way run in waiting-job mode had taken 25.913 s to create,
9.355 s to make guest directories,
9.021 s to push the tarball,
and 18.22 s to destroy,
while two other trials' machines were listed;
its result was failure because of the draft release delete bug,
but its step outputs were captured in commit comment 218226785.
That run printed from `what the job sees`:
macOS 27.3.1 build 26C91,
arm64,
`launchctl-managername Background`,
`user-name-length 3, home-entries 13, volumes 1, ssh-entry-count 1`,
`home-kinds dirs 11, files 2, symlinks 0, hidden 4`,
`home-path-component-count 2, workspace-basename work, runner-temp-basename runner-temp`,
`2` processors and `4294967296` bytes of memory,
`seed absent`,
`left-behind-in-workspace absent`,
`left-behind-in-runner-temp absent`,
`trial-folder-previous-marker absent`
and `trial-folder not writable`.
The files the workflow's checkout action would create were supplied by `mvm push` of a commit tarball,
because the trial repository is private and no GitHub credential reaches the guest;
a public repository could be cloned inside the guest instead,
which was not tried here.
The environment variables `GITHUB_WORKSPACE`,
`GITHUB_RUN_ID`,
`GITHUB_RUN_ATTEMPT` and `RUNNER_TEMP`
were supplied by the script because no GitHub runner supplies them.
The disk image step succeeded and printed:
`created: <guest home>/agent/mac-job-ways-trial-2027-01-01/work/trial.dmg`,
`-rw-r--r--@ 1 <guest user> staff 17010 Jan  1 13:11 trial.dmg`,
and `hdiutil` printed its deprecation warning.
The compiler step's commands failed as above,
but its last command `head -n 2 xcodebuild-version.txt` ended 0,
so the step's exit was 0 in the workflow's shape,
and the workflow gives `compiler` and `disk image` `continue-on-error: true`;
the job colour therefore does not tell the reader what the compiler log says.

## What went wrong, on purpose and by accident

- Script ended in the middle:
  on commit `745dde4c`,
  the first watcher posted `pending` at 20:55:59 and then threw
  because another trial's machine was listed.
  The combined status at 21:12 still showed
  `{"state":"pending", ... "description":"taken by the program on the computer"}`,
  with no later result and no log comment.
  A person sees a stuck pending status on the commit page.
  An interrupted run was not killed during a guest command in this trial;
  the machine created for the successful run was ended by name.
- A command in the machine failed:
  in both whole-way runs `xcode-select`,
  `xcrun`,
  the C compiler check and `xcodebuild` failed
  with `compile-exit 1` and `xcodebuild-exit 1`,
  and the guest opened `Install Command Line Developer Tools.app`.
  The dialog was recorded and not answered;
  the step was marked `continue-on-error` as in the workflow,
  so the overall commit status was `success` while the log comment showed the failures.
  A required step made to fail deliberately was not tried in a fresh guest;
  the first waiting-job failure run 53199007781 showed that when the script itself fails before answering,
  it can post a `failure` status with description `failure: uncaught error failed`,
  and the waiting job then printed those fields and exited 1.
  Run 53199194534 showed a failure status `failure: hand file in: delete draft release failed`
  when the draft release delete command returned 422;
  the job waited 6 minutes 52 seconds before seeing it.

## Steps that exist only as actions

Read at the worktree's current files.
The macOS tests job in `.github/workflows/music-player-tests-on-windows-and-mac.yml` has two action steps:
`Checkout` at line 119 and `Run the macOS tests` at line 124,
the second a local composite action.
Inside `.github/actions/music-player-desktop/action.yml`,
the macOS path has six action steps:
lines 26 (`Set up node and the task CLI`,
local composite `pants-setup`),
105 (`Restore the macOS test cache`,
`actions/cache/restore`),
171 (`Save the macOS test cache`,
`actions/cache/save`,
main only),
201 (`Restore the cargo and target caches`,
`actions/cache/restore`,
release only),
275 (`Save the cargo and target caches`,
`actions/cache/save`,
release main only),
and 294 (`Upload asset as workflow artifact`,
`actions/upload-artifact`,
release only).
On a real macOS tests-only job on a branch,
four action steps execute:
`Checkout`,
`Run the macOS tests`,
`pants-setup` and `Restore the macOS test cache`.
The external actions among them are `actions/checkout` and `actions/cache/restore`;
the other two are local composite actions whose inner `run` steps can be copied,
though `pants-setup` still reads GitHub values such as `runner.os` and `runner.arch`
(`.github/actions/pants-setup/action.yml:66`) and the cache key uses `hashFiles`,
`runner.os`,
`runner.arch`,
`fromJSON(inputs.platform)` and `steps.*.outputs`.
Windows-only action steps at lines 52,
78 and 287 were left out of this macOS count.

## Open questions

- Is a GitHub App installation wanted for check runs,
  with only Checks write and no repository settings access?
  This trial only showed that the `gh` sign-in is refused and that a workflow's own token can create one.
- Should the commit-only watcher be restricted to protected branches,
  and how does it handle several new commits during one run?
  Only one commit was observed at a time here.
- Can the macOS base image carry the developer tools and cache without a dialog,
  and does the resulting image still match the release's pinned SDK?
  That was not tried.
- Does the full 401 MB macOS cache transfer acceptably over the Mac external drive route?
  Only 1 MiB and a 176 byte cache were measured.
- Should the program post a separate failure status when a `continue-on-error` step fails,
  given that the workflow's job colour stays success?
  This trial only recorded the mismatch.

## What was not checked

- No GitHub App was created and no fine-grained token with Checks write was tried.
- No real macOS tests or release disk image were built in the guest;
  the trial repository only ran the workflow's probe commands.
- Full Xcode,
  Command Line Tools installation,
  an Apple account dialog and SDK 26.2 were not tried.
- The machine was not left to end by its `--delete-after` deadline;
  it was destroyed by name,
  and no runner was registered in this trial.
- A deliberately killed script in the middle of a guest command was not run;
  only the stuck pending status after an error was observed.
- The commit page and check run pages were read through the GitHub API,
  not through a signed-in browser page.
- Windows and other repositories or settings were not touched.
