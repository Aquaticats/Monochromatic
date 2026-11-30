<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-gitfile-reads-trim-what-git-trims-and-the-two-controls-exist
KIND: fix
ISSUES: 6411
TITLE: Every reader of a linked worktree's .git file answers the path Git answers, and the two controls the review found missing are written and shown red
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/repo_read/git_directory_roots.rs :: The pointer is read as a plain file, so a name swapped for a pipe after the look above is refused at once rather than waited on (`git_directory_roots_tests`).
QUOTE: package/git-policy/cli/src/native/landing/held_push_release_wakes_the_service.rs :: A record a command settles here is one the service learns nothing about from the queue, and the values it was given live in the service's memory alone (`service_push_programs_held_in_memory`). Best effort, as the wake is.
QUOTE: package/git-policy/cli/src/native/landing/held_push_release_wakes_the_service_tests.rs :: No control constructed `AskTheService`,
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A guard counts once it is shown failing without its code: commit the control, take the guarded line out, run, restore (`AGENTS.md`'s GFP).
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
REPORT: Git's own rule for that file with the version and lines, each reader's answer beside Git's for a git directory whose name ends in a space, what each control proves and its red, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
A linked worktree keeps no Git directory of its own:
its `.git` is a plain file holding one line,
`gitdir: <path>`,
which is how Git finds the administrative directory of a worktree made with `git worktree add`.
Five places in the wrapper read that file,
strip the `gitdir:` prefix and `.trim()` the rest,
which takes a trailing space off a path that may end in one.
The readers today:
`src/native/repo_read/git_directory_roots.rs:60` (in `git_directory_of`,
line 57),
`src/native/worktree/worktree_snapshot_ahead_job.rs:98`,
`src/native/worktree/worktree_convert_candidate.rs:105`,
`src/native/subvolume/subvolume_command.rs:127` (which trims the whole file before the prefix),
and `src/native/worktree/worktree_trash_dispose_the_worktree_is_the_recorded_one.rs:126`.

What the issue saw,
in its own words:

> What happens (read,
> not run):
> several readers of a linked worktree's `.git` file call `.trim()` after `strip_prefix("gitdir:")` ... If Git strips only line ends from that file,
> a git directory whose name ends in a space is read as a different path by the wrapper than by Git.
>
> Two controls are also missing,
> both noted by the reviewer of the fix for issue 6336:
> the function `git_directory_of` has no controls of its own,
> and `AskTheService::forget_programs` still has no control of its own ... No failure has been observed.

So both halves are readings and neither was run:
the trim may or may not be a wrong-path defect (Git's own rule decides it),
and two behaviours have no control.

The wrapper reads that file as a plain file already,
"The pointer is read as a plain file,
so a name swapped for a pipe after the look above is refused at once rather than waited on (`git_directory_roots_tests`).",
and `src/native/repo_read/git_directory_roots_tests.rs` exists now with three controls
(a `gitdir:` file,
a `.git` that is a named pipe,
and a `commondir` that is a named pipe),
so the issue's "no test file" is stale while the two missing controls it names are not.

## Your task

One thing:
what Git itself does with that line,
and the wrapper's readers and their controls made to follow it.

1. Read Git's own reader before anything else:
   `read_gitfile_gently` in Git's `setup.c`,
   at the version this package is tested against (pacman's current `git` in the gate image,
   `package/git-policy/cli/native-test-base.Containerfile`),
  and the writer beside it (`builtin/worktree.c`) that produces the line.
  Quote the lines you rely on and name the version;
   a rule read from memory is not a source.
2. Build the fixture the issue asks for:
  a worktree whose Git directory name ends in a space,
  and,
   if Git's own writer allows them,
   a name ending in a tab and one holding a newline.
  Ask real Git for its answer on each tree (`git rev-parse --git-dir`,
   `git rev-parse --absolute-git-dir`,
   and a command that uses the worktree),
  and ask each of the five readers for its answer on the same tree.
  Put the two answers side by side in your report,
   before and after any change.
3. Then change what the comparison shows:
   where Git trims only the line end,
   the wrapper trims only what Git trims (`\r\n` handled as Git handles it),
   at every one of the five places and at any other reader a search finds;
  where the comparison shows the trim is harmless,
   the trim stays and a control pins Git's own answer with the reason beside it.
  Say of each of the five places which it is,
   and why.
4. The two controls the review found missing,
   each red first:
  - a control of `git_directory_of` itself,
    in `repo_read/git_directory_roots_tests.rs` beside the three there;
  - a control of `AskTheService::forget_programs` (the trait's method at `landing/held_push_release_wakes_the_service.rs:83`,
    its implementation at line 188),
    which is worth one because of what the seam is for:
    "A record a command settles here is one the service learns nothing about from the queue,
    and the values it was given live in the service's memory alone (`service_push_programs_held_in_memory`).
    Best effort,
    as the wake is."
  The order control's doc still says "No control constructed `AskTheService`,"
    and that sentence follows the new control.
5. Every sentence of `SPEC.md`,
   `README.md` and a module doc that describes how that file is read,
   or what `forget_programs` does,
   checked against the code you leave and corrected where it differs.

## What the build has to meet

- The comparison is the evidence,
  not a claim:
  each reader's answer beside Git's own,
  for a Git directory name that ends in a space,
  before and after the change.
  Where a case cannot be made on this host (a name Git refuses to write,
  a file system that will not hold it),
  say so and leave it as a named open item with the check that would close it.
- Each new control is shown red first,
  and the red output is in your report:
  "A guard test proves nothing until shown to fail:"
  with the code it guards removed,
  the control must fail,
  and "A guard counts once it is shown failing without its code:
  commit the control,
  take the guarded line out,
  run,
  restore (`AGENTS.md`'s GFP)."
- A control's red names the behaviour it guards:
  the reader's own answer,
  or the forget that reaches no service.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  and the modules of the files you changed through `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints>`,
  naming each `test result` line,
  threaded as the guide says.
  `repo_read::git_directory_roots` and `landing::held_push_release_wakes_the_service` are two of them,
  and the guide's rule that a module runs threaded is why.
- A control that starts a child or a service runs with a runtime directory of the round's own and no session bus address
  (`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md`).

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- Git's own rule for that file,
  quoted,
  with the version and the lines;
- each of the five readers,
  Git's answer and the reader's answer for a name ending in a space,
  before and after,
  and which case you could not make;
- each new control,
  what it guards,
  and its red and then green,
  with both `test result` lines;
- the sentences you corrected,
  and the doc comment that stopped saying no control constructed `AskTheService`;
- what you did not verify,
  and why.
