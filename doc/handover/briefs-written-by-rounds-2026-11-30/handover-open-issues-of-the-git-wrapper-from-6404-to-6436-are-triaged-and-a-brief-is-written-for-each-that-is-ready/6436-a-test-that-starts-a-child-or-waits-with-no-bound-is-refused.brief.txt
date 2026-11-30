<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-a-test-that-starts-a-child-or-waits-with-no-bound-is-refused
KIND: test
ISSUES: 6436
TITLE: A source guard refuses a test's child start or wait with no bound, names the bounded helper, and holds the sites it cannot yet refuse in a ledger
CPU: 800
MEMORY: 24G
QUOTE: doc/planning/cli-git-no-unbounded-waits.md :: nothing should ever wait forever or indefinitely
QUOTE: doc/planning/cli-git-no-unbounded-waits.md :: Binary controls that wait on children (`command_test_support.rs:190`, `index_reset_support.rs:58`, `fixture_executable.rs:50`, `umask_child_test_support.rs:30`) have no timeout of their own;
QUOTE: package/git-policy/cli/.config/nextest.toml :: so a hang ends the run with the test named instead of holding it
QUOTE: package/git-policy/cli/src/native/source_guard/test_children_owned_tests.rs :: The sites the tree still holds are one line each in `test_children_not_yet_owned.txt`, so this control fails on a new site and on a ledger line whose site is gone, and the list can only shrink.
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A guard counts once it is shown failing without its code: commit the control, take the guarded line out, run, restore (`AGENTS.md`'s GFP).
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A guard that states its scope as prefixes reads the tree through it (`release_sources_under`, `release_sources_holding`), so a file a split makes inside a scope is covered the day it lands (issue 6599).
REPORT: the measured count of unbounded starts before and after, the guard's scope, its excuses and its anchor, each control red and green, every ledger line with its reason, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
It guards its own source text with controls under `src/native/source_guard/`:
63 files there,
21 of which name a bound,
a deadline or a timeout,
and they fail when the crate's code or its tests take a shape the project refuses.
Two of them read tests:
`test_children_owned_tests.rs` refuses a test that starts a child no test owns,
with a ledger of 142 sites it has not moved yet,
and its own doc says how that ledger works:
"The sites the tree still holds are one line each in `test_children_not_yet_owned.txt`,
so this control fails on a new site and on a ledger line whose site is gone,
and the list can only shrink."
The guards that pin a kind of call in release code read the release sources,
which are the files no `cfg(test)` gates (`release_sources_in`,
`blocking_code_off_the_runtime_tests.rs:102`),
so a test's own start is outside their scope.

What the issue saw,
in its own words:

> A guard,
> in the family of the wrapper's other source guards (`package/git-policy/cli/src/native/source_guard`),
> that fails when a test of the Git wrapper starts a process with no bound on its wait.
> The project holds a test to "nothing waits for good" as it holds the program.
>
> `blocking_code_off_the_runtime_tests.rs` ... and `no_self_invocation_tests.rs` ... build their file lists from "the release source files",
> the files no `cfg(test)` gates.
> A search of the guard files in that folder for an unbounded or test start finds none.
>
> On 2026-11-15 a review of the branch that fixed the wrapper's controls under the Git the gate's container installs found two tests that ran `git --version` with no bound ... with a Git that never answers,
> each gave no verdict until the review's own deadline ended it.
> The branch bounded them ... through a bounded helper `real_git_within` ...
>
> A hung test file held a Pi run for six hours on 2026-11-14 to 2026-11-15;
> a test command that never returns cannot read a note sent to the run.

The owner's rule the guard would hold a test to is in the record of every wait:
"nothing should ever wait forever or indefinitely".
The bounded helper the issue names is on `main`:
`real_git_within` has 16 call sites in 11 files (`rg --count-matches 'real_git_within\(' package/git-policy/cli/src/native`),
for example `repo_read/git_metadata_tests.rs:80`.

The record that decides part of this guard already exists,
and the guard may not contradict it:
four binary test helpers are listed as having no timeout of their own,
"Binary controls that wait on children (`command_test_support.rs:190`,
`index_reset_support.rs:58`,
`fixture_executable.rs:50`,
`umask_child_test_support.rs:30`) have no timeout of their own;",
because the harness ends a test at five minutes,
and "a hang ends the run with the test named instead of holding it".
So some test waits are bounded by the harness by decision,
and the guard's scope,
its excuses or its ledger say which ones and why.

## Your task

One thing:
a guard over this crate's test sources that refuses a child start or a wait with no bound of its own,
names the bounded helper,
and passes on `main`.

1. Read,
   in your worktree:
  `src/native/source_guard/blocking_code_off_the_runtime_tests.rs` (its scan,
   `release_sources_in`,
   and what it covers),
  `src/native/source_guard/test_children_owned_tests.rs` with `test_children_owned_scan_tests.rs` and `test_children_not_yet_owned.txt`,
  `src/native/source_guard/no_self_invocation_tests.rs`,
  `src/native/source_guard/records_read_without_blocking_tests.rs`,
  the guide's sections "Show that a guard works",
   "A guard over part of the tree states its scope,
   its excuses and its anchor",
   "A control that reads another module's source follows that file" and "Walk the sources through the one walk,
   never a recursive read",
  and the record `doc/planning/cli-git-no-unbounded-waits.md`'s items 34 and 35 under "Test helpers",
   with `.config/nextest.toml`.
2. Measure the tree before you design anything,
   and put the numbers in your report:
  how many test files of this crate start a child (`Command::new`,
   `.spawn(`,
   `.output(`,
   `.status(`,
   `.wait(` in the test-only files the module tree reaches),
  how many of those name a bound (`real_git_within`,
   a bounded helper of `testing/`,
   a fixture's own watchdog),
  and how many are the four helpers item 35 leaves to the harness.
  The numbers decide whether the guard starts with a ledger;
   a guard that fails on a hundred sites on `main` cannot pass on `main`,
   and the issue asks for one that does.
3. Design the guard,
   and write in its top doc what a reader has to check,
   as the guide asks of a guard over part of a tree:
  - its scope:
    the test-only files (the classification `test_children_owned_tests.rs` uses) and,
    where a test drives a release file,
    that file too;
  - what it forbids:
    a `Command` start,
    a `spawn`,
    an `output`,
    a `status` or a `wait` with no bound,
    and where the bound is a value the guard can see (`Duration`,
    a constant) against where it is a helper's;
  - what it names as the fix:
    the bounded helper the tree already uses,
    by name,
    in the message (`real_git_within`,
    and any other the search finds);
  - its excuses and its ledger:
    a site whose bound is the harness's five minutes is excused with that reason,
    and a site not yet moved is a ledger line with its own reason,
    the way `test_children_not_yet_owned.txt` holds its own.
    An excuse covers one line,
    not a count,
    and an entry whose site is gone is a finding.
4. Build it in the shape the folder already uses:
   a scan in a `*_tests.rs` module,
   fixture controls on planted trees (`write_tree` of `source_scan_tests.rs`),
   and a ledger text file where the sites need one.
5. Controls,
   each red first:
  - a planted test file that starts a child with no bound:
    reported,
    and the message names the helper;
  - a planted test file that starts one through the bounded helper:
    not reported;
  - a planted test file that waits with a `Duration` bound the scan can see:
    not reported;
  - a ledger line whose site is gone:
    reported;
  - a new site not in the ledger:
    reported;
  - the guard over the real tree:
    passes,
    and every site it cannot refuse yet has its ledger line.
  The reds are in your report:
    "A guard counts once it is shown failing without its code:
    commit the control,
    take the guarded line out,
    run,
    restore (`AGENTS.md`'s GFP)."
6. Move one or two of the smallest sites onto the bounded helper and delete their ledger lines,
   so the list is shown to be able to shrink;
   the rest stay,
   each with its reason.
  A guard that states its scope as a classification or a prefix is the guide's own shape:
  "A guard that states its scope as prefixes reads the tree through it (`release_sources_under`,
   `release_sources_holding`),
   so a file a split makes inside a scope is covered the day it lands (issue 6599)."

## What the build has to meet

- The guard passes on `main`'s tree with its ledger,
  and fails on each planted shape its controls name.
- Its message says what to do:
  which line,
  which call,
  and the bounded helper by name;
  a reader who has never seen the guard can act on it.
- Its top doc states the scope,
  what a file would have to look like to be missed,
  the excuses and the anchor,
  and says where a bound it cannot see (a macro,
  a glob import,
  a call split over two lines) is not covered.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  the whole `source_guard` module through `mise run //package/git-policy/cli:native:test:host -- source_guard`,
  and the module of every control that reads a file you changed,
  naming every `test result` line.
  The guide's rule for a filtered run applies:
  the filter names the module path libtest prints,
  and the run counts only when its `test result` line names the tests you meant.
- A control that starts a child owns it and ends it on every path,
  as `test_children_owned_tests.rs` requires of every test in this crate,
  and a control that starts a service carries a runtime directory of the round's own and no session bus address.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- the counts:
  test files that start a child,
  starts with a bound,
  starts the harness bounds,
  and the searches that produced each number;
- the guard's scope,
  what it forbids,
  the helper it names,
  its excuses and its ledger,
  and what it does not cover;
- each control's red and then green,
  with both `test result` lines,
  and the plant that turned it red;
- the whole `source_guard` module's `test result` line;
- each ledger line you added,
  with its reason,
  and each you deleted with the site you moved;
- what you did not verify,
  and why.
