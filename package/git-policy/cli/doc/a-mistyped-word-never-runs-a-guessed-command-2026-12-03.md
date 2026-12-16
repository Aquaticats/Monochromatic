# A mistyped word never runs the command Git guessed

Status:
unapproved and non-final.
The owner declares completion.
This page records state R12 of issue 6383,
"A mistyped word is never corrected into a discarding form",
which the page `the-states-issue-6383-leaves-free-2026-12-02.md` leaves open.
Written on 2026-12-03 by the round on branch
`fix/git-policy-cli-a-mistyped-word-is-never-corrected-into-a-discarding-form`.

## The state, in plain words

A word that resolves to no command was forwarded to real Git unchanged,
and nothing in the crate switched Git's autocorrection off.
So in a repository,
or with a `-c` of the person's own,
whose `help.autocorrect` is `immediate` or a number,
Git ran the command it guessed:
`git rset --hard` became `git reset --hard`,
and the guard was never asked about it.
Nothing was refused and no audit line was written.

What `main` did before this round:

- `package/git-policy/cli/src/native/invocation/entry_forward_action_planning.rs`
  forwarded the caller's arguments unchanged for `Route::Unresolved`
  (`Route::Direct | Route::ShellAlias | Route::Unresolved | Route::Unread => arguments`);
- the guard left such a word to Git,
  because the resolver names no command the guard can read
  (`guarded_forwarded_command.rs`,
  the `let Some(command_git_runs) = ... else` branch);
- `rg -n 'autocorrect' package/git-policy/cli/src` printed nothing:
  no `-c` of the wrapper's and no reading of the setting.

No real run has met the state.
The survey row says `Records: none of a loss`,
and the search of the issue list for `autocorrect mistyped command`,
made on 2026-12-03,
returned nothing.
What is lost when it is met is whatever the guessed command discards.

## What Git 2.56.1 itself answers

Measured on 2026-12-03T22:37:09-05:00 with Git 2.56.1,
in a throwaway repository holding one commit and one uncommitted edit of `tracked.txt`,
with the word `rset`.

`help.autocorrect=immediate`:
exit 0,
standard output `HEAD is now at <the fixture's own first commit> first`,
and the uncommitted edit gone.
Its standard error was exactly:

```text
WARNING: You called a Git command named 'rset', which does not exist.
Continuing under the assumption that you meant 'reset'.
```

`help.autocorrect=3` (three tenths of a second):
exit 0,
the same standard output,
the edit gone,
and its standard error was exactly:

```text
WARNING: You called a Git command named 'rset', which does not exist.
Continuing in 0.3 seconds, assuming that you meant 'reset'.
```

`help.autocorrect=0`:
exit 1,
standard output empty,
the edit standing,
and its standard error was exactly:

```text
git: 'rset' is not a git command. See 'git --help'.

The most similar command is
	reset
```

`help.autocorrect=never`:
exit 1,
the edit standing,
and its standard error was exactly:

```text
git: 'rset' is not a git command. See 'git --help'.
```

So `0` is the spelling this wrapper uses:
Git runs nothing and still names the command it guessed,
where `never` takes the suggestion away from the person.

## The shape chosen

The control of this round was committed before the code that guards it,
so this section is the shape the mending commit adds.
One `-c help.autocorrect=0` is written after the caller's own global options,
and before the command word,
for the one route whose word names no command at all.
`ResolvedCommand::missing_word`,
in `package/git-policy/cli/src/native/invocation/forwarded_command.rs`,
says whether the route is that one,
and `without_autocorrection`,
in `package/git-policy/cli/src/native/invocation/forwarded_command_without_autocorrection.rs`,
writes `-c help.autocorrect=0` between the two halves of the argument list.
The option lives in a file of its own because `forwarded_command.rs` held 290 code lines
by `tokei` before this round and the linter's limit is 300.

Why this shape:

- the setting is a command-line option,
  so Git's own precedence gives it the last word over both the repository's configuration
  and a `-c` of the person's own,
  without the wrapper touching either;
- it is written only for a word the resolver proved names nothing:
  no built-in,
  no installed `git-<word>` and no alias;
  a command Git does resolve keeps its exact argument list;
- it never reaches `Route::Alias` or `Route::ShellAlias`,
  so no alias is expanded or run differently;
- Git's own error and suggestion stand,
  so the person still learns the word Git guessed.

What it deliberately leaves unchanged:

- a `!` shell alias,
  and the owner's answer of 2026-12-02 that keeps the plain `!git` spelling judged,
  so `guarded_forwarded_command.rs` is not touched;
- the `--f` forms,
  which are their own state;
- the wrapper's hook switches;
- every command Git resolves,
  whose argument list is untouched;
- a word Git refuses as an alias (an alias loop,
  a malformed value,
  a value that changes the environment),
  which `missing_word` leaves false.

## The controls

The controls live in one file:
`package/git-policy/cli/src/native/binary/binary_autocorrection_tests.rs`.
Each one runs real Git directly first,
in a repository of its own,
as the positive control that the setting really discards the edit.

- `a_mistyped_word_is_never_corrected_into_a_discarding_form`:
  the repository's configuration sets `help.autocorrect=immediate`;
- `a_callers_own_autocorrection_option_never_runs_the_guess`:
  the caller writes `-c help.autocorrect=immediate`;
- `a_numeric_autocorrection_setting_never_runs_the_guess`:
  the repository's configuration sets `help.autocorrect=3`.

Each asserts that the edit stands,
that the command exited nonzero,
that nothing was printed on standard output,
and that Git's own words name the mistyped word and the command it guessed.

The control was committed before the code it guards.

## What the controls showed

Measured on one rented `c3-16-flex` machine on 2026-12-03,
with `mise run //package/git-policy/cli:native:rented:test:binary`.

On the tree the controls were committed to,
before any mending code,
they ran three tests and all three failed:
each reported `the wrapper ran the guessed command and discarded the edit`,
with the file's bytes `BASE` where `USER DATA` was wanted.

With the mending code the same three run and all three pass,
and `mise run //package/git-policy/cli:native:rented:test -- <machine> invocation::forwarded_command`
ran the 31 controls of the module that resolves a command and passed all 31.
The executable's `autocorrection` and `alias_expansion` modules ran 16 controls,
and all of them passed on the merged tree.
The modules that build a resolved command by hand ran 462 controls,
and all of them passed.

The whole `source_guard` module ran too,
and it holds one failure this round did not cause.
`test_children_owned_tests::no_test_file_starts_a_child_it_does_not_own`
reports that the ledger still names five sites of
`binary/binary_zfs_holder_scan_guest_tests.rs` where the file holds four,
because `97f75a11f7` on `main` started one of them through
`crate::test_process_owner::spawn_owned` and left its ledger line.
This round touches neither the file nor the ledger,
so the guard answers the same on `main`.
