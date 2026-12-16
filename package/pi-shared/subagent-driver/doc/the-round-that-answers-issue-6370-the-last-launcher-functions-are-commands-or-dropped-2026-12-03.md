# The round that answers issue 6370: the last launcher functions are commands of this package or are dropped with their reasons

Unapproved and non-final.
Written by the round itself,
which is an agent;
the owner declares completion.
Every claim about behaviour below says what it rests on:
a real invocation of a command of this branch,
the producer's source,
or a stand-in.

## What this round was asked for

Issue 6370 (`gh issue view 6370`):
"Each remaining scratch function that coordinating sessions use to launch,
watch and clean up Pi runs becomes a tested command of `package/pi-shared/subagent-driver`,
and the scratch copy is then deleted."
Its own "What would count as done" asks three things of the round:
every function in its list is a package command with tests or is dropped with its reason,
the scratch scripts are deleted,
and the first real batch started only through the package confirms the switch.

The last clause is the session's:
a real batch is started by the queue the session holds,
never by a round,
so the round leaves that clause open.

## The list answered item by item

The list is the issue's own "Not ported" sentence,
seven items,
each answered below from this branch's tree.
An item's line numbers are the ones this branch holds.
The tools of the 2026-12-02 batch round are marked as that round's own answers:
they came in `45152af77e` ("the tools that start,
hold and wait for rounds are commands of the package").

### Already a command before this round

- `start-pi-runs-from-a-batch-list`:
  `package/pi-shared/subagent-driver/mise.toml:87`,
  the command in `src/start-pi-runs-from-a-batch-list.ts`.
- `start-a-batch-in-its-own-unit`:
  `mise.toml:115`,
  `src/start-a-batch-in-its-own-unit.ts`.
- The eight tools of the 2026-12-02 round,
  each with its `mise.toml` line and its module:
  `start-held-batches-at-the-writers-pace` (`mise.toml:127`,
  `src/start-held-batches-at-the-writers-pace.ts`,
  test `src/start-held-batches-at-the-writers-pace.unit.test.ts`),
  `start-batches-in-turn-and-say-which-rounds-did-not-start` (`mise.toml:131`,
  `src/a-batch-started-in-turn.unit.test.ts`),
  `say-whether-a-held-batch-may-start-this-pass` (`mise.toml:135`,
  `src/whether-a-held-batch-may-start-this-pass.unit.test.ts`),
  `name-held-batches-the-pool-refuses-past-one-pass` (`mise.toml:139`,
  `src/held-batches-the-pool-refuses.unit.test.ts`),
  `hold-a-batch-until-every-named-round-has-merged` (`mise.toml:143`,
  `src/hold-a-batch-until-every-named-round-has-merged.unit.test.ts`),
  `wait-for-the-rounds-a-session-acts-on` (`mise.toml:147`,
  `src/wait-for-the-rounds-a-session-acts-on.unit.test.ts`),
  `resume-one-ended-round-with-a-note-from-the-session` (`mise.toml:151`,
  `src/a-resume-of-one-ended-round.unit.test.ts`),
  `write-a-prompt-and-its-batch-entry-from-a-frame` (`mise.toml:155`,
  `src/frames-of-a-round.unit.test.ts`).
- `remove-finished-worktrees` (`1d44c82185`),
  which answers the list's worktrees item:
  `mise.toml:111`,
  and the sentence below on what it leaves alone.

### Built by this round

- The whole final report from a session file:
  `print-the-whole-final-message-of-a-run`,
  `mise.toml:175`,
  `src/print-the-whole-final-message-of-a-run.ts` over `src/whole-final-message-of-a-run.ts`.
  Before this branch the package read the head of a run's last message out of its summary,
  which the driver cuts to 900 characters,
  and the whole message of a review only
  (`src/last-message-of-a-review.ts`).
- Finished branches an integration lacks:
  `list-unmerged-branches-of-finished-rounds`,
  `mise.toml:179`,
  `src/list-unmerged-branches-of-finished-rounds.ts` over `src/unmerged-branches-of-finished-rounds.ts`.
  A search of `src/` and `mise.toml` for a listing of unmerged branches found nothing before this branch.
- Sending one note to runs:
  `send-a-note-to-each-run-named`,
  `mise.toml:183`,
  `src/send-a-note-to-each-run-named.ts` over `src/a-note-put-in-a-runs-inbox.ts`.
  The package delivered notes from an inbox and published none
  (`src/watch-pi-run.ts`),
  so every session wrote the entry by hand.
- Inbox-note delivery and its check:
  the delivery is the driver's own
  (`src/watch-pi-run.ts:163` writes the feed's `inbox` line),
  and its check is `list-the-notes-a-run-was-sent-and-whether-pi-took-each`,
  `mise.toml:187`,
  `src/list-the-notes-a-run-was-sent-and-whether-pi-took-each.ts` over `src/notes-a-run-was-sent.ts`.
  No command read that line back before this branch.

### Dropped, with the sentence written and where it stands

- Worktrees holding local-only work:
  answered by `remove-finished-worktrees` and not built again.
  `src/finished-worktrees.ts:498` keeps a worktree whose `git status` holds anything,
  with the reason `it holds uncommitted work (N entries)`,
  and the README's section "`remove-finished-worktrees`" says the same at line 2988.
  The README's section "The functions issue 6370 lists,
  and who owns each" writes it out.
- Cleaning build trees of ended runs:
  dropped,
  and the sentence stands in the README under that heading.
  The owner is `package/cargo-shadow/cli`,
  whose section "Keeping the build folders lean" removes the tree of every workspace that is gone under the bar
  that package keeps for its own removals.
  What this package owns is the clean that belongs to a removal:
  `remove-finished-worktrees --clean-folder=target --clean-word=cargo --clean-word=clean`.
- Rescue snapshots:
  dropped,
  and the sentence stands in the README under that heading.
  The owner is `package/git-policy/cli`,
  whose `src/native/worktree/worktree_removal_rescue.rs` takes the snapshot before `git worktree remove` runs and
  settles it later;
  the removal here runs the `git` the launcher has already asked to be that wrapper,
  so the program that owns the snapshot takes it.

## The controls

Each control is a test file of the branch.
The three command test files were committed before the commands existed (`bacd67d957`),
so each was red on that commit and green on the next (`bd285f6c0a`).

- `src/whole-final-message-of-a-run.unit.test.ts`,
  8 tests:
  the message longer than the 900 characters the summary keeps is printed whole,
  a run whose summary names no session is one line and a `1` status,
  a session holding no assistant message says so,
  a summary another tool wrote is named as holding no JSON,
  and the `--agent` and `--run-folder` readings and their refusals are each run.
  Red before the command existed:
  `Cannot find module` naming `src/print-the-whole-final-message-of-a-run.ts`.
- `src/unmerged-branches-of-finished-rounds.unit.test.ts`,
  6 tests,
  with `git` a stand-in on a `PATH` of the test's own:
  a finished round whose branch no merge names is printed,
  a round the integration merged is not,
  a round still going and a round no prompt names a branch for are each answered as the command says,
  a resume's prompt is read once,
  and a fetch that failed is one line and still reads the merges the last fetch left.
- `src/a-note-and-its-delivery.unit.test.ts`,
  7 tests:
  the note lands under its own name and no dot name is left,
  a run whose `feed.jsonl` is not there is refused,
  the runs that take the note and the one that refuses it are each named,
  a name with a leading dot and a name holding `/` are refused,
  the feed's own `inbox` line is read as taken or kept,
  a note still standing in the inbox prints as waiting,
  and both commands refuse a line that names no run.
- `src/launcher-tools-reads.unit.test.ts`,
  11 tests over the module surface in `src/index-of-launcher-tools.ts`:
  the branches a command cannot reach,
  such as a feed line no tool wrote,
  a note record another tool left,
  and a resume's prompt file.
- `src/tasks-hand-every-word-to-their-command.unit.test.ts` gained the four tasks,
  so each is run through `mise` and each answers `--help` with its usage line and a zero status.

## What was run, and what each answered

All of it in `mise run` tasks of the package,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`:

- `lint:types`:
  exit 0,
  three times
  (before the first merge of `main`,
  after it,
  and on the final tree).
- `lint:oxlint`:
  exit 0 with `Found 0 warnings and 0 errors`,
  after the round's own files were brought to it,
  and once more through `lint` after the last merge of `main`.
- `test:unit`:
  exit 0 with 400 `[PASS]` lines and no `[FAIL]` line,
  run once on the tree before the first merge of `main`,
  once after it,
  and once on the final tree,
  each time on a tree the run before it did not measure.
- Each of the five test files above alone:
  exit 0,
  the whole of each in its own run.
- `format:oxlint`:
  exit 1 on its first run,
  before the four commands' own style findings were mended,
  and the fixes it applies were then applied by hand and rechecked with `lint:oxlint`.
- `monochromatic-lint`,
  the repository's linter,
  on every file this round changed:
  18 files exit 0,
  and `README.md` exit 1 at first,
  with 19 lines carrying an error and 41 carrying a warning.
  After the two fix commits it exits 0 with 0 errors and 41 warnings,
  which is exactly what `origin/main`'s copy of the file reports,
  and every one of those 41 stands on a line `origin/main` already holds,
  which a script checked by asking `git show origin/main:...README.md` for each line the linter named.

## What this round changed, in size

Lines added and removed outside test files:
+2445 -3,
by `git diff --numstat origin/main..HEAD -- package/pi-shared/subagent-driver`,
this page's 269 lines counted among them,
and the test files add +1337 lines.
Of those,
the README gains the four commands' sections and the section on the items this package does not build,
and `mise.toml`,
`package.json` and `rolldown.node.config.ts` gain one entry each per command.

## The scratch folders and scripts that are now unused

They are named here and deleted by the coordinating session,
never by a round:

- `~/temp/agent/briefs-script-of-2026-11-29/start-held-batches-at-the-writers-pace-several-a-pass.sh.txt`,
  `start-batches-in-turn-and-say-which-rounds-did-not-start.sh.txt`,
  `whether-a-held-batch-may-start-this-pass.py`,
  `wait-until-a-held-batch-has-waited-past-one-pass.py`,
  `hold-a-batch-until-every-named-round-has-merged.py`,
  `wait-for-the-rounds-the-session-acts-on.py`,
  `resume-one-ended-round-with-a-note-from-the-session.py`,
  and `brief-a-wrapper-round-from-a-kept-prompt.py`,
  each replaced by the command of the same name in the 2026-12-02 round's record
  (`doc/the-round-that-answers-issue-6893-the-round-tools-become-commands-of-the-package-2026-12-02.md`);
- the same folder's hold and start scripts,
  which are its `hold-round-*.sh.txt` and `start-the-round-*.sh.txt`,
  and its `keep-the-merge-toolkits-and-kept-evidence-from-the-day-old-cleaner-2026-12-02.sh.txt`,
  whose work `hold-a-batch-until-every-named-round-has-merged`,
  `wait-for-the-rounds-a-session-acts-on`,
  and `resume-one-ended-round-with-a-note-from-the-session` now do;
- the stopgap unit `keep-the-coordinating-sessions-scratch-tools-from-the-day-old-cleaner-2026-12-02`,
  which exists only while those files are what runs.

No script of that folder reads a run's whole report,
lists unmerged branches,
publishes a note or checks one:
those four were the session's hand work,
and they are the commands this round built.

## Which commit of `main` this work rests on

This branch is `main` at `1d9784d16b` (2026-12-04T02:20:59-05:00) plus its own commits,
and `git merge-base --is-ancestor origin/main HEAD` answers on the tree the report was written from.

## What this round did not verify

- A real batch started only through the package:
  the issue's last done-means,
  which is the session's own and no round's.
- A real run steered by `send-a-note-to-each-run-named` and read back by
  `list-the-notes-a-run-was-sent-and-whether-pi-took-each`:
  both commands were run against throwaway run folders holding the feed lines the driver writes,
  and no live Pi took a note this round.
- `list-unmerged-branches-of-finished-rounds` against a real `origin` and a real night of rounds:
  its merges were read from a stand-in `git`,
  so what it reads on a real repository rests on the reading `src/rounds-that-merged.ts` makes,
  which is the one a hold already used.
- `print-the-whole-final-message-of-a-run` on a real session file of a real round:
  the session files it read were made by the test,
  with the shape `src/last-message-of-a-review.ts` already parses.
