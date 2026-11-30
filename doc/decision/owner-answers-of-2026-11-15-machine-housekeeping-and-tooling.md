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
