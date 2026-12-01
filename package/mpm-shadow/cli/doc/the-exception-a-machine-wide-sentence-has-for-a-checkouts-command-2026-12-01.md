# The exception a machine-wide sentence has for a checkout's command

Unapproved and non-final.
The owner declares completion.
What this round changed,
what it read,
what it ran,
what it chose and what it left open are in this file.

The rule is the README's:
a machine-wide run's printed command carries `-g` after its verb.
One machine-wide sentence also names `mpm-shadow install`,
a command a person runs inside a checkout,
because no machine-wide command removes an old copy.
The project took that this does not break the rule,
and that what was missing is the exception in words plus a control that sees every such place
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "Four items the shadow tools' merge owner left:
what the session takes,
with the owner's veto open",
third bullet).
No behaviour of the tool changes in this round:
words,
comments and controls only,
so the crate's `src/shadow_identity/` folder,
which four crates share byte for byte,
is not touched.

The work rests on `main` at `4ecdb362c15a98b92855d5094139997ad51620e9`
(`git rev-parse HEAD` and `git rev-parse origin/main` answered the same commit at the round's start).
Every quotation below was copied from a file of this branch
and checked against that file by a script the round ran,
which normalises whitespace and looks for each quotation in the file it was copied from;
the script's own positive control asks it about a line no file holds and reads its refusal,
so a script that found nothing would not have passed.

## The commits, and what each carries

The work is five commits on
`fix/mpm-shadow-cli-a-machine-wide-sentence-that-names-a-checkouts-command-is-a-stated-exception-and-a-control-lists-each-such-place`,
one per step of the task,
and the page's own text is carried by four small commits after them,
which record the merges of `origin/main` and the runs that followed each:

- `5cf267fb97`:
  this page,
  with the seven calls and what each prints.
- `4313cc94e6`:
  the README's exception paragraph,
  and this page's section on it.
- `8611d1e779`:
  the header of the machine-wide control.
- `317a96718e`:
  the call list,
  its scan,
  its sample and its control,
  and this page's section on them.
- `0d8a8a4fe0`:
  the assertion beside the command without `-g`,
  and this page's section on it.

`origin/main` was merged seven times,
at `ec2a7adec8`,
`52c9d18a2b`,
`6ce2f1e937`,
`4deed2dff9`,
`09406aa7bd`,
`da822fd8f1`,
and `a0c0f99176`,
and the two Rust tasks and the linter were run again after five of those and once more after the last
formatting change,
on the tree this page is committed with.
The merges brought `main` to `023d805db5`,
which is the commit of `main` this branch contains last.
`main` moves several times an hour while this is written,
so the commit of `main` a later reader finds on top of this branch will be newer than that one;
the crate's sources are what this page's numbers are about,
and every merge after `ec8ee8b054` changed no file under `package/mpm-shadow/cli`,
which `git diff --name-only ec8ee8b054..HEAD -- package/mpm-shadow/cli` answers with this round's own files alone.

No process,
scope unit,
container or guest of this round is left:
each command ran in a `systemd-run --user --scope` that ended with its command,
and this round started no container and no guest.

## Every call that builds a command for a scope other than the run's own

### How the calls were found

Two functions build a printed command,
both in `src/toolchain/the_command_a_remedy_prints.rs`:
`the_command(scope, verb, arguments)` writes `mpm-shadow`,
the verb,
the scope word and the arguments,
and `the_command_in_a_checkout(verb, arguments)` writes `mpm`,
the verb and the arguments,
with no scope argument at all,
because its scope is the checkout and its name is the one only a checkout's install links.

The searches,
all run from `package/mpm-shadow/cli`:

- `rg --line-number 'the_command\(' src --glob '!*_tests.rs'` answered forty occurrences:
  one declaration (`the_command_a_remedy_prints.rs:65`) and thirty-nine calls.
  Four of the calls write their scope as a fixed `ScopeKind::` value;
  the other thirty-five pass the run's own scope
  (`scope`,
  `scope.kind` or `ctx.scope.kind`).
- `rg --line-number 'the_command_in_a_checkout\(' src --glob '!*_tests.rs'` answered four occurrences:
  one declaration (`the_command_a_remedy_prints.rs:123`) and three calls.
- `rg --line-number 'ScopeKind::(Repo|Global)\s*,' src --glob '!*_tests.rs'` answered ten occurrences,
  which is every place a scope is written as a fixed value rather than read from the run.
  Six of the ten are not command calls:
  `launcher.rs:138` and `launcher.rs:139` read a record's scope word,
  `scope.rs:306` and `scope.rs:351` build a `Scope`,
  `fixtures.rs:139` parses the sample plan,
  and `the_older_lock_sentence.rs:167` is the fixed-scope wrapper described below.
- `rg --line-number 'repair_command\(' src` answered five occurrences,
  and every caller passes the run's own scope
  (`record.scope` at `src/toolchain/launcher/starting_it.rs:235` and `:319`,
  `facts.scope` at `src/toolchain/launcher_current_link.rs:227`).
- `rg --line-number -- '-g |--global' src` was read line by line for commands spelled without either builder.
  Each hit is a listed site of the scan this round extends
  (`src/toolchain/cargo_installs/the_older_lock_sentence.rs:155`,
  `src/shadow_notice.rs:220`,
  `src/toolchain/scope.rs:426`,
  `src/toolchain/worktrees/the_machine_wide_lock_that_is_not_there.rs:414` and `:510`),
  or a `pnpm` verb of its own (`src/toolchain/install_managers.rs:122`,
  `:143`,
  `:163`,
  `:166`).

The scan is over the shipped source only.
`rg --files src | wc --lines` answers 329 files under `src`,
of which `rg --files src --glob '*.rs' --glob '!*_tests.rs'` answers 237 `.rs` files that ship,
`rg --files src --glob '*_tests.rs'` answers 90 test modules the scan skips,
and two are text files the scan reads as neither.
A `.rs` module named `*_tests.rs` is mounted under `#[cfg(test)]`,
so nothing in it is printed by a shipped run.

### The seven calls of the two builders, and what each prints

Every call below is read from the source,
and the words the seven print are confirmed by a run:
the red runs of the listing control and of the old-copy control quote the printed sentence,
and the kept logs named in the sections for those two controls hold it whole.
1. `src/toolchain/old_copies/why_the_copy_stays.rs:125`,
   `the_command_in_a_checkout("update", &word)`.
   Prints `` `mpm update <tool id>` ``.
   It stands in the `ScopeKind::Repo` arm of the same `match`,
   so the command's scope is the run's own.
2. `src/toolchain/old_copies/why_the_copy_stays.rs:126`,
   `the_command_in_a_checkout("install", "")`.
   Prints `` `mpm install` ``.
   The same `ScopeKind::Repo` arm,
   so the scope is the run's own.
3. `src/toolchain/old_copies/why_the_copy_stays.rs:131`,
   `the_command(ScopeKind::Global, "update", &word)`.
   Prints `` `mpm-shadow update -g <tool id>` ``.
   It stands in the `ScopeKind::Global` arm,
   so the scope is the run's own.
4. `src/toolchain/old_copies/why_the_copy_stays.rs:132`,
   `the_command(ScopeKind::Global, "install", "")`.
   Prints `` `mpm-shadow install -g` ``.
   The same `ScopeKind::Global` arm,
   so the scope is the run's own.
5. `src/toolchain/old_copies/why_the_copy_stays.rs:133`,
   `the_command(ScopeKind::Repo, "install", "")`.
   Prints `` `mpm-shadow install` ``,
   with no scope word.
   It stands in the `ScopeKind::Global` arm,
   so its scope is **not** the run's own:
   this is the one call the exception is about.
   The words after it in the sentence are "inside a checkout",
   and the clause after those says why a machine-wide run cannot do the work
   (a machine-wide install keeps the copy,
   because it does not search the checkouts).
6. `src/toolchain/launcher_current_link.rs:259`,
   `the_command_in_a_checkout("install", "")`.
   Prints `` `mpm install` ``,
   in the sentence "run `mpm install` in <tree> to make this tree's links again".
   It stands in `repair_command`'s `ScopeKind::Repo` arm,
   so the scope is the run's own.
7. `src/toolchain/launcher_current_link.rs:266`,
   `the_command(ScopeKind::Global, "install", "")`.
   Prints `` `mpm-shadow install -g` ``,
   in the sentence "run `mpm-shadow install -g` to make the machine-global links again".
   It stands in `repair_command`'s `ScopeKind::Global` arm,
   so the scope is the run's own.

### The fixed-scope text builder that is not one of the seven

`src/toolchain/cargo_installs/the_older_lock_sentence.rs:167` is
`older_lock_message_for(ScopeKind::Repo, tool_id, locked, used, lock_file)`,
the body of the wrapper `older_lock_message`,
which pins the repository scope for a caller that has no scope to give.
It builds no command through either builder:
it writes both arms of its own text with `format!`,
one naming `` `mpm update <tool id>` `` and the other `` `mpm-shadow update -g <tool id>` ``,
and both of those spans are listed sites of the source scan.
Its only callers are two test modules
(`src/toolchain/cargo_installs_tests.rs`,
`src/toolchain/launcher_tests.rs`),
so no shipped run prints it through that wrapper.
The new control does not list it,
and the reason is written in that control's header:
it is a helper whose *callers* choose the scope rather than a call that spells one,
and a shipped caller of it would print a repository sentence from any scope,
which the source scan catches only as the two spans it already lists.

## The README's exception

The rule is stated in `README.md`,
under the heading "The scope word of a printed command",
which opens with the rule and then the issue that reported what a missing word cost (issue 6402).
The exception is one paragraph,
put after the rule's own three sentences and before the issue 6402 paragraph,
so a reader meets it while the rule is still in view:

A machine-wide sentence may name a checkout's command when it says "inside a checkout",
and no machine-wide command does that work.

That paragraph goes on,
in the same breath,
to cite the two sentences that do it:
the sentence printed for an old copy,
in `src/toolchain/old_copies/why_the_copy_stays.rs`,
which names `mpm-shadow install` because a machine-wide install searches no checkout and keeps the copy,
and the note a machine-wide install records when it searched no checkout,
in `src/toolchain/old_copy_places.rs`,
which names the same command for the checkouts it did not read.

That is the whole of the exception:
no other rule of the README is widened,
and nothing the tool prints changes.
The passage gained ten lines,
and no other line of the README moved.

What was chosen,
and what it costs:
the exception is a paragraph of its own rather than a clause inside the rule's sentence,
because the rule's sentence is quoted by the controls and by other records,
and a clause inside it would make every one of those quotations stale.
The way not taken is a section of its own,
"The exception",
which would read as a second rule and would put the exception out of sight of the rule it qualifies.
The cost of the paragraph chosen is that a reader who stops at the rule's three sentences has read an incomplete rule;
the cost of the section not taken is that the exception would be easy to miss.

### What the linter says about the README, before and after

The README is not at zero findings in this crate,
so the round measured the file before it and after it.
`monochromatic-lint package/mpm-shadow/cli/README.md` reports 54 findings at the file this round found and 54 at the
file it left;
every finding of the second run is a finding of the first with its line number raised by ten,
which is the number of lines the paragraph added,
and no finding is new.
The 54 include one error,
`markdown/semantic-line-breaks` at line 3019 of `origin/main` (line 3029 of this branch),
which stood on `main` before the round,
in the passage about a copy a killed run was removing:
it is not on a line this round wrote,
and this round did not touch it.
The whole output of both runs is kept,
as `readme-lint-at-origin-main-before-the-exception-sentence.jsonl` and `readme-lint-after-the-exception-sentence.jsonl`,
and a script compared them by shifting every base finding at or below the insertion by ten lines
(the insertion is at line 973 of the file as `origin/main` stands at `ec8ee8b054`):
the two lists are equal,
and the script printed `findings that are not a shifted base finding: 0`
and `findings on a line the round wrote (973 to 982): []`.

## The header of the machine-wide control

`tests/printed_remedy/the_commands_of_a_machine_wide_sentence_run_outside_every_checkout.rs`
is the control that runs a machine-wide sentence's commands where a person pastes them,
in a fresh shell outside every checkout.
Its header named the three states it builds and nothing else,
so a reader could take it for every machine-wide sentence this crate prints,
and it is not:
the old-copy sentence's machine-wide arm prints a fourth.

The header now says both things in its own words:
that these three are the machine-wide sentences whose every command runs outside every checkout,
which is what the file's two assertions hold,
and that the fourth,
the sentence for an old copy whose cargo record outranks the managed version,
is held in `tests/old_copies/the_printed_steps_remove_the_old_copy_machine_wide.rs`,
because it names one command a person runs inside a checkout,
which is the exception the README's "The scope word of a printed command" gives.
It says why that file can hold it and this one cannot:
this file's `assert_they_run_as_printed` refuses any command without the scope word,
which is exactly right for a sentence with nothing to say inside a checkout,
and wrong for the one sentence that has.

No test in the file changed,
and the file's tests were run in the same full run the other controls were.

## The control that lists every fixed-scope call

The scan that lists every place a source prints a command
(`tests/printed_remedy/every_command_the_source_prints_is_a_listed_site.rs`) now carries a second list,
`CALLS`,
of every call of the two builders whose scope is written as a fixed value.
The list holds seven entries,
which is what the four searches in the first section find:

- `the_command_in_a_checkout("update", &word)` and `the_command_in_a_checkout("install", "")`
  in the checkout arm of the old-copy sentence,
  whose scope is that arm's own;
- `the_command(ScopeKind::Global, "update", &word)` and `the_command(ScopeKind::Global, "install", "")`
  in the machine-wide arm of the same sentence,
  whose scope is that arm's own;
- `the_command(ScopeKind::Repo, "install", "")` in that same machine-wide arm,
  which is the one call whose scope is not its arm's and which the words "inside a checkout" beside it say;
- `the_command_in_a_checkout("install", "")` in `repair_command`'s repository arm,
  whose scope is that arm's own;
- `the_command(ScopeKind::Global, "install", "")` in `repair_command`'s machine arm,
  whose scope is that arm's own.

A call that writes the run's own scope needs no entry,
and the control counts those calls as well,
so a rule that simply listed every call cannot pass:
the scan found 42 calls,
of which 35 write `scope`,
`scope.kind` or `ctx.scope.kind` and are exempt by construction.

### What the control reads, and what it cannot

It reads the whole of `src` as text,
skips the crate's 90 `*_tests.rs` modules by the same walk the command scan uses,
and finds each call by the builder's name followed by a parenthesis.
It takes the call from that name to its matching closing parenthesis,
so a call written over several lines is one call,
and it keys a listed entry on the file and the whole call with every run of whitespace read as one space.
It skips a call standing on a comment line,
and the builders' own declarations.

What it cannot see is written in the file's header beside the list:
it reads calls by the builders' names,
so a helper that builds a command's text out of its own `match` on a scope,
which is `older_lock_message_for` in `src/toolchain/cargo_installs/the_older_lock_sentence.rs`,
is the command scan's business and not this list's;
and a `)` written inside a string argument would end a call early.

### The control is shown red first

The plant was one unlisted fixed-scope call in the machine-wide arm of the old-copy sentence,
`let planted: String = the_command(ScopeKind::Global, "list", "");`,
which compiles and prints nothing.
`cargo nextest run --release --test printed_remedy -E "test(every_call_that_spells_a_fixed_scope_is_a_listed_call)"`
failed with status 100 and named the place:

`toolchain/old_copies/why_the_copy_stays.rs:129: the_command(ScopeKind::Global, "list", "") writes a scope of its own and is in no list of calls`

The whole output is kept as `the-listing-control-red-with-one-planted-unlisted-fixed-scope-call.log`.
The plant was then removed,
and `git status --short package/mpm-shadow/cli/src/` shows no change under `src`,
so the arm is the file's own text again.
The same control then passed,
with three others of its file,
in the run the section "The tasks this round ran" names.

### What was chosen, and what it costs

The entry is keyed on the whole call and not on the scope argument alone.
Keying on `ScopeKind::Global` would let a second Global call in the same file hide behind the first,
which is the defect the list exists for;
the cost of the whole call is that a reformat of a call makes its entry stale,
and the control then fails and asks for the entry to be written again.
That failure is loud and named by file and line,
which is the trade this control wants.

Calls of `the_command_in_a_checkout` are listed even though that builder takes no scope,
because its scope is fixed by construction:
the command it prints is a checkout's,
under the name only a checkout's install links,
so a call of it inside a machine-wide arm is the same defect a fixed `ScopeKind::` value would be,
and this list is the only place that can see it.

## The assertion beside the command without `-g`

The control for the machine-wide arm of the old-copy sentence
(`tests/old_copies/the_printed_steps_remove_the_old_copy_machine_wide.rs`)
decided where each command runs by the scope word it carries and by nothing else about the sentence.
So a sentence that told a person to run a checkout's install in a machine-wide run,
without the words that say where it belongs,
would have passed it.

The loop now names that decision once,
in a `machine_wide` binding,
and for a command without the scope word it asserts the words beside the command:

`let place_the_sentence_gives: String = format!("`{command}` inside a checkout");`

and the sentence must contain it,
so `mpm-shadow install` has to be followed by ` inside a checkout` in the printed sentence,
and not merely somewhere in it.
The words are the ones the exception rests on,
so the assertion is written against them and not against the whole sentence:
a round that rewrites the sentence to name commands only keeps them,
and a round that drops them fails this control by the printed sentence it quotes.

### The assertion is shown red first

The plant was the words taken out of the source's sentence:
the string `and then {} inside a checkout` became `and then {}`,
and nothing else changed.
The control failed with status 100:

`the sentence says where `mpm-shadow install` belongs, in the words beside the command: ... and then `mpm-shadow install`, which is the run that removes this copy: a machine-wide install keeps it, because it does not search the checkouts`

The failure quotes the whole printed sentence,
which is also the run that shows what the machine-wide arm prints:
the two commands with `-g` and then `mpm-shadow install` with none.
The whole output is kept as `the-inside-a-checkout-assertion-red-with-the-words-taken-out-of-the-sentence.log`.
The plant was then removed,
`git status --short package/mpm-shadow/cli/src/` shows no change under `src`,
and the control passed again in the run the section "The tasks this round ran" names.

### What was chosen, and what it costs

"Beside" means immediately after the command,
which is the shape both places that use the exception have:
`run `mpm-shadow install` inside a checkout` in `src/toolchain/old_copy_places.rs`
and ``and then `mpm-shadow install` inside a checkout`` in the old-copy sentence.
The way not taken is asserting only that the sentence contains the words somewhere,
which stays green if a round moves them beside another command or into a clause of their own far from the command they
explain;
the cost of the assertion chosen is that a round which puts the words before the command,
as "inside a checkout,
run ...",
fails this control and has to change this line with it,
which is a change a reader sees in the diff rather than a silence.

## The tasks this round ran

Every command below ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`,
and every one of them exited 0.
Two runs of each Rust task exist:
the one before the second merge of `origin/main`,
and the one after it,
on the tree this page is committed with.

- `mise run //package/mpm-shadow/cli:lint` (`cargo check`) ran inside `lint:types`,
  which is the two-check task below.
- `mise run //package/mpm-shadow/cli:lint:types`,
  twice,
  ran `cargo check` and then `cargo clippy --release --all-targets -- --deny warnings`
  and ended with `Finished \`release\` profile [optimized] target(s)` and no warning.
- `mise run //package/mpm-shadow/cli:test`,
  twice,
  ran `cargo nextest run --release`.
  The first run printed `Starting 1362 tests across 14 binaries (6 tests skipped)`
  and `Summary [ 46.414s] 1362 tests run: 1362 passed, 6 skipped`.
  The second,
  on the tree after the merge of `origin/main` at `3f004457e8`,
  printed `Starting 1371 tests across 15 binaries (6 tests skipped)`
  and `Summary [ 46.466s] 1371 tests run: 1371 passed, 6 skipped`.
  A third run followed the merge of `origin/main` at `ec8ee8b054`,
  and printed `Starting 1383 tests across 15 binaries (6 tests skipped)`
  and `Summary [ 47.201s] 1383 tests run: 1383 passed, 6 skipped`,
  with `lint:types` ahead of it in the same scope and no warning.
  A fourth run followed `135fe9db3d`,
  which changed nothing under this crate,
  and printed the same `1383 tests run: 1383 passed, 6 skipped`,
  again after `lint:types` in the same scope.
  A fifth ran after the merges of `adb1ed3b7f` and `d103c8217f`,
  and printed `1383 tests run: 1383 passed, 6 skipped` in `46.835s`.
  A sixth followed the two lines this round laid out as `cargo fmt` asks,
  and printed `1383 tests run: 1383 passed, 6 skipped` in `46.326s`.
  A seventh followed the merges of `adb1ed3b7f` and its two successors,
  and printed `1383 tests run: 1383 passed, 6 skipped` in `47.856s`.
  The nine more tests between the first two runs are the ones `main` merged in that time,
  and the twelve more between the second and the third are the ones it merged after:
  a comparison of each pair of runs' test names lists them one by one,
  and none of them is one this round wrote.
  Seven of the last twelve are in `the_sentences_about_a_killed_install_tests`,
  two in `the_rust_rows_own_toolchain_holds_every_bin_it_declares_tests`,
  and three in `toolchain` name the Android copy a prune keeps.
  The names this round's files answer to,
  read from that output:

  - `old_copies the_printed_steps_remove_the_old_copy_machine_wide::the_machine_wide_sentence_steps_remove_the_old_copy`
  - `printed_remedy every_command_the_source_prints_is_a_listed_site::every_call_that_spells_a_fixed_scope_is_a_listed_call`
  - `printed_remedy every_command_the_source_prints_is_a_listed_site::every_command_the_source_prints_is_a_listed_site`
  - `printed_remedy every_command_the_source_prints_is_a_listed_site::the_scan_reports_a_fixed_scope_call_and_skips_the_runs_own_scope`
  - `printed_remedy every_command_the_source_prints_is_a_listed_site::the_scan_reports_a_new_sentence_and_skips_a_comment`
  - `printed_remedy the_commands_of_a_machine_wide_sentence_run_outside_every_checkout::a_run_that_could_not_read_the_host_tuple_prints_a_command_that_runs_where_it_is_pasted`
  - `printed_remedy the_commands_of_a_machine_wide_sentence_run_outside_every_checkout::a_components_row_whose_toolchain_is_not_installed_prints_a_command_that_runs_where_it_is_pasted`
  - `printed_remedy the_commands_of_a_machine_wide_sentence_run_outside_every_checkout::a_machine_global_launcher_whose_record_leads_back_prints_a_command_that_runs_where_it_is_pasted`

  All seven runs' whole output is kept,
  as `test-run-1-full-suite.log`,
  `test-run-2-full-suite-after-the-merge-of-origin-main-ec2a7adec8.log`,
  `test-run-3-lint-types-and-full-suite-after-the-third-merge-6ce2f1e937.log`,
  `test-run-4-lint-types-and-full-suite-after-the-fourth-merge-4deed2dff9.log`,
  `test-run-5-lint-types-and-full-suite-after-the-last-merge-da822fd8f1.log`,
  `test-run-6-lint-types-and-full-suite-after-the-format-hunk.log`,
  and `test-run-7-lint-types-and-full-suite-after-the-seventh-merge-a0c0f99176.log`.
- `monochromatic-lint` (the repository's own linter,
  from the worktree's root) on every Markdown and Rust file this round changed,
  It reports no finding on a line this round wrote,
  and the 54 findings it reports on `README.md` are the ones the section "What the linter says about the README" counts.
- `pandoc --from=gfm --to=html5` rendered each of the two Markdown files this round changed once,
  and both were read.

### The formatting check the crate gained while the round ran

`main` added a `format:rust` task to this crate during the round
(`mise run //package/mpm-shadow/cli:format:rust -- --check`),
so the round ran it on the merged tree.
It fails there,
on this crate as `main` left it,
with 900-odd hunks over some forty files,
most of them in `src/toolchain/manager_installs_tests.rs` and the test modules beside the code.
Its whole output at that point is kept as `format-check-of-the-whole-crate-after-the-last-merge.log`.

Five of those hunks stood in the three Rust files this round changed,
and every one of them was on a line an earlier round wrote,
except two this round wrote:
a chain read in the new call scan,
and the line that finds the beginning of a call's line.
Those two were laid out as `cargo fmt` asks and committed;
the five that the earlier rounds' lines hold were left exactly as they are,
because rewriting another round's code inside these files is not this round's change
and one `cargo fmt` over the crate would have put all of it in this diff.
After that,
`cargo fmt --check` still fails on the same three hunks in the file the scan lives in
and the two next to it in the machine-wide control,
all of them an earlier round's,
and the output after the change is kept as `format-check-after-formatting-my-two-hunks.log`.

A round of its own is what the crate's formatting wants,
and the task that arrived is the tool for it.

### The threshold on the walk

The control over the call list takes `AT_LEAST_THIS_MANY_CALLS` as forty,
against the forty-two calls the scan found.
The figure that test requires is the smallest number that fails it if the walker reads nothing,
and it is two below what the source held when it was written,
so a call added by a later round raises the count without touching the constant.

## What the round chose that the brief did not decide

Each of these is a choice with a way not taken,
and what that way costs.

1. Where this page is written.
   The brief asks for a report file at the path its rules give,
   and the rules say a finding that must outlast the run goes into the branch's own records.
   So the page is a document of the package,
   `package/mpm-shadow/cli/doc/the-exception-a-machine-wide-sentence-has-for-a-checkouts-command-2026-12-01.md`,
   and the same text is also written to the run's `keep/report.md`.
   The way not taken is keeping the report only in the run's scratch folder,
   which costs the finding in a day,
   when everything under `~/temp` is deleted.
2. Where in the README the exception stands.
   It is a paragraph of its own after the rule's three sentences.
   The ways not taken are a clause inside the rule's sentence,
   which would make every quotation of that sentence stale in the controls and the records that quote it,
   and a section of its own,
   which costs a reader finding the exception pages away from the rule it qualifies.
3. What the call list is keyed on.
   An entry is keyed on the file and the whole call,
   not on the scope argument alone.
   The way not taken,
   keying on `ScopeKind::Global` or `ScopeKind::Repo`,
   costs a second call in the same file hiding behind the first,
   which is the defect the list is for;
   the key chosen costs a reflow of a listed call a stale entry that has to be written again.
4. Which calls the list holds.
   It holds the calls of both builders that name a scope of their own,
   which includes the three calls of `the_command_in_a_checkout`.
   The way not taken,
   holding only the calls that write a `ScopeKind::` value,
   costs the list's blindness to that builder called inside a machine-wide arm,
   because that builder takes no scope argument to inspect.
5. The fixed-scope wrapper that is not listed.
   `older_lock_message` calls `older_lock_message_for(ScopeKind::Repo, ...)` at
   `src/toolchain/cargo_installs/the_older_lock_sentence.rs:167`,
   and that call builds a sentence's text out of its own `match` rather than calling either builder.
   It is not in the call list:
   its callers are the two test modules that name a scope themselves,
   and its two commands are already listed sites of the command scan.
   What it costs is stated in the control's header:
   a shipped caller of that wrapper would print a repository sentence from any scope,
   and the command scan would see only the two spans it already lists.
   The way not taken,
   listing the wrapper as well,
   costs a control over a helper's callers,
   which is a different question from the one this control asks.
6. How the assertion reads "beside".
   It requires the command,
   then a space,
   then the words.
   The way not taken,
   requiring the words anywhere in the sentence,
   costs staying green if a round moves them beside another command.

## What this page's evidence is, and where it is kept

The three red logs and the seven whole runs this page names are in the run's `keep/` folder beside a copy of this page,
and so are the two `cargo fmt --check` outputs the section on formatting names,
and the two scripts the page's counts come from:
a quotation checker,
with a copy that carries one check the file cannot satisfy so its refusal is shown,
and the comparison of the two lint runs,
whose whole output is there too.
That folder expires with the scratch folder it sits in,
which is why every count,
every failing line and every promise above stands in this page
and in the commits rather than only in a log.

## What was not verified, and why

- The two launcher-repair sentences' exact words are read from the source
  (`src/toolchain/launcher_current_link.rs`),
  and their commands are confirmed by the control that runs a machine-wide sentence where it is pasted,
  which passes;
  the words themselves were not quoted from a run's output.
  The old-copy sentence's words,
  by contrast,
  are quoted from a run:
  the red logs hold the printed sentence whole.
- The claim that `install` reaches the old copies and so removes them is the project's taken reading of another round's source
  (the decision record's second bullet),
  not something this round ran,
  and this round needed no more than the sentence's own clause about it.
- The claim that a caller of `older_lock_message` other than the two test modules does not exist
  is from `rg --line-number 'older_lock_message' src`,
  which lists the wrapper's declaration,
  its one internal call,
  and its importers;
  a caller reached through a re-export two levels away would be missed by that reading.
- Whether `main`'s merge changed any behaviour this crate's tests do not cover:
  the three tasks ran on the merged tree and passed,
  and nothing outside this crate was built or tested.
- The count `AT_LEAST_THIS_MANY_CALLS = 40` is a threshold,
  not a measurement of what a later round will find:
  the forty-two calls are this round's count.

## What this round did not run, and why

- Nothing of the other packages the merge of `origin/main` brought:
  this round changes one crate,
  and the repository's own tasks are run per package.
  The merge itself was not built or tested beyond this crate's three tasks.
- No guest,
  no container and no rented machine.
  No test here needs one:
  every test runs in a disposable home under the crate's target directory.
- No `mpm`,
  `mpm-shadow` or `mise` verb that installs,
  upgrades,
  prunes or removes anything on this workstation,
  and no `mise run toolchain:install`.
  The installs the tests make are in their own throwaway homes.
- No mutation campaign,
  no release,
  no workflow dispatch.
- The repository-wide linter task,
  which would read the whole tree rather than the files this round changed:
  the brief asks for `monochromatic-lint` on the Markdown files touched,
  and this round ran it on those and on the three Rust files too.
- Nothing that changes this workstation:
  no `sudo`,
  no ZFS command,
  no service manager of the system,
  no ZFS or mount probe.

## The one defect this round found and did not fix

`README.md` carries one `markdown/semantic-line-breaks` error,
in the passage about a copy a killed run was removing,
and 53 warnings,
none of them on a line this round wrote.
They stood before this round at `4ecdb362c1`,
which is the commit the round started from,
and they stand on `origin/main` too.
Fixing them is not this round's task,
which is one exception in words and one control,
and a reader who lands in those lines may want a round of their own for them.
