# Which scanner, daily update and Pi driver repairs real use has met, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
Read only:
no case was provoked,
no service was started or stopped,
nothing in `.git` was changed,
and no issue was closed or commented on.

All seven issues were open when read on 2026-12-30,
so none is left out.

## Sources and version times

- Issues 7118,
  7172,
  7190,
  7243,
  6556,
  7281 and 7295 were read with `gh issue view <number> --comments`.
  The daily update's own issues 7140 to 7145,
  7164,
  7166 to 7169,
  7308,
  7322 to 7325 and 7335 were read the same way,
  and `gh issue list --search "created:2026-12-21..2026-12-30"` listed the issues of those days.
- The daily update journal was read with
  `journalctl --user --unit=toolchain-daily-update.service --since 2026-12-21T00:00:00Z --lines 100000 --no-pager --output=json --no-hostname`.
  Its rows run from `2026-12-21T06:59:39.460Z` to `2026-12-30T05:47:03.330Z`.
  The unit's `ExecStart` in `package/monorepo-task/core-exec/systemd/toolchain-daily-update.service`
  runs `node <checkout>/package/monorepo-task/core-exec/src/daily-update.ts` with `WorkingDirectory=<checkout>`,
  so the code in use is the commit on `main` when the run started.
- The user journal was read in bounded windows:
  `2026-12-23T00:30Z` to `01:20Z`,
  `2026-12-24T12:34:29Z` to `2026-12-25T10:34:58Z`,
  `2026-12-25T10:30Z` to `2026-12-26T00:30Z`,
  and `2026-12-26T00:23:39Z` to `2026-12-30T12:06:42Z`,
  with `--output=json --no-hostname` and bounded `--lines`.
- Pi run files under the temporary agent folder were read without change:
  105 readable Pi `summary.json` files,
  110 `feed.jsonl` files,
  and their `stderr.log` files.
  No `start-ended-without-a-run.txt` stood under that folder.
  The default runs folder `pi-runs` was born at `2026-11-17T23:22:38Z`.
- The wrapper's logs in the common Git directory were searched:
  `.git/monochromatic-git-policy-cli-audit.jsonl` and its rotations,
  `.git/monochromatic-git-policy-cli-push-trigger.jsonl` and its rotations,
  and `.git/monochromatic-git-policy-cli-commit-timing.jsonl` and its rotations.
- `git monochromatic-git-policy-cli doctor` was run once,
  at `2026-12-30T12:08:41Z`,
  with installed `0.6.1-alpha.153`.
- Install times are the commits touching `chromapm.lock.json`:
  `0.6.1-alpha.144`:
  commit `60b37513530`,
  `2026-12-25T10:34:30Z`;
  `0.6.1-alpha.149`:
  commit `8bed57f3e89`,
  `2026-12-27T09:40:10Z`;
  `0.6.1-alpha.153`:
  commit `fe5f2a4f772`,
  `2026-12-30T09:34:58Z`.

## Issue 7118: met and went well

The weval patch pair was dropped by `8b28c584038` in the merge `00ba76c4928` at `2026-12-20T15:04:22Z`,
and the failed-step report and exact-version patch hold in `14d655366d7`
reached `main` in `3078aece4eb` at `2026-12-20T21:06:08Z`.
Both were before the first night in the journal.

For the pnpm failure itself,
the run of `2026-12-21` on `main d718ba879fb` logged at `2026-12-21T07:02:49.391Z`:
`pnpm update succeeded`,
and at `2026-12-21T07:04:19.644Z`:
`daily-update: group dependency locks: landed (65 files committed)`.
The same step landed again on 2026-12-28,
2026-12-29 and 2026-12-30,
with `main 34dec502da5`,
`main 2b9e65a3a34` and `main e1f039dbad4`.
No `ERR_PNPM_UNUSED_PATCH` line appears in the journal.

For the failure's visibility,
the night of `2026-12-25` created issue 7308 at `2026-12-25T07:08:59.655Z`,
but systemd then killed that run with `status=15/TERM` at `2026-12-25T07:09:22.629Z`,
so that night did not end with a failing status.
The night of `2026-12-28`,
on `main 34dec502da5`,
logged at `2026-12-28T07:04:41.644Z`:
`daily-update: failed step issue daily update failed step: dependency locks: update the Cargo locks: created #7335`.
At `2026-12-28T07:09:32.337Z` it logged
`daily update failed step: dependency locks: update the Cargo locks: issue opened (<URL of issue 7335>)`,
and at `2026-12-28T07:09:32.396Z`:
`toolchain-daily-update.service: Main process exited, code=exited, status=1/FAILURE`.
The nights of `2026-12-29` and `2026-12-30` commented on issue 7335 at `06:33:21.879Z` and `05:42:09.382Z`,
and each ended `status=1/FAILURE` at `06:37:45.295Z` and `05:47:03.329Z`.

The exact-version patch hold had no real case to meet:
no `holding patched packages` line appears in the daily journal,
and `pnpm-workspace.yaml` at `d718ba879fb` and on current `main` has no `patchedDependencies` entry.
The fault's own nights of 2026-12-19 and 2026-12-20 precede the daily journal's first row,
so their own lines were not searched.

## Issue 7172: not met

The repair commits `95141ac97b7`,
`5deef897a39` and `e8d4d1fbea5` reached `main` on 2026-12-22 from `07:45:34Z` to `07:55:34Z`,
after the night of 2026-12-22 had ended.

That night,
on `main e58f5b46946`,
shows the fault's own case:
at `2026-12-22T05:55:27.637Z` to `.638Z` three `gh issue create` calls failed
because the wrapper refused Git while an unfinished ZFS add could not be settled,
and at `2026-12-22T05:55:27.765Z`:
`SubprocessError: Command failed with exit code 1: git -C <checkout> log '--format=%H%x00%s' 2d62fe86f14607f7458401a242d814985ab8f450..HEAD`.

The nights from `2026-12-23` to `2026-12-30` ran `main 8f020c06dd7`,
`36e10d41c97`,
`8d27579c2e2`,
`eff591a176f`,
`0c8496c39e6`,
`ac87a4d3ebc`,
`34dec502da5`,
`2b9e65a3a34` and `e1f039dbad4`,
all holding the repair.
The repaired catch's line `The daily update could not check for other commits during the run. Git reported ...`
(`package/monorepo-task/core-exec/src/daily-update-landed-commits.ts:123`) matched no row,
and neither did `gh repo view did not identify the repository before the update`
nor `gh repo view could not run before the update`.
No `gh issue create exited` line appears after 2026-12-22 either.

The journal does contain lines of the form
`daily-update: <commit> is not in the history of <commit>: SubprocessError: ... git ... merge-base --is-ancestor ...`,
for example at `2026-12-26T05:26:45.968Z` on `main 0c8496c39e6`.
These are not the failed history lookup of the issue:
`isAncestorCommit` writes that line when Git answers `no` with status 1
(`package/monorepo-task/core-exec/src/daily-update-check-effects.ts:323`),
returns false,
and the run goes on to create issues 7322 to 7325 and finish at `2026-12-26T05:38:10.558Z`.
No repaired line was met by real use.

## Issue 7190: not met

The repairs `86929d2c810` and `5586c761baa` reached `main` directly
at `2026-12-22T08:30:56Z` and `2026-12-22T08:36:53Z`,
after the night of 2026-12-22.
The first night after them,
`2026-12-23` on `main 8f020c06dd7`,
had no local check failure:
at `2026-12-23T06:18:19.991Z` it logged
`daily-update: Preparing the package checks before the update failed: SubprocessError: Command failed with exit code 1: pants --no-pantsd list '--filter-target-type=adhoc_tool' 'package::'`.
The night of `2026-12-24` on `main 36e10d41c97` failed the same preparation at `2026-12-24T05:39:17.321Z`.
The morning run of `2026-12-25` on `main 8d27579c2e2` logged one local check passing,
`daily-update: check passed in 4.6 s: package/dsh-plugin/neuralwatt lint:types` at `2026-12-25T07:09:04.515Z`,
and was killed at `2026-12-25T07:09:22.629Z`.
No failed local check was reported after the repair.

Commit `bf5c1f5d2a1`
(`feat(monorepo-task-core-exec): the daily update reads GitHub's checks instead of building and testing`)
removed `package/monorepo-task/core-exec/src/daily-update-error-for-issue.ts`,
and reached `main` in the merge `83f19c10839` at `2026-12-25T10:57:34Z`.
The run of `2026-12-25T22:04:51Z` on `main eff591a176f` then logged
`daily-update: Package checks run on GitHub, in the workflow push-checks.yml on the push of each commit to main; this update builds and tests no package on this computer.`
at `2026-12-25T22:21:31.067Z`,
and every later night logged the same.
The repaired issue-text lines
(`the diagnostic contains file data`,
`The check printed non-text data or file contents`) appear in no daily journal row.
The issue's own comment records only a local replay through the check and issue functions,
not a nightly run.
The fault's night of 2026-12-22 is inside the daily journal,
but it was before the repair;
no night after the repair used that path.

## Issue 7243: not met

The repairs `5dc55d091b4` and `31a034c7f2b` reached `main` in `681fff22dd5` at `2026-12-24T21:39:37Z`
and `0857f495c68` at `2026-12-24T21:54:10Z`.
Pi starts after that run from the main checkout:
their unit lines name `<checkout>/package/pi-shared/subagent-driver/src/drive-pi-subagent.ts`.

The fault's own time is in the journal.
At `2026-12-23T01:07:14.059Z`,
the `start-a-run` recording scenario logged a timeout with the last output holding `'scandir'` and
`'<recorder home>/temp/agent/pi-runs'`.
The recording ran from the worktree `pi-record-subagent-driver-for-its-readme`;
the main commit at that time was `6bc0ad1dbd1`.
That was before the repair.

After the repair,
the only invocations with a runs folder that did not exist are the fix round's own probes:
at `2026-12-24T21:28:19.291Z` and `2026-12-24T21:28:25.240Z`,
systemd started `start-pi-run-in-a-worktree.mjs` from the repair worktree with
`--runs-folder=<scratch>/first-pi-run-without-a-runs-folder-writer-2026-12-24/real-command/no-such-runs-folder`,
and at `2026-12-24T21:19:58.198Z` and `21:21:18.778Z`
it started that worktree's `start-pi-run-in-a-worktree.unit.test.ts`.
These are repair probes,
not a command or service run for its own sake.

Real starts after the repair kept using folders that already existed.
The default runs folder was born at `2026-11-17T23:22:38Z`,
before the repair,
and the other parent folder used by real runs was born on 2026-12-22.
For example,
at `2026-12-26T00:26:06.369Z` on `main 6cc1bf69bbd`,
systemd started
`drive-pi-subagent.ts --run-folder=<...>/pi-runs/music-player-android-the-folder-walk-asks-several-folders-at-once-1`.
The read windows contain no `ENOENT` or `scandir` line after the repair.
The search found the probe commands and the real starts,
so it was able to find such lines;
it found no real start whose runs folder was absent.

## Issue 6556: met in part

The line for a start that ended without a run reached `main` in `faa52ab2af6` at `2026-11-27T09:58:44Z`
(commits `936a3d00c09` and `d53b1c5f817`).
The sops timeout retry reached `main` in `ce239dc64d5` at `2026-12-17T06:46:31Z`
and in `1eefd9fd685` at `2026-12-21T19:33:29Z`.

Real starts met the repaired line for starts that reached Pi and ended before the prompt.
At `2026-12-26T07:57:05.222Z`,
the unit `pi-ci-compositor-cache-with-githubs-own-key.service`,
started at `07:56:42.888Z` on `main e43a953ab7b`,
printed
`PiRunEndedEarlyError: The Pi run ended with "pi-exited-before-prompt". Pi exited before it took the prompt on each of its 3 starts, the last of them with status 1, ... The waits that ended it, in the order they ended: Pi's answer to get_state ... had waited 321 ms; then Pi's answer to get_commands ... had waited 0 ms; then the number of starts a run is allowed ... given 3 starts, and it had waited 326 ms. What to do next: ...`
At `2026-12-27T07:36:56.643Z`,
`pi-chromapm-folders-mends-deepseek.service` on `main 1ab9d237fe5` printed the same shape with waits `285 ms`,
`0 ms` and `288 ms`,
and the same limit of 3 starts.
At `2026-12-28T08:39:49.531Z`,
`pi-the-tests-hold-where-coreutils-are-the-rust-ones-6360.service` on `main ee7382a3212` printed
`The Pi run ended with "pi-exited". Pi left before it answered its command list, so no prompt was sent. The waits that ended it ... had waited 0 ms ... had waited 0 ms.`
These are the repair's waits,
bounds and waited times in the printed line.
The three run folders are no longer under the temporary agent folder,
so their `start-ended-without-a-run.txt` files were not available to read.

The other half was not met in the retained logs.
No row in the read journal windows from 2026-12-23 to 2026-12-30,
and no `stderr.log` of the readable Pi runs,
contains `SecretEnvironmentUnreadableError`,
`sops could not decrypt env store`,
or `start-ended-without-a-run.txt`.
No such file stands under the temporary agent folder.
The fault of 2026-11-26 is older than the read journal windows,
so its own time could not be searched.

## Issue 7281: met and went well

The short doctor report reached `main` in `e1d4d1ac586` at `2026-12-25T05:40:42Z`
and was installed in `0.6.1-alpha.144` at `2026-12-25T10:34:30Z`.
The warning was read with `0.6.1-alpha.142`.

I ran `git monochromatic-git-policy-cli doctor` once,
at `2026-12-30T12:08:41Z`,
on installed `0.6.1-alpha.153`.
It exited 0,
printed no line on standard output,
and printed 73 lines on standard error.
The lines by kind were:

- 33 findings:
  23 `zfs: slot-identity: finding:`,
  4 `zfs: clone-state: finding:`,
  4 `zfs: managed-lock: finding:`,
  1 `zfs: boot-protection: finding:`,
  and 1 kept-worktree finding.
- 22 unknown lines:
  9 `clone records: unknown:`,
  4 `zfs: clone-snapshots: unknown:`,
  4 `zfs: clone-retention: unknown:`,
  4 `zfs: holders: unknown:`,
  and 1 `zfs: backup-coverage: unknown:`.
- 5 `zfs: cut-off add:` notes.
- 1 removed-worktree service and journal note.
- 2 section lines:
  the `zfs route: what needs a person` header and the `rest needs nobody and is counted` header.
- 10 indented summary count lines.

The report put what needs a person first:

- Its first line is the kept-worktree finding:
  `git monochromatic-git-policy-cli doctor: kept worktree: the commit service left the worktree <worktree> of branch <branch> in place though its branch landed: ... Remove it with git worktree remove -- <worktree> when nothing there is yours.`
- The next line is
  `git monochromatic-git-policy-cli doctor: zfs route: what needs a person, from one gather of this machine's facts`,
  followed by findings and unknowns with instructions.
- A missing folder with neither record is a finding,
  for example
  `zfs: slot-identity: finding: <slot>: The recorded folder <slot> is missing, and neither a finished removal nor a cut-off add is on record for it. ...`
  It was printed 23 times.
- The passed checks and the two per-clone unknowns are counted under
  `git monochromatic-git-policy-cli doctor: the rest needs nobody and is counted; git monochromatic-git-policy-cli doctor --every-line prints each line:`
  The indented lines include `doctor: Git LFS shim hooks, byte for byte: 4`,
  one `zfs: passed:` line with each check name and count
  (including `slot-identity 9`,
  `store-entries 1`,
  `staging-forms 1` and `unknown-dot-entry 1`),
  `zfs: slot-identity: not judged for 8, each hidden by its own mounted clone`,
  `zfs: holders: not judged for 8, because no unmount was asked for them and only that scans for holders`,
  `zfs: slot-identity: folders missing after a removal that finished: 1`,
  `zfs: clone records: tallies of the clone record folder 1`,
  and `zfs: staging forms: none to remove`.
- The exit status was 0 with findings present,
  and `package/git-policy/cli/README.md:3708` says `The exit status does not tell whether something needs a person.`

No earlier doctor invocation appears in the read journal,
audit,
push-trigger or commit-timing logs.
This run is the installed command's report on the real workstation state,
made read-only as the task asked.

## Issue 7295: not met

The repairs `3fe947e85a2`,
`24a1e211e06` and `14b666742d6` are in tag `0.6.1-alpha.144` (`4c01dd5b028`,
`2026-12-25T10:05:18Z`),
installed at `2026-12-25T10:34:30Z`.

The rule-file mistake was repaired in `fe306630f1d` at `2026-12-25T03:41:00Z`.
The faulty rule had been silent before that commit,
so no refusal line exists before the install;
the journal window of 2026-12-24 to 2026-12-25 covers that time.

The only occurrences of the new refusal in the read logs are three probe-fixture lines,
from a debug executable under `<scratch>/probe-rule-file/target/debug/`:
at `2026-12-25T05:52:01.225Z`,
`05:52:28.725Z` and `05:52:29.774Z`,
before the installed release,
the service wrote
`rules not warmed repository="<scratch>/probe-rule-file/two/main" reason="monochromatic-git-policy-cli could not load the forbidden-strings rules, so no file was scanned: rules <scratch>/probe-rule-file/two/main/forbidden-strings.append.txt: line 170: a '/PATTERN/FLAGS' line is not alone in the section opened at line 160, so the whole body would be one pattern; give each rule its own '==> name <==' header, or, inside a pattern of several lines, write a leading '/' as '[/]'."`
These are probe fixtures,
not real use.

After the install,
no line in the read journal windows,
the wrapper audit logs,
the push-trigger logs or the commit-timing logs contains `could not load the forbidden-strings rules`,
`a '/PATTERN/FLAGS' line is not alone`,
`holds several lines of plain text`,
`a plain space in a '/PATTERN/'`,
`a raw tab in a '/PATTERN/'`,
or `comment after the closing '/'`.
The search did find the scanner loading valid rules after the install,
for example at `2026-12-25T10:35:00.439Z`:
`rules warmed repository="<checkout>" warm_ms=27`.

Four real commit attempts were stopped by the policy on `0.6.1-alpha.149`:
at `2026-12-27T13:10:32.063Z`,
`15:18:22.909Z`,
`15:19:32.135Z` and `15:28:12.841Z`,
all in the worktree `clean-up-every-lint-error-of-the-new-rules`.
Their commit-timing lines say only
`"outcome":"ended","exitCode":1,"stop":{"kind":"policy","policy":"security/forbidden-strings"}`.
They carry no rule-load message,
and the worktree's commits are Markdown lint cleanup,
so they do not show the issue's case of a rule file with an unheaded rule.
No real use met the repaired refusal.
