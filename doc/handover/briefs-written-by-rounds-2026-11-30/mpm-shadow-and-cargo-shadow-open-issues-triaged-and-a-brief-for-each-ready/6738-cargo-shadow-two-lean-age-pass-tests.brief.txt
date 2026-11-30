```text
NAME: cargo-shadow-the-two-lean-age-pass-tests-run-green-or-say-they-did-not-run-here
KIND: test
ISSUES: 6738
TITLE: A whole-suite run of cargo-shadow on this machine is green, with the two lean age-pass tests either green or saying they did not run, and the crate's docs naming which
 CPU: 400
MEMORY: 24G
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
QUOTE: AGENTS.md :: Tests cover every implementation branch (sync/async, string/object, direct/delegated), not just the happy path; passing tests show completeness only after comparing test names against branches.
QUOTE: package/cargo-shadow/cli/src/lean_age_record.rs :: a mount with `noatime` among its options records no access time whatever the pool's properties say.
QUOTE: package/cargo-shadow/cli/src/lean_age_record.rs :: nothing is removed by age, because the mount {} of {} records no access time (`noatime`)
QUOTE: package/cargo-shadow/cli/src/lean_age_pass_tests.rs :: this fixture's mount records reads
QUOTE: package/cargo-shadow/cli/src/cgroup_test_support.rs :: The prefix of the line a test that cannot run prints,
QUOTE: package/cargo-shadow/cli/mise.toml :: The line a test that cannot run prints: its panic opens with this, names the test between the brackets, and says why it did not
QUOTE: package/cargo-shadow/cli/src/test_scratch.rs :: A test that returns green without running its schedule is evidence of nothing (sixth pass);
QUOTE: package/cargo-shadow/cli/doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md :: The home dataset above it still reads `rw,noatime,...`, so a file outside `~/.cargo/build` records no read at all.
QUOTE: package/cargo-shadow/cli/doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md :: The two facts about this machine's dataset
QUOTE: package/cargo-shadow/cli/README.md :: Keeping the build folders lean
QUOTE: package/cargo-shadow/cli/README.md :: Removal by age: a unit goes once nothing read it for the bar
QUOTE: package/cargo-shadow/cli/src/lean_age_pass_tests.rs :: nothing is removed by age yet
REPORT: which of the two shapes you built and why; the two tests' red output and their green or their not-run line; the whole-suite run's totals line and whether the two ran or were left out; each doc sentence you changed; whether you could run the two tests on a mount that records reads, and how; what you did not verify, and why
```
BODY:
## What this is

`package/cargo-shadow/cli` builds `cargo-shadow`,
a shadow for `cargo`:
started as `cargo` it keeps every `Cargo.lock` satisfying its manifests under the repository's trust policy,
and started under another name it is the repository's Rust catalog CLI.
One of its parts,
`lean`,
keeps the shared build folder (`~/.cargo/build`) lean,
and one rule there removes a build unit whole once nothing read it for a day.
That rule rests on the file system recording a read.
Read `package/cargo-shadow/cli/README.md`,
the section "Keeping the build folders lean" and its subsection "Removal by age:
a unit goes once nothing read it for the bar",
and `package/cargo-shadow/cli/doc/a-cleanup-removes-a-unit-whole-when-nothing-read-it-for-a-day.md` whole.

GitHub issue 6738 is open.
Two tests of the lean age pass call for a mount that records access time,
and the whole suite runs on a mount that records none,
so they fail with "nothing is removed by age,
because the mount /home ... records no access time (`noatime`)",
which is the message quoted above from `.../src/lean_age_record.rs`.
Where,
on `main`:
`package/cargo-shadow/cli/src/lean_age_pass_tests.rs:110`
(`the_pass_says_the_bar_has_not_passed_yet_and_names_the_time_left`)
and `:153` (`a_bar_that_has_passed_leaves_the_pass_judging_every_unit_by_its_two_times`).

What was seen,
and what this round measured again:

- The issue's reading,
  on 2026-11-30:
  `findmnt --target "$HOME/temp" --output TARGET,FSTYPE,OPTIONS --noheadings` answered `/home zfs rw,noatime,xattr,posixacl,casesensitive`,
  so the whole home is `noatime`.
- This round,
  in its own worktree,
  on 2026-11-30:
  the same command answered `/home zfs rw,noatime,xattr,posixacl,casesensitive`.
- The round that merged the feature reported its suite as `1130 tests run: 1130 passed, 26 skipped`,
  and the round that merged it reported these two failing in a whole-suite run on this machine,
  both with that message,
  while the same test alone passed.

Why the two fail,
from the code,
without a run:

- `.../src/test_scratch.rs:107` (`scratch`) makes a fixture with `tempfile::tempdir_in(scratch_root())`,
  and `scratch_root()` at `:91` is the package's own `target/test-scratch` inside the worktree,
  which is on the home dataset,
  which records no read.
- `.../src/lean_age_pass_tests.rs:123` asks `crate::lean_age_record::recording_of(&build)`,
  which reads `/proc/self/mountinfo` (`.../src/lean_age_record.rs:174`),
  and `:124` asserts the record is `ReadRecording::Recorded`,
  with the message quoted above.
  On this machine it is `NotRecorded`,
  by the first sentence quoted above.
- The second test reads the pass's summary line instead.
  Under `noatime` the pass prints the line quoted above,
  where `:144` asserts "nothing is removed by age yet",
  quoted above.

The crate already has a way for a test to say it cannot run on this host,
and the `test` task already accounts for it:
the prefix quoted above from `.../src/cgroup_test_support.rs:64`,
the task's own comment quoted above from `mise.toml`,
and the older `skip_or_fail` at `.../src/test_scratch.rs:130` with the sentence quoted above.
The crate's own doc already records both facts about this machine's mounts,
in the sentence quoted above,
under "The two facts about this machine's dataset".

What the issue leaves open is the shape,
and this brief leaves that to you:
the two tests skip on a mount that records no access time with a line saying so,
or they build the atime-recording mount they need.
Both are its own words for done.

## Your task

One thing:
a whole-suite run of this crate on this machine is green,
with the two tests either green
or saying they did not run,
and the crate's docs naming which.

1. Reproduce it first,
   and quote what you saw.
   From `package/cargo-shadow/cli`:
   `mise exec -- cargo nextest run --release -E 'test(=the_pass_says_the_bar_has_not_passed_yet_and_names_the_time_left) | test(=a_bar_that_has_passed_leaves_the_pass_judging_every_unit_by_its_two_times)'`.
   That run is the red both shapes rest on.
2. Choose the shape,
   and rank the two by what each gives a whole-suite run on a host like this one.
   The first is that the two tests say they did not run,
   in the crate's existing form,
   naming why and the command that runs them where the mount records reads.
   The second is that the tests make the fixture on a mount that records reads.
   A suggestion of mine is the first,
   and it is not the project's:
   it is the crate's existing mechanism for exactly this state,
   and a mount made by a test is a privilege the gate's container may not have.
   Design the second until its disqualifying problem shows before you pick,
   and say in your report what showed it.
3. A test that does not run must not read as a pass,
   which is the rule quoted second above,
   so its line says why it did not run and where it does.
   Keep the skip to this one reason:
   no other test in the crate may start skipping because of this change,
   and every other assertion of the two tests stays as it is,
   because they are what holds the rule on a host that records reads.
4. Name the skip or the fixture where a reader meets it:
   in the crate's doc section that already records this machine's mounts,
   and in the README's "Removal by age" subsection if it says which hosts a check runs on.
   Quote the sentence you add.
5. If a mount that records reads can be had on this machine without privilege (a private mount namespace,
   the build folder's own dataset),
   run the two tests there once and quote it,
   so the crate's rule is shown green somewhere,
   not only skipped here.
   If it cannot,
   say what you tried.
6. Show the whole suite once,
   at the end:
   `mise run //package/cargo-shadow/cli:test`,
   and read its totals.
   On a host that cannot give the tests a delegated control group that task runs the suite
   twice and leaves those tests out by name;
   either way,
   say whether the two tests ran or were left out,
   and quote the line that says so.

## What the build has to meet

- The red first,
  quoted,
  from the run in step 1.
  The rule quoted at the top is the one this asks for.
- After the change,
  on this machine:
  the two tests either pass,
  or print the crate's not-run line with the reason and the command that runs them elsewhere,
  and the `test` task counts them as skipped rather than passed.
- The suite's own accounting stays honest:
  no total counts a test that did not run as passed,
  and nothing else is left out.
- Once,
  after your last change,
  from your worktree's root:
  `mise run //package/cargo-shadow/cli:lint:clippy`,
  and then `mise run //package/cargo-shadow/cli:test` once.
- The crate's code and tests are written as `.agents/skills/dum-dum-non-ts/SKILL.md` says;
  read it whole before your first change.

## What the report must say

Which shape you built,
and what disqualified the other.
The two tests' red output,
quoted,
and then their green or their not-run line,
quoted.
The whole-suite run's totals line,
and whether the two ran or were left out.
Each doc sentence you added or changed,
with the file and line.
Whether the two could be run on a mount that records reads,
how,
and what it printed,
or what you tried and what refused it.
What you did not verify,
and why.
