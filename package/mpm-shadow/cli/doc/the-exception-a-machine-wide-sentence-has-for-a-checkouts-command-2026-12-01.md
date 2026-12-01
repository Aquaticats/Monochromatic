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

The scan is over the shipped source only:
`src` holds 329 `.rs` files,
239 of which the scan reads after skipping the 90 named `*_tests.rs`,
which are the test modules the crate mounts under `#[cfg(test)]`.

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
`markdown/semantic-line-breaks` at line 2995 of the file before this round (line 3005 after it),
which stood on `main` before the round,
in the passage about a copy a killed run was removing:
it is not on a line this round wrote,
and this round did not touch it.
The whole output of both runs is kept,
as `readme-lint-errors-at-base-4ecdb362c1.jsonl` and `readme-lint-after-the-exception-sentence.jsonl`,
and a script compared them by shifting every base finding below the insertion by ten lines:
the two lists are equal,
and no finding is a shifted base finding's absence.

## The header of the machine-wide control

Pending.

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

Pending.

## What was not verified, and why

Pending.
