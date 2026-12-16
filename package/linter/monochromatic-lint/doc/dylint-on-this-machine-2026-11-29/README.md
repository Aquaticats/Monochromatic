# The Dylint driver on this machine, 2026-11-29: what was built, and what the arms measured

Purpose:
the logs and the arms behind the dated section this round added to `doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`,
in the shape that proposal's own measurements used:
one container per arm,
inputs baked into the image,
no part of the account's home mounted.
Status:
a record of measurements,
unapproved and non-final.
The owner declares completion.

## What the arms ran

`Containerfile` builds `localhost/dylint-on-this-machine-2026-11-29` from `cachyos/cachyos-v4`:

- the two rustup toolchains the arms name,
  `nightly-2026-11-16` and `nightly-2026-11-29`,
  each with `rustc-dev` and `llvm-tools-preview`,
  copied from this account's `~/.rustup`;
- a cargo home holding the registry and git caches,
  copied from this account's `~/.cargo`;
- `cargo-dylint` and `dylint-link` 6.4.0,
  and `monochromatic-lint` 0.5.2-alpha.31 (`sha256 9409ebb739fd46179b3469beca0aeef7e97de62b9a40ea30810cceda87ad7a66`);
- a driver for `nightly-2026-11-16` built on this host by the linter's own warm command;
- the Dylint library,
  `package/wg/cli-quicker-exempt`,
  `toolchain.lock.json` and a measurement configuration (`config-measurement.jsonc`),
  copied from the worktree;
- the warm state:
  one run of the linter's own warm command with the driver present,
  so the library and the package are compiled before any arm starts.

`entry.sh` runs one arm.
What it does is what the root task `lint:monochromatic-lint` does,
in the same order and with the same environment (`package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`):
read the channel from the library's `rust-toolchain.toml`,
export it as `RUSTUP_TOOLCHAIN`,
put the rustup proxies first in `PATH`,
run the warm command with `CARGO_NET_OFFLINE` unset,
then run the linter.

Each arm ran as `podman run --rm --cpus 4 --memory 6g --pids-limit 1024 --blkio-weight 10 --network=<host|none>`,
inside its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

## The arms, and what each measured

One thing differs between the working arms and the worktree:
the file that names the compiler.
The image names `nightly-2026-11-16`,
because that is the newest toolchain this round could build Dylint 6.4.0 on;
the `shipped` arm sets the file back to the worktree's own state,
the lock's `nightly-2026-11-29`,
at run time.

- The working arms with the driver present,
  three rounds.
  The warm took 645,
  508 and 484 ms.
  The lint took 932,
  820 and 845 ms.
  Each round reported six `rust/avoidable-closure` records and exited `0`.
  The findings sit at offsets 7146,
  1649,
  1962,
  2526,
  4978 and 2292 of four package files,
  the same six positions the proposal's M7,
  M13 and M15a arm C measured.
  Logs:
  `measurements/arm-working-present-1.out`,
  `-2.out`,
  `-3.out` and the `.err` beside each,
  which hold the six records whole.
- The shipped arm,
  the lock's `nightly-2026-11-29` and no driver and no network.
  The warm failed after 28068 ms with status `1`.
  The compiler refused `dylint_linting` 6.4.0 with `error[E0603]`,
  because `ErrorOutputType` is private.
  The lint took 380 ms.
  It reported one `core/processing-failure` at the package's `Cargo.toml`,
  with status `2`,
  and no finding.
  Logs:
  `measurements/arm-shipped-absent.out`,
  `measurements/arm-shipped-absent.err`.
- The working arm with no driver.
  It was meant to measure the driver build inside an image,
  and it could not.
  The warm needs the network for the registry index,
  and this machine's application firewall refuses the container's `cargo`
  with `transfer too slow: failed to transfer more than 10 bytes in 30s`.
  It ran 262875 ms and exited `1`,
  and the lint then reported one `core/processing-failure`.
  Logs:
  `measurements/arm-working-absent.out`,
  `measurements/arm-working-absent.err`.
  That arm was measured on this host instead,
  and those rounds are below.

## The warm's cost on this host, three rounds each, alternating

On this host,
with the library and the package compiled,
the artifact under test being the library copy `host-library-with-2026-11-16-file` whose toolchain file names `nightly-2026-11-16`,
a scratch `CARGO_HOME` and `DYLINT_DRIVER_PATH` (so no host cache was touched),
the warm command alone:

- driver absent,
  empty `DYLINT_DRIVER_PATH`:
  44263,
  41373,
  36247 ms;
- driver present,
  the same cache:
  368,
  174,
  172 ms;
- round by round,
  absent over present:
  120.3,
  237.8 and 210.7.

So the warm costs a lint run about **211 times** what it costs when the driver is already built (median of the three interleaved ratios;
the three span 120 to 238),
and the absolute price is 36 to 44 seconds once,
against 0.17 to 0.37 seconds on every run after that.
The present arm's own spread (172 to 368 ms,
a factor of 2.1) is larger than any difference between the two present shapes,
so only the ratio between the arms is reported as a finding.
Logs:
`measurements/warm-timing.txt`,
and `measurements/warm-timing-<arm>-<round>.err` for each round.

## What a lint run does without the network

Both arms ran in a private network namespace that holds only loopback (`unshare --user --map-root-user --net`),
so a connection attempt fails at once:

- with the driver built:
  warm 179 ms,
  lint 384 ms,
  six findings,
  status `0`.
  A lint run needs no network once the driver is there.
- without the driver:
  the warm fails after 22347 ms with `unable to update registry crates-io ... Could not connect to server (Failed to connect to index.crates.io:443 ...)`;
  the linter then reports one `core/processing-failure` at the package's `Cargo.toml`,
  status `2`,
  and no finding.
  It says so rather than passing quietly.
  Logs:
  `measurements/offline-arms.txt`,
  `measurements/offline-warm-<arm>.err`,
  `measurements/offline-lint-<arm>.jsonl`.

## The compiler the lock names does not build Dylint 6.4.0

Measured on this host,
read-only:

- the lock's `rust` row is `nightly-2026-11-29`,
  whose compiler is `rustc 1.102.0-nightly (6181cc4f0 2026-11-28)` (`rustup run nightly-2026-11-29 rustc --version`);
- `dylint_linting` 6.4.0 fails on it with ``error[E0603]``:
  enum ``ErrorOutputType`` is private at `dylint_linting-6.4.0/src/lib.rs:794` (`measurements/library-build-on-lock-nightly.err`);
- `dylint_driver` 6.4.0 fails on it with the same `E0603` (`measurements/driver-build-on-lock-nightly.err`),
  so no `cargo-dylint` release can help either:
  the driver crate is built by `cargo-dylint` from crates.io at exactly its own version,
  and that version is 6.4.0,
  the newest published (`measurements/crates-io-dylint-releases.json`);
- the same library and driver build on `nightly-2026-11-16`,
  whose compiler is `rustc 1.102.0-nightly (5f4effd57 2026-11-13)`,
  which is why the arms above name it.

What a run of the root task does with the lock as it stands,
on this host:
`measurements/host-task-lock-nightly.err` and `.out`:
the warm step fails with the compiler's `E0603`,
and the linter then reports one `core/processing-failure` at the package's `Cargo.toml` with status `2`.
No skip warning is printed,
and no closure is checked.

## What this folder does not hold

- A driver build inside a container:
  this machine's application firewall refuses the container's `cargo`,
  so the absent-driver arm was measured on this host instead.
- Any arm on this host that builds Dylint 6.4.0 with the lock's `nightly-2026-11-29`:
  both crates fail on that compiler,
  so there is no such state to measure.
- Any `rustup` command that installs,
  removes or re-points a toolchain:
  the toolchains this machine has were read,
  and the absence of a usable one is the finding,
  not a thing to install.


## The one more log this folder gained last

`measurements/library-file-parse-refusal.err` and `.txt`:
the refusal a bare `channel = ...` line draws in a `rust-toolchain.toml`,
captured 2026-11-29 from the round's first warm probe.
