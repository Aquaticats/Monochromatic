# Gate reading of the daily update proposal, 2026-12-20

Status:
unapproved and non-final.
Read by a Claude Sonnet subagent of the coordinating session on 2026-12-20,
reading only.
It changed nothing in the repository;
one command wrote a file list under `~/temp/agent/nonexistent`,
which it removed at once by its literal path.
Nobody has checked this read itself.
The page it read is [the daily update proposal](a-daily-update-that-finishes-within-a-minute.md).

## The reader's report

Findings are ranked,
most serious first.
All checks were read-only:
journal queries with host-name lines filtered out,
read-only git,
`rg`,
and reading source files.

**Disclosure:**
one of my commands redirected a file list into `~/temp/agent/nonexistent` by mistake.
I removed it at once with `rm` on that literal path.
It was a 257-line list of BUILD paths.
No repository file was touched.

## Findings, most serious first

### 1. Question 1 reopens what the record settles and fails the page's own numbers

- **Record:**
  the chosen option says the run itself would
  "check only what the update moved and take 'already failing' from results recorded earlier" (decision record,
  section "A daily update finishes within a minute").
  The checks are inside the run.
- **Page,
  recommendation:**
  option 1C moves the checks to another unit.
  That is a request to relax the chosen requirement,
  and the page does not say so.
  It says only "whether a follow-up check unit counts is Question 1" (lines 1303-1306).
- **Page,
  reason given:**
  1C ranks first as "the only option that leaves a daily unit whose timed body can be under a minute" (1004-1006).
- **Page,
  own numbers:**
  line 1003 says the lock work "still measures 157 s with start-up".
  Line 978 says "No design measured here puts those three parts into one minute".
  So no Question 1 option meets a minute.
- **Mixed measurement:**
  the 157 s adds a start-up measured under the 200% cap to groups measured after the cap was lifted.
- **Questions 1,
  4 and 5 are not independent.**
  Option 1B is Question 4's 4A plus Question 5's 5A.
  Question 6's recommendation (6A) is only justified if 1C is chosen.
- **What the page should say:**
  - Quote the record's option text.
  - State plainly that the shortest measured path with no checks at all is about 157 s.
  - Ask the question only the owner can answer:
    how far over a minute still counts as "about a minute".
  - Mark the dependencies between Questions 1,
    4,
    5 and 6.

### 2. Numbers that do not match the journal

- **Lines 321,
  331-332,
  541-543:**
  the page says the check lines end at 09:23:49 and that publishing and notification took 16 s.
  - The last check line is at 09:24:05.450.
  - The "Daily update needs a look" notice is at 09:24:05.462.
  - The service finishes at 09:24:05.647.
  - Publishing took about 0.2 s.
    The 16 s was still checks (`package/zfs/...` and others).
  - The 2026-12-18 claim of 8 s is right:
    last check 02:26:10,
    notice 02:26:17.8.
- **Line 394:**
  "the dependency group failed in all four runs of 2026-12-20" is false.
  - Run starts and outcomes:
    01:29 failed,
    08:02 failed,
    08:08 failed,
    08:40 "landed (40 files committed)".
  - The three failures were Pants store corruption (`MDB_INVALID`,
    `MDB_CORRUPTED`,
    `MDB_PAGE_NOTFOUND`).
    The page never mentions this.
  - The cause is recorded in
    `doc/troubleshooting/pants-2-33-opens-its-lmdb-store-twice-in-a-process-and-concurrent-runs-corrupt-a-shard.md`.
- **Lines 344-350 (2026-12-18,
  pass before):**
  the page says 259 checks,
  256 passed,
  13 over a minute,
  sum 5837.5 s.
  - The journal says 260 checks (it logs "checking 260"),
    257 passed,
    3 failed,
    14 over a minute,
    sum 6184.4 s.
  - The page drops the 346.9 s `package/terminal/app` `lint:types` check.
  - Second-pass figures for that night match.
- **Line 30:**
  the run lock is `.cache/chromapm-daily-update.lock`,
  not `.cache/toolchain-daily-update.lock`.
  - Source:
    `src/cache-folder-paths.ts:42` and `src/daily-update-lock.ts:154`.
- **Line 417:**
  commit `3ca700c4dd4` touched 31 package folders,
  not 32.
  - Verified:
    31 `Cargo.lock`,
    8 `Cargo.toml`,
    `rust-catalog.toml`,
    40 files in total.
  - `pnpm-lock.yaml` did not change in that commit.
- **Lines 321 and 503 s:**
  the fetch (09:15:42.9 to about 09:15:52) overlaps the second pass.
  - TypeScript checks started at 09:15:42.9,
    while the Rust pool waited for the fetch.
    The first clippy check started at about 09:15:52.
  - The page lists them as sequential parts,
    so its parts overlap.

### 3. Confounded and unsupported measurements that Questions 4 and 5 and the ranking rest on

- **Different launcher (lines 334-389,
  534-567,
  860,
  950):**
  the runs of 12-17 to 12-19 ran `mise run ...` and `mise exec -- ...`.
  The 12-20 run ran `pants run //:...` and `launcher exec -- ...` (journal step lines).
  - So "203 s capped versus 27 s unthrottled" for the machine-global group mixes the cap with the end of mise.
  - Install step per night:
    153.7 s (12-17),
    202.8 s (12-18),
    62.8 s (12-19),
    4.4 s (12-20).
  - Option U1 and Question 4's 4A rank first on the capped numbers and on the 14 min 34 s rehearsal of 2026-11-07,
    a one-off build from source.
  - Unthrottled,
    the group was "unchanged" and cost 27 s,
    of which 22 s is the lookup.
- **Start-up varies from 4.6 s to 44 s (lines 524-529,
  980):**
  - 12-19:
    4.6 s.
    12-18:
    23.8 s.
    12-17:
    32 s.
    12-20:
    39.5 s,
    41 s,
    41 s,
    44 s.
  - The 39.5 s start-up of the 08:40 run was itself under the cap.
  - The journal logs nothing inside the 39 s.
    Only `pants list` (4.4 s) was timed,
    so "most of it is the listing" is unmeasured.
  - The four sequential `pants peek` batches (`daily-update-pants-tasks.ts`,
    `PEEK_BATCH_SIZE`) were not timed.
- **"No throttle" (lines 509,
  553-557):**
  the second pass was not unthrottled.
  - `MemoryMax=8G` is in `SERVICE_LIMITS` (`daily-update-timer-install-logic.ts:60`).
  - The Consumed lines show "8G memory peak" on every run,
    and "4.9G memory swap peak" on this run.
    Earlier runs peaked at 866M,
    477M and 1.5G of swap.
  - The page never mentions that the unit sat at its memory cap and swapped heavily.
    The 503 s is not a clean uncapped figure.
  - The CPU cap was removed.
    The memory cap was not.
- **Line 955 and 1011 ("pnpm update 5 to 34 s"):**
  the 5 s is the duration of a failure (`ERR_PNPM_UNUSED_PATCH`).
  - Successful pnpm updates measured 34.6 s (12-17) and 20.2 s (12-18).
    Both were capped and under mise.
  - The 84 s dependency group of 12-20 contains no real pnpm work.
    12-17 added a 14.9 s `pnpm install` as well.
  - A normal night's floor is therefore higher than the page states.
- **Question 5,
  option 5A (lines 1208-1220):**
  the Cargo family with its proofs is 60.1 s:
  `cargo-shadow update` 47.6 s,
  `cargo-shadow install` 6.9 s and frozen install 5.6 s.
  That is over a minute before `catalog.tighten`,
  `sync.files` and start-up.
  - "Each measured piece fits alone" is therefore false for this piece.
- **Line 1086:**
  "reads lock importers and workspace dependents in 79 ms" overstates the measurement.
  - The script on lines 423-446 read only `package.json` files and counted direct edges.
  - It parsed no `pnpm-lock.yaml` (629,560 bytes) and no `Cargo.lock`,
    and computed no transitive dependents.
  - It found 228 manifests.
    There are 234 tracked `package/*/*/package.json` now.

### 4. The recorded-red design has holes the page does not cover

- **The state file has no rule for a night where the tooling failed (lines 692-704,
  238-246).**
  - 12-20 01:29 and 08:02:
    Pants's store was corrupt and every check failed in about 2 s.
  - The troubleshooting record says the 08:08 run logged 682 failed-check lines and filed 56 issues,
    numbers 7059 to 7114,
    from checks that examined nothing.
  - A rule "record the run's own verdict as red,
    open no issue" would silence all of them as "already red" on the next night.
  - The page must say what counts as a verdict,
    and that a Pants or tool failure is "unknown",
    never "red".
- **`package/logger/core.fuzz` (lines 229-246):
  the page says the cause "is not shown",
  but the journal points at a start-together race.**
  - First pass:
    `core.fuzz` failed (`TS2307`) at 08:43:53.708 after 5 s,
    so it started at about 08:43:48.7.
    `logger/core` (combined `buildAndLint.types`) passed at 08:43:54.926 after 6.3 s,
    so it started at about 08:43:48.6.
  - Second pass:
    `core.fuzz` failed at 09:16:43.836 after 1.7 s.
    `core` passed at 09:16:44.093 after 2.0 s.
    Both started at about 09:16:42.1.
  - The second pass reuses the first pass's check list,
    so the same mis-ordering is repeated.
  - The two "declaration did not parse" lines at 08:40:58 may be related.
    That is a hypothesis,
    not proven.
  - This is the page's one example of a check that is red before and after.
    If it is a race,
    the proposed rule would record a falsely red check and hide real breaks in it.
- **Question 3 (lines 1091-1148) misdescribes its precedent.**
  - The push-check record keeps only the red set (`ci-push-checks-oxlint-record-state.ts`:
    `state=0` or `state=<count>:<folder>,...`).
    Unchanged packages that passed are "not looked at again" (`ci-push-checks-oxlint-package-selection.ts`,
    header).
  - Option 3A says it records "all package verdicts".
  - Option 3B's stated con ("records failures,
    not the passing verdicts needed") is refuted by that same precedent.
  - Option 3D contradicts the record's "results recorded earlier".
    Option 3C is manual,
    against the same wording.
- **Question 6 (1260-1299) is settled by the repository's precedent.**
  The toolchain plan (lines about "Oxlint package check",
  1075-1085) already re-runs recorded-red packages on every push.
  AGENTS.md rule `EPR` says to adopt the repository's own precedent unasked.
  - The page's body (238-244) says "re-run it when its inputs move",
    which is option 6B.
  - The page's recommendation is 6A.
  - The page contradicts itself here.

### 5. The measured example does not show what option C1 selects

- **Lines 705-709,
  728-731,
  1307:**
  the example says `package/git-policy/cli` is "selected as a changed `Cargo.lock`".
  - Commit `6c73d9a463f` also moved the Rust nightly from `nightly-2026-12-19` to `nightly-2026-12-20`,
    and `rust-toolchain.toml`.
  - Under C1's own rule (line 689),
    every Rust check is selected.
  - The measured second pass had 63 Rust-kind checks (packages that have a `lint:clippy` check) summing to 969.3 s,
    plus the tail of the pass.
  - The page presents a 2-check selection for that night.
- **C1 is never replayed on past nights.**
  From `git show` of the dependency and toolchain commits:
  - Changed `Cargo.lock` files per night:
    4,
    15,
    25,
    25,
    29,
    31,
    33,
    34,
    35 (12-06 to 12-20).
    Some nights moved none.
  - Changed importer blocks in `pnpm-lock.yaml` per night:
    1,
    1,
    1,
    4,
    9,
    16,
    25,
    32 and 230 of 242 (12-13).
  - The nightly row moved in 6 of the 18 toolchain commits since 2026-11-28.
  - Toolchain commits landed on 17 distinct days.
    Rows that moved were `uv`,
    `bun`,
    `node`,
    `dprint` and the nightly.
- **Line 1307's validity rule** ("valid while both root locks are unchanged") conflicts with C1's narrower selection.
  `chromapm.lock.json` changes on most nights,
  so on that rule almost every verdict is invalid.
  - The page never says which tool rows invalidate which checks,
    for example whether a `uv` or `dprint` row move affects any type check.
  - The reading code already exists:
    `daily-update-lock-moves.ts` has `pnpmImporterMoves`,
    `cargoLockMoves` and `toolchainLockMoves` (per tool row).
    The page never cites it.
  - Option 2A's con "new lock parsing" is overstated.
    What is new is the selection,
    the dependents graph and the tool-to-check mapping.
- **Lines 822-824 and 773 contradict lines 225-243.**
  - C7 says `zbus` 6.6.0 to 6.7.0 "would land with no check and no issue;
    that failure was seen only because the second pass ran".
  - The page itself says `git-policy/cli` `lint:clippy` failed before the update too (125.5 s),
    was a real break on main,
    and opened no issue.
  - The `zbus` move cannot be blamed.
  - C4's "becomes an issue after the daily unit has finished" is also wrong under the "already red" rule.

### 6. Option mechanisms and rankings that do not follow from the measurements

- **Option C5 (lines 777-791) is mis-ranked and its arithmetic is the wrong lever.**
  - The pass was bounded by the 2-worker Rust pool:
    969.3 s / 2 = 485 s against 503 s measured.
    The TypeScript pool needed about 692 s / 4 = 173 s.
  - The pools were sized for the old two-core cap.
    `daily-update-check-bounds.ts` says "the service's two cores and 8 GiB hold that",
    and `CARGO_BUILD_JOBS_PER_CHECK = 2`.
  - "1661.4 s / 26 threads = 64 s" is neither a floor nor a forecast.
    The floor is the longest check (90 to 108 s) and the pool size.
  - Memory (8G,
    with swap in use) is the binding constraint on raising the pools.
  - My Rust-kind classification is approximate (packages with a clippy check);
    it is arithmetic from the journal,
    not a rerun.
- **Option C4's mechanism (lines 755-757,
  774-775) is wrong for the stated purpose.**
  - `pi-plugins-refresh.path` uses `PathChanged=` on the reflog of `main`,
    so it fires on every move of `main` by any session,
    not on the update commit.
  - The 398 ms evidence is for that trigger.
  - The page never names a trigger that fires only after the daily unit:
    `OnSuccess=`,
    or a marker file written by the unit.
- **Live checkout hazard.**
  C1 and C4 would run checks in the live checkout while other sessions edit.
  The page only says another session's commit is "not the update's move" (lines 599-600).
- **Rankings use "each piece fits a minute" (ranking text,
  lines 826-843,
  947-965,
  1037-1041,
  1253-1258).**
  That is the "each single check" reading the owner declined,
  applied to units.
  - C7 ("stop checking") ranks above C3 (the present design).
  - The record's "gives up" list names only a full re-check of untouched packages.
  - C5 and C2 are ranked against each other,
    but they do different jobs (speed versus selection).
  - U5 ranks below U2 although the page's own numbers give 84 s for both dependency pieces.
- **Cache claim (lines 454-457,
  483-506).**
  The BUILD counts are right.
  The page's conclusion stands for most checks,
  but the generalisation does not.
  - 274 = 232 `lint.types` + 42 `lint.clippy`.
  - 140 of the 207 TypeScript checks actually run as `pants export-codegen //pkg:buildAndLint.types`,
    the combined task.
    The journal shows this.
    The page's experiment used `lint.types` only.
  - Five packages' combined chains carry no `workspace_invalidation_sources` anywhere in `_buildAndLint.types_step_0`,
    `_step_1` and `buildAndLint.types`:
    `kwin/key-helper`,
    `pi-plugin/vercel-token-pass`,
    `pi-plugin/qwen-token-plan-individual`,
    `agent-harness-shared/qwen-token-plan-individual-listing`,
    `dsh-plugin/qwen-token-plan-individual`.
  - Those chains are `cache_scope="session"`,
    with the BUILD comment "never cached or replayed".
    They always run.
  - Across all check-chain targets,
    11 `buildAndLint.types`,
    4 `lint.clippy` and 1 `lint.types` are session-scoped.
    The page says `cache_scope="success"` for "a check's target".
  - The page should say:
    140 checks run as the combined task,
    five chains have no list and are never cached,
    and the lock-move invalidation holds for every cacheable one.
  - Separately,
    the key hashes `created` and `modified` times of the matched files (Pants 2.34.0 source,
    `_path_metadata_to_bytes`).
    A `touch` or a rewrite with equal content invalidates every key.

### 7. Missing options, unmeasured and to be listed as candidates, not wins

- **No before pass at all.**
  Run only the after pass.
  For each check that fails,
  rerun it at the pre-update commit in a throwaway worktree under `.claude/worktrees/`.
  The cost is the red checks only (two on 12-20).
  No recorded state and no recorded-red rule would be needed.
  It has its own limit:
  `node_modules` and the installed toolchain are not at the old state.
- **Narrower cache keys.**
  Generate a per-package slice (importer block,
  own `Cargo.lock`,
  the tool rows it uses) as the invalidation source instead of both whole root locks.
  Pants' own cache could then select.
  This is bigger work than C1,
  but the page only considers `--changed-since`.
- **One Pants invocation for many targets.**
  The daily update starts 274 separate `pants --no-pantsd` runs.
  Typical second-pass TypeScript checks took 2.3 to 3.8 s each,
  mostly process start.
- **Shorten the long update steps themselves.**
  `cargo-shadow update` (47.6 s of the 84 s group) and `chromapm.update` (26.6 s) are never examined.
  Every option here reschedules work;
  none shortens a step.
  I did not check whether `cargo-shadow update` is serial.
- **Remote machines.**
  C6 and 5D measure only Beam (`doc/planning/any-work-of-this-repository-runs-on-beam.md`,
  lines 306-308).
  The owner's record also allows Google Cloud.
- **Wait for tonight's run.**
  The fixed cap was installed at 09:41:34 (decision record).
  Tonight's run is the first complete run under it and gives a clean uncapped measurement of both passes.
  The page does not say this,
  and does not offer "measure that first" as an option.

### 8. What the owner needs before saying yes, and cannot get from the page

- The one plain statement:
  the shortest path measured with no checks is about 157 s,
  and no combination reaches a minute.
- What a typical night selects:
  the git history above (4 to 35 Rust locks,
  1 to 230 importers,
  nightly in a third of nights).
- What the owner would see:
  when an issue arrives,
  what the daily unit's exit status means afterwards,
  and which breaks go unreported.
- The jargon in option text,
  which the owner cannot picture and which the page itself criticises in its first paragraph:
  - "importer blocks"
  - "ordered landing"
  - "frozen proofs"
  - "path unit"
  - "same-checkout baseline"
  - "hidden marker"
  - "template overhead"
  - "commit-diff selection"
- Question 2 is mostly decided by the page's own findings:
  2B maps no pnpm lock and costs 35.9 s,
  2C cannot map a root lock.
  Only a behavioural question remains:
  should a Rust nightly move select all Rust checks,
  and how far should dependents reach?
- Other process flaws:
  - Three lines are over 119 characters:
    148,
    169 and 234 (rule `MD1`).
  - Six figures use numerals for list lengths (`WR4`),
    for example "six questions".
  - The 2026-12-17 and 12-19 failure figures are not included in the budget.

## Checked and found correct

- **BUILD counts (lines 483-490).**
  270 package BUILD files.
  257 name both `../../../pnpm-lock.yaml` and `../../../chromapm.lock.json`,
  and the same 257 contain `workspace_invalidation_sources`.
  Four step-style `lint.types` targets carry the list in `_lint.types_step_0`.
- **Pants.**
  `pants.toml` has 2.34.0.
  The 2.34.0 venv's `adhoc_process_support.py` has the hash code at lines 758-803,
  including the environment variable `__PANTS_WORKSPACE_INVALIDATION_SOURCES_HASH`.
  No `_lockfile` targets exist.
- **Run of 2026-12-20,
  08:40:19 to 09:24:05.**
  274 checks in each pass.
  Before:
  271 passed,
  2 failed,
  1 timed out;
  208 / 49 / 17 by size;
  sum 6278.6 s.
  After:
  272 passed,
  2 failed;
  248 / 22 / 4;
  sum 1661.4 s.
  The slowest checks and the Consumed line match.
- **Step times (rounded up in the page).**
  Start-up 39.5 s.
  Pass before 1939.0 s.
  Repository group 33.3 s.
  Global group 26.9 s.
  Dependency group 84.7 s.
  Second pass about 503 s.
  `cargo-shadow update` 47.6 s.
- **12-18 group and second-pass figures** (81,
  225,
  221 s;
  2696 s;
  260 checks,
  sum 9062.4 s).
- **Commits.**
  `6c73d9a463f`,
  `3ca700c4dd4` (`zbus` 6.6.0 to 6.7.0),
  `21c2270dcb4` (09:31:04),
  `781f8752150` (09:34:21) match their times and content.
  `git-policy/cli` check times 125.5 s and 90.0 s,
  `lint:types` 5.2 s.
- **Code facts.**
  `RUST_CHECK_PARALLEL` 2,
  `TYPESCRIPT_CHECK_PARALLEL` 4;
  timeouts 30 min Rust,
  10 min TypeScript,
  90 min pass (`daily-update-check-bounds.ts`);
  `checkAfterUpdate` skips when nothing moved;
  the update never waits on the check verdict;
  the `task-tsrs` `.tsbuildinfo` deletion is in the core-exec README line 335;
  the timer and service settings are correct.
- **Cited files all exist** (every `doc/...` path and every `src/` file the page names).
  All 234 tracked `package.json` files parse today,
  as line 235 says.
- **The 12-19 and 08:40 `ERR_PNPM_UNUSED_PATCH` claim** is correct.
- **`.cache` file names** are `chromapm-daily-update-holds.json` and `chromapm-daily-update-pending-issues.json`,
  in `cache-folder-paths.ts`.

## Not checked

- Anything needing a Pants run:
  `pants list` 4.4 s / 4212 targets;
  `--changed-since` 35.9 s / 870 / 39 / 30;
  the 330 targets in four batches;
  the Pants cache control experiment on `pi-plugin/current-time-context`;
  the Pants help text.
- The timing and scale of the 79 ms script (not run);
  the 1095 dependency edges.
- Issue 7117 and issue 7118 text.
  (The 17,935 of 18,313 throttled periods match the comment in `daily-update-cpu-quota.ts`.)
- The 09:12:16 cap lift time.
- The 2026-12-17 fetch (64 s) and second-pass (58 min 50 s) figures.
  I confirmed only the 32 s start-up,
  the 25 min 46 s before pass and the 506 s groups.
- Whether `cargo-shadow update` is serial.
- Whether `chromapm.update` or other tool installs overwrite tools the dependency group uses (the claim behind U5).
- Whether any 5-second `pants` startup could be cut.
- The Rust/TypeScript split in my pool arithmetic is approximate (packages with a clippy check);
  the journal does not log kind.
