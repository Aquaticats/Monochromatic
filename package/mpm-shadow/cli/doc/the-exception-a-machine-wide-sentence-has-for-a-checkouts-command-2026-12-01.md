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

Every call below is read from the source and none of them was run to produce the words;
what was run is the two controls that print these sentences,
named in the section "The tasks this round ran".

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

Pending:
written in the section "The README sentence" of this file's final text.

## The header of the machine-wide control

Pending.

## The control that lists every fixed-scope call

Pending.

## The assertion beside the command without `-g`

Pending.

## The tasks this round ran

Pending.

## What was not verified, and why

Pending.
