# Owner answers of 2026 11 15 machine housekeeping and tooling

## Status

Moved on 2026-11-23 from the old handover,
verbatim;
not yet edited into a record of its own.

## Moved from the old handover

From lines 45955 to 45972 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:


The machine:

- OpenSnitch's reject rules for freshly built programs:
  **"You remove the piled-up rules and you add regex allow rules so we'd never have to worry about it again."**
  The session reads the rule files first and asks the scope of the allow rules before changing the firewall.

Rounds twelve to fourteen,
written here at 2026-11-15T19:56:30-05:00:

- The 3,606 `rn-<number>-0` and 134 `rt-<number>-0` folders at the top of `~/temp/agent`:
  **"Delete those older than a day,
  and fix the tests (Recommended)"**.
- The IDE and a blank at the end of a wrapped row:
  **"Adopt the CSS rule (Recommended)"**.
- Container images held only by exited containers:
  **"Yes,
  after 24h."**
  (the option offered a week).
- The order of work:
  **"Pass 55 now,
  then the remaining questions (Recommended)"**.
- The firewall's allow rules,
  asked by folder:
  **"No no no. It should be regex allow rules matching specific programs.
  Allowlisting a whole worktree is never good.
  Like for example how I allowlisted codex."**
  Asked again by program,
  ticked:
  **"This repository's five tools as built"**,
  **"Tool managers in agents' throwaway homes"**,
  and typed:
  **"You're still proposing allowlist too much on the launchers.
  What happened to "allowlist per program"?
  For example,
  tokei doesn't need network."**
  So:
  one regex per program,
  the program's name at the end of the pattern,
  in the launcher folders too;
  no pattern ends in "any name".
  The session twice offered a wider rule than the owner's stated principle;
  the second time after being told.
- The two root-owned folders in an old build folder:
  **"Remove both,
  and fix the tests (Recommended)"**.

From lines 45974 to 45982 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- A token source for `mise` inside agents:
  **"Anonymous until a limit is hit (Recommended)"**.
- Four older picks,
  each ticked as confirmed:
  **"Port three fixes,
  leave the branch"** (copy-in-service),
  **"Launcher records heal on next run"**,
  **"Retire old-style build folders after 7 idle days"**,
  **"Limits share the sweep's reading,
  with those numbers"**.
- Four more:
  ticked **"Renewal stop has a measured ceiling"**,
  **"A commit does not wait for an earlier flush"**,
  **"The two tokio choices stand"**;
  and for the linter,
  typed:
  **"No,
  we need to follow oxlint's --fix.
  Oxlint isn't whitespace-only by default."**
  So `monochromatic-lint --fix` follows oxlint's `--fix` and the whitespace-only default is reversed.
  That option also carried the blockquote continuation,
  which the answer does not speak to;
  it stays as built until asked alone.
- Four small actions,
  each ticked:
  **"Add the four retired codes to your local file"**,
  **"Keep SSH_AUTH_SOCK blocked"**,
  **"Mount unit's stop succeeds when nothing is mapped"**,
  **"Remove the dead old-name units and 0.5.34 folder"**.

From lines 45998 to 45998 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- monochromatic-lint,
  a line the fixer breaks inside a blockquote:
  **"Add `>` to the new line (Recommended)"**.

From lines 33400 to 33408 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

`922fa7d1fb` merged the move tool's fixes,
and `cargo-shadow-lean.timer` is running again.
The old trees,
the source snapshots and the received first-pass copies of the move were deleted on 2026-11-10,
under the owner's "860 move:
You delete it."
and "Delete both (Recommended)".
No rollback to the NVMe remains.

From lines 45973 to 45973 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- `hall-monitor/daemon` and its lint rule:
  **"Move hall-monitor to package-paused altogether."**
## Carried from the questions file on 2026-11-30: the line breaks of `doc/research`, `doc/handover` and `doc/runbook`

The heading `The `doc/research`, `doc/handover` and `doc/runbook` records' line breaks, cleared form only`
left `doc/handover/questions-for-the-owner.md` on 2026-11-30,
because this record's answer on the fixer's `>` marker is what its one question waited on.

Round:
`semantic-line-breaks-cleared-in-doc-research-handover-and-runbook-form-only-every-file-renders-as-it-did`,
branch `style/doc-semantic-line-breaks-cleared-in-doc-research-handover-and-runbook-form-only-every-file-renders-as-it-did`,
merge into `main` `4bc5a13a58`.

What it chose that its brief did not decide,
each with the way not taken and its cost:

- The second and third derivations ignore this run's own branch.
  Way not taken:
  derive without an exclusion and discard the run's own branch by hand,
  which costs a wrong answer that looks right,
  and a reader cannot tell which rows came from it.
- The scripts live in that round's folder and not in the repository.
  Cost:
  they expire with the folder a day after its last change,
  so a later round rewriting them pays for them again.
- The runbook's one file is its own commit rather than folded into the `doc` family's.
  The brief allows one family or one package a commit;
  three commits cost one more commit and read one folder further.
- Four positive controls,
  where the brief asks for one per comparison.
  The extra three cost four small copies in the scratch folder,
  and cover the shapes a single changed word would not:
  a mid-line `>` and a second rule's finding.

What it left,
which the round named for whoever takes it:

- `doc/planning/repository-linter-stays-at-zero.md` listed round 5 as work to come,
  `312` findings in `11` files;
  those eleven were cleared on that branch and the two held files were not.
- The rule's `4` findings in the two held files join that scope's round when
  `docs/prose-rules-issues-1749-1748-1717-1715-1693-1686` lands or is deleted.

## Carried from the questions file on 2026-11-30: what the coordinator picked on 2026-11-07 with the veto open

The heading `Coordinator picks made 2026-11-07 with your veto open` left
`doc/handover/questions-for-the-owner.md` on 2026-11-30,
because this record's answers of 2026-11-15 confirmed or reversed them.

Each pick,
with what this record did to it and what the questions file held beside it alone:

- The 860 move copies each subvolume so that every first-pass copy is sent against one empty read-only snapshot,
  with every earlier copy as a clone source,
  and only the final pass sends a subvolume as an increment on its own first-pass snapshot.
  The plan it replaced sent a worktree as an increment on a snapshot of `main`,
  which the kernel's send code can pair with the wrong file,
  because it treats two inodes as one when their number and creating transaction match
  (`fs/btrfs/send.c`,
  `changed_inode`);
  on the throwaway fixture that plan failed,
  and the new one copied every file exactly and kept sharing.
  Two records hold it:
  `doc/troubleshooting/btrfs-send-clone-sources-need-a-parent.md`,
  and `doc/planning/repository-on-the-860-drive.md`.
  Confirmed by this record's "Port three fixes,
  leave the branch",
  which covers the copy-in-service fix of the same work.
- `monochromatic-lint --fix` applied only whitespace fixes,
  and content-changing fixes needed `--fix-content` (0.5.2-alpha.5),
  so the repository's `format:monochromatic-lint` task changed no word.
  Reversed by this record:
  "No,
  we need to follow oxlint's --fix.
  Oxlint isn't whitespace-only by default.",
  so `--fix` follows oxlint's `--fix`.
- When the fixer broke a line inside a blockquote,
  the new line carried no `>`,
  a lazy continuation that renders the same under CommonMark 0.31.2,
  section 5.1,
  rule 2,
  so the fixer never added a character to a text.
  Reversed by this record:
  "Add `>` to the new line (Recommended)".
- After the repository move,
  the wrapper checks on every Git command that the repository link still leads to the 860
  (W2,
  merged `b842b34fff`),
  so a dangling link gives a plain message instead of creating things in the wrong place.
  Measured cost:
  about 1.0 ms per forwarded command at the median on `status`,
  0.8 ms on `rev-parse`,
  beyond the same-binary spread,
  and nothing before the move.
  Cheaper forms were rejected because they would let a dangling link go unnoticed,
  so the full check stays.
  Confirmed.
- Tokio step T10,
  which turns the commit service's connections,
  claim renewal and syncs into tasks,
  raised one idle service from 4 threads to 27,
  because the runtime starts one worker per CPU.
  Many services run at once,
  so the coordinator picked a cap on workers,
  measured at 2,
  4 and 8,
  taking the smallest within the measurement spread and never below 2.
  Confirmed by this record's "The two tokio choices stand".
- T10 also made the service-memory fault test find no limit at which the service starts but a commit cannot land,
  because the service now reserves room for a commit before it starts.
  The agent recommended accepting that,
  which would leave the test testing nothing;
  the coordinator picked lowering the running service's address-space limit after it starts,
  so the test still reaches exhaustion in the middle of a landing and checks that the repository recovers.
  Confirmed.
- The claim-renewal stop still waited without a limit,
  against the rule that nothing waits forever;
  the coordinator picked a measured ceiling,
  with the claim expiring by its lease if that ceiling passes.
  Confirmed by this record's "Renewal stop has a measured ceiling".
- An equivalent mutant that no test can kill,
  `workspace_count -> 0` in `package/linter/monochromatic-lint/src/rust_file_engine_syntax.rs`,
  a function that already returns 0,
  stays recorded as equivalent,
  so the linter's `--syntax-only` mutation campaign reports one miss every run
  until `mutation:coverage` learns to skip recorded equivalent mutants
  (record:
  `doc/handover/monochromatic-lint-layout-and-workflow-mutants.md`).
  Confirmed.
- The wrapper's own `markdown/autofix` commit policy keeps applying its one content fix,
  the LFS image link rewrite,
  since that rewrite is the policy's whole purpose.
  Confirmed.

## Carried from the questions file on 2026-11-30: the lean build folders, and the blank at the end of a row

Two headings left `doc/handover/questions-for-the-owner.md` on 2026-11-30,
because this record's answers of 2026-11-15 settle them.

`Open: lean build folders, after the first run`:
the first run of `cargo-shadow` `0.1.5-alpha.7` freed 128.1 GiB on the 860,
retired 12 of 17 dated nightlies (52.95 GB to 22.47 GB),
and removed 251 Podman images and 27 volumes;
the daily timer runs at 04:30 and never at login.
Its question,
whether images held only by exited containers are removed too,
was answered "Yes,
after 24h.",
where the option offered a week.
Its coordinator picks,
which this record confirms:
"Retire old-style build folders after 7 idle days",
and "Limits share the sweep's reading,
with those numbers".
were:
an old build tree of a live worktree is retired after the 7-day idle period once a keyed folder exists for the same workspace,
without which nothing ever removes those trees and most of the 6,884 trees the first run kept are these;
the size caps read the same fingerprint fields as the sweep;
and grace 7 days,
unidentified trees 21 days,
run records 14 days and 2 GiB per folder,
caps 12 GiB in a checkout and 24 GiB in the shared build folder,
each measured
(`doc/planning/lean-build-dirs.md`).
The timer's pass order and Podman's three refusals are fixed in the sources (merge `a5b31ab7de`).

`Open: where a blank at the end of a row goes in the IDE`:
answered "Adopt the CSS rule (Recommended)".
What the entry measured:
the text-layout library the IDE uses,
Parley,
moved to 0.12 in the daily update and now follows the CSS Text 4 rule for blanks at a line end,
an overflowing blank hangs past the edge instead of staying on the row and pushing what follows down;
two IDE tests describe the old behavior and now fail
(`ide::wrap_keys a_hanging_blank_at_the_end_of_the_text_leaves_no_empty_row`,
`ide::wrap_keys the_fixtures_wrap_as_described`);
their fixture text says "an overflowing blank stays on the upper row,
so a tab right after it starts the next row";
and at width 240,
scale 1,
a continuation row now starts with a tab (rows `0..28`,
`28..38`),
and no fixture produced an empty tail
(`parley-0.12.0/src/layout/whitespace.rs` header doc,
merge `d2598b2842`).

## Carried from the questions file on 2026-11-30: the landing's marker flush, and the two tokio choices

Two headings of `doc/handover/questions-for-the-owner.md` left on 2026-11-30,
because this record answers them:
"A commit does not wait for an earlier flush",
and "The two tokio choices stand".

`A landing waiting for the flush of a marker made ahead`:
the agent `commit-waiting-path-with-dozens-of-agents` measured landings waiting 9 to 13 seconds
for the index lock's marker made ahead to finish its flush (`lock_stage_kind=pre`),
and asked whether that marker may be published without its flush.
The coordinator picked neither side of that trade:
the flush stays,
it starts as early as the code allows,
and a landing that finds the marker still flushing takes the lock the ordinary way and never waits for that flush.
Built by the same agent as `c72e9f3174`:
the marker of the next batch starts as soon as a landing has its lock,
and a landing that finds the flush still running stages its own,
waiting for nothing,
with the marker left to finish and removed once it is done.
Measured:
`lock_wait_ms` 9,369 and 12,867 with `lock_stage_kind=pre` before,
0 across 46 landings after,
and 8,086 ms of a wrapped commit at the median before against 804 with the host quieter.

`Two tokio choices made by an agent`:
the agent `tokio-next-step-on-the-runtime`,
building the owner's "Full on tokio.
Multi-thread.",
made two choices on branch `refactor/git-policy-cli-tokio-next-step-on-the-runtime`,
both recorded in `doc/planning/git-policy-cli-full-tokio.md`:
at the service loop's three state steps,
a job the system refuses a thread for no longer runs in turn on the awaiting task,
because the loop keeps its state and lets the pool or the next wake write it,
so no storage call runs on a runtime worker;
and the stronger fix for a job that starts after its caller gave up,
which hands its value back through a store the caller awaits,
was not built,
because it changes the helper every command's blocking work goes through,
and the plan records it as the alternative.
This record keeps both as built,
and the next tokio agent builds on them.
