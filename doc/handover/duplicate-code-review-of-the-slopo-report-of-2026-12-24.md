# Handover: review of the slopo duplicate-code report of 2026-12-24

**Written by Claude**.
The earlier review,
its method and its verdict words are in
[the triage of the October report](slopo-cluster-issue-triage.md)
and [its ledger](../artifact/slopo-cluster-review-ledger.md).

## What the owner decided on 2026-12-24

- Asked whether to exclude `.git` and rerun,
  the owner chose "Exclude and rerun".
- Asked what to do with the real duplicates,
  the owner answered "Update issues and review every cluster."

## State

- `slopo.conf.yaml` leaves `.git` out since `2fbee66f8b0`,
  and the index was rebuilt after it.
- The report in `.slopo.local.dir/` is the one generated at 2026-12-24 18:42:36.
  It has 3400 clusters,
  none with a file under `.git/`.
  The report before it,
  of 18:07:48,
  had 3632,
  and 3365 of the hashes are in both.
- A script proved 345 of the 3400 clusters,
  and its rows are in `~/temp/agent/slopo-report-snapshot-2026-12-24/ledger-by-script.jsonl`.
  The other 3055 have no verdict.
- **A first review was thrown away on 2026-12-24.**
  Claude gave each of 61 DeepSeek agents a list of up to 50 clusters,
  most of them unrelated,
  against the rule that one agent gets one task.
  The owner said:
  "And the existing one agent many things work has to be discarded."
  The agents were stopped and their verdicts deleted.
  It cost 22.61 USD at the prices Pi records,
  spent on work that could not be used.
- The owner said on 2026-12-24 that Sonnet writes and DeepSeek reviews,
  and "Use your own Claude Code native sonnet subagents as writers."
  Another session passed on that the owner swapped this back on 2026-12-25 at about 03:40:
  "Swap back now and notify everyone else.
  Applies from the next writer/reviewer launch."
  So the next writer is Pi's virtual writer,
  and the next long review goes to a native Sonnet subagent.
- Asked what happens next,
  the owner chose "All open issues" on 2026-12-24:
  one native Sonnet subagent for each of the 33 issues of the October review that are still open
  brings that issue up to date.
  Claude advised against reviewing the 3055 clusters,
  because one agent for each pattern would be 2196 agents.
- Joined by overlapping lines and equal sets of files,
  the 3055 clusters make 2196 patterns,
  1878 of them of a single cluster.
- Every code unit has an embedding since the owner ran `slopo embed` with a working key on 2026-12-24.
- Voyage refused the key stored as `SLOPO_EMBEDDING_API_KEY` in `.env.local.json` that evening:
  "Provided API key is invalid."
  Whether the working key has been stored since is not known here.

## Running slopo with its key

`launcher exec` does not hand the key over;
`env-local-json` does.

```sh
# run from the repository root
node package/env-local-json/core/src/bin/env-local-json.ts exec --keys SLOPO_EMBEDDING_API_KEY -- slopo embed
pants --no-pantsd export-codegen //:slopo.analyze
```

## Groups that stay as they are for now

- `shadow_identity` in the Cargo,
  pnpm and search shadows is copied on purpose,
  and `tests/shadow_identity_copies.rs` keeps the copies identical.
  The owner said on 2026-12-24:
  "We're designing and migrating to our mise+sops+age alternative which would hopefully make it cleaner."
  So the 60 clusters stay as they are now and are judged again when that design is settled.
  [The design page](../planning/the-secret-store-without-sops-reads-and-changes-one-secret-at-a-time.md)
  named no shadow when read that day.
  What the copied code does is find the real program behind a shadow and stop shadows from starting each other,
  which is not about secrets.

## Two suspected defects of the Git wrapper, read again

- `the_object_names_are_moved` in
  `worktree_clean_a_removals_proof.rs` of `package/git-policy/cli` looks for files under `refs/replace/`,
  and it runs only where references are kept in `reftable` tables,
  where `git replace` makes no such files.
  So its refusal never fires.
  Nothing is removed wrongly for it:
  Git then compares the index with `HEAD` as its own removal does.
- `waiting_removal_notices` was called a defect here and is none.
  A notice it could not read stays claimed until that command ends,
  and the next command takes the claim over.

## The October issues are up to date

- All 33 open issues of the October review were rewritten on 2026-12-24,
  one native Sonnet subagent for each.
  Claude checked the counts,
  commits,
  paths and main claims of each text at the source,
  posted it,
  and read every one back from GitHub.
- 26 titles named a count,
  a package or a state that was no longer true and were corrected.
- Three texts held a claim that was wrong or out of date and were corrected first:
  #624,
  #651 and #648.
- #617 showed a message of the harness with a local path for about a minute.
  The text is repaired,
  and the edit history of the issue still holds that version.
- New issues for what no issue covered:
  #7283 (the cost-dismissal log has three locks,
  and two take over a lock that is still held,
  reproduced),
  #7284 (the disposable Pi host that two plugins hold),
  #7285 (three runners for one desktop notification),
  #7286 (`tomlSet` prints TOML that does not parse)
  and #7287 (the test support repeated across the packages of the Git wrapper and `cli-cargo-mutants`).

## Fixed on the way

- `tomlSet`,
  `tomlGetValue`,
  `tomlHas` and `tomlKeys` of `package/toml-edit/core` reach an array of tables inside one element
  (merge `b2a8b957830`).
  Its tests read the built package,
  so `main` needs `//package/toml-edit/core:build` before `test.unit` shows it.
- `slopo.conf.yaml` leaves `package/done/variant-postcss` out again (`a504c375f28`).
  160 of the 3400 clusters name it.
- The replay test of the daily update passes on `main` since `ea9703d3726`,
  which another session made.
  One run of it took 405 seconds here.

- The autofix of `stylistic/comma-dangle` no longer puts its comma inside the parentheses of a tuple type,
  which was a syntax error (merge `80f09cc944c`).
  Item 6 of #660 says so.
- [A page about `gh`](../troubleshooting/gh-issue-list-with-search-or-label-is-empty-under-a-renamed-owner.md)
  says why a search or a label under the old name `Aquaticat/Monochromatic` finds nothing and reports no error.

## Problems reported by the writers, looked into on 2026-12-24

- The watcher in `package/hardware-error/watch` was said to stop recording when `notify-send` hangs.
  That was wrong:
  the running watcher never starts `notify-send`,
  so it has never shown a finding on the screen.
  The branch `fix/hardware-error-watch-gives-notify-send-a-limit` holds a limit and its tests and is not merged,
  because [plain `notify-send` is deprecated](../decision/plain-notify-send-is-deprecated-everywhere.md).
- The unused import and the stale comment in `MainActivity.kt`,
  the README of `package/file-manager/variant-gtk-sticky`
  and the picker that `package/done/app/PLAN.md` called done are corrected.
- The inlined client scripts of `package/wc/app` and `package/doodle-widget/app` belong to #649,
  which names both now.
- That nothing runs `//package/music-player/design:test.offline-pages` stands in #611.
- `flushDirectory` of `package/mvm/cli` ignores a failed sync on purpose;
  its comment says best effort.
- `isInside` in `package/monorepo-task/pants-build/src/sandbox-setup.ts` takes a folder named `..x` for one outside.
  Only an extra check that the target exists follows from it.

## Next steps

1.  Move the programs off `notify-send`,
    in the order the decision gives.
    The Rust crate has channels and a critical urgency,
    and `package/desktop-notification/core` posts from TypeScript.
    The crate creates a channel by itself and sends `<` and `&` so that they show.
    Why `kwriteconfig6 --notify` loses its signal stands in
    [its page](../troubleshooting/kwriteconfig6-notify-sometimes-loses-its-change-signal.md):
    the defect is Qt's,
    nothing was posted,
    and the page names what is missing before anyone could.
    Its writer saw a Fedora 44 container fail to install a package with
    `/usr/bin/fc-cache-64: Permission denied`,
    and suspects AppArmor;
    nobody has read the audit log for it.
    Ten briefs are written,
    in `~/temp/agent/briefs-ten-programs-off-notify-send-2026-12-25/keep/`
    (that folder expires a day after its last change).
    The eight TypeScript programs depend on the package since `ef37c54e5d7`,
    on `main` since 02:07 on 2026-12-25.
    Ten worktree copies at once were a large part of the disk load that made the owner's typing lag
    in the night of 2026-12-25:
    one took 23 minutes and more,
    and one alone takes under a minute.
    Worktrees are therefore made one after the other,
    and builds and tests run on rented machines with `mvm run-commit`.
    State at 2026-12-25T03:42.
    On `main` and running here:
    `claude-cpu-cap/daemon` and `garage-file-sync/linux-client`.
    On `main` and waiting for an alpha:
    `file-enforcer` and `before-enter/cli`.
    With a Sonnet writer,
    each in a worktree and on a branch of its own:
    `feat/hardware-error-watch-posts-its-findings`,
    and `feat/<package>-moves-off-notify-send` for
    `pi-plugin-agent-settled-notification`,
    `pi-shared-subagent-driver`,
    `claude-code-plugin-source`,
    `mvm-cli`,
    `monorepo-task-core-exec`.
    These end on the model they started with.
    The six that are not on `main` declare the package already,
    which keeps a test of `core-exec` red:
    the declaration of each that has not landed by 06:00 is taken out,
    as was promised to the session that asked.
    The library that programs of the checkout load is built by
    `pants --no-pantsd export-codegen //package/desktop-notification/core:build`,
    last on 2026-12-25 at 03:06.
    The real-shell and notification tests of `before-enter` passed on its merge,
    52 of 52,
    on a rented machine with fish 4.9.3 at 2026-12-25T03:45.
    With fish 3.7.0,
    which does not know a key by its name,
    36 of them fail on the old program and the new one alike.
    The run borrowed the worktree `hardware-error-watch-gives-notify-send-a-limit`,
    which goes,
    with its branch and its Beam template `wt-b705f36187a9`,
    once the hardware watcher is on `main`.
    `feat/the-notification-crate-joins-the-release-pipeline-for-alphas` sets up the alphas on GitHub.
    The texts of Plasma's job view are encoded too since `4b5a6a85fb7`.
    Left over:
    nobody has seen that on a running desktop,
    and a screen reader is given the entities
    (`package/desktop-notification/core-rust/README.md`,
    "A Plasma job view").
    The notification crate still has to join the release pipeline for its alphas.

The owner said on 2026-12-24 that the DeepSeek Harness writer of the cost-dismissal log is off too,
and it was removed from the `web` profile.
So #7283 waits until a writer is turned on again.
