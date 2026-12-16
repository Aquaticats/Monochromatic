# The parked questions of batches 36 to 42 triaged (2026-12-15)

Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

Status:
unapproved and non-final.
A Pi run on the project's writer wrote this file,
and nobody has checked it.
It reads the groups of `### Batch 36` to `### Batch 42` in
`doc/handover/questions-for-the-owner-sorted-2026-12-15/the-live-entries-grouped-into-batches.md`,
each entry at its source lines under `doc/handover/questions-for-the-owner-sorted-2026-12-15/`,
and the records and tree of `origin/main` at `facc76022f`.
It classifies each group,
splitting a group whose entries have different classes,
and writes each `ask` ready for the owner's question tool.
It commits nothing.

## Counts

There are 25 groups in batches 36 to 42.
Four groups are split (142,
143,
153 and 158) and 21 hold one class.
Counted by group and class,
a split group counted in each class it holds:

- `ask`:
  6 groups (3 whole and 3 split).
- `settled by a rule`:
  7 groups (4 whole and 3 split).
- `settled by a record`:
  3 groups (1 whole and 2 split).
- `a pick with the veto open`:
  16 groups (13 whole and 3 split).
- `overtaken`:
  1 group (inside a split group).

Counted by group-part,
the file holds 36 classed parts:
7 `ask` parts holding 13 questions,
7 `settled by a rule` parts,
3 `settled by a record` parts,
18 `a pick with the veto open` parts,
and 1 `overtaken` part.

### Group 137

Class:
`a pick with the veto open`

What was picked:
the journal cap of 4G was picked and built as the drop-in
`/etc/systemd/journald.conf.d/50-keep-more-than-a-day-of-journal.conf` (`SystemMaxUse=4G`),
which stands on this host today (read on 2026-12-15);
what undoing it takes is deleting that file,
which restores the distribution's 50M cap from `/usr/lib/systemd/journald.conf.d/00-journal-size.conf`.
Sources:
`lines-2907-to-5576.md` lines 1019 to 1041;
`doc/troubleshooting/journald-50m-cap-of-cachyos-settings-drops-early-boot-lines-within-half-an-hour.md` lines 125 to 127.

### Group 138

Class:
`settled by a rule`

Rule `RXS` settles it:
every per-command cgroup is started as `systemd-run --user --scope --slice=agent-work.slice`,
so the TypeScript check's scope is counted in `agent-work.slice` (option A).
Sources:
`lines-5577-to-8296.md` lines 139 to 161;
`AGENTS.md` rule `RXS`;
`package/git-policy/cli/bin/native-check-scope-accounting.ts` line 48 (still `app.slice`).

### Group 139

Class:
`settled by a rule`

Rule `QGR` settles it:
one set of bounds for every check is a settled technical choice with one ranked answer and no owner-only preference,
so a session adopts the entry's first-ranked option A
(as now,
one set) and records it unasked.
Sources:
`lines-5577-to-8296.md` lines 180 to 202;
`package/git-policy/cli/bin/native-capped-scope-command.ts` lines 117 to 122;
`package/git-policy/cli/mise.toml` line 89.

### Group 140

Class:
`settled by a rule`

Rule `QGR` settles it:
whether the package guide's children and waits sections bind its TypeScript tests
is an internal test-authoring choice with no owner-only preference and a ranked answer A,
so a session adopts A and records it unasked.
Sources:
`lines-5577-to-8296.md` lines 203 to 219;
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` section `Own every child, end it on every path`;
`gh issue view 6596` and `gh issue view 6608` (both closed 2026-11-27).

### Group 141

Class:
`settled by a rule`

Rule `QGR` settles it:
how wide a batch is when the memory figure cannot be read is a technical
budget choice with one ranked answer A (keep the last good reading) and no owner-only preference,
so a session adopts A and records it unasked.
Sources:
`lines-5577-to-8296.md` lines 256 to 283;
`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/how_many_jobs_may_run_together.rs` lines 136 to 141 and 262 to 284.

### Group 142

Part:
a scope whose directory was never made.

Class:
`settled by a rule`

Rule `QGR` settles it:
whether a run records the group it made or asks the manager is an internal
implementation choice with one ranked answer A and no owner-only preference,
so a session adopts A and records it unasked,
and the entry's own condition still holds before a round starts:
a unit left loaded must be shown outside a stand-in's race.
Sources:
`lines-5577-to-8296.md` lines 335 to 353;
`package/cargo-shadow/cli/src/control_group_retire_scope_not_made_yet_tests.rs`.

Part:
an unreadable `populated` line in the retire gate and the three picks from the kernel measurement.

Class:
`a pick with the veto open`

Merged `3bf99cd706` and `92a10aa7dc` took the three picks and they stand in `package/cargo-shadow/cli`:
`No such device` with the directory there answers as a collected scope,
`No such file` with the directory there keeps its warning,
and the control of the bound at a run's end allows one second over the promise;
what undoing it takes is reverting each to its other way (alpha.14's silence for the first,
dropping the check for the second,
the five-second control margin for the third).
Sources:
`lines-5577-to-8296.md` lines 354 to 414;
`git show -s 3bf99cd706` and `git show -s 92a10aa7dc`;
`doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md`.

### Group 143

Part:
the bullets a record answers.

Class:
`settled by a record`

- `mise`'s GitHub token home:
  the owner answered `Anonymous until a limit is hit (Recommended)`
  (`doc/decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md` line 67).
- `SSH_AUTH_SOCK` for `ssh m1` probes:
  the owner answered `Keep SSH_AUTH_SOCK blocked` (same file line 92).
- The `container-`,
  `windows-` and `test-` record prefixes in `cargo-shadow lean`'s list:
  they are in `RECORD_PREFIXES` today
  (`package/cargo-shadow/cli/src/lean_run_records.rs` lines 119,
  134 and 135;
  `package/cargo-shadow/cli/README.md` lines 3239 to 3260).
- The eighteen hand-redirected logs and the one renamed 17.9 MB record:
  the owner's answer is that they stay where the docs cite them and are never swept
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` lines 395 to 397).
- Fuzzing's artifact reference:
  the owner's answer is that it stays as history with one added line saying its bytes are not kept
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` line 398).
- `package/hall-monitor/daemon` gaining a `dist` build or an exemption:
  the owner answered `Move hall-monitor to package-paused altogether`
  (`doc/decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md` lines 121 to 122);
  the move sits unmerged on branch
  `chore/hall-monitor-moves-to-package-paused-with-everything-that-names-it` (`9a22010e74`),
  and the package stands under `package/hall-monitor/daemon` on `origin/main` today.
- The unmerged copy-in-service branch:
  the owner answered `Port three fixes, leave the branch`
  (`doc/decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md` lines 70 to 71),
  confirmed at lines 186 to 188,
  and issue 6407 was closed 2026-12-02
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` lines 6859 to 6870).
- The mount unit's stop block guarding its `luksClose`:
  the owner answered `Mount unit's stop succeeds when nothing is mapped`
  (`doc/decision/owner-answers-of-2026-11-15-machine-housekeeping-and-tooling.md` line 93).
- The umbrella list's release-artifact gate:
  the owner answered `What exists is the gate (Recommended)` with no listing check built
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` lines 167 to 175).
- The wrapper's own test runners getting container limits:
  `doc/handover/container-limits-everywhere.md` lines 908 to 912 says `package/git-policy/**`
  already uses the shared helpers.
- The two bullets the entry records as answered:
  fuzzing seeds `Leave them to campaigns` and audit history `Keep more, capped (Recommended)`
  (quoted at `doc/handover/questions-for-the-owner-sorted-2026-12-15/lines-5577-to-8296.md` lines 448 to 449;
  the audit history answer at `package/git-policy/cli/README.md` lines 5457 to 5464).

Part:
the shipped limits audit's questions.

Class:
`a pick with the veto open`

The audit's follow-up picks were taken by the coordinator under the owner's delegation with the veto open,
applied on branch `fix/git-policy-cli-limits-cite-measurements` (merged as `09b2513f08`):
batch size and claim lease B,
idle exit A,
concurrent queries B,
copy stage and install thresholds A,
foreign-owner patience A now and derived later,
lock age margin B and free-space preflight A;
the branch `fix/git-policy-cli-limits-cite-measurements` stands merged,
and what undoing it takes is reversing the chosen pick or stating the veto.
Sources:
`lines-5577-to-8296.md` lines 426 to 457;
`doc/planning/cli-git-shipped-limits-audit.md` lines 6365 to 6395;
`git merge-base --is-ancestor 09b2513f08 HEAD`.

Part:
container limits for two paused packages.

Class:
`ask`

Question header:
`Paused box`

Context:
The entry asks whether `package-paused/dev-script/inference-canary` and
`package-paused/webapp-edu/paper2vn` (and the wrapper's own test runners,
whose half is settled above) get container limits.
`doc/handover/container-limits-everywhere.md` lines 909 to 914 records both as `paused packages; proposed,
not changed (the narrower reading of the request)`,
and today `inference-canary/src/container-runtime.ts` starts `podman` or `docker`,
and `webapp-edu/paper2vn/mise.toml:37` runs `podman run` with no limits.
No record answers whether they get the limits.

Options:

- A:
  leave both paused packages without container limits.
  How it works:
  no edit to either package.
  Changes for good:
  nothing.
  Pro:
  paused packages get no work while paused and stay out of passes.
  Con:
  if one is resumed,
  its container starts without the shared limits until changed.
- B:
  give both paused packages the shared container limits.
  How it works:
  both call sites take `@monochromatic-dev/container-limit-core`'s arguments.
  Changes for good:
  both files change while the packages are paused.
  Pro:
  the shared limits cover every container start in the repository.
  Con:
  changes a package work is meant to stay away from.

Ranking:
A > B,
because the folders hold work not being done and the list already reaches a returning package.
Sources:
`lines-5577-to-8296.md` lines 426 to 457;
`doc/handover/container-limits-everywhere.md` lines 908 to 918.

Part:
the umbrella list's disagreeing maintenance mutation records.

Class:
`ask`

Question header:
`Mutation row`

Context:
The entry records,
from the umbrella list of `225a3b6318`,
an open point about which of two disagreeing maintenance mutation records is right.
I could not find in the tree what the two disagreeing records are or whether either stands today;
the entry is the only source I found for this point.

Options:

- A:
  a session reads the two records against the tree and keeps the one that matches the code,
  correcting the other.
  How it works:
  one round reads both records and the code they describe and records which is right.
  Changes for good:
  the other record is corrected or marked superseded.
  Pro:
  one record is left standing and no longer disagrees.
  Con:
  spends a round on an unclear record pair.
- B:
  leave both records as they stand.
  How it works:
  no change.
  Changes for good:
  nothing,
  and the disagreement stays.
  Pro:
  no round spent.
  Con:
  the disagreement stays open and unread.

Ranking:
A > B,
because one reading settles which record matches the code while leaving both keeps the disagreement unread.
Sources:
`lines-5577-to-8296.md` lines 426 to 457;
`git show -s 225a3b6318`.

### Group 144

Class:
`a pick with the veto open`

What was picked:
the resume loop and its first helper became commands of `package/pi-shared/subagent-driver`,
with the six-hour rule,
two error texts and at most three resumes of a round written in the package,
while the placeholder second helper stays absent (issue 6893);
where it stands:
`package/pi-shared/subagent-driver/README.md` lines 3567 and 3601 and 3636 state the rule and the
`resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes` command,
and `src/a-pass-of-the-resume-loop.ts` is shipped;
what undoing it takes is moving the loop and helper back to scratch behind the stopgap unit and deleting the
package commands.
Sources:
`lines-5577-to-8296.md` lines 458 to 472;
`gh issue view 6893` (open).

### Group 145

Class:
`a pick with the veto open`

What was picked:
the guard adds `--slice=agent.slice` to a `systemd-run --user` call that names no slice,
before the command word,
and passes every other call untouched;
where it stands:
`package/pi-shared/subagent-driver/README.md` lines 1089 to 1104 states the behaviour;
what undoing it takes is removing that rewrite so a call with no slice is left as written.
Sources:
`lines-5577-to-8296.md` lines 484 to 495;
`package/pi-shared/subagent-driver/README.md` lines 1089 to 1104.

### Group 146

Class:
`a pick with the veto open`

What was picked:
a record buffer holds its page lifecycle listeners only while records wait,
and no public teardown method was added because nothing calls one today;
where it stands:
`package/logger/core/src/sink/record-buffer.ts` line 80 documents the two page lifecycle hooks
registered only while records are waiting,
and `package/logger/core/DECISIONS.md` lines 788 to 796 records the alternative;
what undoing it takes is adding `Sink.dispose` and a `Logger` method.
Sources:
`lines-5577-to-8296.md` lines 746 to 756;
`package/logger/core/DECISIONS.md` lines 788 to 796.

### Group 147

Class:
`a pick with the veto open`

What was picked:
the publish-list reader in `dependent_version` accepts only the line forms
`package/config/pnpr/src/generated-config-render.ts` writes and refuses every other line by name and number,
adding no YAML crate;
where it stands:
`package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml.rs`
reads the block subset and refuses flow collections,
block scalars,
anchors,
aliases and tags,
and `yaml_serde` appears in no manifest;
what undoing it takes is having the YAML crate vetted and replacing the strict reader.
Sources:
`lines-5577-to-8296.md` lines 769 to 781;
`package/dependent-version-bump-check/core-rust/src/planning_version_bumps_of_dependents/dependent_version_yaml.rs` lines 1 to 18.

### Group 148

Class:
`a pick with the veto open`

What was picked:
the TOML library refuses a float wrapper holding a numeric string
(`{ tomlKind: 'float', value: '1.5' }`) instead of turning it into a number,
while a plain number or bigint with no wrapper is still written unchecked;
where it stands:
`encodeFloatPayload` in `package/toml-edit/core/src/value-encoders.ts` rejects any payload whose
`typeof` is not `number`;
what undoing it takes is accepting a numeric string in that wrapper again,
which one unit test relied on before.
Sources:
`lines-5577-to-8296.md` lines 829 to 841;
`package/toml-edit/core/src/value-encoders.ts` lines 177 to 184.

### Group 149

Class:
`a pick with the veto open`

What was picked:
a bare `-0` in `@monochromatic-dev/toml-edit-core` emits `-0.0`,
so the sign survives a reparse;
where it stands:
`package/toml-edit/core/src/value-encoders.ts` lines 194 to 204 uses `NEGATIVE_ZERO_TEXT` when `Object.is(value, -0)`,
and a unit test at `value-encoders.unit.test.ts` lines 38 to 64 checks the emitted text and the reparsed sign;
what undoing it takes is emitting `0.0` or letting `String(-0)` drop the sign.
Sources:
`lines-5577-to-8296.md` lines 861 to 872;
`package/toml-edit/core/src/value-encoders.ts` lines 194 to 204.

### Group 150

Class:
`a pick with the veto open`

What was picked:
a writer request waits out a provider window of the lengths the provider names and waits again when the
window is renewed,
with one line per wait,
while a request whose nearest window is hours or days off still ends at once naming each member;
where it stands:
`package/pi-plugin/rate-limit-fallback/README.md` lines 164 to 199 describes the behaviour as built,
including waiting for the window that ends first and waiting again when it is renewed;
what undoing it takes is keeping the wait at Pi's own cap and leaving cut rounds to the restart loop.
Sources:
`lines-5577-to-8296.md` lines 900 to 917;
`package/pi-plugin/rate-limit-fallback/README.md` lines 164 to 199.

### Group 151

Class:
`ask`

Question header:
`Stop rule`

Context:
The entry proposes a rule `SYO` for `AGENTS.md`:
`Stop or remove only processes, units and containers you started, known by a name or ID you recorded at start; never one because ps or podman ps lists it.`
It answers a real failure of 2026-12-15 at 22:34:24:
a ZFS fix round's agent listed running containers,
took two running `cargo nextest` for its own and removed both by ID,
stopping one session's container gate after 8446 of 9199 tests and another session's container.
Rule `NLD` says to stop what a subagent left but does not say how it knows one is its own.
`AGENTS.md` holds no `SYO` rule today (searched its whole text),
and the entry says the proposal waits for the owner's word because `AGENTS.md` changes are the owner's to accept.

Options:

- A:
  add `SYO` to `AGENTS.md` as written.
  How it works:
  one new tagged rule in `AGENTS.md` states the ownership test.
  Changes for good:
  every brief and agent reads one more rule about what it may stop.
  Pro:
  closes the gap `NLD` leaves and answers a failure another session's work met.
  Con:
  one more entry in `AGENTS.md`.
- B:
  leave `AGENTS.md` unchanged.
  How it works:
  no rule is added;
  the incident stays in its record only.
  Changes for good:
  nothing.
  Pro:
  `AGENTS.md` stays as it is.
  Con:
  the failure has no cross-session rule against it,
  so another agent can repeat it.

Ranking:
A > B,
because `NLD` names no ownership test and the failure cost another session's container gate.
Sources:
`lines-5577-to-8296.md` lines 936 to 950;
`AGENTS.md` rule `NLD`.

### Group 152

Class:
`ask`

Question header:
`Commit date`

Context:
The entry proposes a rule `KDT` for `AGENTS.md`:
`Never set GIT_AUTHOR_DATE, GIT_COMMITTER_DATE or --date; a label naming a commit's time names one already made, never the commit that writes the label.`
It answers two design writers setting those variables on fifteen commits,
one to a future time,
so a revision label could equal the last commit's `%cI` as their brief asked.
Rule `WHN` asks for a second-precise timestamp and names `git log --format=%cI`,
which reads as permission to make the commit match.
`AGENTS.md` holds no `KDT` rule today (searched its whole text),
and the entry says it waits for the owner's acceptance.

Options:

- A:
  add `KDT` to `AGENTS.md` as written.
  How it works:
  one new tagged rule states that commit dates are the clock's.
  Changes for good:
  `WHN`'s timestamp no longer reads as permission to set a commit's date.
  Pro:
  closes the misreading that produced fifteen altered commit dates.
  Con:
  one more entry in `AGENTS.md`.
- B:
  leave `AGENTS.md` unchanged.
  How it works:
  no rule is added;
  the incident stays in its record only.
  Changes for good:
  nothing.
  Pro:
  `AGENTS.md` stays as it is.
  Con:
  `WHN` still reads as permission and another writer can set dates again.

Ranking:
A > B,
because the incident shows `WHN` being read as permission to make a commit's date match its label.
Sources:
`lines-5577-to-8296.md` lines 951 to 964;
`AGENTS.md` rule `WHN`.

### Group 153

Part:
the bullets a record answers.

Class:
`settled by a record`

- Hand-written writes to standard error and the commit reports going through the log door next:
  the owner answered `Only where another command can be held (Recommended)`:
  writes by the resident service or by a command while it holds a lock go through the door,
  and a one-shot command's own last words keep a blocking write
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` lines 106 to 110).
- A merge on a branch with no upstream:
  the owner answered `Push it to origin`
  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md` lines 345 to 350;
  `package/git-policy/cli/README.md` lines 538 to 548).

Part:
three details of the commit service the sizing rule settled.

Class:
`settled by a rule`

Rule `SZ1` settles them,
as the plan applies it:
a state nobody has met and that loses nothing gets one stated sentence,
never a round,
so a service that answers after `START_WAIT` gets no grace period,
the claim file keeps its name (and is not built),
and a service that is alive but stopped keeps its existing bound
(`doc/planning/cli-git-the-rebuild-of-the-commit-service-that-needs-no-service-manager-laid-out-in-rounds.md` lines 1590 to 1625 and 2453 to 2465).

Part:
the three push settings left as built.

Class:
`a pick with the veto open`

What was picked:
the three settings left as built:
`push.default=nothing` with no upstream and an `origin`
(the wrapper pushes;
plain Git refuses),
`remote.pushDefault` naming another remote with no `origin` (skipped in silence),
and `branch.<name>.remote` naming another remote with no `.merge` (pushed to `origin`;
plain Git refuses);
where it stands:
`package/git-policy/cli/SPEC.md` lines 15871 to 15901 and `README.md` lines 538 to 595 state the push rules today,
and `push.default=nothing` or `upstream` makes a branch with no upstream a skip;
what undoing it takes is changing the push rules so each setting does exactly what plain Git does,
which changes where automatic pushes land.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003;
`package/git-policy/cli/SPEC.md` lines 15871 to 15901;
`package/git-policy/cli/README.md` lines 538 to 595.

Part:
the durable record before `update-ref`.

Class:
`a pick with the veto open`

What was picked:
a move writes a durable record before `update-ref`,
swept at every command,
at +13.1 ms paired at the median over the rounds without a stall;
where it stands:
the entry records the move and its cost as built,
and no record I found reverses it;
what undoing it takes is removing the record write before `update-ref`,
which leaves a killed command without its durable record.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003.

Part:
the retry of a merge that hits the 300-second ceiling.

Class:
`a pick with the veto open`

What was picked:
a merge that passes the 300-second step ceiling is retried,
and its answer is admitted whatever its part count;
where it stands:
the entry says the service retries such a merge today;
what undoing it takes is reporting the ceiling and stopping instead of retrying,
which would drop the retry a merge that was only slow once needs.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003;
`package/git-policy/cli/SPEC.md` lines 24991 and 25033.

Part:
the bullets overtaken.

Class:
`overtaken`

- The four `mpm-shadow` points (one year for the work limit and one hundred years for the age floor,
  Windows write time alone judging an entry,
  a dangling `current` link without a store lock,
  keeping a version when all 32 claim names are taken) and the `cargo-git` `packageId` requirement
  are overtaken because `mpm-shadow` was replaced by `chromapm` on 2026-12-14
  (`doc/decision/chromapm-adoption.md` lines 1 to 21).
- The put-back question about an interrupted set-aside:
  the queue of runs now lives in `package/pi-shared/subagent-driver`'s held-batches pass,
  the set-aside file was removed in `f64f049db6`,
  and `src/start-held-batches-at-the-writers-pace.ts` lines 6 to 12 states that nothing is set aside for failing
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  the determination of 2026-12-04T10:10:34-05:00).
- The half-hour bound for a stalled-filling notice:
  the filling unit at tip `9a778654e9` is replaced by the held-batches pass,
  which prints a line for a held file and a claim whose holder is gone and holds the queue when its gate cannot answer;
  no stalled-filling notice stands in the tree I read.

Part:
the remaining questions.

Class:
`ask`

Question 1 header:
`Quiet margin`

Context:
The quiet windows of Git child steps and of non-Git tools and checks (limits audit picks 4 and 9) stay as labelled unmeasured windows until ordinary runs log their longest healthy quiet gaps.
The margin above the longest healthy gap for each window is the owner's to approve (`doc/planning/cli-git-shipped-limits-audit.md` lines 4204 to 4248),
and the entry says it is not yet framed with measurements.

Options:

- A:
  keep the labelled windows and collect from ordinary use,
  healthy runs only,
  then set each class's window above the longest healthy gap by a margin the owner approves,
  recording the file,
  the count and the margin beside the constant.
  How it works:
  runs write longest healthy quiet gaps through `src/native/quiet_ledger.rs`;
  when enough are logged the window is raised by the approved margin.
  Changes for good:
  each window constant carries its file,
  count and margin.
  Pro:
  real hosts and real loads,
  and the margin is the owner's.
  Con:
  slow,
  and a rarely quiet step may not appear for a long time.
- B:
  collect on purpose by timing slow steps on a stat-dirty large checkout during work the host already does.
  How it works:
  new records are turned on for such a run and their gaps read.
  Changes for good:
  a measured window from one kind of checkout.
  Pro:
  fast.
  Con:
  a fixture's gap is the fixture's and the synthetic-load ban rules out making the load.
- C:
  set the windows now to the largest whole time seen (59.9 s for a bulk step and 117.7 s for a tool),
  with no margin.
  How it works:
  the constants are changed to those whole times.
  Changes for good:
  the windows take those numbers.
  Pro:
  no margin invented.
  Con:
  it reads a whole time as a gap,
  so it is a guess and would cut a quick step's window.

Ranking:
A > B > C,
because A is the only one whose figure is a quiet gap on the person's own hosts and loads with the owner's margin;
B > C because B at least measures gaps while C relabels elapsed time as quiet time.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003;
`doc/planning/cli-git-shipped-limits-audit.md` lines 4059 to 4077 and 4200 to 4248.

Question 2 header:
`Silent push`

Context:
An automatic push the wrapper declines says nothing to the person;
only the trigger's record file in the common Git directory explains it (`package/git-policy/cli/README.md` line 622 names `monochromatic-git-policy-cli-push-trigger.jsonl`).
The entry asks whether one line of notice is wanted,
or a README line naming the record file.

Options:

- A:
  print one line of notice when an automatic push is declined.
  How it works:
  the declining command prints one line naming the refusal and the record file.
  Changes for good:
  one line on the command's output at each declined push.
  Pro:
  the person learns the push did not go and where the reason is.
  Con:
  one more line on every declined push.
- B:
  add one README line naming the record file.
  How it works:
  documentation only;
  the command stays silent.
  Changes for good:
  one README sentence.
  Pro:
  no output change.
  Con:
  a person meets silence and must read the README to know where to look.
- C:
  leave it as built.
  How it works:
  no change.
  Changes for good:
  nothing.
  Pro:
  no change at all.
  Con:
  only the trigger record explains a declined push.

Ranking:
A > B > C,
because A tells the person at the command while the push is declined,
B beats C because a reader of the README at least finds the record file.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003;
`package/git-policy/cli/README.md` lines 618 to 624.

Question 3 header:
`Late batch`

Context:
The entry asks whether an entry whose batch gave up waiting for a place at its two-hour deadline is put back into the queue.
`BATCH_DEFAULT_DEADLINE_SECONDS` in `package/pi-shared/subagent-driver/src/batch-list.ts` line 28 is 7,200 seconds,
and the held-batches pass moves a held file to the started folder only when the batch starts (`README.md` lines 2820 to 2845).
No record answers what becomes of an entry when its batch ends at that deadline.

Options:

- A:
  put the entry back in the waiting folder when its batch gives up at the two-hour deadline.
  How it works:
  the batch reports the give-up and the file returns to the waiting folder for a later pass.
  Changes for good:
  the entry stays in the queue and can start later.
  Pro:
  a batch that only waited too long keeps its place.
  Con:
  an entry that can never start is retried forever.
- B:
  leave it as built,
  and do not put it back.
  How it works:
  no change.
  Changes for good:
  nothing.
  Pro:
  no change.
  Con:
  a batch that waited two hours for a slot loses its place without starting.

Ranking:
A > B,
because an entry that never started waiting for a slot loses its place under B without having done anything.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003;
`package/pi-shared/subagent-driver/src/batch-list.ts` lines 24 to 28;
`package/pi-shared/subagent-driver/README.md` lines 2820 to 2900.

Question 4 header:
`Parts cap`

Context:
The entry records a merge whose answer passes the ceiling is admitted whatever its part count,
with its commit message and journal entry growing with that count (35 MB for 103,000 parts).
It asks whether the part list keeps a cap.
No record answers it.

Options:

- A:
  keep no cap on the part list.
  How it works:
  no change;
  the message and journal grow with the part count.
  Changes for good:
  nothing.
  Pro:
  a large merge is described in full.
  Con:
  a 103,000-part merge writes a 35 MB commit message and journal entry.
- B:
  keep a cap on the part list.
  How it works:
  the part list is cut at a stated count and the rest counted in one line.
  Changes for good:
  a merge's message and journal are bounded.
  Pro:
  bounds one merge's output.
  Con:
  the exact parts beyond the cap are no longer listed.

Ranking:
B > A,
because a 35 MB commit message and journal entry is a real cost and a counted remainder keeps the record readable.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003.

Question 5 header:
`Review count`

Context:
The entry reports a review that states `4 of 9 listed files read in full` is counted as covering its change,
since its statement does not contradict the brief.
The entry asks whether a review should count only when it states that it read every listed file.
No record answers it.

Options:

- A:
  a review counts only when it states it read every listed file in full.
  How it works:
  the rule for counting a review requires that statement.
  Changes for good:
  a review that read part of its list no longer counts as covering the change.
  Pro:
  the count means full coverage.
  Con:
  a review that read the important files in full and says so is not counted.
- B:
  keep today's reading.
  How it works:
  no change;
  a statement that does not contradict the brief counts.
  Changes for good:
  nothing.
  Pro:
  no rule change.
  Con:
  a review of 4 of 9 files counts as covering its change.

Ranking:
A > B,
because a coverage count that admits 4 of 9 read files does not say the change was read.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003.

Question 6 header:
`Log wait`

Context:
Before the wrapper ends it waits up to 250 ms for its log thread to write what was handed to it (`WAIT_BEFORE_AN_EXIT`,
`package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/service_log_lines_off_the_calling_thread.rs` line 118),
with its measurement beside it:
a median of 3,160 µs against 3,052 µs on an exit,
inside the spread.
The entry asks whether 250 ms is the bound wanted.

Options:

- A:
  keep 250 ms.
  How it works:
  no change.
  Changes for good:
  nothing.
  Pro:
  the measurement sits inside the spread and a stream nobody drains ends within the bound.
  Con:
  an exit can wait up to 250 ms on a stuck reader.
- B:
  shorten the bound.
  How it works:
  the constant is lowered.
  Changes for good:
  exits wait less when a reader stopped draining.
  Pro:
  shorter worst-case exit.
  Con:
  a slow machine's log line can be lost at exit.

Ranking:
A > B,
because the measured difference is inside the run-to-run spread while shortening can drop a line on a slow exit.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003;
`package/git-policy/cli/src/what_the_wrapper_and_the_commit_helper_say_to_each_other/log_lines_of_the_commit_service/service_log_lines_off_the_calling_thread.rs` lines 108 to 132.

Question 7 header:
`Stop bounds`

Context:
The entry records two new constants from the stop of a stopped push:
50 ms for the reap after the kill and 200 ms for the sweep after the stop,
marked by the author as questions for the owner,
with both controls failing with the fix out (a zombie;
300.6 ms against a bound of 100 ms).
The entry asks whether those two bounds are right.

Options:

- A:
  keep 50 ms and 200 ms.
  How it works:
  no change to the two constants.
  Changes for good:
  nothing.
  Pro:
  both controls fail without their fix.
  Con:
  the values have no measurement or owner decision beside them.
- B:
  measure the reap and sweep and set each from its measurement.
  How it works:
  the waits are timed in the service's own journal and the constants take the measured values.
  Changes for good:
  both constants get their measurement beside them.
  Pro:
  satisfies the rule that a shipped limit cites a measurement.
  Con:
  a measurement round is owed.

Ranking:
A > B,
because the controls already fail with the fix out while a measurement is owed either way and B can follow A unchanged.
Sources:
`lines-5577-to-8296.md` lines 965 to 1003.

### Group 154

Class:
`a pick with the veto open`

What was picked:
the `package.json` repository rule covers `package/` and leaves `package-paused/` and `package-deprecated/`
out (the entry's recommendation becomes the built state);
where it stands:
`file-enforcer.config.jsonc` matches package manifests under `package/`,
and the acceptance search still returns eight manifests with the old URL:
`package-deprecated/mcp/nvim` and seven under `package-paused/`
(`dev-script/inference-canary-viewer`,
`dev-script/inference-canary`,
`module/es`,
`pi-plugin/morph-compact`,
`stylesheet/monochromatic`,
`web-demo/glass`,
`webapp-edu/paper2vn`);
what undoing it takes is widening the rule to both folders and regenerating those eight manifests,
changing a paused package while work is meant to stay away.
Sources:
`lines-5577-to-8296.md` lines 1004 to 1030;
`file-enforcer.config.jsonc`;
`git grep --files-with-matches 'github.com/Aquaticat/Monochromatic' -- '*package.json'`;
`gh issue view 1124` (closed 2026-11-26).

### Group 155

Class:
`a pick with the veto open`

What was picked:
a Pi router member is too small when the request's input alone exceeds its window,
taking a short answer near the edge so a request whose input fits is served
(the round's case left 10,875 tokens of answer for an input of 509,317 in a 524,288 window);
where it stands:
`package/pi-plugin/rate-limit-fallback/README.md` lines 687 to 701 says the router keeps comparing the input alone;
what undoing it takes is comparing the input plus the member's output limit instead,
passing over a request Pi can serve.
Sources:
`lines-5577-to-8296.md` lines 1125 to 1144;
`package/pi-plugin/rate-limit-fallback/README.md` lines 687 to 701.

### Group 156

Class:
`a pick with the veto open`

What was picked:
no margin beside the router's token estimate,
the estimate being Pi's own,
which over 48,805 requests in 200 sessions stood within 0.1% to 0.2% of the member's reported count
at the 5th and 95th percentiles;
where it stands:
`package/pi-plugin/rate-limit-fallback/README.md` lines 670 to 701 says no margin sits between the estimate
and a member's window;
what undoing it takes is adding a margin of a few percent,
which passes over a member for a request it can hold.
Sources:
`lines-5577-to-8296.md` lines 1145 to 1165;
`package/pi-plugin/rate-limit-fallback/README.md` lines 670 to 701.

### Group 157

Class:
`a pick with the veto open`

What was picked:
where the first member of the router's list is not registered,
the pool advertises the next registered member's limits as its head
(for example 524,288 and 65,536 where Qwen's member is missing),
since keeping the first member's limits advertises a window no member of the session has;
where it stands:
`package/pi-plugin/rate-limit-fallback/README.md` lines 610 to 632 and 1198 state the head is the first
registered member's;
what undoing it takes is keeping the first member's limits whether or not it is registered.
Sources:
`lines-5577-to-8296.md` lines 1166 to 1178;
`package/pi-plugin/rate-limit-fallback/README.md` lines 610 to 632.

### Group 158

Part:
the release binary's growth.

Class:
`settled by a rule`

Rule `SZ1` settles it:
an unexplained growth of about 112 KiB that no run has met losing work or time gets one stated sentence in its record,
never a round.
Sources:
`lines-8297-to-10840.md` lines 622 to 646.

Part:
the `vim` rule.

Class:
`ask`

Question header:
`Viminfo rule`

Context:
A review round's headless `vim` runs on 2026-11-27 rewrote `~/.viminfo` in the account's home;
`doc/troubleshooting/agent-runs-of-vim-rewrite-the-accounts-viminfo.md` records the mechanism and
the remedy (`-i NONE` or a fixture `HOME`).
`AGENTS.md` holds no `viminfo` rule (searched its whole text),
and the entry asks whether an agent's `vim` run rewriting `~/.viminfo` becomes a rule in `AGENTS.md`
or stays a record briefs point at.

Options:

- A:
  add a rule to `AGENTS.md`.
  How it works:
  one tagged rule tells agents to pass `-i NONE` or use a fixture `HOME`.
  Changes for good:
  one more entry in `AGENTS.md`.
  Pro:
  the warning reaches every run without a brief pointing at the record.
  Con:
  one more entry in `AGENTS.md`.
- B:
  stay a record briefs point at.
  How it works:
  no change;
  the troubleshooting record stands.
  Changes for good:
  nothing.
  Pro:
  `AGENTS.md` stays as it is.
  Con:
  the warning reaches only runs whose brief points at the file.

Ranking:
A > B,
because the record already states the fix in two lines and a rule reaches runs whose brief never mentions it.
Sources:
`lines-8297-to-10840.md` lines 622 to 646;
`doc/troubleshooting/agent-runs-of-vim-rewrite-the-accounts-viminfo.md`;
`AGENTS.md`.

### Group 159

Class:
`a pick with the veto open`

What was picked:
merge `9afd7194ab` makes `mvm` run the TypeScript source beside it,
`src/cli.ts`,
with Node stripping the types,
and `dist/final/node/cli.mjs` is a launcher for that source;
where it stands:
`package/mvm/cli/README.md` lines 840 to 855 states it and `package/mvm/cli/package.json` line 6 is still
`"private": true`,
while issue 6660 is open and lists the twenty other commands and `mvm-mcp` that have the old shape;
what undoing it takes is restoring a built copy behind the command and a check of another kind,
because a published copy cannot run TypeScript under `node_modules`.
Sources:
`lines-8297-to-10840.md` lines 753 to 769;
`package/mvm/cli/README.md` lines 840 to 855;
`git show -s 9afd7194ab`;
`gh issue view 6660`.

### Group 160

Class:
`settled by a record`

The accepted decision took the mount trigger provisionally,
to be dropped if the guest measurement shows that it misses a replacement typed by hand or that it loops
(`doc/decision/cli-git-zfs-checkout-propagation-repair.md` lines 44 to 57 and 180 to 191);
the guest measurement found ten of ten replacements at a person's pace seen once each,
no loop,
and a burst of eight held to three starts,
so the trigger stays (`doc/planning/cli-git-zfs-private-propagation-guest-measurements.md` lines 126 to 166).

### Group 161

Class:
`ask`

Question header:
`Clause style`

Context:
The Markdown fixer breaks at every place it finds and writes one clause per line.
On 2026-12-15 the whole tree of Markdown files was swept with it,
including the 61 changed `doc/troubleshooting` files and the 26 Markdown files of packages
(merged as `b844837a72` and `60c5f6e564`).
`AGENTS.md` rule `MD1` asks for a break at a semantic boundary,
and `doc/planning/repository-linter-stays-at-zero.md` lines 326 to 333 and 558 to 562 says whether one
clause per line is the house style is the owner's to say and is still unanswered.
The entry's other questions (which round takes held files and the Rust doc comments) are answered or moot
at `origin/main` (`doc/planning/repository-linter-stays-at-zero.md` lines 533 to 545 and 588 to 652;
`doc/decision/owner-answers-of-2026-12-15-on-the-markdown-lint-sweep.md`).

Options:

- A:
  one clause per line is the house style from now on.
  How it works:
  `MD1` and the writing guides name one clause per line as the form,
  matching what the fixer emits and what the swept tree holds.
  Changes for good:
  the rule and guides state the form,
  and hand-wrapped prose is no longer the form.
  Pro:
  the rule,
  the fixer and the whole swept tree agree.
  Con:
  hand-wrapped prose that reads better in some passages is no longer the house form.
- B:
  the house style stays a break at a semantic boundary,
  and the fixer's one-clause form is its mechanical output only.
  How it works:
  `MD1` is kept as it reads and no guide claims one clause per line is required.
  Changes for good:
  nothing changes in the rule.
  Pro:
  prose keeps its semantic breaks.
  Con:
  the rule and the tree's one-clause form continue to differ,
  so the question returns with every sweep.

Ranking:
A > B,
because the whole tree already holds the fixer's one-clause form and A makes the rule and tree agree,
while B leaves them differing.
Sources:
`lines-10841-to-13138.md` lines 512 to 542 and 543 to 580;
`doc/planning/repository-linter-stays-at-zero.md` lines 326 to 333 and 558 to 562;
`AGENTS.md` rule `MD1`.
