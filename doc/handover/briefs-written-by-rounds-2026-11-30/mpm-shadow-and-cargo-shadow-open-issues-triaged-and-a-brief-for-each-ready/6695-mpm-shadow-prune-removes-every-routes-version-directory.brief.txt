```text
NAME: mpm-shadow-prune-toolchain-removes-a-version-directory-of-every-route-that-installs-one
KIND: fix
ISSUES: 6695
TITLE: mpm-shadow prune --toolchain removes every version directory no known lock names, whichever route installed it, and prints each one a dry run would remove
 CPU: 800
MEMORY: 24G
QUOTE: AGENTS.md :: A guard test proves nothing until shown to fail:
QUOTE: package/mpm-shadow/cli/README.md :: deletes the cargo tool versions no known lock names and the superseded versions of this repository's release archives (see "Cleanup").
QUOTE: package/mpm-shadow/cli/src/toolchain/prune_cargo/the_versions_on_disk.rs :: Every crate and version directory under `<toolchain root>/cargo`,
QUOTE: package/mpm-shadow/cli/src/toolchain/published_archive/what_a_lock_names.rs :: Only tools some known lock names as repository-published are looked at:
QUOTE: package/mpm-shadow/cli/src/toolchain/layout/install_directories.rs :: The directory that holds every installed version of a tool:
QUOTE: package/mpm-shadow/cli/src/toolchain/layout/install_directories.rs :: the `bin` directory a Go-installed tool writes into,
QUOTE: package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_command.rs :: and one line per path the run deleted or would delete.
QUOTE: package/mpm-shadow/cli/src/toolchain/install.rs :: Route::RustupComponents => {}
QUOTE: package/mpm-shadow/cli/src/toolchain/published_archive.rs :: "No older repo-maintained tools should ever exist when newer is present."
REPORT: for each of the three routes: where its version directory lives, what the run printed and what stood on disk before and after, in a real run and a dry run; the rule you applied and how you told a repository-published archive from a third-party one; each control's red and green; the `rustup-components` question with the lines that decide; what you did not verify, and why
```
BODY:
## What this is

`package/mpm-shadow/cli` builds `mpm-shadow`,
the program that stands in for `mpm` in this repository.
It reads `toolchain.plan.jsonc`,
resolves it into `toolchain.lock.json`,
and installs every tool the lock names.
Each installed version lives in a version directory under the toolchain root,
and several trees (one per worktree,
and the machine-wide scope) hold locks of their own that may name different versions of the same tool,
so nothing is removed when a lock stops naming a version.

Two commands are the cleanup.
`install` removes what it installed for a row that left the plan,
through `pnpm`,
`uv`,
`rustup` or the `bin` CLI.
`mpm-shadow prune --toolchain` is the manual cleanup,
and the README sums it up in the sentence quoted above.

GitHub issue 6695 is open.
It was found on 2026-11-28 by the round that resolved issue 6687,
and left open there on purpose.
What it saw,
in its words:
three routes install into a version directory under the toolchain root,
and nothing removes that directory.

- `archive` for a third-party release:
  `<toolchain root>/<tool id>/<version>` stays.
  Measured in that round's fixture:
  after a `uv` row left,
  its version directory and program were still there,
  and `prune --toolchain --dry-run --global` printed that it had nothing to delete,
  because it walks `<toolchain root>/cargo` and this repository's own release archives only.
- `go-install`:
  `<toolchain root>/<tool id>/<version>/bin` stays,
  and `prune --toolchain` does not walk it.
- `android-sdk`:
  `<toolchain root>/<tool id>/<version>` stays,
  and `prune --toolchain` does not walk it.

The code says the same,
and these are the two walks that decide it:

- The cargo walk,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_versions_on_disk.rs:62`
  (`present_versions`),
  reads `toolchain_root.join(CARGO_NAMESPACE)` and nothing beside it,
  which is the directory the first sentence above names.
- The archive walk,
  `package/mpm-shadow/cli/src/toolchain/prune_cargo/the_prune_itself.rs:155`
  (`prune_archives`),
  asks `present_archive_versions` about the map `named_by_all` gives it,
  and that map holds only tools a known lock names as repository-published,
  which is the second sentence above.

Where each route installs,
as the code stands today:

- `archive`:
  `package/mpm-shadow/cli/src/toolchain/install_archive.rs:420` calls `tool_install_dir(toolchain_root, id, version)`,
  and `package/mpm-shadow/cli/src/toolchain/layout/install_directories.rs:114` builds that path from the
  sentence quoted above.
- `go-install`:
  `package/mpm-shadow/cli/src/toolchain/install_managers.rs:233` sets `GOBIN` to
  `go_bin_dir_of(toolchain_root, id, version)` (`.../layout/install_directories.rs:141`),
  which is the directory the fourth sentence above names.
- `android-sdk`:
  `package/mpm-shadow/cli/src/toolchain/install_rust_android.rs:165` extracts under
  `tool_install_dir(toolchain_root, id, version)`.

The rule to apply is not new,
and the issue names it as `prune --toolchain`'s own:
those directories "are shared by every scope that has a lock of its own,
and `prune --toolchain` already owns the rule 'keep what any known lock names',
so a per-scope record would either duplicate that rule or remove a version another checkout's lock still names".
The command already reads those locks in one place
(`.../toolchain/worktrees.rs`,
`known_locks`),
refuses to delete when one of them cannot be read,
and prints each deletion,
which is the sentence quoted above from `the_prune_command.rs:5`.

One distinction the round has to keep:
the archive rule for this repository's own releases is not "keep what any known lock names".
`.../published_archive.rs:11` records the owner's rule for those,
quoted above,
and `plan_archive_prune` implements it (the newest finished version is kept,
whatever names it).
A third-party archive,
a Go tool and an Android SDK have no such rule,
so they must not inherit it.

The issue's second half,
which it asks to be settled in the same read:
a row of the `rustup-components` route installs nothing of its own
(`package/mpm-shadow/cli/src/toolchain/install.rs:71`,
quoted above),
so a leaving row leaves components and targets on a toolchain another row asked for.

## Your task

One thing:
`prune --toolchain` removes every version directory that a route installs into and that no known lock names,
for each of the three routes above,
and a dry run names each one.

1. Say what each route leaves today,
   from the code and from a fixture of your own:
   the directory,
   what the run prints about it,
   and what stands on disk.
   The issue's measurement is a fixture's;
   repeat it,
   because it is the red your controls rest on.
2. Apply the rule `prune --toolchain` already owns to each of the three routes:
   keep a version any known lock names,
   remove the rest.
   Where a route's directory needs a finished-install test before it can be judged,
   `.../prune_cargo/the_versions_on_disk.rs` and `.../published_archive.rs` show how the two existing walks do it;
   say what each route needs and why.
   The archive route needs the repository distinction above:
   this repository's releases keep only the newest,
   a third-party archive keeps what any known lock names.
   How you tell the two apart is yours to design,
   and the lines that decide it belong in your report.
3. What a person sees:
   in a real run and in a dry run,
   the same shape `prune --toolchain` already prints,
   one line per path.
   Say the lines for each route,
   before and after,
   in your report.
4. What must stay,
   each held by a control:
   a version that this scope's own lock names;
   a version another worktree's lock names;
   a version a file given with `--lock` names;
   and an unreadable known lock,
   which still refuses the whole run before anything is deleted.
5. A control per route,
   red first,
   from the crate's own rig
   (`package/mpm-shadow/cli/src/toolchain/fakes/the_test_rig.rs` builds tool directories).
   Red on the code as it stands:
   the run prints nothing about that directory and the directory is still there.
   Green after the change:
   it is printed,
   and in a real run it is gone.
6. The `rustup-components` question:
   read what a row of that route installs and what a row leaving does (`.../toolchain/install.rs`,
   `.../toolchain/observe/what_the_file_system_holds.rs`),
   say what stands after the row leaves,
   and put the question to the owner in your report,
   with the lines that decide it.
   Build nothing for it in this round:
   the issue says it is worth settling,
   not that the rule is known.

## What the build has to meet

- Red first for every control,
  against the code as it stands.
  The rule quoted at the top is the one this asks for.
- After the change,
  a `uv`-style departure and each of the three routes leave no version directory
  that no known lock names,
  and nothing a known lock names is removed.
- A dry run names each directory it would remove,
  and a real run names each one it removed,
  in the shape the command already prints.
- Once,
  after your last change,
  from your worktree's root:
  `mise run //package/mpm-shadow/cli:lint:clippy` and `mise run //package/mpm-shadow/cli:test`.
  For the red-green loop,
  `mise run //package/mpm-shadow/cli:test:filter -- <a test name or a filter>`.
- The crate's code and tests are written as `.agents/skills/dum-dum-non-ts/SKILL.md` says;
  read it whole before your first change.

## What the report must say

For each of the three routes:
where its version directory lives,
what the run printed and what stood on disk before and after,
in a real run and in a dry run.
The rule you applied to each,
and how you told a repository-published archive from a third-party one,
with the lines that decide it.
Each control's red and green,
quoted.
The four "what must stay" cases.
The `rustup-components` question,
in words an owner can answer,
with the lines that decide what stands.
What you did not verify,
and why.
