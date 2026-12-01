# Every age the lean pass weighs survives a stepped clock and an unreadable clock record

Unapproved and non-final.
The owner declares completion.
Recorded 2026-12-01T07:24:50-05:00.
This is one round's work on `package/cargo-shadow/cli`.
It is on branch `fix/cargo-shadow-cli-every-age-the-lean-pass-weighs-survives-a-stepped-clock-and-a-clock-record-it-cannot-read`.
The branch was made from `main` at `aef91246e6`.
The work rests on `main` at `11cdf582ad`.
The merges of `main` are `1b9bfcb035` and `c3498b38d0` and `932b00e62a` and `1f6fee971b` and `78c80eaa8f`.
The last of them moved no file of this package,
so the suite run named below is the run of this tree's crate sources.
The finding it answers is the second-pass read of `0.1.5-alpha.29`
(`package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md`).
The three findings are its High 1 and High 3 and High 4.
Its High 2 was answered by another round while this one ran.
That read is a second pass of the same vendor and never an independent review.
It ran nothing.
Where it says "reasoned" it means it.
Everything below was reproduced or run on this machine.

## The commits of this round

`8b1c6581a8` wrote the controls and committed them before any mend.
That is why the red they show is red on `main`.
`a9f6d503a1` is the mend.
`5f8c99d7f4` makes two closures of the put-back control return explicitly.
The crate's lint denies a closure that does not.
`76347c90e9` gives a mechanism its own word in one place and names the record once in the clock line.
`6636318133` is the README and the clock document.
`b5f8551abb` is this record.
`511245823a` answers a passage another round merged into the README while this one ran.
`bd364d6cb8` counts all four states of that read as answered and names which round answers each.
`2fc14e7309` and `8835ce9e97` and `34790fadb3` keep this record's numbers true as the suite ran again.
The last commit of the round widens the clock scan to `SystemTime::now`,
which is what an advisor's review of the mend named as the one reader the first version missed.
Five merges of `main` ran and the last of them moved no file of this package.
The third brings another round's H-2 answer into the crate and moved no line this round wrote.
The fourth and the fifth touch no file of it either.

## The three reproductions, red on `main`

Each control was written first and run against the sources of `main`.
The sources were `aef91246e6` with nothing of this round in them but the tests.
The log is `keep/red-controls-on-the-lean-pass-on-main.log`.
It names four red tests and quotes each message.

High 1 is the dated nightlies' grace weighed against the raw wall clock.
The control is `a_wall_clock_set_forward_keeps_a_nightly_only_the_step_pushed_out_of_its_grace`.
The fixture installs one nightly and ages it ten days.
It records a wall clock moved eight days forward while the boot clock moved a minute.
The nightly is ten days old by the machine's clock and two days old by the clock it was written on.
Its grace is seven days.
The first arm has no record at all and prints `would retire 1`.
That arm is the control of the second and it passed on `main`.
The second arm failed on `main` with this line from the run.
`toolchains: 1 dated nightlies judged; would retire 1 (0.00 GiB)`.
Its own log says the pass weighed every age against the clock its files were written on.
The retirement did not.
The assertion it broke is `a nightly only the step pushed out of its grace is kept`.

High 3 is a clock put back by less than the step it counted.
The control is `a_wall_clock_put_back_by_less_than_the_step_still_hides_the_rest_of_it`.
It states a record of a three-day step and a wall clock put back one hour.
It failed on `main` with `left: 0` against `right: 255600`.
That is the whole step forgotten where one hour of it was given back.

High 4 is a clock record taken for a first pass.
The control is `a_clock_record_that_cannot_be_read_keeps_every_tree_and_says_so`.
The fixture ages a keyed tree eight days against a seven-day bar.
Its first arm has no record and removes the tree.
That arm passed on `main` and shows the fixture removes at all.
Its second arm puts a folder at `lean-clock` and failed on `main` with this line from the run.
`idle trees: 1 of 1 trees judged; removed 1 (0.00 GiB by disk blocks)`.
The third arm writes a record cut short and removes the tree too.
The assertion it broke is `the trees pass says it judged nothing rather than that it found nothing to remove`.
The log also shows what `main` printed about the folder.
It said the moment could not be kept and that the next pass compares against an older one.
It said nothing about a step lost.

The records command is a second production path that removes by age.
Its control is `a_clock_record_that_cannot_be_read_keeps_the_run_records_the_command_would_sweep`.
It was written with the mends and run against the sources of the commit before them.
The log is `keep/red-records-command-on-the-pre-mend-sources.log`.
The command removed a record thirty days old through the same folder at `lean-clock`.
This is its line from that run.
`run records: 1 verification directories read; removed 1 records (0.00 GiB); kept in use 0`.

The same two commits carry the fifth control.
It is `no_lean_source_weighs_an_age_against_the_raw_wall_clock`.
It failed on `main` and named one file.
`["lean_run/toolchain_step.rs"] read the wall clock as the machine reports it`.
The log for that run is `keep/red-controls-on-the-lean-pass-on-main.log`.
The file it named is the High 1 mechanism itself.

## What the fixtures already stepped, and where they fell short

`tests/lean.rs` already had `record_the_clock` and one end-to-end control of the clock.
That control is `a_wall_clock_set_forward_keeps_a_tree_only_the_step_made_idle`.
It steps a wall clock two days and a minute forward and keeps a tree only the step made idle.
It runs `--only trees`.
`src/lean_clock_tests.rs` already had the rule's controls as pure readings.
The fixed ones are `a_step_found_once_stays_counted_while_the_clock_stays_where_it_was`
and `a_wall_clock_put_back_forgets_the_step`.
They fell short in three places.
The first is that every clock fixture named `--only trees` or `--only toolchains` with a pin in place.
So no fixture asked the toolchains pass what the clock said.
The second is that the only put-back arm put the clock back by exactly the step.
That is the one move for which zero is the right answer.
The third is that no fixture left a file at `lean-clock` that was not the record.
The record's own reader returned `None` for a folder and for a cut-short file alike.
`None` was the first pass.

## The search for every consumer of an age

The search is two commands in the package folder.
The first finds every read of a clock in the tool's own code.

```sh
rg -n 'pass_now\(\)|now_seconds\(\)' src --glob '*.rs' --glob '!*_tests.rs'
```

The list is in `keep/the-search-for-age-consumers.txt`.
It holds nine lines.
Two of them are `pass_now`'s own documentation and its definition.
The other seven are the reads.
`src/lean_run/toolchain_step.rs` reads `pass_now()` at line 207.
Before the mend that line read `now_seconds()`.
`src/lean_run_records_glue.rs:58` reads `pass_now()`.
`src/lean_run_steps.rs:123` and `:374` read it.
`src/lean_run_trees.rs:324` reads it.
`src/lean_identity.rs:127` defines `now_seconds`.
`src/lean_clock.rs` is the one other place that reads it and it judges the two clocks there.
So the toolchains step was the only consumer of an age that read the wall clock.

The second finds every function that weighs an age by the clock it is handed.

```sh
rg -n --no-heading 'now: i64' src --glob '*.rs' --glob '!*_tests.rs'
```

That answered 51 declarations.
32 of them are in the lean tool's own sources.
The other 19 are the verify and install and policy paths of `cargo-shadow update`.
That path removes no build folder and is not this round's.

The lean declarations say this.
Four of the five mechanisms of a run take the clock as a value.
They are `sweep_and_cap` and `run_records` and `run_podman` and `collect_idle_trees`.
The decisions under them are `apply_removals` and `sweep_run_records` and `clean_podman` and `qualifies`.
`retire_nightlies` takes it too.
The fifth mechanism is `run_toolchains` and it took no clock before the mend,
which is why it read one.
That is the shape High 1 found.
A function handed `now: i64` cannot read a clock and cannot drift from the pass's.

The five production entries of the mechanisms are these.
`lean_run/mechanism_dispatch.rs` calls all five of them.
`lean_command.rs` calls `run_records` for the `records` command.
Nothing else in the crate calls one from production code.
The search for that is:

```sh
rg -n 'sweep_and_cap|run_records\(|run_podman\(|tree_report_with_the_folders_not_listed\(|run_toolchains\(' src --glob '!*_tests.rs'
```

So a pass asks the clock in exactly two places and both were held.
They are `run_mechanism` and the `records` arm of `lean_command`.

The control that fails when a new consumer reads the wall clock is a scan of the sources.
It is `no_lean_source_weighs_an_age_against_the_raw_wall_clock` in `src/lean_no_recursion_tests.rs`.
It walks the crate's own source tree through `source_tree_files`.
It reads every `.rs` file that is not a test whose name or folder starts `lean_`.
It fails on a mention of `now_seconds(` and on a mention of `SystemTime::now`,
which are the two ways a source of this crate reaches the wall clock.
Four allowances exist and the control checks each of them against the tree it is written for.
`lean_identity.rs` defines the accessor and the function over `SystemTime`.
`lean_clock.rs` reads the accessor once to judge the two clocks.
`lean_removal/claim_into_trash.rs` stamps a name in the trash with `SystemTime::now` and weighs no age against it.
The scan names the file and the call it found.
Red on `main` it named `lean_run/toolchain_step.rs` and `now_seconds(`.
An advisor's review of this round pointed at the second reader,
which the first version of the control did not look for.

## Each mend and its control

### High 1: every consumer of an age takes the pass's clock

`run_toolchains` now reads `crate::lean_clock::pass_now()` where it read `now_seconds()`.
The import of `now_seconds` left the file.
The line that makes the age is unchanged and still `now - modified <= grace_seconds`.
So the clock is the only thing the grace changed.
The control is `a_wall_clock_set_forward_keeps_a_nightly_only_the_step_pushed_out_of_its_grace`.
It is green on the branch.
The arm that has no record still retires the nightly.
That shows the answer is the corrected clock and not a frozen retirement.
The scan above is the second control and it is green on the branch.

### High 3: a step put back is subtracted and never forgotten

`judge` had one put-back arm and it returned `skew: 0` on any move back past the tolerance.
It now subtracts the move from the step the last pass counted.
It takes the larger of that and zero.
A clock put back by the whole step or more leaves no step and the arm is the old answer word for word.
A clock put back by less keeps the rest and says so in one line naming what is left.
The two controls are `a_wall_clock_put_back_by_less_than_the_step_still_hides_the_rest_of_it`
and `a_wall_clock_put_back_past_the_whole_step_forgets_it`.
The first is red on `main` and green here.
The second is the boundary and it states that no step goes below zero.
`a_wall_clock_put_back_forgets_the_step` is the case of a move back equal to the step and it is still green.
The number the first control states is 255600 s where `main` gave 0.

### High 4: a record that cannot be read keeps everything for that pass

`read_record` returned `Option<ClockRecord>`.
One `None` covered a name nothing is at and a name that holds something else.
The two answers now have their own type.
`ClockReading` is a record or nothing there or unreadable with the reason the operating system or the reader gave.
`NotFound` alone is the first pass.
Every other error and every file that parses as something else is unreadable.
`Judgement` gained one field and it is `keeps_everything`.
The pass sets it when the record is unreadable.
It prints one line naming the file and the reason and what a person does about it.
It leaves the record as it was.
That is the point of the mend and it is held.
A pass that wrote `skew: 0` over the file would forget the step on the strength of one unreadable file.
The query the gate reads is `keeps_everything()`.
The clause it prints is `keep_everything_note()`.
The gate is one place and it is the dispatch of every mechanism.
`run_mechanism` answers each mechanism with one line instead of its counts.
That line opens with the mechanism's own name so a reader finds it where its line always stands.
The `records` arm of `lean_command` answers the same way for the command that does not go through a run.
No mechanism judges anything and no mechanism removes or retires anything.
The position a long pass records is copied and not moved.

Three controls hold it.
`a_clock_record_that_is_there_and_cannot_be_read_keeps_everything_and_is_left_as_it_was` is the unit control in `src/lean_clock_tests.rs`.
Its three arms are a name nothing is at and a folder at the name and a record cut short.
It asserts the flag and the one line and that the folder and the bytes survive.
`a_clock_record_that_cannot_be_read_keeps_every_tree_and_says_so` is the end-to-end control in `tests/lean.rs`.
Its last arm runs a whole pass over all five mechanisms.
It asserts that each of the five names answers `nothing is judged and nothing is removed`.
It asserts that no line of the run would remove or retire anything.
`a_clock_record_that_cannot_be_read_keeps_the_run_records_the_command_would_sweep` holds the command.
Every one of the three is red on the sources before the mend and green after it.

## The README passage, and the clock document

The README's passage on the clock is in the units section of the tool.
That section is the one on removal by age.
Its heading is `Removal by age: a unit goes once nothing read it for the bar`.
It now says three things the code does.
A step forward is subtracted from every age and every mechanism reads that one clock.
That sentence names the dated nightlies' grace and the idle trees' bar.
So the sentence the read found false is true now.
A clock put back subtracts the move and the rest of the step stays counted.
A record at `lean-clock` that is there and cannot be read is not a first pass.
That pass weighs no age and judges nothing in any mechanism.
It prints one line naming the file and leaves the record as it was.
A record that is not there at all is still the ordinary first pass.
The fourth record's own paragraph now says the same three states.
The passage in the idle-trees section that said nothing in the pass sees a stepped clock is gone.
It names the record and the section instead.
`doc/how-a-pass-tells-its-own-clock.md` states rule 4 as a subtraction and states the unreadable record as its own state.
Its list of what the pass cannot tell has the unreadable record as loud and not closed.
`pass_now()` is described there as what every mechanism reads and that list now has the nightlies' grace in it.

## Tasks run, and the names read from their output

`mise run //package/cargo-shadow/cli:lint` ran `cargo check` and finished with `Finished dev profile`.
`mise run //package/cargo-shadow/cli:lint:clippy` ran `cargo clippy --release --all-targets -- --deny warnings` and printed no warning.
`mise run //package/cargo-shadow/cli:test` ran the package's suite six times.
The first run was before the merge of `main`.
Its summary line was `1330 tests run: 1330 passed, 27 skipped`.
That log is `keep/full-suite-release-1330-tests.log`.
The names read from the output include the controls named above.
Five of them are this round's and each is named here.
`a_clock_record_that_cannot_be_read_keeps_every_tree_and_says_so`.
`a_clock_record_that_cannot_be_read_keeps_the_run_records_the_command_would_sweep`.
`a_clock_record_that_is_there_and_cannot_be_read_keeps_everything_and_is_left_as_it_was`.
`a_wall_clock_put_back_by_less_than_the_step_still_hides_the_rest_of_it`.
`no_lean_source_weighs_an_age_against_the_raw_wall_clock`.
Also read from it are `a_wall_clock_set_forward_keeps_a_nightly_only_the_step_pushed_out_of_its_grace`
and `a_wall_clock_set_forward_keeps_a_tree_only_the_step_made_idle` and `a_wall_clock_put_back_forgets_the_step`.
The last one is the tree after the fourth merge of `main`.
The widened clock scan is in it.
Its summary line was `1338 tests run: 1338 passed, 27 skipped`.
Its log is `keep/full-suite-with-the-widened-clock-scan.log`.
The 1338 are the six controls another round's H-2 answer added to the 1332.
Each of this round's controls is a `PASS` line in all six.
`mise run //package/cargo-shadow/cli:lint` and its clippy task ran again on that tree and both finished with no error.
The 27 skipped are the tests this host cannot give a delegated control group,
which the task names as it does on `main`.
`mise exec -- monochromatic-lint` ran on `README.md` and on this record and on `doc/how-a-pass-tells-its-own-clock.md`.
No finding stands on a line this round wrote.
This record and the clock document answer no finding at all.
The README carries the warnings it carried on `main`.
One log of that is `keep/markdown-lint-README-and-clock-doc.jsonl`.
All three files were rendered with `pandoc --from=gfm --to=html5` and read.

## What I did not verify, and why

Nothing of this round ran against a real stepped clock.
No test can step this machine's clock and none tried.
Every clock reading is stated as two numbers the rule is handed.
So the mend rests on the rule being a pure function of those readings and on the controls that state them.
The claim that a pass under a stepped clock keeps its files on the real machine is reasoned and not run.
The checks of the binary ran in fixtures whose `HOME` and `XDG_STATE_HOME` are their own.
No fixture removed anything of this workstation.
`/proc/uptime` was read by the fixtures as it is and never faked.

The scan control reads the sources this crate is built from.
It does not read a file another package has and it does not read a file that is not `.rs`.
A mechanism written in another language would not be seen.

I did not measure what the withhold costs a real pass on this account.
A pass whose record stays unreadable removes nothing and does not move a long pass's position.
The cost is one pass of removals deferred and the line says so on every pass.

The `records` command's arm was run on the sources before the mend and after it.
It was not run against a real producing task.

## Choices this brief did not decide, and the way not taken

The brief says a record that cannot be read keeps every tree for that pass.
I made the withhold cover every mechanism of the pass and the `records` command as well.
The way not taken is to keep only the trees.
That would leave the units pass and the run records and Podman and the nightlies removing on a clock no one can trust.
The cost of the way taken is that one bad file at `lean-clock` stops every removal by age until a person reads it or removes it.
The line says so on every pass and that is the trade.
A control states each of the five lines.

The brief names the trees and I read "keeps every tree" as the smallest case of the invariant it states at its head.
That invariant is that no age the lean pass weighs is made older by a clock fault.

The gate sits in the dispatch of the mechanisms and not in each mechanism's own decision.
The way not taken is a keep cause inside the trees decision and four more like it.
That way adds a cause to `KEEP_CAUSES` and lets a mechanism that forgot to ask remove on an age.
The cost of the way taken is that a withheld pass judges nothing at all and its counts are absent for that pass.
The line that replaces them says exactly that.

A first pass is still the ordinary pass and still trusts the wall clock.
The way not taken is to take the first pass as a pass that keeps everything too.
That would mean a fresh install never removes anything on its first pass and the release's own sentence would change.
The brief does not ask for it and that decision is the owner's.
A machine with no state directory is the same state and was left as it was.
Both are named in the record as states the pass cannot tell.

`judge` keeps its signature and `judge_this_pass` reads the record's three answers.
The way not taken is to hand `ClockReading` to `judge` and change every control of the rule.
The cost of the way taken is one branch at the boundary of the rule and the record,
which the unit control of the two halves reads.

## What I did not run, and why

I ran no container and no guest.
Nothing here needs one and the crate's own suite is enough.
I did not run `cargo fmt` over the crate.
The crate is not `cargo fmt` clean on `main` and the command reports 520 hunks in files this round did not touch.
Running it would rewrite other rounds' files.
Every line I added follows the shape of the lines around it.
I did not run `mise run toolchain:install` and I installed nothing.
I published no release and dispatched no workflow.
No call of mine went to OVHcloud or Hetzner and no `mise` task of mine printed an environment.
No `sudo` and no ZFS command ran and I opened no mount.
No service manager was started and the system manager was never asked.
One `git switch --detach` of this worktree ran to run the controls against the sources before the mend.
It came back to the branch and the tree is clean.
The `--no-enforce-worktree` hatch of `git restore` was used twice on files of this round's own work.

## Nothing of mine is left running

No scope and no guest and no container of this round is left.
Every scope this round started ended.
`systemctl --user list-units` was read afterwards and named none of them.
No process of mine holds this worktree.
The scratch folder's `keep/` holds this report and the logs it names.
`tests-lean-rs-after-the-mend.rs` and the two `toolchain_step` copies in the scratch folder are working copies.
They go when the run ends.
