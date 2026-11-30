<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-conflicted-file-saving-code-and-its-pages-are-gone
KIND: refactor
ISSUES: 6430
TITLE: The copy-saving code no production path calls is removed with its controls, its ledger line and the sentences that describe it
CPU: 800
MEMORY: 24G
QUOTE: doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md :: It does not mean that the wrapper saves a copy of everything and lets the command run.
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: Before you delete one as unused, search every branch on origin for its name (`git grep <name> $(git for-each-ref --format='%(refname)' refs/remotes/origin)`).
QUOTE: package/git-policy/cli/SPEC.md :: the days after which a saved copy of a conflicted file is removed.
QUOTE: AGENTS.md :: Delete what is superseded unasked, everywhere it lives (branches, worktrees, units, briefs, scratch), once its content is shown to live elsewhere; unshown: keep it and say why.
REPORT: what each of the three held branches still calls, what you kept and why, each symbol and control removed with the search that proved nothing calls it, every sentence removed or kept with its path, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
Until 2026-11-13 its guards could save a copy of a person's conflicted file and let the command run.
The owner's rule of 2026-11-12 replaced that behaviour with refusals:
"It does not mean that the wrapper saves a copy of everything and lets the command run."
The change that made the refusals landed as `63b55a57d0` (2026-11-13),
and after it the function that saved those copies,
`save_copies` (`src/native/conflict/conflict_sides.rs:155`),
had no caller outside tests.
It is still there,
with the types it returns (`SavedCopy`,
`SaveFailure`),
the directory helpers beside it
(`fresh_saved_directory`,
`fresh_directory`),
its controls,
and sentences of `SPEC.md` that describe saving a copy.

What the issue saw,
in its own words:

> After it,
> `save_copies` in `package/git-policy/cli/src/native/conflict/conflict_sides.rs` had no caller outside tests (counted with `rg` on 2026-11-13 at 23:06),
> and the specification still described that machinery.
> The unused functions,
> their tests and every sentence of `SPEC.md` and `README.md` that describes saving a copy for a typed command are to be removed.
>
> The removal run that was queued on 2026-11-13 left no branch,
> so the work was not done.
> `SPEC.md` still speaks of the answer "Save a copy first" (line 162) and of "the days after which a saved copy of a conflicted file is removed" (line 565).
>
> Whatever a branch not yet in `main` still calls is kept.
> A search of the tips of the three held branches the draft names found the function called from production code on two ... Those branches are to be read first,
> and their fate (merge or close) decides how much of the removal stays unwritten.

Two of the issue's own readings are stale,
and the work follows what the tree shows:
`SPEC.md:162` records the owner answer "Save a copy first" as the answer the later one supersedes,
so it is a history and not a description of behaviour;
and `SPEC.md`'s sentence about "the days after which a saved copy of a conflicted file is removed" (line 592 today) belongs to the `discardedCopies` settings,
which still govern the copies a `git clean` audit records,
so it is not a sentence to delete.

The three branches still exist on origin and two of them still call the function,
so the first step is the search the package's guide requires before anything is deleted:
"Before you delete one as unused,
search every branch on origin for its name (`git grep <name> $(git for-each-ref --format='%(refname)' refs/remotes/origin)`)."

## Your task

One thing:
the copy-saving machinery that nothing in production calls is gone,
and no page describes behaviour the wrapper no longer has.

1. Search every branch on origin for each name you would remove,
   by the guide's command,
   and write the answer into your report:
  `save_copies`,
   `SavedCopy`,
   `SaveFailure`,
   `fresh_saved_directory`,
   and any helper only they reach.
  Name each branch that calls one from production code,
   with the file and the line,
   and what its caller is for.
  The issue's own check found the two branches
  `fix/git-policy-cli-exempt-repository-saves-untracked-files-and-nested-repositories-before-it-discards`
  and `fix/git-policy-cli-fast-forward-merge-and-pull-carry-what-a-diverged-merge-carries`
  calling it from `abort_discard_guard.rs` and `conflict_side_guard.rs`,
   and the third branch not calling it at all.
2. Decide by what you found:
  - a name no branch calls,
    and nothing on `main` calls,
    is removed with the controls that test it;
  - a name a branch still calls from production code is kept,
    and your report says which branch,
    which caller,
    and what the branch's work is,
    so the coordinating session can decide the branch's fate with that in front of it.
  The `--no-enforce-*` refusal is the behaviour;
    a helper that only a superseded save path reached is not.
  "Delete what is superseded unasked,
    everywhere it lives (branches,
    worktrees,
    units,
    briefs,
    scratch),
    once its content is shown to live elsewhere;
    unshown:
    keep it and say why."
3. The pages,
   sentence by sentence,
   and each one checked against the code you leave:
  - `SPEC.md`:
    what it says a typed command does with a conflicted file,
    and every sentence about saving a copy for one;
  - `README.md`:
    the same,
    including what it says of the `discardedCopies` settings,
    which stay and are not the save;
  - the module docs of `src/native/conflict/` that describe the save;
  - `src/native/source_guard/items_nameable_from_outside_release.txt`,
    which holds one line per published name and must lose the line of each name you remove,
    in the same commit.
  The historical records (`doc/decision/`,
    `doc/planning/`,
    a dated troubleshooting record) keep their text:
  they say what the owner answered and what the wrapper did then.
4. Where a control of the removed code is the only proof of something that still happens (the audit line,
   the folder of copies a `git clean` records,
   the pruning by age and size),
   that proof is kept and moved to the code that still does it,
   and your report names it.
  Where a control exists only for the removed function,
   it goes with it.

## What the build has to meet

- The search's answer is the evidence for every deletion,
  and it is in your report with the command that produced it.
- Nothing the wrapper prints or does changes for a person:
  the refusals,
  their `--no-enforce-*` opt-out and their words are the same before and after,
  and the report says how you know (the controls of the refusing paths that still pass).
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  the modules of the files you changed through `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints>`,
  and the whole `source_guard` module,
  which a change to Rust under `src/native/` owes and which the published-name list is checked by,
  naming every `test result` line.
  `conflict::conflict_sides` and `conflict::discarded_prune` are two of the modules.
- `mise run //package/git-policy/cli:lint:monochromatic-lint` (or the repository's linter from your worktree's root) reports no finding on a line you wrote,
  and no `rust/max-lines` finding on a file whose removal you shortened.
- A file you leave at or under the package's own line budget,
  and the folder's `uses/` links agreeing with its code.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- the search's answer,
  branch by branch,
  for every name,
  with the caller and line each branch holds;
- each name you removed,
  with what proved nothing calls it,
  and each name you kept,
  with the branch and caller that keep it;
- each control removed or moved,
  and the proof a moved one still gives;
- each sentence removed,
  kept or corrected,
  with its path,
  and why a historical record kept its text;
- every `test result` line and the linter's answer;
- what you did not verify,
  and why.
