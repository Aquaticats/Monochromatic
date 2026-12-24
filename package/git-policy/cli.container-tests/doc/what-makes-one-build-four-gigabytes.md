# What makes one build of the container tests four gigabytes

Status of 2026-12-24T05:02-05:00:
measured,
and no change was made to the package.
One run split a fresh build and tried four changes on copies;
the session that started it corrected two statements about file systems
and measured the section "Leaving out the debug information of dependencies".
No test suite ran on a changed copy.
The owner is asked in [the questions](../../../../doc/handover/questions-for-the-owner.md) which form to take.

## How the build was made

One copy of the package and its path dependencies was built in a scratch folder
with the mandated build directory,
following [`doc/decision/cargo-build-dir-host-cache.md`](../../../../doc/decision/cargo-build-dir-host-cache.md):

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
CARGO_BUILD_BUILD_DIR=/mnt/encrypted/temp/agent/build-of-what-makes-one-container-tests-build-four-gigabytes \
  cargo build --locked --offline --jobs 4
```

The first build took 269 s.
Cargo 1.103.0-nightly (09f5d233d 2026-12-22) reported
`Finished dev profile [unoptimized + partial debuginfo]`.
`cargo metadata --format-version=1 --no-deps` counts 70 `bin` targets,
180 `test` targets and one library target.
The build compiled the library and the 70 programs under `src/bin`.
It compiled none of the 180 test files under `tests/`.

`cargo build --offline --locked --unit-graph -Z unstable-options` shows that the
default dev profile in this Cargo already has `"debuginfo": "line-tables-only"`.

## Where the 4 GB are

The sizes below are allocated KiB from `du -sk` on the `/mnt/encrypted` build
directory.
That is Btrfs,
which compresses,
but `du` there counts a file by its uncompressed blocks.
The whole build folder is 7,324,548 KiB (6.99 GiB).
Its apparent size is 7,304,587 KiB.
The builds of everyday work go to `~/.cargo/build`,
which is ZFS with compression (2.21 times over the whole dataset),
and `du` counts the compressed blocks there.
That is why the list of build folders by owner has 3.4 to 4 GB for each new worktree.

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
# from inside the build directory
du -sk . debug/incremental debug/build
du --apparent-size -sk .
du -sk debug/build/git-policy-cli-container-tests
du -sk debug/build/monochromatic-git-policy-cli
du -sk debug/incremental/* | sort -n
du -sk debug/build/*/*/out | sort -n
readelf --section-headers --wide target/debug/<program> | rg '\.debug_'
```

The split by cause:

- The 70 programs under `src/bin`,
  in
  `debug/build/git-policy-cli-container-tests/*/out`:
  4,927,156 KiB (67%).
  - 45 large programs take 99 to 111 MiB each,
    about 4.57 GiB together.
  - 25 small stand-in programs take 4 to 6 MiB each,
    about 0.14 GiB together.
  - 90.1% of the 70 executables' bytes are DWARF sections:
    `readelf --section-headers --wide` sums 4,547,511,438 bytes of `.debug_*`
    in 5,047,737,864 bytes of executables.
    `.debug_str` alone is 1.79 GB,
    `.debug_line` 1.49 GB and `.debug_info` 0.70 GB.
- Incremental state in `debug/incremental`:
  1,448,048 KiB (20%).
  - `git_policy_cli` (package `git-policy/cli` as a path dependency):
    751,292 KiB.
  - The package's own library:
    273,380 KiB.
  - The 70 programs:
    127,944 KiB.
  - Other path dependencies:
    292,436 KiB.
  - `build_script_build`:
    2,996 KiB.
- Dependency outputs in `debug/build`:
  942,276 KiB (13%).
  - rlib and rmeta outputs of all dependency crates:
    880,632 KiB,
    of which `monochromatic-git-policy-cli` is 268,376 KiB.
  - Dependency build-script outputs:
    53,908 KiB.
  - Fingerprints of both:
    7,736 KiB.
- The package's own library outputs
  (`libgit_policy_cli_container_tests.rlib` 64 MB and `.rmeta` 16 MB):
  79,040 KiB (1%).
- The package's unit fingerprints:
  1,452 KiB.

The per-directory `du` sums double-count 334 files that are hardlinked between
`debug/build/*/out` and `debug/incremental/*/final`
(for example `.pre-lto.bc` files and `metadata.rmeta`).
Those links total 73,424 KiB,
and the whole-folder `du` counts each inode once.
Subtract that overlap and the parts add up to the measured 7,324,548 KiB
exactly.

The worktree's `target/debug` holds the same 70 executables as final artifacts.
On the worktree's ZFS it measures 1,467,033 KiB for 5.01 GiB apparent.
Each worktree is a file system of its own,
so Cargo cannot link them to `debug/build` and copies them:
in eight worktrees looked at on 2026-12-24 every one of those executables had one link,
and the folder took up to 1.4 GB beside the build folder.

## What each part is good for

- Incremental state gives the fast second build after a one-line change.
  With it,
  changing one line in `src/lib.rs` and running `cargo build` took 29 s.
  Without it the same change took 35 s.
  It stores rustc's per-crate query cache and object files.
  Losing it costs correctness nothing,
  but every changed crate compiles from scratch,
  and the first build has to write that state.
- Dependency outputs let the package link without rebuilding its dependency
  crates.
  Their `.rmeta` files let `cargo check --all-targets` and the linters see types
  without code generation.
  Their `.rlib` files carry the debug information used for backtrace line
  numbers through dependency code.
  Without them the next build recompiles dependencies.
- The package's own `.rlib` and `.rmeta` are linked into all 70 programs and,
  later,
  into integration test crates.
  They are one copy because every program statically links the same library.
- Each of the 70 programs in `src/bin` is a real command entry point,
  not a test file.
  Tests start them through `env!("CARGO_BIN_EXE_<name>")`,
  and release and preparation scripts name some through `target/debug/<name>`.
  Losing one breaks the test or script that starts it,
  and building it again costs its link.
- Debug information gives file and line numbers in panic backtraces and
  debugger line mapping.
  The panic message's own `file:line:col` does not depend on it:
  a `debug = false` binary still printed
  `panicked at src/bin/fuzz_controls_cargo_stand_in.rs:147:67`
  when started without its fixture file.
  In the same run,
  the default build printed `at /path:line:col` for every backtrace frame,
  while the `debug = false` build printed only symbol names.
- Build-script outputs are generated files and probes that `build.rs` would
  otherwise rerun.
  Fingerprints record which units are current so unchanged units are not
  rebuilt.
  Together they are under 1% of the folder.

The 180 files under `tests/` contribute nothing to this build folder.
They become separate test crates only on `cargo nextest run` or
`cargo check --all-targets`.

## Changes tried one at a time and measured

Each change was made on a fresh copy of the package,
with the build directory
emptied before the first build.
The one-line change was appending `// second build probe` to `src/lib.rs`,
then running the same `cargo build --locked --offline --jobs 4`.

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
start=$(date +%s)
CARGO_BUILD_BUILD_DIR=/mnt/encrypted/temp/agent/build-of-what-makes-one-container-tests-build-four-gigabytes \
  cargo build --locked --offline --jobs 4
end=$(date +%s)
du -sk /mnt/encrypted/temp/agent/build-of-what-makes-one-container-tests-build-four-gigabytes
```

The host is shared with other agents.
First-build wall times varied with cache warmth and other load:
the identical-configuration control pair (default and `line-tables-only`)
took 269 s and 197 s for the first build,
while its second builds took 29 s and 30 s.

Ranked by the kilobytes each change removed from the build folder:

1.  Reduce the 70 `src/bin` programs to one (`fewer` copy:
    69 programs moved
    aside,
    one kept):
    7,324,548 KiB before,
    2,377,404 KiB after,
    saving 4,947,144 KiB (4.72 GiB,
    68%).
    First build 240 s,
    second build 38 s.
    What is lost:
    the other 69 program names and paths.
    Tests naming them through `CARGO_BIN_EXE_*` and scripts calling
    `target/debug/<name>` fail.
    A real change would merge them into one multi-call program or build them
    only on demand,
    not delete them.
2.  Set `[profile.dev] debug = false`:
    7,324,548 KiB before,
    2,531,696 KiB after,
    saving 4,792,852 KiB (4.57 GiB,
    65%).
    First build 198 s,
    second build 22 s.
    The worktree's `target/debug` also fell from 1,467,041 KiB to 207,105 KiB.
    What is lost:
    file and line numbers in backtraces and debugger line
    mapping.
    The panic message's own source location stays.
3.  Set `[profile.dev] incremental = false`:
    7,324,548 KiB before,
    5,836,036 KiB after,
    saving 1,488,512 KiB (1.42 GiB,
    20%).
    First build 212 s,
    second build 35 s (6 s slower than the 29 s control).
    What is lost:
    the incremental state itself,
    so every changed crate
    compiles from scratch.
    No feature or backtrace line is lost.
4.  Set `[profile.dev] debug = "line-tables-only"`:
    7,324,548 KiB before,
    7,322,352 KiB after,
    saving 2,196 KiB (about 0.002 GiB,
    measurement noise).
    First build 197 s,
    second build 30 s.
    Nothing is lost because Cargo 1.103's default dev profile already uses
    `line-tables-only`.

## Leaving out the debug information of dependencies

Measured on 2026-12-24 by one script,
one form after the other in the same worktree with `--jobs 6`,
while other work ran on the computer.
Its load fell during the run,
so the times of the default form,
which came first,
are too high by an amount nobody measured.
The sizes do not depend on that.

A change to the wrapper is one line at the end of `package/git-policy/cli/src/lib.rs`,
the usual reason to build these tests again.

- **Default,
  as now**:
  build folder 7,306,928 KiB,
  worktree's `target/debug` 1,464,324 KiB.
  First build 306 s,
  after a change to this package 76 s,
  after two changes to the wrapper 66 s and 41 s.
- **No debug information for dependencies**:
  build folder 3,415,236 KiB (53% less),
  `target/debug` 435,000 KiB (70% less).
  First build 155 s,
  then 22 s,
  32 s and 25 s.
- **The same,
  and incremental data for this package alone**,
  the form [the wrapper's own profile](../../cli/Cargo.toml) has:
  build folder 2,540,788 KiB (65% less),
  `target/debug` 396,536 KiB.
  First build 174 s,
  then 21 s,
  40 s and 64 s.
- **The wrapper's form without the first change**,
  from an earlier run on the same day:
  build folder 6,241,164 KiB (15% less),
  `target/debug` 1,312,516 KiB.

The first change is two lines in the package's `Cargo.toml`:

```toml
# package/git-policy/cli.container-tests/Cargo.toml: not applied
[profile.dev.package."*"]
debug = false
```

`"*"` names every package that is no member of this workspace,
so the wrapper's library counts as a dependency here.
What is lost is the file and line of a backtrace frame that lies in a dependency.
The panic message itself still says where it was raised,
also in a dependency,
and frames of this package keep their lines.

The second form keeps the incremental data of the wrapper's library,
which is what makes the build after a change to the wrapper fast.
That is why it ranks before the third,
although the third is smaller:
the difference of 0.8 GiB goes with the worktree now.

## The wrapper's other large packages

The owner list records 43 GB in 13 folders for
`package/git-policy/cli.e2e` and 40 GB in 19 folders for
`package/git-policy/cli`.
One folder of each was split read only,
by the same `du` commands:

```sh
# package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md
du -sk ~/.cargo/build/2b/324db76cb669dd
du -sk ~/.cargo/build/2b/324db76cb669dd/debug/incremental \
  ~/.cargo/build/2b/324db76cb669dd/debug/build
du -sk ~/.cargo/build/2b/324db76cb669dd/debug/incremental/* | sort -n
du -sk ~/.cargo/build/87/20bda9cfeae100
du -sk ~/.cargo/build/87/20bda9cfeae100/debug/incremental \
  ~/.cargo/build/87/20bda9cfeae100/debug/build
du -sk ~/.cargo/build/87/20bda9cfeae100/debug/incremental/* | sort -n
```

`package/git-policy/cli.e2e`,
folder `~/.cargo/build/2b/324db76cb669dd`:
3,938,301 KiB allocated (7.74 GiB apparent).
Incremental state is 2,948,187 KiB (75%).
Of that,
`git_policy_cli` is 2,069,352 KiB,
`git_policy_cli_container_tests` is 551,192 KiB,
other path dependencies are 325,585 KiB and `build_script_build` 2,026 KiB.
Dependency outputs are 990,079 KiB (25%):
`monochromatic-git-policy-cli` 415,866 KiB,
`git-policy-cli-container-tests` 100,051 KiB,
and the other crates' rlib,
rmeta,
build-script and fingerprint outputs the
rest.

`package/git-policy/cli`,
folder `~/.cargo/build/87/20bda9cfeae100`:
4,425,133 KiB allocated (8.16 GiB apparent).
Incremental state is 3,197,357 KiB (72%).
Of that,
`git_policy_cli` is 2,885,545 KiB,
`native_binary` is 304,649 KiB,
`native_candidates` is 3,945 KiB and `monochromatic_git_policy_cli` is
3,212 KiB.
Outputs under `debug/build` are 1,297,929 KiB (29%):
rlib and rmeta outputs 865,493 KiB,
build-script outputs 30,883 KiB,
fingerprints 22,694 KiB,
and a `test-fixtures` directory left by tests 370,023 KiB.

The same cause holds in both folders:
incremental state of path dependencies is 72% to 75%,
dominated by repeated copies of `git_policy_cli`'s incremental folder,
and the rest is dependency outputs carrying the same debug information.
`git_policy_cli` is the common heavy dependency of all three packages.
For size comparison,
`package/git-policy/cli.e2e` declares 43 bin and 60 test targets and one
library,
while `package/git-policy/cli` declares one bin,
two tests and one
library.
Both existing folders were built before their worktrees were removed and hold
no workspace-member program outputs,
so the program and debug-information share could not be split there.
No change was tried in either package.
