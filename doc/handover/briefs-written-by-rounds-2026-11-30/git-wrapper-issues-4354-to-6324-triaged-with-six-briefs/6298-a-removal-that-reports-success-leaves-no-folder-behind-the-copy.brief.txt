NAME: git-policy-cli-a-removal-that-reports-success-leaves-no-folder-behind-the-copy
KIND: fix
ISSUES: 6298
TITLE: A worktree removal that reports success ends with the folder gone, or says it could not remove it and why
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/README.md :: Another process that replaces or relinks directories of the new worktree while this runs is a risk the person accepts by using the command: only the cheap checks (no followed links, identities compared on opening) guard against it.
QUOTE: package/git-policy/cli/README.md :: A tree whose only trouble is entries missing from it is the shape a removal left: the wrapper writes a record of the worktree, its registration and its path before it deletes the first entry, and the same unforced command reads it and finishes the removal, so a command killed in that pass costs the person one more run of what they typed.
QUOTE: package/git-policy/cli/README.md :: The record is kept in the repository's work directory, so a service that was not running when you added the worktree relinks it the next time it runs for that repository.
QUOTE: package/git-policy/cli/README.md :: When no service can be reached at all (a session with no user service manager, such as a container), the add relinks the worktree itself, which is what every release before this one did.
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
REPORT: what you found writing into the folder after the removal's own pass, shown by a control and not by reading alone, with the writer's code path named; the run shape that makes it common and how many runs of each arm; the line a person reads when a removal cannot finish, whole; what changed and where; each control red and then green; the two old fix branches' relation to what you built; what you did not verify, and why
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`. Its `git worktree add` copies the
main checkout's Git-ignored state into the new worktree (`package/git-policy/cli/src/native/worktree_copying/`), and its
`git worktree remove` takes a worktree's folder with its registration, deleting a subvolume root when the folder is one
(`package/git-policy/cli/src/native/worktree/worktree_remove.rs`, `worktree_remove_operations.rs`).

On 2026-11-13, twice out of about eight runs, a script in a throwaway clone on btrfs saw `git worktree remove --force
<path>` report success and leave the folder behind, holding `node_modules/.pnpm-store/v11` and nothing else, and the next
`git worktree add --detach <same path> <commit>` then failed with Git's own `fatal: '<path>' already exists`.
`git worktree list` showed the worktree gone both times; only the folder stayed.
The issue's guess, in its own words and marked as a guess, is that the ignored-state copy was still writing when the removal
ran and recreated the folder after Git deleted it, and it says it did not read the wrapper's source for that.
A comment on the issue reports a matching sighting on release `0.6.1-alpha.10` (2026-11-11), where the removal printed
Git's `failed to delete ...: Directory not empty`, dropped the registration and left the folder, with a package written into
it minutes later.
The issue's own expectation is the requirement: after a `git worktree remove` that reports success, the folder is gone, or
the command says that it could not remove it and why.

What `main` holds today about the two writers the issue's guess points at:

- The copy is no longer made only inside the add. An add that was interrupted records what it owes, and a copy it still owes
  is made by the first command run in that worktree (`worktree_copying/worktree_copy_owed_copy.rs`), under the same
  ceiling.
- The relink of a new worktree's package state is handed to the commit service, and the add does it itself only when no
  service can be reached: "The record is kept in the repository's work directory, so a service that was not running when you
  added the worktree relinks it the next time it runs for that repository." and "When no service can be reached at all (a
  session with no user service manager, such as a container), the add relinks the worktree itself, which is what every
  release before this one did." (`README.md:3931` to `3935`).
- The removal finishes a tree it left, but only from a record its own pass writes, which is the removal's own interruption
  and not a writer filling the folder: "A tree whose only trouble is entries missing from it is the shape a removal left: the
  wrapper writes a record of the worktree, its registration and its path before it deletes the first entry, and the same
  unforced command reads it and finishes the removal, so a command killed in that pass costs the person one more run of what
  they typed." (`README.md:1361`).
- The one sentence on `main` about another process writing into a worktree while the wrapper works on it is the copy's own,
  and it accepts the risk: "Another process that replaces or relinks directories of the new worktree while this runs is a
  risk the person accepts by using the command: only the cheap checks (no followed links, identities compared on opening)
  guard against it." (`README.md:1293`).

That last sentence is about the copy's own run; the removal's promise is the issue's. Two fix branches from 2026-11-11 and
2026-11-12 exist for it (`fix/git-policy-cli-worktree-removal-finishes-while-its-dependencies-are-being-linked`, tip
`fbaf3fe41a`, and `fix/git-policy-cli-removal-while-linking-brought-onto-main-with-controls-that-can-fail`, tip
`1f7730d50d`), and neither is in `main`: `git merge-base --is-ancestor fbaf3fe41a HEAD` and the same with `1f7730d50d` both
exit 1. They are about five thousand commits behind and were never merged; read them for what they learned, and do not
assume their fix is right for today's code, which has changed under them.

## Your task

One thing: a removal that reports success ends with the folder gone, or it reports that it could not remove the folder and
why.

The cause is not established, so the task begins with finding it. The issue's guess names the copy; the code above shows
two writers that can act in or after an add (the owed copy, and the relink the service or the add runs), and a third
possibility the issue does not name is the removal's own pass being killed or refused part way. Find which one it is in a
fixture, with a control, and say which line of which file it is.

Then:

1. **Make the race common without load.** The failure was seen twice in about eight runs. Do not run a loop dozens of
   times to catch it: plant the delay instead. The package's own seam for the copy's stage, its journal and its ceiling is
   in `worktree_copying/`, and the guide's section "A plan a control plants comes from the removal's writer" says how a
   plan is planted. A control that holds a writer in the folder while the removal runs, and then lets it write, shows the
   folder coming back every time.
2. **Decide by the project's own words, not by a new rule.** The removal's promise is the issue's sentence; the copy's
   accepted risk above is about the copy, and nothing in the records says a removal may leave a folder it reported gone.
   If what you find is a writer that the design intends to be able to write after the add returned (the relink handed to
   the service), the design's own answer is that the writer must not write into a worktree that is gone: make the writer
   prove the worktree still is the one it recorded before it writes, rather than making the removal wait, and say in your
   report which sentence of which record decides that.
3. **A removal that cannot finish says so.** Where the folder is still held when the pass ends, the line the person reads
   names the folder, what holds it (the process or the record), and the command that ends it. The words follow
   `AGENTS.md` rule `DGT`: name the affected input, explain the uncertainty, give every valid remediation path, and use no
   implementation term.
4. **What the two old branches learned.** Read both tips' commit messages and their tests, take what is still true of
   today's code, and say in your report what you took and what no longer applies. Do not merge or rebase them.

## What the build has to meet

**A control that shows the folder coming back, red first.** In a fixture repository the round makes under its own scratch
folder, on a file system that supports what the removal needs (the suite's btrfs fixtures are how the package does that;
`worktree_trash_remove_tests.rs` shows the shape and where a btrfs root is skipped), with a writer the control starts and
stops. Rule `GFP` of `AGENTS.md`: "A guard test proves nothing until shown to fail:" commit the control, take the guard
out, run it, restore, and quote both runs.

**What a person sees.** For a removal that finishes: nothing new. For one that cannot: one line naming the folder, what
holds it, and the command that ends it, and a nonzero status where the removal did not happen. A removal that reports
success reports a folder that is gone.

**What must not move.** The removal's guards (the registration that belongs to the invoking repository, the lock, the
cleanliness proof, the mount option, the recorded destroy), what it does with a foreign volume, and the trash's own
records.

**How this package's code and tests are written**: `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
and `.agents/skills/dum-dum-non-ts/SKILL.md`; read both before your first change. The sections that bind this work are
"Own every child, end it on every path", "Every wait has a deadline", "One fixture folder per test", "Show that a guard
works", "Format with the root `rustfmt.toml` before each commit" and "Run the whole `source_guard` module before you
report".

**Run these once, after your last change**, through `mise` from the worktree:

- `mise run //package/git-policy/cli:native:check`
- `mise run //package/git-policy/cli:native:clippy`, and the feature variant of it if you touch a line behind a feature
  name
- `mise run //package/git-policy/cli:native:test:host -- <the module path libtest prints for each module you touched>`,
  once per module, and say each run's `test result` line; a btrfs control runs under
  `mise run //package/git-policy/cli:native:test:host:btrfs -- <filter>` on a btrfs fixture root, and a control that cannot
  run there says so rather than passing
- the whole `source_guard` module, as the guide's section names it, since this is Rust under `src/native/`
- `cargo fmt` in the crate before each commit, and `cargo fmt --check` printing nothing at the end

The whole container gate is not yours to run.

## What the report must say

Everything the `REPORT` line above lists, each claim marked with what it rests on (a real run, the producer's source, or
a stand-in), and the report marked unapproved and non-final.
