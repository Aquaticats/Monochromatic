# Cargo 1.102.0-nightly rebuilds a build folder a 24-hour cleanup has aged, except for a build running during the sweep and for a build script whose `out/` folder it deletes alone

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
This record keeps the names of its time.

## Status

Unapproved and non-final;
the owner declares completion.

Measured on this host on 2026-11-28 with the toolchain this repository pins
(`toolchain.lock.json`,
row `rust`):
`rustc 1.102.0-nightly (c82ce1563 2026-11-27)`,
`cargo 1.102.0-nightly (ae8f06eb4 2026-11-21)`,
reached through `cargo-shadow 0.1.5-alpha.20`.

Every build ran in its own `systemd-run --user --scope --slice=agent-work.slice`,
and every file the measurements read or wrote stayed in the run's own worktree or its own scratch folder.
No build folder on this host was read,
written or deleted,
and `~/.cargo/build` was not walked.

What was measured,
with which commands,
is under "What was measured";
what each of the five arms showed is under "What each arm showed";
the evidence type behind every claim is under "What this rests on".

## The answer, and how to get unstuck

Cold builds and not broken trees holds for a build folder this cleanup empties while nothing is building,
and it does not hold for arm 4,
a build running when the sweep deletes artifacts cargo has already judged fresh,
nor for arm 3D,
a tree whose build-script `out/` folder is deleted while that script's fingerprints stay.

Every arm that emptied a folder while nothing built held,
and each was measured:

- a folder it has already emptied rebuilds from cold,
  every crate of the workspace (arm 1);
- a partly emptied one rebuilds every unit it took and every unit above them (arm 2);
- compiled outputs without fingerprints and fingerprints without compiled outputs both rebuild (arms 3A and 3B);
- a lost incremental folder costs nothing at that moment (arm 3C);
- a partly emptied test build relinks its test binaries and passes every test (arm 5).

What the two failing cases look like,
and how to get going again:

- A build that is running when the sweep lands fails,
  with rustc naming extern files that no longer exist (arm 4).
  Nothing is left broken:
  running the same command again succeeded,
  and nothing had to be removed.
- A tree whose build-script `out/` folder is deleted while that script's fingerprints stay
  fails every build with `error: couldn't find file .../generated_constant.rs`,
  and never recovers by itself (arm 3D).
  Remove that build script's unit folder,
  which is `~/.cargo/build/toolchain/<toolchain>/<shard>/<remainder>/debug/build/<crate>/<unit-hash>`
  under this machine's `cargo-shadow`,
  or run `cargo clean --package <crate>` from the package with the same `build.build-dir` value in effect;
  both are in "Verified workarounds".

## Symptom

Three things a person meets after a cleanup that deletes build files by age.

A build that was warm yesterday compiles everything again.
Nothing is wrong and nothing says why:
the same command that printed `Finished` in a second now prints a `Compiling` line per crate.
The build folder holds no `.fingerprint/` or `deps/` folder to inspect either,
because on this machine those never lived in the package's `target/`
(`doc/decision/cargo-build-dir-host-cache.md`,
"What Cargo splits").

A build that was running when the cleanup fired dies,
and the error names files,
not sources:

```text
error: extern location for `zmij` does not exist at `<build-dir>/.../out/libzmij-<unit-hash>.rmeta`
error: extern location for `itoa` does not exist at `<build-dir>/.../out/libitoa-<unit-hash>.rmeta`
error: extern location for `memchr` does not exist at `<build-dir>/.../out/libmemchr-<unit-hash>.rmeta`
error: could not compile `serde_json` (lib) due to 3 previous errors
```

A crate with a build script stops building altogether,
and the message blames a generated file that the build script would write:

```text
error: couldn't find file `<build-dir>/.../out/generated_constant.rs`
error: could not compile `build-script-writes-a-constant` (lib) due to 1 previous error
```

The third one repeats on every later build until a folder is removed by hand,
which is what the top of this record says how to do.

## What was measured

Recorded from the run's own clock,
`date --iso-8601=seconds`,
between 2026-11-28T19:29:33-05:00 and 2026-11-28T19:46:01-05:00.

### Machine, toolchain and scope

- The host has 6 CPUs (`nproc`).
- Every build,
  test and clean ran in its own scope of this shape:

  ```sh
  systemd-run --user --scope --slice=agent-work.slice \
    --property=MemoryMax=<cap> --property=CPUQuota=<cap> --property=TasksMax=1024 \
    --property=IOWeight=1 --property=RuntimeMaxSec=<bound> --expand-environment=no \
    -- <command>
  ```

  The toy workspace ran at `CPUQuota=300%` and `MemoryMax=4G`;
  the real crate of arm 4 ran at `CPUQuota=100%` and `MemoryMax=4G`,
  so that its build was long enough to act in
  (see arm 4);
  the 135-package crate of the cost measurement ran at `CPUQuota=300%` and `MemoryMax=8G`.
- A time in this record is wall time,
  measured with `date +%s%3N` around the scoped command,
  so it includes the scope's own start (tens of milliseconds).
  Each is written beside a warm build of the same command in the same round.

### Where cargo puts what, on this machine

`~/.cargo/config.toml` sets:

```toml
# ~/.cargo/config.toml
[build]
build-dir = "/home/user/.cargo/build/{workspace-path-hash}"
```

so the intermediates of every build land in `<cargo home>/build/<shard>/<remainder>`,
one folder per workspace path,
and `<workspace>/target/` keeps only final artifacts
(`doc/decision/cargo-build-dir-host-cache.md`,
"How the template resolves here").

On this machine `cargo` on `PATH` is `cargo-shadow`,
which re-keys that folder per toolchain:
`<base>/toolchain/<toolchain>/<shard>/<remainder>`
(`package/cargo-shadow/cli/src/lean_keyed_folder.rs`,
line 5:
`//! '<base>/toolchain/<toolchain>/<xx>/<14 hex>' for the child cargo only,`).
So a build run as plain `cargo` here writes one level deeper than the template says,
and the cleanup deletes both shapes,
because both live under `~/.cargo/build`.

Two consequences decide how this measurement had to be built.

- `--target-dir` alone moves nothing that matters.
  Measured:
  a fresh build with `--target-dir <folder>` and no other override wrote 6 files there:
  the binary `.../debug/bin-prints`,
  its `.d`,
  the proc-macro cdylib,
  `examples/`,
  and cargo's two lock files,
  which `find <folder> -type f | wc --lines` counted.
  The intermediates went to the configured build dir instead.
  There is no `deps/` and no `.fingerprint/` in a package's `target/` on this machine.
- The layout is per unit,
  not per category.
  Under the build dir each unit owns a folder:

  ```text
  <build-dir>/<profile>/build/<crate>/<unit-hash>/{fingerprint,out,run}/
  <build-dir>/<profile>/incremental/<crate>-<hash>/<session>/
  ```

  `out/` holds the compiled outputs,
  `fingerprint/` the freshness records,
  and `run/` a build script's run record.
  A `test` build puts its test executables in `out/` too,
  which is why `cargo test --no-run` names them there (arm 5).

So every arm below gives two folders,
as the account does:
a **build folder**,
the analogue of `~/.cargo/build/toolchain/<toolchain>/<shard>/<remainder>` for a cargo run here,
which is the one the cleanup deletes,
and a **target folder**,
the analogue of `<workspace>/target/`,
which the cleanup never touches.

### The rule this imitates, and what the guard allows

The account's rule is `e %h/.cargo/build - - - 24h -`
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The 24-hour cleanup of cargo's build folder is allowed its lock").
`systemd-tmpfiles` was not run and no tmpfiles rule was written.
Instead,
for each arm a marker file was touched at the chosen moment,
`find <build-dir> -type f ! -newer <marker> -print` listed the files older than it,
the list was checked with `rg --count --invert-match --fixed-strings <build-dir>/` to confirm every
path lay under the build folder,
and only then was the deletion issued,
over literal folder names,
followed by the removal of the folders it left empty.

This repository's guard on deletions refuses a path a shell computes,
so a deletion is issued as literal folder names.
That makes the deletion coarse in one direction,
and each arm states exactly where it was coarser than the rule:

- Whole unit folders,
  and whole incremental session folders,
  were removed by name.
- Arm 5's deletion therefore took 18 files that were newer than its marker,
  all inside incremental session folders;
  no unit those sessions belonged to was recompiled next,
  so nothing observable changed.
- Arm 4 kept the folders the running compiler was writing into.

`find -delete`,
a path built from a variable,
and a deletion re-expressed through another program are all refused here (`AGENTS.md` rule `RLW`),
so a deletion is the list in section `The rule this imitates, and what the guard allows` followed by `rm --recursive --force` over names a reader can check.

### The toy workspace

Four members,
no third-party dependency,
so every build runs offline:

```toml
# <fixture>/Cargo.toml
[workspace]
resolver = "3"
members = [
  "libs/lib-total",
  "libs/build-script-writes-a-constant",
  "libs/macro-shout",
  "apps/bin-prints",
]
```

```toml
# <fixture>/libs/lib-total/Cargo.toml
[package]
name = "lib-total"
version = "0.1.0"
edition = "2024"

[lib]
path = "src/lib.rs"
```

```rust
// <fixture>/libs/lib-total/src/lib.rs
//! A library the binary calls, with one unit test so `cargo test` has something to run.

/// Adds two numbers.
pub fn sum_of(left: i32, right: i32) -> i32 {
  left + right
}

#[cfg(test)]
mod tests {
  use super::sum_of;

  #[test]
  fn adds_two_numbers() {
    assert_eq!(sum_of(2, 3), 5);
  }
}
```

```toml
# <fixture>/libs/build-script-writes-a-constant/Cargo.toml
[package]
name = "build-script-writes-a-constant"
version = "0.1.0"
edition = "2024"
build = "build.rs"

[lib]
path = "src/lib.rs"
```

```rust
// <fixture>/libs/build-script-writes-a-constant/build.rs
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
  let out_dir = PathBuf::from(
    env::var_os("OUT_DIR").expect("cargo sets OUT_DIR for a build script"),
  );
  fs::write(
    out_dir.join("generated_constant.rs"),
    "pub const BUILT_CONSTANT: i32 = 7;\n",
  )
  .expect("the build script writes its generated file");
  println!("cargo::rerun-if-changed=build.rs");
}
```

```rust
// <fixture>/libs/build-script-writes-a-constant/src/lib.rs
include!(concat!(env!("OUT_DIR"), "/generated_constant.rs"));

/// Returns the constant the build script generated.
pub fn built_constant() -> i32 {
  BUILT_CONSTANT
}
```

```toml
# <fixture>/libs/macro-shout/Cargo.toml
[package]
name = "macro-shout"
version = "0.1.0"
edition = "2024"

[lib]
name = "macro_shout"
path = "src/lib.rs"
proc-macro = true
```

```rust
// <fixture>/libs/macro-shout/src/lib.rs
use proc_macro::TokenStream;

/// Upper-cases the string literal passed to it, at compile time.
#[proc_macro]
pub fn shout(input: TokenStream) -> TokenStream {
  let source = input.to_string();
  let upper = source.to_uppercase();
  upper.parse().expect("an upper-cased string literal is still a string literal")
}
```

```toml
# <fixture>/apps/bin-prints/Cargo.toml
[package]
name = "bin-prints"
version = "0.1.0"
edition = "2024"

[dependencies]
lib-total = { path = "../../libs/lib-total" }
build-script-writes-a-constant = { path = "../../libs/build-script-writes-a-constant" }
macro-shout = { path = "../../libs/macro-shout" }

[[bin]]
name = "bin-prints"
path = "src/main.rs"
```

```rust
// <fixture>/apps/bin-prints/src/main.rs
use build_script_writes_a_constant::built_constant;
use lib_total::sum_of;
use macro_shout::shout;

fn main() {
  let total = sum_of(2, 3);
  println!("total {total} built {} {}", built_constant(), shout!("shouted"));
}

#[cfg(test)]
mod tests {
  #[test]
  fn total_is_five() {
    assert_eq!(super::sum_of(2, 3), 5);
  }
}
```

Every toy command in section `The toy workspace` is this shape,
with the two folders named on the command line:

```sh
cargo -Z unstable-options -C <fixture> \
  --config 'build.build-dir="<build-dir>"' \
  build|test --offline --target-dir <target-dir>
```

`-Z unstable-options` is needed for `-C`.
`--config build.build-dir` overrides the account's value for the run,
which is what kept every intermediate inside the run's own scratch folder.
Each round checked that the build went where it was told,
from the folder's own contents:
`find <build-dir> -type f | wc --lines` lists what it holds,
and `ls -a <target-dir>/debug` lists what reached the target folder.
`--verbose` says the same,
its `--out-dir` arguments naming `<build-dir>`.

The real crates,
each built with the same two overrides:

- `package/codex-plugin/bash-limit`:
  12 packages in its `Cargo.lock`,
  one binary,
  no build script.
  This is the crate of arm 4,
  chosen small so that the folders a deletion names stay short enough to write literally.
- `package/forbidden-strings/cli`:
  135 packages in its `Cargo.lock`,
  one binary,
  one build script,
  9,635 lines of source.
  Used only for the cold-versus-warm cost of a large real crate.

## What each arm showed

### Arm 1: everything old

Sequence:
build into an empty build folder,
warm build,
marker,
delete every file older than the marker,
build again.

- First build,
  empty folder:
  exit 0,
  530 ms,
  `Compiling build-script-writes-a-constant`,
  `macro-shout`,
  `lib-total`,
  `bin-prints`,
  `Finished dev profile ... in 0.50s`.
- Warm builds,
  nothing changed:
  exit 0,
  24 ms,
  25 ms and 29 ms,
  each `Finished ... in 0.00s`.
- Marker at 2026-11-28T19:34:24-05:00,
  after the last warm build.
  The list held 130 files,
  which was every file in the build folder
  (`wc --lines` on the listing,
  and `find <build-dir> -type f | wc --lines` on the folder);
  none of them was outside the build folder.
  The deletion removed the folder's `debug/` tree and `.rustc_info.json` whole.
- Build again,
  2026-11-28T19:34:48-05:00:
  exit 0,
  831 ms,
  the same four `Compiling` lines,
  `Finished dev profile ... in 0.66s`.
  Every crate of the workspace compiled again,
  so it was a whole cold build.
- Warm build after it:
  30 ms.

Cost:
831 ms against 24 to 29 ms warm,
a factor of 29 to 35,
for four small crates.
The cost of this arm is the whole compile,
which is what the owner was shown it would be.

### Arm 2: partly old

Sequence,
in the folder arm 1 ended in:
change one source file of the binary,
build,
warm build,
marker,
delete every file older than the marker,
build again.

- The second build (after adding a comment to `apps/bin-prints/src/main.rs`):
  exit 0,
  339 ms,
  `Dirty bin-prints ...: the file 'apps/bin-prints/src/main.rs' has changed (...)` and one `Compiling` line.
  The other three units stayed `Fresh`.
- Marker at 2026-11-28T19:34:59-05:00,
  before that build started.
- The listing held 118 of the folder's 130 files:
  the three dependency unit folders whole,
  the incremental sessions of every crate that was not rebuilt,
  `.rustc_info.json`,
  and `debug/.cargo-build-lock`.
  Deleted as the three unit folders and the incremental session folders those units owned;
  `find ... ! -newer <marker> | wc --lines` was 0 afterwards,
  so the deletion matched the listing exactly.
  The binary's own unit folder and its incremental session stayed,
  as the marker said they should.
- Build again,
  2026-11-28T19:35:25-05:00:
  exit 0,
  279 ms.
  Cargo rebuilt all three dependencies,
  `Compiling build-script-writes-a-constant`,
  `Compiling macro-shout`,
  `Compiling lib-total`,
  and marked the binary:
  `Dirty bin-prints ...: info of dependency 'build-script-writes-a-constant' changed`,
  then `Compiling bin-prints`,
  `Finished dev profile ... in 0.24s`.
- Warm build after it:
  60 ms and 30 ms.

Does anything get rebuilt wrongly,
or left stale?
No,
in this arm.
Everything whose fingerprint went was compiled again,
and the binary that cargo had judged fresh,
because a dependency's fingerprint information had changed,
was compiled again.
No unit linked against a file that was gone:
the check ran before the link.

Cost:
279 ms against 30 to 60 ms warm,
a factor of 5 to 9,
and less than a cold build because the rebuilt units kept their incremental sessions.

### Arm 3: outputs gone, fingerprints kept, and the other way round

Four separate deletions,
each followed by one build,
in one folder that each build repaired.
Cold build in an empty folder:
exit 0,
366 ms. Warm builds:
37 ms and 32 ms.

#### Arm 3A: every compiled output deleted, every fingerprint kept

- Deleted the `out/` folder of all six units (`rm --recursive --force` over the six literal paths).
- Build:
  exit 0,
  1,012 ms,
  and cargo named the reason for each unit:

  ```text
  Dirty build-script-writes-a-constant ...: couldn't read metadata for file `<build-dir>/.../out/build_script_build`
  Dirty lib-total ...: couldn't read metadata for file `<build-dir>/.../out/liblib_total-<unit-hash>.rlib`
  Dirty macro-shout ...: couldn't read metadata for file `<build-dir>/.../out/libmacro_shout-<unit-hash>.so`
  Dirty bin-prints ...: couldn't read metadata for file `<build-dir>/.../out/bin_prints`
  ```

  All four crates compiled again,
  the build script ran again,
  and the build succeeded.
  The crate folders between `<build-dir>` and `out/` are `<profile>/build/<crate>/<unit-hash>`,
  each unit owning its own hash.
- Cost:
  1,012 ms against 32 to 37 ms warm,
  a factor of 27 to 32.

#### Arm 3B: every fingerprint deleted, every compiled output kept

- Deleted the `fingerprint/` folder of all six units.
- Build:
  exit 0,
  188 ms,
  four `Compiling` lines,
  `Finished dev profile ... in 0.15s`,
  and no `Fresh` or `Dirty` line,
  because there was no fingerprint left to compare with.
- Cost:
  188 ms against 32 to 37 ms warm,
  a factor of 5 to 6.

#### Arm 3C: the incremental folder alone

- Deleted `<build-dir>/debug/incremental` whole.
- Build:
  exit 0,
  53 ms,
  `Fresh` for all four units,
  `Finished dev profile ... in 0.00s`.
  Nothing was rebuilt and nothing failed.
  The loss is paid by the next unit that actually recompiles,
  not by this build.
- Cost:
  53 ms,
  indistinguishable from a warm build at 32 to 37 ms.

#### Arm 3D: the build script's output folder alone

- Deleted `out/` of the build script's run unit,
  the folder holding `generated_constant.rs` that the library's `include!` reads.
  The script's own fingerprint stayed.
- Build:
  exit 101,
  331 ms,
  and cargo did not run the script again:

  ```text
  Dirty build-script-writes-a-constant ...: the file `<build-dir>/.../out/generated_constant.rs` is missing
  Compiling build-script-writes-a-constant v0.1.0 (<fixture>/libs/build-script-writes-a-constant)
  error: couldn't find file `<build-dir>/.../out/generated_constant.rs`
  error: could not compile `build-script-writes-a-constant` (lib) due to 1 previous error
  ```

  The run unit's fingerprint still said the script had run with the same inputs,
  so cargo recompiled the library and never regenerated the file it reads.
- Build again,
  nothing changed:
  exit 101,
  78 ms,
  the same two error lines.
  It does not recover by itself.
  A third attempt on a second fixture failed the same way.
- Recovery that works:
  delete the run unit's `fingerprint/` folder,
  then build.
  Exit 0,
  1,352 ms:
  the script ran again (`Compiling build-script-writes-a-constant`),
  the binary relinked,
  `Dirty bin-prints ...: the dependency 'build-script-writes-a-constant' was rebuilt`.
  "Verified workarounds" has the command and a second recipe.
- A warm build after the recovery wrote nothing into the build folder
  (`find <build-dir> -type f -newer <marker> | wc --lines` printed 0 files):
  no build refreshes a fingerprint it does not rewrite,
  so ages inside one folder move together.

### Arm 4: emptied while a build runs

The real crate is `package/codex-plugin/bash-limit`:
one binary,
12 packages,
no build script.

- Cold build into an empty folder:
  exit 0,
  7,914 ms,
  `Finished dev profile ... in 4.73s`.
- Warm builds,
  nothing changed:
  220 ms and 192 ms,
  each `Finished ... in 0.01s`.
- To have a build long enough to act in,
  the two slowest dependencies' unit folders
  (`serde_core` and `serde_json`) were deleted before it,
  so cargo had to rebuild them;
  the tree was then partly old,
  which is the state a daily sweep leaves.
- Marker at 2026-11-28T19:43:08-05:00,
  before the build started.
  The build started at 19:43:14,
  the deletion ran at 19:43:15,
  and the run ended at 19:43:17.
- The deletion removed the unit folders of `itoa`,
  `memchr` and `zmij`,
  every file in which was older than the marker (the cold build had finished at 19:42).
  The folders the running compiler writes into,
  the crate's own and the incremental folder,
  were kept,
  so the deletion was coarser than the rule in one direction only:
  it left the crate's own older files,
  which cargo had already judged stale.
- Build:
  exit 101,
  2,772 ms for the whole scoped run,
  and the error named the three deleted externs (the text is under "Symptom"),
  ending `error: could not compile 'serde_json' (lib) due to 3 previous errors`.
  Before the deletion cargo had printed `Fresh zmij`,
  `Fresh itoa` and `Fresh memchr`:
  it had judged them good and never looked again.
- Build again,
  unchanged:
  exit 0,
  1,738 ms.
  `Compiling zmij`,
  `Fresh serde_core`,
  `Compiling itoa`,
  `Compiling memchr`,
  `Compiling serde_json`,
  `Dirty monochromatic-codex-plugin-bash-limit ...`,
  `Compiling monochromatic-codex-plugin-bash-limit`,
  `Finished ... in 1.57s`.
  Nothing had to be removed and nothing was left behind.
- Warm build after it:
  204 ms.

Cost:
the arm's build is not a cost figure,
since it failed;
the cold build of this crate against its warm build is 7,914 ms against 192 to 220 ms,
a factor of 36 to 41.

### Arm 5: a test binary

Sequence in a folder of its own:
`cargo test --no-run`,
warm `--no-run`,
change one test in the library,
`--no-run` again,
marker,
delete every file older than the marker,
then `cargo test`.

- First `cargo test --no-run` in an empty folder:
  exit 0,
  304 ms,
  four `Compiling` lines and four `Executable` lines.
  Every test executable is named under `<build-dir>/debug/build/<crate>/<unit-hash>/out/`,
  so the cleanup deletes the test binaries themselves.
- Warm `--no-run`:
  30 ms and 27 ms.
- Second build after adding a test to `libs/lib-total/src/lib.rs`:
  exit 0,
  172 ms,
  `Dirty lib-total ...: the file 'libs/lib-total/src/lib.rs' has changed (...)`.
- Marker at 2026-11-28T19:37:39-05:00,
  before that build started.
  171 of the folder's 210 files were older than it.
  The deletion removed 13 unit folders and 8 incremental folders;
  21 files remained afterwards.
  That took 18 files that were newer than the marker,
  all inside incremental session folders,
  whose loss shows only at a later recompile:
  no unit they belonged to was rebuilt by the next build.
- `cargo test`,
  2026-11-28T19:38:36-05:00:
  exit 0,
  811 ms.
  `Compiling build-script-writes-a-constant`,
  `Compiling macro-shout`,
  `Fresh lib-total`,
  `Dirty bin-prints ...: info of dependency 'build-script-writes-a-constant' changed`,
  `Compiling bin-prints`,
  `Finished test profile ... in 0.52s`.
  Then `running 1 test ... test tests::total_is_five ... ok`,
  `running 2 tests ... test tests::adds_negatives ... ok`,
  `test tests::adds_two_numbers ... ok`,
  and `test result: ok. 3 passed; 0 failed` across the binaries.
  So the deleted test executables of the two crates were relinked and every test ran.
- Warm `cargo test` after it:
  320 ms and 126 ms,
  all tests passing again.
  `cargo test` spends that time starting seven test binaries even when it compiles nothing.

Cost:
811 ms against 126 to 320 ms warm,
a factor of 2.5 to 6.4.

## Cold against warm, for a real crate

`package/forbidden-strings/cli`,
135 packages,
`CPUQuota=300%`:

- Two cold builds from an empty build folder:
  103,239 ms (`Finished ... in 1m 40s`) and 84,953 ms (`Finished ... in 1m 24s`).
  Both printed `Blocking waiting for file lock on package cache`,
  three times and once,
  so both include waiting for another session's cargo;
  neither is a clean figure,
  and the spread of 18 s between them is that wait plus host load.
- Warm builds:
  345 ms (`Finished ... in 0.13s`),
  and one run at 3,400 ms that printed `Blocking waiting for file lock on package cache` three times.

So a cold build of a large real crate on this machine costs between 85 and 103 seconds,
where the warm build costs about a third of a second,
a factor of roughly 250 to 300,
and the factor is not tighter than that because this host is shared and its package cache locks are shared.

## What does not work

- **Building again after a build-script `out/` folder is gone.**
  Arm 3D:
  two more builds printed the same two error lines.
  Cargo does not re-run a build script whose fingerprint still matches.
- **`cargo clean --package <crate>` where cargo did not create the target dir.**
  A target folder made with `mkdir` and then used through `--target-dir` has no `CACHEDIR.TAG`,
  and cargo refuses:

  ```text
  error: cannot clean `<target-dir>`: missing or invalid `CACHEDIR.TAG` file
   |
   = note: cleaning has been aborted to prevent accidental deletion of unrelated files
  ```

  It exits 101 and deletes nothing.
  A target dir cargo created itself holds the tag
  (measured:
  the first build into a target folder that did not exist wrote `CACHEDIR.TAG` there),
  and in that case the clean works.
- **Deleting `target/debug/deps` or `target/debug/.fingerprint` on this machine.**
  Neither exists:
  `--target-dir` moves nothing that matters here,
  and a package's `target/debug/` holds only final artifacts and cargo's two lock files.
  A cleanup aimed at those paths deletes nothing and changes nothing.
- **Expecting a build folder emptied by age to be rebuilt the way it was left.**
  It is compiled from cold;
  nothing is remembered about it,
  and nothing needs to be.

## Verified workarounds

1. **A build that failed because a build script's output folder went missing** (arm 3D).
   Run `cargo clean --package <crate>` from the package,
   with the same `build.build-dir` value in effect,
   and build again.
   Measured on a fresh fixture whose target dir cargo had created:
   `Removed 26 files, 488.1KiB total`,
   then a build that exited 0 and compiled `build-script-writes-a-constant` and `bin-prints`.
   Tradeoff:
   the clean removes that crate's final artifacts too,
   so its dependents link again,
   which here took 0.17 s.

2. **The same failure where `cargo clean` refuses because of the tag** (that is,
   where the target dir came into being another way).
   Remove the build script's unit folder by name instead,
   and build again:

   ```sh
   rm --recursive ~/.cargo/build/toolchain/<toolchain>/<shard>/<remainder>/debug/build/<crate>/<unit-hash>
   ```

   Measured:
   deleting only that unit's `fingerprint/` folder was enough;
   the next build exited 0 in 1,352 ms.
   Tradeoff:
   the whole crate and everything above it compiles again,
   which is the same cost as the clean,
   without touching the target dir.

3. **A build killed by a sweep that landed while it ran** (arm 4).
   Run the same command again.
   Measured:
   exit 0 in 1,738 ms,
   compiling the three deleted dependencies,
   `serde_json` and the crate itself;
   the `serde_core` rebuild the killed run had finished was still `Fresh`.
   Tradeoff:
   the time of a partly cold build,
   and nothing else.

## What this rests on

- Every exit status,
  time,
  `Fresh`,
  `Dirty`,
  `Compiling` and error line in section `What this rests on` is a real invocation of the pinned toolchain,
  quoted from that invocation's saved log.
  Paths that were the run's own scratch folder are written as `<build-dir>`,
  `<target-dir>` and `<fixture>`,
  and unit hashes as `<unit-hash>`,
  because scratch expires a day after the run;
  the folders and line text are otherwise as printed.
- The two sentences this measurement was asked to test are the project's own record
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`):
  "cargo rebuilds a missing output,"
  and "so the cost is cold builds and not broken trees;".
  Both hold for arms 1,
  2,
  3A,
  3B,
  3C and 5.
  Arm 4 keeps the first,
  since the next build rebuilt what was gone,
  and breaks the second,
  since a build that ran across the sweep failed.
  Arm 3D breaks the first,
  since cargo did not rebuild the missing output,
  and it costs work until a folder is removed.
- The layout facts rest on this machine's configuration,
  and on `doc/decision/cargo-build-dir-host-cache.md`:
  `build-dir` splits intermediates from final artifacts,
  and nothing of interest sits in a package's `target/`.
  Both were re-checked here by listing the folders a build created.
- Cargo's own source was not read.
  It is not part of the pinned toolchain's components on this machine,
  and no statement above claims what cargo's code does:
  each one is what the tool printed,
  with the mechanism named only where the print itself names it
  (`couldn't read metadata for file ...`,
  `extern location for ... does not exist at ...`,
  `couldn't find file ...`).
- No stand-in for any program's output is used anywhere in this record.

## Upstream filing decision

Nothing was filed,
and this record holds no draft.

The run that produced it was not asked to file,
and its brief says filing is not part of the task.
Beyond that,
nothing here is upstream's fault in a way that needs a report:

- The behaviour of arms 1,
  2,
  3A,
  3B,
  3C and 5 is correct and by design:
  a missing output,
  a missing fingerprint and a lost incremental cache are all handled by rebuilding.
- Arm 4 is the interaction of two programs each behaving as designed:
  a cleanup deletes by age,
  and a build caches the judgement it made at its start.
  The defect,
  if any,
  is in the decision to let that cleanup run over build folders that builds use,
  which is this repository's decision to revisit,
  not cargo's.
- Arm 3D is the one case where cargo could plausibly be argued to be at fault:
  the build script's run unit does not notice that a file it wrote has gone.
  Filing that would need the six-constraint audit in `.agents/skills/troubleshooting-doc/SKILL.md`,
  a source trace with commit-pinned citations,
  a duplicate search and a runnable reproduction,
  none of which this measurement round did.

## Open questions

- Could a sweep that never runs across a build be had,
  by giving the rule a cutoff longer than this host's longest build,
  or by having it skip while a `cargo` or `rustc` runs under the workload slice?
  Not tried here:
  the rule is the owner's,
  and this run writes no tmpfiles rule.
- Does a build script that writes one file per run,
  and reads it from a later unit,
  hit the arm 3D failure on every cargo version in use here,
  or only on this nightly's per-unit layout?
  Not measured;
  only this toolchain was run.
- Would arm 4 fail the same way if the sweep ran at the start of a build instead of 1.5 s in?
  The timing of the deletion inside the build was not varied.
- Does `cargo-shadow lean`,
  the other cleanup that removes build trees,
  ever leave a build script's `out/` folder behind its fingerprint?
  Not measured;
  the decision record says the two cleanups then delete in one tree by different rules.
