# A `cargo-dylint` built from upstream's merged fix, measured on 2026-11-29

Purpose:
  the measurement behind the dated section this round added to the proposal,
  `doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`,
  for the last of the ways that proposal lists to make `rust/avoidable-closure` report on the nightly `toolchain.lock.json` names:
  a `cargo-dylint` built from upstream's own source.
  Status:
  a record of measurements,
  unapproved and non-final.
  The owner declares completion,
  and nothing here puts the question to them.

Nothing changed in the plan,
  the lock,
  `toolchain.plan.json`,
  any `rust-toolchain.toml`,
  or the library crate:
  the library's toolchain file named `nightly-2026-11-29` in every run below,
  and the two states that needed a different file or a patch were scratch copies under the round's scratch folder.

## The commit, and what its fix changes

- The pull request is 2203,
  "Infer early diagnostic output type across nightlies",
  merged 2026-11-24T14:24:59Z (`gh pr view 2203 --repo trailofbits/dylint --json mergeCommit,title,state,mergedAt`).
- Its merge commit is `a7c307ff5d0efa930d0c653ff8258abfd16d86f7`,
  committed 2026-11-24T14:24:06Z,
  with one parent,
  `f22a08d848800827a5409ea9ede2e5b2c0dd130e`.
  The commit is not a merge commit:
  it is a squash of the branch,
  so the change is in the commit itself.
- The change is four lines in two files,
  and it is the same line in each.
  `measurements/upstream-merge-commit-a7c307ff.txt` holds the commit object and the whole diff;
  the function the fix touches now reads:

  ```text
  // driver/src/lib.rs:182-187 at a7c307ff, and utils/linting/src/lib.rs:789-794 there.
  #[rustversion::since(2024-03-05)]
  fn early_error(msg: impl Into<rustc_errors::DiagMessage>) -> ! {
      #[allow(clippy::default_trait_access)]
      let handler = rustc_session::EarlyDiagCtxt::new(Default::default());
      handler.early_fatal(msg)
  }
  ```

  Its parent's version of that function named the path the compiler moved,
  `rustc_session::config::ErrorOutputType`,
  in the same call (`driver/src/lib.rs:177-178` and `utils/linting/src/lib.rs:784-785` of the parent).
- The mechanism,
  in the commit's own words:
  "Use the argument type of EarlyDiagCtxt::new to select the default error output type.
  This keeps the driver and linting utility compatible with nightly toolchains that moved ErrorOutputType out of rustc_session::config."
  On `nightly-2026-11-29` that path is no longer public:
  the compiler says so at `dylint_linting-6.4.0/src/lib.rs:794:66`,
  `error[E0603]`,
  because `ErrorOutputType` is private there,
  and its note points at `rustc_session/src/config.rs:44`,
  where the compiler re-imports the enum from `crate::output` instead of defining it (`measurements/arm-released-2026-11-29.log`).
  Writing `Default::default()` lets the argument type of `EarlyDiagCtxt::new` pick the type,
  so the source names no path that can move.
- The newest commit of upstream's `master` on this day that holds the fix is `98e6dcd89af4811246a4952d122cfc1f879e9a06`,
  committed 2026-11-29T15:48:14Z,
  which differs from the merge commit in examples and CI only;
  both commits carry `driver/src/lib.rs:185` and `utils/linting/src/lib.rs:792` with `Default::default()`,
  and both carry version `6.4.0` in all five manifests (`measurements/upstream-master-head-commit-98e6dcd8.txt`).

## How `cargo-dylint` names the driver it builds, read from source

Every line below is from `trailofbits/dylint` at `a7c307ff`,
  which is `measurements/upstream-source-excerpts.txt` in full.

- Which crate and which version:
  `dylint/src/driver_builder/mod.rs:215` builds the spec `version = "=<CARGO_PKG_VERSION>"`,
  from the version of the `dylint` crate that `cargo-dylint` is linked with,
  and `:217-219` appends `path = <DYLINT_DRIVER_MANIFEST_DIR>` when that constant is `Some`.
  The two halves are joined at `:221` and written into the throwaway crate's `Cargo.toml` at `:224`,
  through the template at `:243-257` whose dependency line is `dylint_driver = {{ {dylint_driver_spec} }}`.
- From where:
  `dylint/build.rs:20-39` decides `DYLINT_DRIVER_MANIFEST_DIR`.
  It is `None` when the `__driver_from_crates_io` feature is on,
  when the `dylint` crate's manifest directory is under `$CARGO_HOME`,
  when that directory ends with `target/package`,
  or when `DOCS_RS` is set;
  otherwise it is `Some(<that directory>/../driver)`,
  and the build asserts that the directory exists.
  A `cargo install --path dylint/cargo-dylint`,
  from a source checkout,
  therefore bakes the checkout's own `driver` directory into the binary,
  and only a crates.io tarball,
  a docs build or an explicit feature makes it ask crates.io.
- What the driver build then runs:
  `dylint/src/driver_builder/mod.rs:140-209` writes the crate into a `tempdir`,
  runs `cargo build` in it with `sanitize_environment` (which removes `RUSTUP_TOOLCHAIN`,
  `CARGO` and `RUSTC`,
  `internal/src/rustup.rs:15-22`) and with `RUSTFLAGS` carrying an absolute `-Wl,-rpath,<toolchain>/lib`,
  and copies `target/debug/dylint_driver-<toolchain>` to `<drivers>/<toolchain>/dylint-driver`.
  The crate it writes depends on `dylint_driver`,
  `anyhow` and `env_logger` (`:251-254`),
  and carries a `rust-toolchain.toml` naming the same toolchain with `llvm-tools-preview` and `rustc-dev` (`:259-266`),
  which is what the rustup proxy reads after `RUSTUP_TOOLCHAIN` was removed.
- Which directory the driver lands in:
  `:70-98` reads `DYLINT_DRIVER_PATH` first (deprecated,
  with a warning) and then `DYLINT_HOME`;
  `:100-113` puts `$DYLINT_HOME/drivers` or `~/.dylint_drivers` behind it.
  The installed 6.4.0 knows only `DYLINT_DRIVER_PATH`.
  Its `dylint-6.4.0/src/driver_builder/mod.rs:70` holds that read,
  with `:193` for the version spec and `:226` for the line of the template that names `dylint_driver`);
  upstream added `DYLINT_HOME` after the release.
- How a driver is known to be current:
  `:115-133` runs the driver with `-V` and compares the last word of its output with `CARGO_PKG_VERSION`.
  `driver/src/lib.rs:388-390` prints `<toolchain> <version>` for `-V`,
  so a driver built by 6.4.0 satisfies a `cargo-dylint` 6.4.0 whatever crate it was built from.
- What the driver's own build fetches besides crates:
  `driver/build/extra_symbols.rs:25-32` reads `RUSTUP_TOOLCHAIN`,
  and for a dated nightly at or after 2025-05-06,
  it asks `dylint_internal::clippy_utils` for the Clippy commit whose channel is at or before that toolchain's,
  then reads `clippy_utils/src/sym.rs` from it.
  `internal/src/clippy_utils/repository.rs:10-56` gets that repository with a clone of the address,
  `https://github.com/rust-lang/rust-clippy`,
  or by cloning a local `DYLINT_CLIPPY_REPO`,
  and `internal/src/git.rs:16-31` clones with the `git` command when `git --version` answers.
  Measured:
  an offline build of the driver crate alone ends at this line of its own:
  `fatal: unable to access 'https://github.com/rust-lang/rust-clippy/': Failed to connect to github.com:443`,
  from `measurements/18-driver-crate-alone-offline.log`,
  and the clone alone costs 31222 ms and 100 MB on this machine (`measurements/11-clippy-clone-probe.log`).

So a `cargo-dylint` built from that commit asks crates.io for the index,
  for `anyhow`,
  `env_logger` and their dependencies,
  and nothing else:
  its `dylint_driver` line is satisfied by the checkout's own `driver` directory,
  and the driver's build then asks github.com for `rust-clippy`.
  Measured corroboration of the first half:
  `strings` on the binary this round built holds `.../dylint-upstream-clone/dylint/../driver` and `version = "=6.4.0"`,
  while the released 6.4.0 binary holds no such path (`measurements/01c-built-binary-driver-path.log`),
  and every arm's driver build names `Compiling dylint_driver v6.4.0 (.../dylint-upstream-clone/driver)` and never the registry's copy.

## What was built, and how

- Two clones of `trailofbits/dylint` under the round's scratch folder,
  made with `gh repo clone`,
  with `git remote set-url --push origin DISABLED` first:
  one at the merge commit `a7c307ff`,
  one at the head of `master` `98e6dcd8`.
- `cargo install --locked --path cargo-dylint` and `--path dylint-link`,
  into `<scratch>/install-root` and `<scratch>/install-root-head`,
  each with its own `--target-dir`,
  with `RUSTUP_TOOLCHAIN=nightly-2026-11-29`,
  `CARGO_HOME` a copy of this account's registry and git caches,
  and `RUSTUP_AUTO_INSTALL=0`.
  No `rustup` command installed,
  removed or re-pointed a toolchain,
  and nothing was written under `~/.cargo/bin`.
  `measurements/01-build-upstream-tools.log` holds the first:
  `cargo-dylint` 31843 ms,
  `dylint-link` 10184 ms,
  and the twelve crate archives the build fetched from crates.io,
  which the copied cache did not hold.
  The script's last line then failed on `ls --long`,
  which GNU `ls` does not accept;
  the listing it meant to print is `measurements/01b-install-root-listing.log`.
  `measurements/16-build-upstream-tools-at-head.log` holds the same from the head commit.
- Each arm ran `run-arm.sh`,
  which exports the channel its library file names as `RUSTUP_TOOLCHAIN`,
  puts the arm's own tool directory first in `PATH` and `/usr/bin` (the rustup proxies) next,
  points `DYLINT_DRIVER_PATH` at a driver cache of its own,
  and starts two scopes of its own:
  the linter's own warm command,
  `env --unset=CARGO_NET_OFFLINE cargo dylint --path <library>`,
  with `--manifest-path package/wg/cli-quicker-exempt/Cargo.toml -- --locked`,
  and then the linter over `package/wg/cli-quicker-exempt`,
  narrowed to the closure rule by a configuration naming that arm's library,
  in the shape `measurements/02-arms-run.log` prints.
  Every scope is `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec`,
  and the outer run of the arm script is one too.

## The arms, the positive controls first

Time is the clock's,
  read with `date +%s%N` around each step inside the arm.
  Each arm is one run,
  and the arms differ in what they had to compile,
  so the wall times of different arms are not comparable with each other.
  Every passing arm reports the same six records,
  at the same six offsets of four package files,
  in this order:

  ```text
  7146 1649 1962 2526 4978 2292
  ```

  They are the six positions the evidence folder's passing arm and the proposal's M7,
  M13 and M15a measured.
  A `driver=` field in a `summary:` line that reads `absent` is a reading of this round's script,
  not a state of the machine:
  the first arms ran it with a `find` option the system's `find` does not accept,
  so it could not name the binary it had just built.
  What the record cites is the `=== the driver directory after the warm ===` block of the same log,
  which lists `dylint-driver` and its size,
  and the arms that ran after the script was repaired print the driver's own version line.

- `released-2026-11-16`,
  the positive control that this harness can report findings at all.
  The released `cargo-dylint` and `dylint-link` 6.4.0,
  a scratch copy of the library whose `channel` line names `nightly-2026-11-16`,
  an empty driver cache,
  the populated cargo home,
  the network on.
  Warm 55125 ms,
  status `0`;
  driver built;
  linter 758 ms,
  status `0`;
  six records,
  all `rust/avoidable-closure`,
  at the six offsets listed above,
  no skip and no processing failure.
  Log:
  `measurements/arm-released-2026-11-16.log`.
- `released-2026-11-29`,
  the positive control that the lock's nightly fails as the evidence folder measured.
  The same released tools,
  the worktree's own library crate as it stands,
  an empty driver cache.
  Warm 7079 ms,
  status `1`:
  the log's line `Building workspace metadata entry` ends at `error[E0603]` on the private `ErrorOutputType`,
  at `dylint_linting-6.4.0/src/lib.rs:794:66`,
  and no driver was built.
  Linter 671 ms,
  status `2`,
  one `core/processing-failure` at the package's `Cargo.toml`,
  no closure record.
  Log:
  `measurements/arm-released-2026-11-29.log`.
- `upstream-2026-11-29`,
  the route with nothing else changed.
  The two programs built from `a7c307ff`,
  the worktree's own library crate,
  an empty driver cache.
  Warm 218 ms,
  status `1`:
  the same `E0603` at the same line of `dylint_linting` 6.4.0,
  because `cargo dylint --path` builds the library before it builds a driver,
  as `dylint/src/library_packages/mod.rs:509-524` shows:
  it runs `cargo build` for the library,
  and only then `dylint/src/lib.rs:382` asks for the driver).
  Linter 419 ms,
  status `2`,
  one `core/processing-failure`,
  no closure record.
  So the driver fix alone changes nothing on the lock's nightly.
  Log:
  `measurements/arm-upstream-2026-11-29.log`.
- `released-2026-11-29-with-linting-patch`,
  the library patch alone.
  The released tools,
  a scratch library copy whose `Cargo.toml` adds `[patch.crates-io]` naming upstream's `utils/linting` at `a7c307ff`,
  an empty driver cache.
  Warm 48488 ms,
  status `1`:
  the library now compiles and the driver build ends at the same `E0603`,
  this time in `dylint_driver-6.4.0/src/lib.rs:185`,
  the crate from crates.io.
  Linter 48254 ms,
  status `2`,
  one `core/processing-failure`,
  no closure record.
  So the library patch alone changes nothing either.
  Log:
  `measurements/arm-released-2026-11-29-with-linting-patch.log`.
- `upstream-2026-11-29-with-linting-patch`,
  the route with the patch the library needs.
  The two programs built from `a7c307ff`,
  the patched library copy,
  an empty driver cache,
  the populated cargo home,
  the network on.
  Warm 112290 ms,
  status `0`:
  the library builds in 18.97 s,
  and the driver builds from `<clone>/driver` in 1 m 05 s.
  Linter 2738 ms,
  status `0`,
  six records at the same six offsets,
  no skip and no processing failure.
  This is the arm that answers the round's question.
  Log:
  `measurements/arm-upstream-2026-11-29-with-linting-patch.log`.
- `upstream-head-2026-11-29-with-linting-patch`,
  the same with the newest commit that holds the fix.
  The two programs built from `98e6dcd8`,
  a library copy patched to that commit's `utils/linting`,
  an empty driver cache,
  a cargo home holding only the registry index,
  the network on.
  Warm 147393 ms,
  status `0`;
  linter 10676 ms,
  status `0`;
  six records at the same six offsets.
  Log:
  `measurements/arm-upstream-head-2026-11-29-with-linting-patch.log`.

The arms that measured what the route costs and what it needs:

- `upstream-2026-11-29-with-linting-patch-cold-cache`:
  the same tools and library as the query arm,
  a cargo home holding only the registry index,
  the network on.
  Warm 56781 ms,
  status `0`,
  having fetched 67 crate archives and then built the library in 11.34 s and the driver in 43.71 s;
  linter 1557 ms,
  status `0`,
  six findings.
  Log:
  `measurements/arm-upstream-2026-11-29-with-linting-patch-cold-cache.log`.
- The same arm with the warm in `unshare --user --map-root-user --net`,
  and the arm's cargo home still holding only the index:
  warm 10875 ms,
  status `1`,
  ending at `error: failed to download from` and the address `https://static.crates.io/crates/libc/0.2.191/download`;
  no driver;
  linter 321 ms,
  status `0`,
  one record,
  which is the rule's skip:
  the message names the driver it would build and the warm command that fills the cache,
  and the run exited `0` because a skip is a warning.
  Log:
  `measurements/arm-upstream-2026-11-29-with-linting-patch-cold-cache-no-network.log`.
- `upstream-2026-11-29-with-linting-patch-warm-cache`:
  the populated cargo home,
  an empty driver cache,
  the network refused for the warm.
  Warm 31139 ms,
  status `1`,
  on cargo's index update;
  the linter then built the driver itself and reported six findings in 39970 ms,
  status `0`.
  The linter's own step was not isolated in that arm,
  so what it did there is what it does with the network available.
  Log:
  `measurements/arm-upstream-2026-11-29-with-linting-patch-warm-cache.log`.
- `upstream-2026-11-29-with-linting-patch-second-run`:
  the same caches with the driver and the library already built,
  the network refused for the warm.
  Warm 853 ms,
  status `0`;
  linter 587 ms,
  status `0`;
  six findings.
  Log:
  `measurements/arm-upstream-2026-11-29-with-linting-patch-second-run.log`.
- `upstream-2026-11-29-with-linting-patch-third-run-both-steps-offline`:
  the same,
  with both steps in `unshare --user --map-root-user --net`.
  Warm 81709 ms,
  status `0`,
  of which 42.51 s was the library rebuilt from scratch;
  linter 14279 ms,
  status `0`;
  six findings;
  the whole log holds no connection error at all,
  so neither step attempted the network.
  Log:
  `measurements/arm-upstream-2026-11-29-with-linting-patch-third-run-both-steps-offline.log`.
- `driver-build-offline-2026-11-28`:
  the route's tools,
  a library copy naming `nightly-2026-11-28` (installed on this machine) with the same patch,
  an empty driver cache,
  the populated cargo home,
  the warm in a private network namespace.
  Warm 33214 ms,
  status `1`,
  because the driver build's `cargo build` wants the index:
  `error: failed to get` and `as a dependency of package` in cargo's own words,
  with `crates-io` named as the registry it could not update.
  The linter's step then built the driver with the network and reported six findings in 72155 ms. Log:
  `measurements/arm-driver-build-offline-2026-11-28.log`.
- Two builds of the driver crate alone,
  by `scripts/build-driver-crate-alone.sh`,
  which copies the crate's three strings out of `dylint/src/driver_builder/mod.rs`:
  with the network,
  75315 ms,
  status `0` (`measurements/13-driver-crate-alone-with-network.log`);
  with the network refused,
  101134 ms,
  status `101`,
  ending at the `git clone` of `rust-clippy`,
  with `fatal: unable to access 'https://github.com/rust-lang/rust-clippy/'` (`measurements/18-driver-crate-alone-offline.log`).

## Whether the library needed a patch as well

It did,
  and the two halves do not substitute for each other:

- the driver fix alone:
  the library crate still fails on `dylint_linting` 6.4.0 from crates.io,
  and the driver is never reached (`arm-upstream-2026-11-29.log`);
- the library patch alone:
  the driver crate still fails on `dylint_driver` 6.4.0 from crates.io (`arm-released-2026-11-29-with-linting-patch.log`);
- both:
  six findings,
  status `0` (`arm-upstream-2026-11-29-with-linting-patch.log` and the head-commit arm).

The smallest library patch was a `[patch.crates-io]` table in a scratch copy's `Cargo.toml`,
  naming the checkout's `utils/linting`:

```toml
[patch.crates-io]
dylint_linting = { path = "<checkout>/utils/linting" }
```

It changes no line of the library's source,
  and it is the same shape the crate's own `dependencies` line allows:
  `dylint_linting = ">=6.4.0"` in `[workspace.dependencies]`,
  which the checkout's `6.4.0` satisfies.
  The worktree's own crate was never patched;
  `scripts/prepare-library-copy.sh` writes the copy,
  and prints its diff against the worktree's crate into each arm log that used one.

## What the proposal read for this route, and what the runs measured

Two sentences in the proposal bear on this route.

The first is at its "So,
  in the measured state" paragraph,
  where it says the library could take `dylint_linting` from a Git revision,
  "but the driver is built by `cargo-dylint` from `dylint_driver = "=<its own version>"` on crates.io,
  which the library cannot patch",
  and marks the sentence as inference from the two build steps.
  Measured,
  its second half is wrong for a `cargo-dylint` built from a source checkout:
  the version pin is still `=<its own version>`,
  but a `path` beside it satisfies it from the checkout's `driver` directory,
  so nothing comes from crates.io (`dylint/build.rs:20-39` and `dylint/src/driver_builder/mod.rs:215-221`,
  and the `Compiling dylint_driver v6.4.0 (.../dylint-upstream-clone/driver)` lines in the arm logs).
  The library can take `dylint_linting` from a path,
  which is what the second half of the fix needed.

The second is the route's own entry,
  which gives it two costs:

- "Its driver spec pins `dylint_driver` at its own version,
  which crates.io need not hold."
  Confirmed as far as the text goes and corrected in what it implies.
  The spec is `=<CARGO_PKG_VERSION>` (`dylint/src/driver_builder/mod.rs:215`),
  and upstream carries `6.4.0` at both the merge commit and the head of `master` (`measurements/upstream-merge-commit-a7c307ff.txt`,
  `measurements/upstream-master-head-commit-98e6dcd8.txt`),
  so on this day crates.io does hold it and nothing failed on the version.
  What the sentence leaves out is the `path`:
  a checkout build resolves the pin locally,
  so an unpublished version would not stop it,
  and a crates.io build would not have the fix at all.
  The cost that a run does show is a different one:
  the driver still needs `rust-clippy` from github.com and the crates.io index on the first build for a toolchain,
  and the built binary keeps an absolute path to the checkout,
  so the install root cannot be moved or the checkout deleted.
- "it moves a repository tool outside the lock."
  Confirmed,
  and larger than one tool.
  Measured on this day:
  - two binaries built from a source checkout,
  outside `toolchain.lock.json` and outside `toolchain.plan.json`,
  with no published artifact to verify;
  - a driver cache per toolchain,
  built by that binary from that checkout,
  so the cache is only as reproducible as the checkout;
  - the library crate's `dylint_linting` moved from crates.io to a path in the same checkout,
  which is a second thing outside the lock,
  and it is the library rather than the tool;
  - one build of `cargo-dylint` and `dylint-link` per machine,
  which needs the network and a crates.io resolution of its own:
  twelve crate archives in the first build here (`measurements/01-build-upstream-tools.log`);
  - the first warm for a toolchain,
  which is the expensive part:
  112290 ms with a full cargo home and 147393 ms from the head commit with a cold one,
  against 853 ms and 587 ms for a later run on this machine (`arm-upstream-2026-11-29-with-linting-patch.log`,
  `arm-upstream-head-2026-11-29-with-linting-patch.log`,
  `arm-upstream-2026-11-29-with-linting-patch-second-run.log`).

## What this round chose that the brief did not decide

- The arms ran on the host rather than in a container,
  because the driver build's `git clone` of `rust-clippy` and its `cargo` resolution both need the network,
  and this machine's application firewall refused a container's `cargo` in the earlier evidence round.
  Cost of the way not taken:
  a container keeps the arms off the account's own `~/.cargo/build` and makes them reproducible elsewhere;
  what that would have needed is a firewall rule for the container's `cargo` and `git`,
  which is not a run's to add.
- The linter was run with `--config` against a configuration naming each arm's library,
  rather than with the repository's own root configuration,
  so that the records are the closure rule's alone and the counts compare with the evidence folder's six.
  Cost of the way not taken:
  the root configuration would also have run the repository's other rust rules,
  which makes the record counts incomparable and lengthens each run.
- The library copies are complete copies of the crate under the scratch folder,
  not the worktree's crate.
  Cost of the way not taken:
  three copies' `target` folders were compiled instead of one,
  and no build of this round could have been confused with the worktree's own state.
- An arm at the head of `master` was added to the four the brief names,
  because the brief asks for the newest commit that holds the fix and the merge commit is not it.
  Cost:
  one more build and one more arm,
  about six minutes.
- The network was refused with `unshare --user --map-root-user --net` rather than by a firewall rule or a proxy.
  Cost of the way not taken:
  a proxy would show what each child asked for by name;
  a network namespace only shows that a connection failed,
  and cargo's own error names the URL.

## What was not run, and why

- No `rustup` command that installs,
  removes or re-points a toolchain.
  The toolchains this machine has were used as found:
  `nightly-2026-11-16`,
  `nightly-2026-11-28`,
  `nightly-2026-11-29` and the floating `nightly`.
- No arm of the repository's root task,
  `mise run lint:monochromatic-lint`,
  with the built tools:
  that task takes the library from the repository's own root configuration,
  which names the worktree's crate,
  and the worktree's crate cannot build `dylint_linting` 6.4.0 on the lock's nightly.
  What the root task would need is the same patch in the repository's crate,
  which is a change to the repository and not this round's.
- No measurement of a linter run alone in a private network namespace with the driver absent and a populated cache:
  the arms show that state only with the network available,
  where the linter builds the driver inside the run (`arm-upstream-2026-11-29-with-linting-patch-warm-cache.log`).
- No release,
  dispatch or repository change beyond this folder and the proposal's dated section.
- Nothing about which route the owner should take:
  that is the question this measurement is for,
  and the proposal's own ranking is theirs to settle.

## The scripts and logs in this folder

Scripts,
  as they were run,
  with the paths of this round's scratch folder as the only absolute paths in them:

- `scripts/build-upstream-tools.sh`:
  the two `cargo install` runs,
  with their times and what they fetched.
- `scripts/prepare-library-copy.sh`:
  a scratch library copy,
  its channel line,
  and the optional patch.
- `scripts/run-all-arms.sh`:
  the tool directories,
  the library copies,
  the configurations,
  and one call per arm.
- `scripts/run-arm.sh`:
  one arm,
  its environment,
  its two scopes,
  and its summary line.
- `scripts/warm-driver.sh`:
  the linter's own warm command,
  alone in a scope.
- `scripts/lint-package.sh`:
  the linter over the package,
  alone in a scope.
- `scripts/build-driver-crate-alone.sh`:
  the crate `cargo-dylint` writes,
  built by hand.
- `scripts/measure-clippy-clone.sh`:
  the clone the driver's build makes,
  timed and sized.
- `scripts/collect-upstream-excerpts.sh`:
  the upstream lines this record cites,
  cut from a clone.
- `scripts/summarize-arms.sh`:
  every arm's `summary:` line,
  read out of the logs.
- `scripts/check-quotations.sh`:
  every quotation in this record,
  checked against the file it is copied from.

Measurements:

- `measurements/upstream-merge-commit-a7c307ff.txt` and `measurements/upstream-master-head-commit-98e6dcd8.txt`:
  the two commit objects,
  their diffs,
  and the versions their crates carry.
- `measurements/upstream-source-excerpts.txt` and `measurements/upstream-source-excerpts-at-master-head-98e6dcd8.txt`:
  every upstream line cited here,
  with file and line.
- `measurements/01-*.log` to `measurements/19-*.log`:
  one log per step of the round,
  in the order the steps ran.
- `measurements/arm-*.log` and `measurements/summary-of-arms.txt`:
  one log per arm,
  whole,
  and the summary lines read out of them.
