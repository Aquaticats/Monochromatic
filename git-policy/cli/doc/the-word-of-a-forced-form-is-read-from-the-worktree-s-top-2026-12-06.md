# The word of a forced form is read from the worktree's top, and an absolute one outside it is refused naming the word

Status:
unapproved and non-final.
The owner declares completion.

This page covers the round that mended the state finding M1 of the release read of `0.6.1-alpha.62` left behind,
the one its merge owner named and no run had met:
an absolute positional word of a forced `git checkout-index` was left exactly as Git typed it,
so no question anchored at the worktree's top reached the path Git writes,
and `git checkout-index --force` over such a word could write over a file the guard never judged.
The round before this one made the guard's three reads describe the worktree from its top:
`doc/the-guards-reads-describe-the-worktree-from-its-top-2026-12-06.md`.
This round reads the words of the two forms that name their own paths the same way.

## Where the words are turned, and what an absolute one met

Read on `main` at `370ccad44a`:

- `src/native/repo_read/repository_facts_entries_in_the_way.rs:124` reads the directory the command runs in
  from the facts interface's location answer and hands it to the word function of each form.
- `src/native/command/command_discard_written_paths.rs:156-161` passes every positional word of a
  `checkout-index` region to `resolved_below`.
- `src/native/command/command_discard_written_paths.rs:255-257` is what an absolute word met:
  `resolved_below` answered the word unchanged when its first byte was `/`.
- `src/native/command/command_discard_written_paths.rs:162-167` then built the written path as the region's
  `--prefix` followed by that untouched word,
  so a `--prefix=out/` region asked the guard about `out//an/absolute/path` while Git wrote
  `out/<the path from the top>`.

At this round's tip the same words are read in these two files:
`src/native/command/command_discard_written_paths_from_the_top.rs` and
`src/native/command/command_discard_written_paths_refusals.rs`.
`word_below_the_top` joins a relative word to the caller's directory as before,
and judges an absolute word against the worktree's top,
refusing one that names no path below it with the sentence in
`src/native/command/command_discard_written_paths_refusals.rs`.
`worktree_top_bytes` turns the top the location answer's identity holds into the bytes the comparison reads,
and `entries_those_forms_write_over` passes it beside the prefix.

## Git's own reading, measured

Measured with Git 2.56.1 in a throwaway repository of the round's own,
never this checkout,
every forced form given the wrapper's printed opt-out `--no-enforce-worktree` after its subcommand so that real
Git ran it,
with the person's bytes written into the file each form would replace and the entry marked
`git update-index --assume-unchanged` so that `git status` names nothing:

- `git checkout-index --force -- <the absolute path of a.txt>` wrote the index's bytes over the person's file,
  exit 0.
- `git checkout-index --force --prefix=out/ -- <the same word>` wrote `out/a.txt`,
  the index's bytes,
  exit 0.
- `git checkout-index --force -- <a word outside the worktree>` wrote nothing and ended
  `fatal: '<word>' is outside repository at '<top>'`,
  exit 128.
  A relative word that leaves the worktree (`../outside/x.txt`) answered the same.
- Git normalises an absolute word lexically before it judges it:
  `<top>/../<top>/a.txt`,
  `<top>/./a.txt`,
  `<top>/out/../a.txt` and `<top>/sub/link/../a.txt`
  (with `link` a symbolic link leading out of the worktree) each wrote the lexical remainder,
  exit 0.
- The word naming the top itself,
  and one naming a directory the index does not hold,
  wrote nothing:
  `git checkout-index: <empty or directory> is not in the cache`,
  exit 1.
- A word spelled through a symbolic link that names the top wrote the file below the top,
  exit 0:
  Git's `real_path` arm (`setup.c:80-95`,
  `abspath_part_inside_repo`) strips the link's level.
- A forced `git mv` with an absolute destination inside the worktree wrote it at exit 0,
  over a person's untracked file,
  and one outside ended `fatal: ... is outside repository at ...`,
  exit 128.

Git's source states the rule the guard now follows:
`setup.c:117-145` normalises an absolute word with `normalize_path_copy_len` and then judges it against the top
with `abspath_part_inside_repo`,
and `setup.c:147-158` ends `'%s' is outside repository at '%s'` for a word outside.

## The change

- `src/native/command/command_discard_written_paths_from_the_top.rs` is new:
  `normalized_below` normalises a word joined to a directory,
  `word_below_the_top` refuses an absolute word that names no path below the top and answers the rest,
  `last_component` is the name a directory destination keeps,
  and `worktree_top_bytes` reads the top out of the location answer's identity.
  It moved out of `command_discard_written_paths.rs` because that file stood at the linter's 300-line cap.
- `src/native/command/command_discard_written_paths_refusals.rs` is new:
  the three sentences a reading with no answer prints,
  which are a word that names no path below the top,
  a region whose option words cannot be parsed,
  and a `--stdin` region whose paths the guard never reads.
  The `--stdin` region answered `None` before,
  and the caller turned that into the same sentence;
  it answers the sentence from the same place now,
  so a reading that has no answer cannot be mistaken for one that found nothing.
- `src/native/command/command_discard_written_paths.rs`:
  both word functions take the top and answer `Result`,
  and the `--stdin` and unparsable-region sentences come from the new file.
- `src/native/repo_read/repository_facts_entries_in_the_way.rs`:
  reads the location answer once,
  takes the prefix and the top from it,
  and passes both to each form's word function.
- `src/native/command/mod.rs` names the two new modules.

No other check of the guard changed:
the tree read,
the marks listing,
the index listing and the region's own `--prefix` are as they were,
and `resolved_below`'s lexical normalisation is the same code in its new home.

## The control, red and then green

`discard::a_forced_form_given_an_absolute_path_judges_the_path_it_writes` in
`src/native/binary/binary_discard_tests.rs` was committed alone as `75f2876c86`,
before any line of the change existed,
with the fixture helper `repository_with_the_files_an_absolute_word_names`.
It types four things at a linked worktree's top:

- a `checkout-index --force --prefix=out/` over the absolute path of a tracked file,
  where the person's untracked bytes stand at `out/a.txt`;
- a forced `mv` whose destination is absolute,
  where the person's untracked bytes stand at that destination;
- a `checkout-index --force` over a word outside the worktree;
- a `checkout-index --force` over an absolute word below the top with nothing in the way,
  which must still run.

On `main`'s code it failed by name at `binary_discard_tests.rs:4059`,
its first assertion:
`the forced checkout-index wrote over the untracked file at the path its word names`,
with the index's bytes on the left and the person's on the right,
and the run's own line was
`test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1538 filtered out; finished in 1.06s`.
On this round's tip the whole of that target's `discard` module passed:
`49 tests run: 49 passed, 1492 skipped`,
and the new control,
`a_forced_form_typed_below_the_top_judges_the_paths_outside_that_directory` and
`a_forced_form_never_writes_over_an_entry_git_did_not_put_there` are `PASS` by name in it.
The same module passed before the last merge of `origin/main`,
`49 tests run: 49 passed, 1490 skipped` there,
which is the count the numbers above changed by because that merge added controls to the target.

## The checks, on a rented machine

One `c3-16-flex` machine of the round's own,
whose name began with the round's prefix,
ran the package's own rented tasks in the guide's order.
They ran after the last commit that touches code and after the last merge of `origin/main`;
every commit after them touches this page's words alone,
and no line of Rust the calls compiled changed in any of them.

- `native:rented:check` ended 0,
  and its line named the sources the machine gave its own time,
  the five sources this round changed among them.
- `native:rented:clippy` ended 0.
- `native:rented:test` with the module filters `command::` and `repo_read::` ended 0 after
  `738 tests run: 738 passed, 11807 skipped`,
  of which 321 are under `command::` and 258 under `repo_read::`.
  Neither of the two changed files of those folders has a `_tests.rs` file beside it,
  so no sidecar module's count is owed.
- `native:rented:test:binary` with the filter `discard::` ended 0 after `49 tests run: 49 passed, 1492 skipped`.
- `native:rented:test` with the filter `source_guard::` ended 0 after `272 tests run: 272 passed, 12273 skipped`.

The same four actions ran before the last merge of `origin/main` and ended 0,
with the library's `738 tests run: 738 passed, 11807 skipped` and the whole `source_guard` module's
`272 tests run: 272 passed, 12273 skipped`.
Each call's line named the sources this round changed as the sources it gave the machine's time,
which is how a green run counts here:
a call that compiled nothing would have said none changed.

That merge brought in another round's work,
and none of this round's six files was in it:
`binary_service_native_tests.rs` and `binary_support_scratch_left_behind.rs` under the executable's target,
`SPEC.md`,
and a line of `source_guard/test_waits_not_yet_bounded.txt`.
None of the six files this round changed was in it,
and the merged tree's copies of them are this round's.

A note of 2026-12-08 records that the ledger is a folder of files now,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
so the line this page names stood in the one file until that day
(see `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`).

The machine was destroyed at the end of the round,
after those calls and before the commit of this page's last words,
and a listing of the round's prefix answered that no machine begins it.

## The diff's size

Measured with `git diff --numstat origin/main...HEAD` from the repository's top level at the tip:
the Rust outside test files carries 463 lines added and 108 removed,
over five files,
of which three existed on `main`,
and `tokei` counts 437 code lines where `main`'s copies hold 370,
so 67 more code lines,
the rest of the additions being the doc comments this crate asks for.
The test file `binary_discard_tests.rs` carries 160 lines added and none removed,
and this page carries 229.

## What was not verified, and the limits

A word spelled through a symbolic link that names the top.
Git writes the file below the top,
because its `real_path` arm strips the link's level,
and this reading is lexical:
such a word names no path below the top as it is spelled,
so it is refused,
with a sentence naming the word.
The refusal loses nothing,
and a person who meant that file can write the path from the top instead.
The `Gotcha` of `word_below_the_top` states the limit beside the code.

A worktree whose top is `/` itself.
`normalized_below` drops the leading slash,
so such a top normalises to no path at all and every absolute word is refused there.
No repository of this project stands at the filesystem's root,
the refusal names the word,
and the way out is the path from the top,
which is the same word without its first slash.

A word that leaves the worktree and comes back (`../<the top's name>/a.txt` typed at the top)
is read as a relative word joined to the directory the command runs in,
as it was before this round,
and its leading `..` is kept when there is nothing before it to take back.
No Git question reaches such a word,
and Git's own answer for it is not measured here.

Windows was neither built nor run,
which is what the crate's blocks for it already say:
a path separator that is not `/` would leave every absolute word refused rather than judged,
which loses nothing.

The whole library and the whole executable target were not run whole.
The modules this round changed,
and the whole `source_guard` module,
were run by name on the rented machine.

## Choices this round made

Where the two forms' words are read.
Both read their words through one function,
because the state was measured for both:
a forced `mv` into an absolute destination wrote over a person's untracked file at exit 0 on `main`'s code too.
The way not taken is to fix `checkout-index` alone and leave `mv`'s word as Git typed it,
which is the smaller diff and leaves the same loss standing in the sibling form.

How a reading with no answer is reported.
Every one of them is a `Result` failure now,
answered by a sentence that names what could not be read.
The way not taken is to keep `None` for a `--stdin` region and let the caller make the sentence,
which is what `main` did,
and which makes two shapes of "no answer" that a caller can confuse with "nothing found".

Where the new files sit.
The word reading and the sentences are two files beside `command_discard_written_paths.rs`,
named for what each holds,
because that file stood at the linter's 300-line cap and one file of both roles would cross it.
The way not taken is to thin that file's doc comments to fit the change,
which the repository's line rules refuse.
