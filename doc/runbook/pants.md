# Pants

Pants runs the tasks defined in the committed `BUILD` files.
Edit the target in its package or the root `BUILD` file,
then format it with `pants --no-pantsd fmt <path to the BUILD file>`,
which puts each item of a long list on its own line.
A test that reads a `BUILD` file as text has to expect that.
[The manifest writer](../../package/monorepo-task/pants-build/README.md) maintains `sandbox-deps.json` only.

## Where Pants is installed and described

The tool is the `pants` row of `chromapm.plan.jsonc` and the `tools.pants` entry of `chromapm.lock.json`.
The plan pins `github:pantsbuild/pants@2.34.0`,
route `archive`,
with the `release_` tag prefix and the asset glob `pants.*-cp314t-*_*64`.
Since release 2.34 names each asset with its full ABI tag and Pants runs on free-threaded CPython by default,
the glob picks the free-threaded `cp314t` asset on purpose and leaves out the GIL `cp314` asset and the `.pex`
siblings.
The lock records version `2.34.0` and one asset for each of `linux-x64`,
`linux-arm64` and `macos-arm64`;
the two Linux assets are built for glibc Linux.
No Windows or musl row is recorded;
issue 1797 closed macOS provisioning rows as not planned under the owner's standing instruction to ignore Windows and
macOS.

The locked asset (`pants.2.34.0-cp314t-linux_x86_64` or `pants.2.34.0-cp314t-linux_aarch64`) is the whole program:
it embeds free-threaded CPython 3.14t,
the Pants PEX and the native engine.
Pants 2.34 also enables the `sandboxer` sidecar program by default;
`[GLOBAL].sandboxer = false` turns it off,
and this repository keeps the default.
This repository installs no `scie-pants` launcher,
so first start downloads no program.
A fresh-home run in a container with no network extracted its embedded interpreter under `~/.cache/nce` and its PEX
under `~/.cache/pex`,
started Pants and ran a task.
An `strace -f -e trace=network` of that start,
a task and the end of the `pantsd` background process showed only two
loopback TCP connections to `127.0.0.1` (the client to `pantsd`'s pailgun listener);
there were no external hosts on first start or later.
The only download is the GitHub release asset that `chromapm install` fetches and checks against the lock.

`chromapm` installs the asset at `${XDG_DATA_HOME:-$HOME/.local/share}/monochromatic-dev/toolchain/pants/2.34.0/pants`.
The version directory carries `.chromapm-installed` and `.chromapm-programs`;
the verified download stays at `<toolchain root>/downloads/pants/2.34.0/`.
Each checkout's exposure directory `.cache/chromapm-bin` holds a link named `pants` to that installed program.
The Pants interpreter and PEX caches are in `~/.cache/nce` and `~/.cache/pex`;
the local results store is `~/.cache/pants/lmdb_store`,
shared by every checkout on the account.
That store lay in the checkout disk in the pilot,
and its measured size after one package task on GitHub was
1,875,968 bytes in 96 files (`~/.cache/pants` in the push-checks measurement).
`pants.toml` bounds it with `local_store_processes_max_size_bytes = 1073741824`,
`local_store_files_max_size_bytes = 68719476736` and `local_store_directories_max_size_bytes = 1073741824`.
Each of the sixteen parts of the store may hold a sixteenth of that.
Only `pantsd` makes the store smaller,
an hour after it starts,
and our calls run without it:
[a full part ends every run that has to keep a new file](../troubleshooting/pants-says-missing-digest-when-a-part-of-its-store-is-full.md).
So the daily update throws the whole store away once it holds more than a quarter of that limit
and no running process uses it
(`package/monorepo-task/core-exec/src/daily-update-large-pants-store.ts`).
The next runs fill it again.
The same `pants.toml` sets `pantsd_max_memory_usage = "256MiB"` and `[anonymous-telemetry] enabled = false`.
The pilot measured idle daemons at about 143 to 147 MiB PSS,
and `list ::` took about 205 MiB RSS;
256 MiB was the tested working bound for the full graph while 248 MiB and below restarted the scheduler.
Telemetry's `enabled` option reads its current value `False (pants.toml)` with `pants help-advanced anonymous-telemetry`.
The generator branch owns the other `pants.toml` keys (`pants_version`,
backends,
ignores,
workspace and system binaries).

The installed tools and their sources of truth are described in:

- `README.md`,
  "Tool inventory and drift",
  and `chromapm.plan.jsonc` for the plan;
- `package/chromapm/cli/README.md`,
  "The plan",
  "How it installs",
  "Cleanup" and "What the exposure folder holds";
- `doc/decision/chromapm-adoption.md` for tool management;
- `doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md` and
  `doc/planning/task-slice-pants-migration.md` for the Pants migration;
- `package/claude-cpu-cap/daemon/README.md`,
  "Idle Pants daemons",
  for the idle shutdown.

## Check and repair an installation

```sh
# doc/runbook/pants.md: check the lock and the installed tools
pants --no-pantsd run //:chromapm.list
# doc/runbook/pants.md: install or repair from the locked asset
pants --no-pantsd run //:chromapm.install -- --frozen-lockfile
```

`pants --no-pantsd run //:chromapm.install -- --frozen-lockfile` verifies the downloaded asset against `chromapm.lock.json`,
replaces a missing or damaged version directory and rebuilds the `.cache/chromapm-bin/pants` link.
`pants --no-pantsd run //:chromapm.lock.check` verifies the plan and lock offline.

## Where Pants writes its work directory and run folders

Pants 2.34.0 creates `<pants_workdir>/run-tracker/pants_run_<time>_<millis>_<uuid>/logs` in `RunTracker.__init__`
for every invocation,
`pantsd` or `--no-pantsd`,
and has no option that trims or bounds those folders
(`src/python/pants/goal/run_tracker.py:70-83` of pantsbuild/pants at commit `a174b8e950d2ca828c353f5353a6dd75129815de`,
the 2.34.0 release tag).
Only that run's `RunTracker.retrieve_logs()` reads its `logs` file (`run_tracker.py:238-249`);
nothing reads an older run's folder.
The default workdir inside every checkout accumulated 5,434 of them in the main checkout on 2026-12-28.

Pants also writes `exceptions.<number>.log` files directly in `.pants.d/workdir`
and keeps its daemon pid files in `.pants.d/pids`.
The `pants_physical_workdir_base` setting is not used:
a new worktree is cloned from the main checkout,
so its `.pants.d/workdir` link would point at the main checkout's workdir and the first run would unlink and recreate it,
where two first runs at once can unlink each other's link or empty the folder the other writes to
(`src/python/pants/init/util.py:14-45`),
and a cache base would gain one folder for every worktree that ever ran Pants.

The daily update removes old Pants leftovers from the main checkout's `.pants.d/workdir`
(`package/monorepo-task/core-exec/src/daily-update-pants-leftovers.ts`):
folders `run-tracker/pants_run_*` and files `exceptions.<number>.log` whose last change is older than one day.
It never follows a link,
never touches `.pants.d/pids`,
keeps other names,
and keeps an old run folder that a running process holds a file inside.
A removal that fails is one journal line and stops nothing.
The update's report counts what it removed and says which old run folders it kept in use.
To do this step alone,
without running the daily update,
run:

```sh
# doc/runbook/pants.md: dry-run or remove old Pants leftovers in the main checkout
node package/monorepo-task/core-exec/src/daily-update-pants-leftovers-cli.ts --repository /home/user/Monochromatic --dry-run
```

Omit `--dry-run` to remove them.
Nothing reads an old run folder.

## When Pants does not start

See `doc/troubleshooting/pants-does-not-start.md`.
The first checks are that `chromapm:list` finds `pants` at `2.34.0`,
that the machine is glibc Linux on x86-64 or arm64,
that the checkout is writable for `.pants.d`,
and that `pants.toml` names a version matching the lock.

## How to remove Pants

1.  Stop the daemons of checkouts that used it.
    The `claude-cpu-cap` watcher ends an idle `pantsd` after ten minutes;
    to stop one at once,
    remove its `.pants.d/pids` directory in the checkout,
    which makes it notice on its next check and exit.
2.  Delete the `pants` entry from `chromapm.plan.jsonc`.
3.  Rewrite the lock from the plan without a network lookup:

    ```sh
    # doc/runbook/pants.md: drop the removed row from the lock
    pants --no-pantsd run //:chromapm.install -- --lockfile-only --offline
    ```

    This keeps every other row's version and artifacts.
4.  Rebuild the exposure links:

    ```sh
    # doc/runbook/pants.md: remove the exposure link and rebuild links from the lock
    pants --no-pantsd run //:chromapm.install -- --frozen-lockfile
    ```

    The report names the removed `pants` exposure link.
    `chromapm` keeps the two newest finished versions of a tool even when no lock names it,
    and this is Pants's only version,
    so `chromapm store prune` leaves the copy.
    Remove the installed copy and its download by hand:
    `${XDG_DATA_HOME:-$HOME/.local/share}/monochromatic-dev/toolchain/pants` and
    `${XDG_DATA_HOME:-$HOME/.local/share}/monochromatic-dev/toolchain/downloads/pants`.
5.  Remove the caches and build state:
    `~/.cache/pants` (the shared `lmdb_store`),
    `~/.cache/nce` and `~/.cache/pex` (the interpreter and PEX this asset extracted),
    and each checkout's `.pants.d`.
    Check `~/.cache/nce` and `~/.cache/pex` before removing them because other tools may use the same cache folders.
    Keep `pants.toml` and the committed `BUILD` files when clearing local state.
