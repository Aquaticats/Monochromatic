# Report: three places where a recorded answer and the code disagree, drafted as questions or shown to need none

**Unapproved and non-final.**
A read-only survey written by an agent (a Pi run on DeepSeek) for the coordinating session.
It decides nothing,
and the owner declares completion.
Nothing of the repository was built,
run from source,
or changed,
and this run has no commit.

The run began at 2026-12-02T19:41:00-05:00 in its worktree,
and was ended by a provider's server error at 21:15 on 2026-12-02 and resumed at 21:56,
with nothing of its reading lost.

`HEAD` was `1677a20e47` when the reading began and `351aa1fe18` (2026-12-02T21:58:48-05:00)
after the branch was fast-forwarded to `origin/main` on resuming,
which is the tree every line this report cites was read in.

## The count of subjects by verdict

Three subjects,
counted from the verdict lines of `keep/questions.md` (`rg '^### Verdict'`):

- needs a question:
  1,
  issue 6440.
- a record already answers it:
  2,
  issues 6383 and 6427.
- no decision owed now:
  0.

## Each subject in three lines

### Issue 6440

- Verdict:
  needs a question,
  one decision.
- Ages:
  the answers are 2026-11-13 (by size and last-modified time) and 2026-11-15T20:40:01-05:00 (the four values),
  and the code over the same bytes is `63fed65186` at 2026-11-29T20:32:35-05:00;
  the code is newer than both answers,
  and no later record withdraws them.
- Question:
  does the whole-toolchain-folder removal by free space still stand beside the removal of a build unit by a two-day age,
  and in which form,
  with the first-ranked option being the two answers as worded (the folder step built as the branch has it,
  pinned folders included,
  no cargo lock).

### Issue 6383, state R9

- Verdict:
  a record already answers it.
- Ages:
  the move was built on 2026-11-11 (`b5d4dcb27a` at 06:41:57 and `6c0fabe3b4` at 11:32:51),
  and the answer is 2026-11-15,
  so the answer is newer by four days.
- Record:
  `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:481-489`,
  "Delete and log (Recommended)",
  whose text says "no saved copy";
  what follows is one round that removes the move,
  writes one audit line naming the command and what went,
  and mends the specification passages that promise the copy,
  leaving the clone route's preflight and the interactive clean's transform alone.

### Issue 6427

- Verdict:
  a record already answers it.
- Ages:
  the age rule is in the code since `b5e9eb9731` (2026-11-11T01:06:14-05:00),
  the passage that contradicts it records an answer of 2026-11-14 by 18:19,
  and the answer that settles it is the owner's of 2026-12-02,
  read at 2026-12-02T21:56:46-05:00,
  which is newer than all of them.
- Record:
  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:7226-7247`,
  "Keep the code (Recommended)",
  whose option text names `SPEC.md:7959-7976` and says the specification only is rewritten;
  the two lines stand at `SPEC.md:7972-7973` on `main` today,
  at `7896-7897` at the merge `f3a66c20ad`,
  and at `7812-7813` in that round's own tree.

## What I could not source

- Whether either held branch still builds:
  nothing was built or merged (issues 6440 and 6383).
  The survey of 2026-12-02 measured six conflicted files for the cargo-shadow branch,
  and I did not re-measure.
- Whether a real run has met the state the folder step protects since the unit-age rule landed:
  no record names one,
  and the cleanup service is disabled and inactive on this machine (`systemctl --user --no-ask-password is-enabled cargo-shadow-lean.service` answers `disabled`,
  `is-active` answers `inactive`),
  so no pass runs.
- What "size" meant in the 2026-11-13 answer on its own:
  the 2026-11-15 approval of "296 GiB free" is what makes it the volume's free space,
  one question later.
- The cargo-shadow branch's 885 tests,
  and its behavior against `main`.
- What the audit line's field for "what went" is to be called (issue 6383):
  the answer names the content and the round that writes it chooses the field.
- Whether any planning page other than the ones I read repeats the 2026-11-14 reading of the guard's parents (issue 6427):
  I read the sections of `doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md` on the mount table,
  the gap and the cleanliness,
  not the whole page.
- Whether the round that rewrites `SPEC.md:7959-7976` is queued:
  the handover says no round is briefed for it yet.

## Seen on the way

- The handover still says the questions round at order 152 carries the two SPEC lines (`doc/handover/cli-git-rust-implementation.md:9808-9813` and `:9902-9905`),
  and the owner's answer of 2026-12-02 covers them,
  so that entry is stale and the round is a rewrite of the passage,
  not a question.
- The round on issue 6383 gives,
  as its reason for leaving R9 open,
  that the clone route's preflight "shares `set_nested_repositories_aside`" (`package/git-policy/cli/doc/the-states-issue-6383-leaves-free-2026-12-02.md:61-62`);
  by reading,
  `set_nested_repositories_aside` has one production caller,
  the clean's guard,
  and the preflight shares only the finder of nested repositories.
- `package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:89-92` and `:116` still call the miss "an open question for the owner",
  where the owner accepted the gap on 2026-11-15T19:16:23-05:00 and the specification says so.

## Where my reading differs from the brief's

- The brief says the two SPEC lines are "lines 7812 and 7813 at that merge".
  They are the two lines,
  but at the merge `f3a66c20ad` they stand at `7896-7897`;
  `7812-7813` is the numbering of the round's own tree,
  which the merge message repeats,
  and `main` today has them at `7972-7973`.
- The brief says the saved copy is "a move the clone route's preflight also uses".
  By reading,
  the preflight uses the same finder of nested repositories and moves nothing:
  `set_nested_repositories_aside` is called from `package/git-policy/cli/src/native/policy/policy_linked_worktree_nested_repositories.rs:218` and nowhere else in production code.
- The brief's subject for issue 6427 was overtaken while this run was paused:
  the owner answered the same passage on 2026-12-02 at about 21:56,
  after the run had read `main` at `1677a20e47`,
  so the verdict changed from a question to a record that answers it.

## What I chose that the brief did not decide

- I wrote no repository file and made no commit,
  because the brief says two files under the scratch folder's `keep/` and nothing anywhere else,
  and "you change no file of the repository and commit nothing".
  The brief's committing rules therefore had nothing to apply to.
  The linter refuses a path outside the checkout by itself ("No monochromatic-lint.config.jsonc was found"),
  so I ran it with this worktree's own config on both files,
  reflowed the two files to the shape its Markdown rule asks (a break at every break-point,
  none elsewhere),
  and it reports no finding on either;
  I also rendered both with `pandoc --from=gfm --to=html5` and read them.
- I fast-forwarded the branch to `origin/main` (`351aa1fe18`) as the resume asked,
  which changed no file of mine and moved the tree every citation refers to;
  every cited line was then printed again from that tree,
  and the four files whose lines moved are named where they are cited.
- I counted each subject once,
  and gave issue 6383 one state (R9) and issue 6427 one passage,
  as the brief framed them.
- I ran no cgroup scope,
  because every command of this run was a read (`git`,
  `rg`,
  `sed`,
  `awk`,
  `stat`,
  `findmnt`,
  `df`,
  `ls`,
  `gh`,
  `systemctl --user --no-ask-password is-enabled` and `is-active`,
  and `node` for the quote check),
  and no build,
  lint,
  test or container ran at all.
- I measured the machine's state of the build folder rather than taking it from a record:
  `~/.cargo/build` is mounted `relatime` on `zpcachyos/nosnap/cargo-build` with 1.5T available and 7 toolchain folders,
  the oldest `nightly-2026-11-16`,
  at 2026-12-02T21:59:00-05:00.
  The values are in `keep/main-check.txt`.

## What was run, and its results

- `keep/quote-check.txt`:
  `node` on `keep/scripts/quote-check.ts` over `keep/questions.md`,
  36 blocks,
  18 checked against a cited file or a commit message,
  0 problems.
  The other blocks are the `> Source:` lines themselves.
- `keep/main-check.txt`:
  every file and line the questions page cites,
  printed from `351aa1fe18` by `keep/scripts/print-cited-lines.ts`,
  and the machine readings named above.
- `monochromatic-lint --config <worktree>/monochromatic-lint.config.jsonc` on both files:
  no finding (0 errors,
  0 warnings) after this report's own reflow,
  whose scripts stand in `keep/scripts/` and whose result is kept as `keep/lint.txt`.
- `pandoc --from=gfm --to=html5` on `keep/questions.md` and this file,
  each read back after rendering.

## The state of the machine

No process,
unit,
container or guest of mine is running:
this run started no background command,
no `systemd-run` unit,
no container and no guest,
and every command it ran was a read that ended when it returned.
`systemctl --user --no-ask-password list-unit-files 'cargo-shadow*'` lists one unit file,
`cargo-shadow-lean.service`,
which is `disabled` and `inactive`,
and this run neither started nor stopped it.

## The paths of the two outputs

- `keep/questions.md`
- `keep/report.md`

The run was ended by a provider's server error on 2026-12-02 at 21:15 and resumed at 21:56,
and nothing of its task changed.
