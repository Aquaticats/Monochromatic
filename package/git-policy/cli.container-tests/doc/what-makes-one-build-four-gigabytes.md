# What makes one build of the container tests four gigabytes

Both test packages of the Git wrapper,
`package/git-policy/cli.container-tests` and `package/git-policy/cli.e2e`,
build the packages they only use with no debug information,
the wrapper's own library among them.
The owner chose this on 2026-12-24,
accepting fewer line numbers in a helper's crash report.
`package/git-policy/cli` keeps [its own profile](../../cli/Cargo.toml).

```toml
# package/git-policy/cli.container-tests/Cargo.toml and package/git-policy/cli.e2e/Cargo.toml
[profile.dev.package."*"]
debug = false
```

`"*"` names every package that is no member of the workspace,
and each of the two packages is a workspace of its own,
so for `cli.e2e` the container tests' library counts as used too.

## What a test build writes and takes

Measured on 2026-12-24 with Cargo 1.103.0-nightly (09f5d233d 2026-12-22),
`cargo test --no-run --locked --offline --jobs 6`,
which builds the library,
every program and every test.
Each form had a build folder of its own,
the two forms took turns,
and other work ran on the computer at load averages from 22 to 96 on 30 threads.
Each figure is given for two runs.
The build folder is on Btrfs,
where `du -sk` counts uncompressed blocks,
and the target folder is on ZFS,
where it counts compressed ones.
"Before" is the same manifest without the setting.
The changed line is a comment appended to `package/git-policy/cli/src/lib.rs`.

### Container tests

- Build folder after a clean build:
  27,922,420 and 27,922,484 KiB before,
  9,730,884 and 9,730,964 KiB after (65% less).
- `target/debug`,
  the copy that lands in the worktree:
  1,424,625 and 1,459,973 KiB before,
  434,297 KiB in both runs after (about 70% less).
- Clean build,
  wall seconds:
  180 and 197 before,
  166 and 209 after.
  Processor seconds:
  1,139 and 1,107 before,
  980 and 1,077 after.
- Rebuild after the changed line,
  wall seconds:
  104 and 101 before,
  108 and 106 after.
  Processor seconds:
  468 and 472 before,
  383 and 358 after.

### End-to-end tests

- Build folder after a clean build:
  13,028,540 and 13,028,600 KiB before,
  4,795,056 and 4,795,036 KiB after (63% less).
- `target/debug`:
  772,144 and 899,668 KiB before,
  193,492 and 201,964 KiB after (about 75% less).
- Clean build,
  wall seconds:
  174 and 238 before,
  174 and 176 after.
  Processor seconds:
  876 and 954 before,
  832 and 870 after.
- Rebuild after the changed line,
  wall seconds:
  52 and 50 before,
  53 and 50 after.
  Processor seconds:
  212 in both runs before,
  167 and 161 after.

### What the times say

The disk saving is large and repeats.
A rebuild after a change to the wrapper takes about a fifth less processor time.
Wall time showed no difference beyond what one form differed from itself by,
so these runs do not show a faster build on a busy computer.
An earlier `cargo build` of the container tests,
without test targets,
fell from 306 to 155 seconds;
its forms ran one after the other while the load fell.

## What a crash report of a helper keeps

The panic line names file and line,
and so does every frame compiled as part of the package being built.
That includes generic code of a used package that the helper instantiates:
`addr2line` on `serde_json::de::from_reader` in a helper built with the setting still answers
`serde_json-1.0.157/src/de.rs:2744`.
The standard library comes with its own line numbers either way.

This is `fuzz_controls_cargo_stand_in`,
started with `RUST_BACKTRACE=1` and without its fixture file.
`<worktree>` stands for the checkout and `<toolchain>` for the toolchain's library source.
Before the setting:

```text
# package/git-policy/cli.container-tests: fuzz_controls_cargo_stand_in before
thread 'main' (1207930) panicked at src/bin/fuzz_controls_cargo_stand_in.rs:147:67:
outcomes file exists: Os { code: 2, kind: NotFound, message: "No such file or directory" }
stack backtrace:
   0: __rustc::rust_begin_unwind
             at /rustc/9431e4e320dee2ca9b1ddc393113a8d41d673ad5/library/std/src/panicking.rs:686:5
   1: core::panicking::panic_fmt
             at /rustc/9431e4e320dee2ca9b1ddc393113a8d41d673ad5/library/core/src/panicking.rs:80:14
   2: core::result::unwrap_failed::unwrap_failed_inner
             at /rustc/9431e4e320dee2ca9b1ddc393113a8d41d673ad5/library/core/src/result.rs:1946:9
   3: core::result::unwrap_failed::<core::io::error::Error>
             at <toolchain>/core/src/result.rs:1948:5
   4: <core::result::Result<std::fs::File, core::io::error::Error>>::expect
             at <toolchain>/core/src/result.rs:1256:23
   5: fuzz_controls_cargo_stand_in::main
             at <worktree>/package/git-policy/cli.container-tests/src/bin/fuzz_controls_cargo_stand_in.rs:147:67
   6: <fn() -> std::process::ExitCode as core::ops::function::FnOnce<()>>::call_once
             at <toolchain>/core/src/ops/function.rs:250:5
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
```

With the setting,
the report is the same line for line except the thread's number,
because this crash passes through no used package.

A frame in the compiled code of a used package names its function and nothing else.
`addr2line --functions --demangle` on the wrapper's `sha256`,
as linked into `check_wrapper`,
shows it:

```text
# package/git-policy/cli.container-tests: check_wrapper, before
git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256
<worktree>/package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/sha_1_and_sha_256_of_bytes/sha_1_and_sha_256.rs:48
# package/git-policy/cli.container-tests: check_wrapper, after
git_policy_cli::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256
??:?
```

With the setting,
`cargo nextest run --no-fail-fast` passed all 3,329 tests of the container tests and all 671 of the end-to-end tests,
so no test expects a file and line of a caller in a used package.

## Where the size came from

The rest of this page was measured on 2026-12-24 before the setting,
on `cargo build` of the container tests,
which builds no test targets.

### How the build was made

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

### Where the 4 GB were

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

### What each part is good for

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

### Changes tried one at a time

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

### Forms of the setting that were compared

One run on the same day built the container tests with `cargo build`:

- the default profile:
  build folder 7,306,928 KiB;
- no debug information for used packages,
  the form chosen:
  3,415,236 KiB;
- the same,
  with incremental data for this package alone:
  2,540,788 KiB,
  and a rebuild after a change to the wrapper then has no incremental data for the wrapper's library;
- incremental data for this package alone,
  debug information kept:
  6,241,164 KiB.

### The wrapper's other large packages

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
No change was tried in either package in this split.
The setting was measured in `cli.e2e` afterwards,
and `cli` has no change from it.
