# monochromatic-empty-home

Gives a Rust test process an empty home and folder set before `main`,
and removes the fresh folder when the process ends.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.

A test binary takes the crate in with one line:

```rust monochromatic-lint-skip-rustdoc
// package/<name>/<crate>/tests/empty_home.rs
use monochromatic_empty_home as _;
```

Before `main`,
one static constructor in the platform's init section
(`.init_array` on Linux,
`__DATA,__mod_init_func` on macOS,
`.CRT$XCU` on Windows) creates one fresh folder and sets:

- `HOME` and `USERPROFILE` to one empty folder inside it,
  which on Windows holds an empty `Documents` folder,
  because Windows and PowerShell ask for it and every account has one;
- `XDG_CACHE_HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_DATA_HOME`,
  `XDG_STATE_HOME` and `XDG_RUNTIME_DIR` to their own empty folders inside it;
- on Windows,
  `APPDATA` and `LOCALAPPDATA` to the folders of `XDG_CONFIG_HOME` and `XDG_CACHE_HOME`;
- `TMPDIR`,
  `TMP` and `TEMP` to one empty folder inside it.

It removes `DBUS_SESSION_BUS_ADDRESS`.
It records its own process number in `MONOCHROMATIC_EMPTY_HOME_PROCESS`,
so a rule that runs only in a test binary can tell the test process from a program the test starts,
which inherits the test's number.
It keeps `CARGO_HOME` and `RUSTUP_HOME` pointing at the real folders,
also when they were not set before,
by deriving `.cargo` and `.rustup` from the real home.
The fresh folder lies under Cargo's test temporary folder when it is known at run time and its path leaves room for a socket path under `XDG_RUNTIME_DIR`,
otherwise under the real temporary folder.
It does not use `~/temp/agent`,
where this repository's scratch goes:
a test that puts a socket below its own `HOME` then gets a path longer than a socket address holds
(eight end-to-end tests of the Git wrapper were red that way on 2026-12-31).
A test whose program may write only there,
such as one that lets `ssh-keygen` make a key,
names that folder with `real_home_path("temp/agent")`.
A child process,
including the same test binary started again,
inherits the test's home and creates none of its own.
A process started with `--list` creates no folder.
A killed process leaves only its fresh folder.
A quick check names each library,
program and file of `tests/` that lacks the line in a package that depends on this crate
(`package/monorepo-task/core-exec/src/rust-test-files-take-the-empty-home.ts`).

A process that can get no empty home says why and ends with status 97 before its tests,
so no test ever runs in the real home by accident.
A child made by `fork` leaves the folder to its parent.
The fresh folder is removed when the process ends,
also after a failed test.

A `git` on `PATH` that is this repository's Git wrapper is skipped:
when a wrapper stands first on `PATH` and another `git` stands after it,
the fresh root gets a `bin` folder holding a link to that other `git`,
and `PATH` starts with that folder.
A `git` whose links end at a file whose name starts with `monochromatic-git-policy-cli` is the wrapper.
The lookup makes no folder and changes nothing when `PATH` already finds another `git` first,
when only the wrapper stands on `PATH`,
or when no `git` stands there.
On Windows this crate leaves `PATH` alone:
the wrapper is installed on Linux alone,
and nothing on a Windows `PATH` is its file.
A test about the wrapper asks for the `PATH` of its start with `real_search_path()` and hands it to the programs it starts.
A child process started with a cleared environment isolates as before and makes no wrapper folder.

A test that asks the service manager of the person's session calls `reach_the_real_session()` first.
It gives the process the `XDG_RUNTIME_DIR` and `DBUS_SESSION_BUS_ADDRESS` it was started with,
and the home stays the empty one.
Without it such a test finds no manager,
and a suite that leaves such tests out stays green while it checks less:
compare how many tests ran before and after a package takes this crate in.

A test that needs a real program on `PATH`,
such as `node`,
calls `program_on_path(name)` or `node_on_path()`.
The lookup answers the first regular file with at least one execute bit (any regular file on Windows),
and panics when `PATH` or the program is missing:

```rust monochromatic-lint-skip-rustdoc
// package/<name>/<crate>/tests/example.rs
use monochromatic_empty_home::node_on_path;

let node = node_on_path();
```

A test that needs something real in the account home names it with:

```rust monochromatic-lint-skip-rustdoc
// package/<name>/<crate>/tests/empty_home.rs
use monochromatic_empty_home::real_home_path;

let gitconfig = real_home_path(".gitconfig");
```

## How a crate uses it

Add it as a development dependency:

```toml
# package/<name>/<crate>/Cargo.toml
[dev-dependencies]
monochromatic-empty-home = { path = "../../test-harness/empty-home-rust", version = "=0.1.0-alpha.1" }
```

## Tests

The crate's own integration tests start its test binary as a child and check the environment from outside:
the empty home and folders,
the session bus removal,
the real tool folders,
the fresh folder's location and short path,
socket binding under the 107-byte Unix limit,
removal after passing and failing processes,
the folder a killed process leaves,
inheritance by child processes,
`--list` runs,
`real_home_path`,
finding a program on `PATH`,
the real Git behind the wrapper,
and `real_search_path`.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
