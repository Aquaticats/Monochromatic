# The four lifts of the wrapper's split, round 11 (task 987): the briefs, and what stood in their way

## What the coordinating session did with this report

Added at 2026-12-07T22:44:33-05:00,
when the report was copied from the round's scratch folder into the repository.
The round's own words follow unchanged,
except that paths outside the checkout are shortened,
its measurements are named by the files beside this page,
and its section on the machine at the time is left out.

- The four briefs are written and held.
  Each waits for the rounds before it,
  and the session starts the first only when the command that says whether the split is finished
  reads the rounds on the libraries' uses,
  on the folder lists and links and on the test-folders library as done.
- Its question,
  whether a lift registers its library for release,
  is decided by the session under the owner's "Make decisions yourself until after the split.",
  with the owner's veto open:
  its option B,
  one round after the last lift registers all four together.
  Registering publishes nothing.
  The first release that would put a new crate name on crates.io stays the owner's decision.
- Which libraries are lifted is the owner's own answer of 2026-11-07T11:05:21-05:00,
  as `doc/planning/cli-git-source-layout-target-tree.md`,
  section "Which libraries are lifted",
  says since its correction;
  where this report or a brief calls it the session's decision,
  that section holds.
- Where the move leaves a library's files before its lift,
  which the round could not judge,
  is decided in the same section and written as data by the round on the group of each target folder:
  a library's folders stand together under one folder named for the library,
  so the lift moves one folder.

## The round's report

Status:
unapproved and non-final.
This round read `main` and wrote four briefs;
it changed no file of the repository,
ran no build and no test,
started no guest and no rented machine,
and committed nothing.
The owner declares completion.

Read at the worktree's base,
commit `c6f34e4d0d` (`docs(*): the split's command is on main and reads 3 of 13 done; what its
libraries line counts, and what closes each part`),
which is `main` as the launcher made this worktree.
`main` moved
while this round read:
`origin/main` is `88da1eb2e2` as the round ended,
and its commit `e9fa0810fb` rewrote the section the briefs lean on most,
so every quoted sentence and every line beside it is taken from `origin/main`'s copy of its file,
kept in `origin-main-copies/` in this scratch folder,
and the plan page's newer wording is the one the briefs use:
the count of libraries is the owner's answer of 2026-11-07T11:05:21,
and the order of the lifts is the session's decision.

## What this round did

It read,
whole or in the sections each brief names:

- `doc/planning/cli-git-source-layout-target-tree.md`:
  "The crate split",
  "How standing alone will be shown",
  "What each passing library changes",
  "Which libraries are lifted",
  "Round 5's rest",
  "Move order",
  "How round 7 runs",
  "Cargo packaging facts that bear on the tree" and "Next".
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  its table of contents and the sections it names,
  and `package/git-policy/cli/mise.toml`.
- `package/git-policy/cli/Cargo.toml` and `.config/nextest.toml`;
  `package/cargo-shadow/cli` and `package/jsonc-edit/core-rust` as the sibling libraries;
  and `package/zfs/request-to-openzfs-kernel-device`,
  the crate whose folders carry `uses/` links.
- `file-enforcer.config.jsonc` with `doc/planning/cargo-toml-file-enforcer.md`,
  for the keys a manifest is given,
  and `rust-catalog.toml` for the versions they take.
- `monochromatic-lint.config.jsonc`,
  for the rules a new package's path gets and the scope of the wrapper's exemption.
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts` with its unit test,
  and `bin/native-test-containerfile.ts`.
- `package/git-policy/cli/bin/the-crate-split-rounds-left-*.ts`,
  for the round 11 predicate and its neighbours.
- `package/git-policy/cli/layout-placement/` (its `README.md`,
  `the-libraries-the-split-lifts.json` and the `decided/` rows) and `doc/planning/cli-git-source-layout-groups.json`.
- `package/crate-release/cli/` (`crates-io-dependency-check.ts`,
  `crates-io-version-label.ts`,
  `crate-registry.ts`,
  `release-steps.ts`,
  `releasable-crates.json`),
  `.github/workflows/crate-release.yml`,
  `.github/workflows/cargo-publish.yml`,
  `doc/planning/crates-io-footprint.md` and `doc/decision/rust-dependency-catalog.md`.
- The two ledgers under `src/native/source_guard/`,
  the guards that read them,
  and the document and surface guards.

It measured,
and kept every number in `the-four-lifts-of-split-round-11-the-procedure-and-what-stands-in-their-way-measured-2026-12-07-the-measurements.txt` and
`the-four-lifts-of-split-round-11-the-procedure-and-what-stands-in-their-way-measured-2026-12-07-the-libraries-counted-with-tokei.txt`:
the five lifted libraries' manifests are all absent;
the four libraries hold 25,
14,
46 and 20 modules,
and 22,
13,
32 and 11 sidecars;
`tokei` counts 2328,
1778,
7031 and 2938 code lines outside their sidecars,
and 3584,
2099,
9184 and 4621 inside them;
none of the four libraries' files is over the 300-line budget;
`tracing` is in the catalog and already in the program's lock;
all 17 crates of the release registry carry no `publish` key.

## The four briefs

- `git-policy-cli-the-job-budget-library-stands-as-its-own-crate-under-package-parallel-work-within-a-budget`
  One thing:
  `parallel-work-within-a-budget` leaves the program crate for
  `package/parallel-work-within-a-budget/core-rust` as `monochromatic-parallel-work-within-a-budget`,
  and the program builds,
  lints and passes its tests against it there.
  Sized `fix with a control`:
  the state is what every run of the split's command reads today and what every build of the program holds,
  and it costs the split's first goal,
  with the stand-alone proof and the guards as its controls.
  It waits for round 5 (the uses that keep the libraries from standing alone),
  round 6 (the re-exports outside index files),
  round 7's two hand moves and its mover,
  round 9 (the folder lists and links) and round 10 (the test-folders library).
- `git-policy-cli-the-version-bump-library-stands-as-its-own-crate-under-package-dependent-version-bump-check`
  One thing:
  `dependent-version-bump-check` leaves the program crate for `package/dependent-version-bump-check/core-rust`,
  and the program builds,
  lints and passes its tests against it there.
  Sized `fix with a control` by the same reading,
  with the same controls.
  It waits for the five waits of the first brief and for that brief's own round,
  since each lift is shown to stand alone before the next one starts.
- `git-policy-cli-the-program-watch-library-stands-as-its-own-crate-under-package-starting-and-watching-programs`
  One thing:
  `starting-and-watching-programs` leaves the program crate for `package/starting-and-watching-programs/core-rust`,
  and the program builds,
  lints and passes its tests against it there.
  Sized `fix with a control` by the same reading.
  It waits for the five waits of the first brief,
  for both earlier lifts,
  and for round 5's plain-terms change and its tracing rule,
  which are what make its 46 modules need nothing above them.
- `git-policy-cli-the-copied-folder-repair-library-stands-under-package-fix-packages-after-copying-a-folder` One thing:
  `fix-packages-after-copying-a-folder` leaves the program crate for
  `package/fix-packages-after-copying-a-folder/core-rust`,
  and the program builds,
  lints and passes its tests against it there.
  Sized `fix with a control` by the same reading.
  It waits for the five waits of the first brief and for all three earlier lifts,
  because its own manifest names `monochromatic-parallel-work-within-a-budget` and
  `monochromatic-starting-and-watching-programs` by path.

Each body is the same procedure,
written once because it is the same work:
create the package with the keys a releasable crate of this repository holds,
move the library's files and sidecars into it,
put the program's path dependency and lock in the same commit,
prune the lists and ledgers and documents the move empties,
and show the library standing alone in a throwaway copy.
What differs per library is the module count,
the folders,
what it depends on,
the tests that stay behind because they need a Git repository,
and the job line its README opens with.

## Work that got no brief

- The test-folders library,
  round 10.
  The task's note gives it to task 986 and a brief-writing round is running for it now (unit
  `pi-survey-briefs-for-lift-the-git-free-half-of-the-wrapper-s-test-folders-as-a-library-split-round-10-of-2026-12-07-night`).
  Every one of these four briefs waits for it.
- Rounds 5,
  6,
  7,
  9 and 12 of the plan's "Next".
  Each is another round's task,
  three have branches running now,
  and every one of them is in these briefs' `waits_for` rather than in a brief of this round.
- The plan's step 0,
  which `main` already meets,
  so no round is briefed for it:
  the wrapper's last plain-number
  release is 0.6.0 and every version after it is an alpha (`gh issue view 6261 --comments`,
  the comment of 2026-11-10),
  which is the state a path dependency on an unpublished crate needs.
- The release registry.
  Nothing is lost today,
  so it is a decision nobody has recorded rather than a brief:
  no library needs a release before the wrapper's next release,
  and every release is an alpha,
  which the label rule keeps off crates.io (`doc/planning/crates-io-footprint.md:53`).
  The question is below with its options.
- One stated sentence,
  for the record and no round:
  a lifted library publishes names with no surface list of its own,
  because the wrapper's list holds only the wrapper's items (the guide,
  line 1198).
  Nobody has met the state and nothing is lost.
  The sentence belongs in the plan page's section "Which libraries are lifted",
  beside the bullet
  that says what a lifted library's log lines do.
- One stated sentence,
  for the record:
  round 12's ledger covers the wrapper crate's test sources only,
  so a lifted library's test waits are covered by no ledger and no guard.
  Nobody has met it and nothing is lost;
  the sentence belongs in that ledger's own header,
  beside the line that says a stale line fails.
- One stated sentence,
  for the record:
  a lifted package's `clippy` reads the repository root `clippy.toml`,
  because no nearer file exists in the new folder,
  and that file holds the general bans but not the wrapper's two
  (`std::env::current_exe` and `std::env::args`),
  which describe a program.
  It belongs in the package's
  "A split keeps each item's reach and its platform gate" section the first time a lift meets it.

### The decision owed: does a lift register its library for release

No record puts a new crate in `package/crate-release/cli/releasable-crates.json`,
and the release tool refuses a crate the registry does not hold (`package/crate-release/cli/bin/dispatch-release.ts`,
which asks `findCrate(registry, name)` before anything else).
A library that is never registered can never be released,
and the wrapper's first `-rc.N` or plain-number release would then be refused by `assertDependenciesReachCratesIo`
(`package/crate-release/cli/src/crates-io-dependency-check.ts:143` to `:262`),
which names the dependency and its pins.
The registry drives one `detect` output and one publish job per crate in `.github/workflows/cargo-publish.yml`,
and `package/crate-release/cli/src/crates-io-label-gate-workflow.unit.test.ts` fails unless the workflow covers the
registry exactly,
so registering a crate is a manifest entry,
a workflow output,
a job,
a dispatch choice and the crate's pins.
Options:

- **B,
  one round after the last lift (recommended).**
  One round registers all four together,
  adds the four workflow jobs and their pinned test,
  and takes the pin cascade in one place.
  Pros:
  the workflow is edited once,
  by one agent,
  with one test to satisfy;
  the four entries and their pins cannot drift apart.
  Cons:
  no library can be released until
  that round runs,
  and the wrapper's first release candidate waits for it.
  It ranks first because nothing needs a library release before then,
  so one edit is cheaper than four and the risk sits in one place.
- **A,
  each lift registers its own library.**
  Pros:
  a library is releasable the day it lands,
  and its author knows its pins.
  Cons:
  four rounds edit `cargo-publish.yml` and its pinned test,
  four merge conflicts with each other,
  and a refactor round carries a release change the owner never saw.
  It ranks second because it buys nothing before an `-rc.N` release exists.
- **C,
  register none.**
  Pros:
  nothing to do;
  every lift stays a move of code.
  Cons:
  the four libraries can never be released,
  and the wrapper's first `-rc.N` or plain-number release is refused naming each of them,
  since the check cannot see a crate the registry does not hold and crates.io refuses the publish after it.
  It ranks last because it leaves a release the owner's own rule allows impossible to make.

## Every recorded decision quoted in the briefs, with path and lines

- `doc/planning/cli-git-source-layout-target-tree.md:7342`:
  "Round 10 lifts the test-folders library,
  and round 11 lifts the four in this order:
  `parallel-work-within-a-budget` and `dependent-version-bump-check`,
  which use no crate of ours,
  then `starting-and-watching-programs`,
  then `fix-packages-after-copying-a-folder`."
- `doc/planning/cli-git-source-layout-target-tree.md:7283`:
  "Which libraries are lifted is the owner's answer,
  not a decision of the session."
- `doc/planning/cli-git-source-layout-target-tree.md:7331`:
  "A lifted library writes its log lines through `tracing`,
  and the program installs the output."
- `doc/planning/cli-git-source-layout-target-tree.md:7308`:
  "On 2026-11-15 the owner answered that the test helpers become "A separate library (Recommended)",
  that the libraries live under "package/<job>/core-rust (Recommended)",
  and "Keep the names,
  exempt them (Recommended)"."
- `doc/planning/cli-git-source-layout-target-tree.md:7006`:
  "Lift the libraries,
  one per commit,
  in the order of the dependency graph:
  new `Cargo.toml` with `path` dependencies pinned `=<version>`,
  a README whose first paragraph is the job line,
  a `mise.toml` like a sibling,
  the sidecars with it,
  the `pub(crate)` items that another package names widened."
- `doc/planning/cli-git-source-layout-target-tree.md:7014`:
  "After each lift,
  show that the library stands alone
  (section "The crate split",
  "How standing alone will be shown") and tell the owner before the next lift."
- `doc/planning/cli-git-source-layout-target-tree.md:7018`:
  "The shared build folder is set only after all are shown."
- `doc/planning/cli-git-source-layout-target-tree.md:7019`:
  "Every generated index file declares its folders and files `pub mod` where another crate names them."
- `doc/planning/cli-git-source-layout-target-tree.md:1838`:
  "each of the nine is lifted bottom first and shown,
  one at a time:"
- `doc/planning/cli-git-source-layout-target-tree.md:1841`:
  "It has its own `Cargo.toml` that lists only the nine
  libraries of the What each passing library changes section as `path` dependencies with an exact `=` pin,
  and,
  for every package except `disposable-test-folders` itself,
  that library as a dev-dependency."
- `doc/planning/cli-git-source-layout-target-tree.md:1846`:
  "Its README opens with the job line its subsection gives;
  a search of its README,
  public names and `Cargo.toml` for the Git words (`git`,
  `lfs`,
  `push`,
  `commit`,
  `worktree`,
  `cli-git`,
  `wrapper`,
  `policy`) finds none,
  and the public items listed from the build (`cargo doc --no-deps`) are read,
  not only searched."
- `doc/planning/cli-git-source-layout-target-tree.md:1860`:
  "Its own tests pass from its own folder with `CARGO_TARGET_DIR` unset,
  through its `mise.toml` tasks,
  in a throwaway copy that holds only that package and its listed dependencies.
  The test output is read for the expected suite and test names (`TRV`)."
- `doc/planning/cli-git-source-layout-target-tree.md:1864`:
  "`cargo tree --depth 1` lists exactly the dependencies of its `Cargo.toml`,
  and the full tree is read for anything else that comes in."
- `doc/planning/cli-git-source-layout-target-tree.md:1866`:
  "The owner is told the result for each before the next one is lifted."
- `doc/planning/cli-git-source-layout-target-tree.md:1276`:
  "This test is the coordinator's reading of them,
  a suggestion the owner can revise:
  the owner has not approved it."
- `doc/planning/cli-git-source-layout-target-tree.md:626`:
  "with no use of a program file by a library file and no loop,"
- `doc/decision/rust-dependency-catalog.md:15`:
  "Every Rust crate is its own Cargo workspace root"
- `doc/planning/crates-io-footprint.md:54`:
  "crates.io refuses a crate that uses a crate it does not hold,
  so a crate can become rc only once everything it uses is rc or stable;
  the release tool refuses such a release and names the dependency"
- `doc/planning/crates-io-footprint.md:53`:
  "Day-to-day releases carry `-alpha.N` from now on."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1151`:
  "A split moves code,
  and two facts of every item it moves belong to the split's own diff."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1155`:
  "an item a sibling calls inside the crate takes `pub(crate)`,
  `pub(super)` or `pub(in path)`,
  never bare `pub`."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1198`:
  "`source_guard/nothing_becomes_nameable_from_outside_tests.rs` holds the library target's published surface to
  `source_guard/items_nameable_from_outside_release.txt`:
  a name another crate can reach without a line fails,
  a line
  whose name is no longer reachable fails,
  and a `pub use` that publishes a name the `pub mod` chain does not already reach fails without its line."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:1660`:
  "A round that changes Rust under `src/native/` also runs the whole `source_guard` module before it reports"
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:2965`:
  "The project's owner set a budget on 2026-12-02:
  the package's Rust code stays at about 500,000 lines at most,
  counted as `tokei` counts code,
  and test files are exempt."
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md:3003`:
  "A change's report says how many lines of code it adds and removes outside test files,
  names each state whose code it cut,
  and says what it refactored."
- `package/git-policy/cli/layout-placement/README.md:70`:
  "The tool that moves the files reads the planning data,
  the rules and these rows,
  and refuses a file that none of them places."
- `package/git-policy/cli/src/native/source_guard/every_test_wait_is_bounded_tests.rs:937`:
  "A ledger line whose site is gone fails,"
- `package/git-policy/cli/src/native/source_guard/test_children_owned_ledger_tests.rs:14`:
  "and a ledger line whose site the file no longer holds fails too,"
- `AGENTS.md`,
  rule `LYD`:
  "Show who depends on whom in the tree:
  every source folder inside a crate holds a `uses/` folder of links to the folders its code uses."
- `AGENTS.md`,
  rule `LYC`:
  "A crate lists the crates it uses in its `Cargo.toml` dependencies,
  never in a `uses/` folder;
  cargo refuses loops between crates."
- `package/git-policy/cli/layout-placement/README.md:53`:
  "A sidecar,
  a file whose name ends in `_tests.rs`,
  has no row:
  it follows its subject."
- `AGENTS.md`,
  rule `AP1`:
  "New packages go under `package/<category>/<name>`."
- `AGENTS.md`,
  rule `AP2`:
  "New packages get a `mise.toml` with tasks mirroring sibling packages."
- `AGENTS.md`,
  rule `MKY`:
  "Name every file and folder so someone who knows only `git commit` and `git push` understands it alone;
  long names are fine;
  jargon nothing can replace is explained in that file's top doc."
- `doc/planning/cli-git-source-layout-target-tree.md:1698`:
  "Runs independent jobs side by side on as many threads as the computer can spare."
- `doc/planning/cli-git-source-layout-target-tree.md:1700`:
  "Nothing leaves or joins,
  nothing changes in its API,
  no use of any other crate.
  Its sidecars use helper children from the test-folders crate."
- `doc/planning/cli-git-source-layout-target-tree.md:7270`:
  "`parallel-work-within-a-budget` stands at the bottom and uses no crate."
- `doc/planning/cli-git-source-layout-target-tree.md:1777`:
  "Plans a version bump for every package that depends on a package whose version was raised."
- `doc/planning/cli-git-source-layout-target-tree.md:1783`:
  "They go to the program folder `checking_version_bumps_in_a_commit`."
- `doc/planning/cli-git-source-layout-target-tree.md:1785`:
  "`PolicyIncomplete` of `dependent_version_content` is renamed."
- `doc/planning/cli-git-source-layout-target-tree.md:1787`:
  "the enum is now `WhatMakesAPolicyCheckIncomplete`"
- `doc/planning/cli-git-source-layout-target-tree.md:1721`:
  "Depends on:
  nothing."
- `doc/planning/cli-git-source-layout-target-tree.md:1637`:
  "Starts another program with its output kept in files,
  passes signals to it,
  tells which programs are running and since when and which hold a file open,
  and ends a program
  that shows no sign of work."
- `doc/planning/cli-git-source-layout-target-tree.md:1658`:
  "`Patience` into the progress file,
  `positive_seconds` into the notice clock,
  `STOP_GRACE` into the watch clock file."
- `doc/planning/cli-git-source-layout-target-tree.md:1666`:
  "the watcher takes plain terms (quiet window,
  notice grace,
  and the name of the variable that changes the window) instead of a Git step class"
- `doc/planning/cli-git-source-layout-target-tree.md:1687`:
  "three sidecar references need a Git repository
  (`REAL_GIT`,
  `repository`,
  `isolated_overlay`);
  those tests move to the program."
- `doc/planning/cli-git-source-layout-target-tree.md:1742`:
  "Repairs the installed packages of a copied folder (linked `node_modules`,
  Cargo build state,
  toolchain launchers) so they work at the new location."
- `doc/planning/cli-git-source-layout-target-tree.md:1749`:
  "`package_repair_cargo_workspaces` runs `git ls-files -z -- *Cargo.toml`"
- `doc/planning/cli-git-source-layout-target-tree.md:1751`:
  "The request carries the list of manifest directories instead,
  and the program builds that list with Git before it calls."
- `doc/planning/cli-git-source-layout-target-tree.md:1756`:
  "The repair reports its step durations in its report,
  and the program records them in `add_timing`"
- `doc/planning/cli-git-source-layout-target-tree.md:1758`:
  "`REPAIR_TOOL_CEILING` moves into `package_repair_request` with its measurement."
- `doc/planning/cli-git-source-layout-target-tree.md:1766`:
  "one sidecar builds a Git context (`git_context`) and moves to the program."
- `doc/planning/cli-git-source-layout-target-tree.md:7401`:
  "`shell_quote` is placed in `fix-packages-after-copying-a-folder`,
  the lowest crate that uses it"

Beyond those sentences the briefs quote,
inside their per-library parts,
the plan's own paragraphs about each
library (all listed above) and the two decisions of 2026-12-07T21:53:33-05:00 ("Round 5's rest:
what the split's command counts,
and what closes each part") that place `shell_quote` in the repair library.

## Where a decision is older than the code it speaks of

- The plan's sentence that the split crates are `publish = false` ("The owner's words and the rules that bind this",
  the paragraph beginning "Since 2026-11-05") is superseded in the same section by the owner's release answer of
  2026-11-07.
  No crate of the release registry carries a `publish` key today,
  so no lift writes one.
- The plan's step 7 spells a library's files as `src/<crate>/<folder>/<file>.rs` (line 6987 to 6997),
  and round 7's own reader requires that shape (`bin/the-crate-split-rounds-left-round-seven.ts`,
  `crateOfPath`,
  lines 50 to 65).
  Round 7's
  later decision of 2026-12-07T19:51:43-05:00 says a tool moves each folder into the target folder the plan names,
  and its example is a program folder,
  so whether a library's files land under `src/<crate>/` or under `src/native/` is settled only by the mover,
  which is unmerged.
  The briefs therefore tell each round to read where the files actually stand.
- The plan's dependency lists for `fix-packages-after-copying-a-folder` and for `starting-and-watching-programs` name
  `safe-file-saving` and `text-time-and-log-line-formats`,
  which the decision of 2026-12-07 folds into the program.
  The briefs read the newer section and tell the round what it leaves.
- The plan's step 10 asks for "a `mise.toml` like a sibling" while nothing registers a new crate for release,
  so a sibling's `release` task cannot work in a lift.
  The briefs leave the pair out with a comment and name the gap.

## What I could not judge by reading

- Where round 7 leaves a library's files.
  The predicate and the mover's decision disagree (above),
  and the mover is unmerged;
  what would settle it is one folder moved by the tool and read back.
- Whether a lift leaves a sidecar that still needs a program-only test helper.
  I searched every sidecar of the four libraries for the Git repository helpers and named what I found,
  but the helpers round 10 lifts are the answer to the rest,
  and round 10's brief is another round's.
  Each brief tells its round to name any it meets.
- What `cargo package` does with a path dependency at an alpha version.
  I read the release tool's own refusal,
  which runs first and needs no answer from cargo,
  and I did not run cargo.
- The size the four packages have after the lift.
  The numbers above are `tokei` over the files the placement data places in each library today,
  not a measurement of the packages after they exist.

## Seen on the way

- `bin/the-crate-split-rounds-left-round-thirteen.ts`,
  `dependencyOn` (lines 53 to 80),
  reads any exact pin of a library in the program's manifest as the program depending on it,
  so round 13 cannot read done once the program uses its libraries by path;
  the plan's step 11 sentence it implements is about losing the dependencies the libraries took.
- `bin/the-crate-split-rounds-left-round-seven.ts`,
  `crateOfPath` (lines 50 to 65),
  needs a library's files under `src/<crate>/`,
  while the mover's decision of 2026-12-07 puts every file in a target folder under the crate's source tree,
  so round 7 may never read done for a library's files.

## How to check what this round wrote

```sh
# run from the scratch folder's keep/
python3 -I -c "import json,sys; d=json.load(open(sys.argv[1])); print(len(d), [b['name'] for b in d])" briefs.json
python3 -I the-quotation-check.py ../origin-main-copies briefs.json
```

The first prints `4` and the four names.
The second prints `53 quotes checked, 0 failed`:
it holds every quoted sentence in the briefs to the file and line named beside it,
with every run of whitespace collapsed to one space.
The copies folder is outside `keep/` because it is a read of git rather than a record;
regenerate it with the same
`git show origin/main:<path> > ../origin-main-copies/<path>` for each path the writer's two tables name:
`doc/planning/cli-git-source-layout-target-tree.md`,
`doc/planning/crates-io-footprint.md`,
`doc/decision/rust-dependency-catalog.md`,
`AGENTS.md`,
the package's guide,
`layout-placement/README.md` and the two `source_guard` files beside the ledgers.
It reads `origin-main-copies/`,
which this round filled with `git show origin/main:<path>` for every file it quotes,
so the check is against the tree the briefs will meet,
not the worktree's older base.
