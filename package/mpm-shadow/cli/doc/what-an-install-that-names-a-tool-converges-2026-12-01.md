# What an install that names a tool converges

Not final and not approved:
written by the round for issue 6834 on 2026-12-01,
which changed no behaviour,
and the owner declares completion.

## What the verb does

`mpm-shadow install <tool>...` declares the tools the command line names in the plan,
and then converges every row of the scope's lock that applies to this host,
the rows it did not name included.
The reach is decided in one place,
which is `run_sync_with_named` in `src/toolchain/sync/the_install_entry_points.rs`:
it prepares the lock for the names it was handed and then calls `sync_tools(&context, None)`,
and `None` is the selection,
which `sync_tools` reads as every row of `sync_order(ctx.tools)`,
in `src/toolchain/sync/the_sync_itself.rs`.

A failure on a row the command line did not name is a failure of the run.
`format_sync_report` prints `toolchain install: <id> failed: <message>` on one line per failure,
in `src/toolchain/sync_report_text.rs`,
and a failure on any row ends the verb with exit code 1,
named or not.
`i32::from(!sync_report.failed.is_empty())` is the whole of that decision,
in `src/toolchain/commands/the_install_verb.rs`.
A failure before the sync is another exit code,
which a plan that cannot be read brings,
and the README's "Exit codes" section names it.
The rows that did install stay installed.

`--frozen-lockfile` changes only whether a plan ahead of the lock is refused or resolved,
and under it only the entries the command line itself added may be resolved.
It never narrows what is installed,
and `--lockfile-only` installs nothing at all.

## What the records say, and what they leave open

No record of this project decides the reach of a named `install`.
The searches are in the round's report,
with what each returned.
Two records bear on it and neither picks a way.

- `doc/decision/mpm-toolchain-adoption.md`,
  "Maintainer confirmations (2026-10-26)":
  "Sync semantics follow pnpm (maintainer 2026-10-26):
  the sync installs the locked versions the way `pnpm install` honors `pnpm-lock.yaml`,
  and re-resolving versions is a separate update action."
  `pnpm install` is documented as installing every dependency of a project,
  at <https://pnpm.io/cli/install>,
  read 2026-12-01,
  so this record settles that the install step converges the lock as a whole.
- `doc/decision/mpm-shadow-install-takes-a-tool-owner-answers-2026-11-13.md`,
  which answers what the argument of `install` names,
  which scopes it works in,
  and where its how-to lives.
  It says nothing about the rows the command line does not name.

Neither decides what a named run converges,
and the README's design rule that pnpm answers first reads two ways here:

- `pnpm add <pkg>` writes the package into the manifest and then runs one install,
  which resolves and materializes the dependency groups,
  as `pnpm/crates/cli/src/cli_args/add/execution.rs` in the pnpm repository puts it:
  "Add a single package to `state`'s manifest and install it".
  So in a project a named add converges every row.
- `pnpm add -g <pkg>` does not:
  "Each globally installed package (or group of packages installed together)
  gets its own isolated installation directory with its own `package.json`,
  `node_modules/`,
  and lockfile".
  That sentence is at <https://pnpm.io/global-packages>,
  read 2026-12-01.
  pnpm keeps one of those per group,
  so adding one globally writes nothing about another,
  and "`pnpm install -g` (without arguments) is not supported".

This tool keeps one plan and one lock per scope,
machine-wide included,
as `doc/decision/mpm-toolchain-adoption.md` records under "Machine-global scope (2026-10-28)".
It has no per-package manifest to write into,
so the pnpm form it can follow is the project one,
which converges the whole lock.

## The choice this leaves to the owner

Both ways below are open,
because no record picks one.
Neither is built by the round that wrote this note.

### Keep converging every row

What a person types,
and what they see,
in the state this round found:
the plan holds `tokei`,
the lock holds `tokei` and `cargo:fastmod`,
and `tokei` is the one that is absent.
The console block below is not a capture.
Each line is the format string named under it,
written with a made-up id and a made-up failure message,
because this round ran no `mpm-shadow` verb.

```console
$ mpm-shadow install -g tokei
toolchain install: platform <platform>, root <toolchain root>, exposure <exposure folder>
toolchain install: 1 installed, 0 unchanged, 1 failed
toolchain install: cargo:fastmod failed: <what that row's install said>
$ echo $?
1
```

The first line is `"toolchain install: platform {}, root {}, exposure {}"`,
from `src/toolchain/commands/the_install_verb.rs`.
The counts line is `"toolchain install: {} installed, {} unchanged, {} failed\n"`,
and the failure line is `"toolchain install: {id} failed: {message}\n"`,
both from `src/toolchain/sync_report_text.rs`.

Costs:
a run that names one tool does the work of the whole lock,
which on 2026-12-01 was measured at 71,321 ms and 1,299,641,373 bytes for one row among many,
in `doc/an-android-install-measured-for-convergence-a-second-installs-price-and-the-package-records-order-2026-12-01.md`.
A failure on a row nobody named makes the command exit 1 as well.
Gives:
no row is left unconverged because the command line did not name it,
and one command always means the same thing.

### Converge only the rows named

What a person types,
and what they see,
in the same state,
if the sync took the names as its selection.
The lines are the same format strings as above,
with the counts line ending `0 failed`,
no failure line at all,
and status `0`.

```console
$ mpm-shadow install -g tokei
toolchain install: platform <platform>, root <toolchain root>, exposure <exposure folder>
toolchain install: 1 installed, 0 unchanged, 0 failed
$ echo $?
0
```

Costs:
the sync would have to take a selection,
a bare `install` and a named one would be two commands wearing one name,
and every step that reads the whole lock would have to say what a subset means for it.
`sync_tools` already skips two of those steps when it is given a subset:
the manager installs the lock no longer declares (`only.is_none()` at `the_sync_itself.rs:519`),
and the tool environment (`only.is_none()` at line 543).
So a named install would either lose those steps or need them written for a subset.
Gives:
a named install costs only what it names,
and it does not report failures of rows the person did not ask about.

## What this note rests on

The producer's source at the lines named above,
and the pnpm pages read on 2026-12-01.
No `mpm-shadow` verb was run to write it,
and no test of this crate pins the reach of a named run.

## How the round checked it

- `mise run //package/mpm-shadow/cli:lint:types`,
  which is `cargo check` then `cargo clippy --release --all-targets -- --deny warnings`.
  The two ended 0 and no warning was denied.
- `mise run //package/mpm-shadow/cli:test`,
  which is `cargo nextest run --release`.
  Before the round merged `origin/main`,
  it printed `Summary [  46.332s] 1369 tests run: 1369 passed, 6 skipped`,
  and after the merge it printed:
  `Summary [  47.360s] 1381 tests run: 1381 passed, 6 skipped`.
  Both are green with no failing line in their output.
- The repository linter on the README and on this note:
  no finding on a line this round wrote.
  Its `rust/avoidable-closure` rule could not run on this machine at this commit,
  because Dylint 6.4.0 does not compile on `nightly-2026-11-30`:
  `error[E0603]: enum `ErrorOutputType` is private` in `dylint_linting-6.4.0/src/lib.rs:794`.
  The rules that read Rust source still ran in a probe with that one rule switched off,
  and found nothing on the lines this round wrote.
- A named install's reach is not pinned by a test,
  which is why the choice above is the owner's and not the code's.
