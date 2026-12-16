# A CI job whose Rust toolchain has no `rust-src` fails the linter's semantic tests with `core/processing-failure`, not a missing component

Note 2026-12-15T18:56:48-05:00:
where this record quotes what `toolchain.lock.json` held,
the file is now `chromapm.lock.json`,
and `toolchain:install` is now `chromapm:install`
(renamed on 2026-12-14 in `f6f0e0ef8b`).

## Symptom

`//package/linter/monochromatic-lint:test` fails in CI on a test that passes on a developer machine,
and the failure line names a rule that could not run rather than the component that is absent:

```text
thread 'run_directive_tests::semantic_findings_follow_the_same_directive_rules' (20900) panicked at src/run_directive_tests.rs:236:5:
assertion `left == right` failed
  left: ["core/processing-failure@1"]
 right: ["rust/require-explicit-types@2"]
```

That is `advisory-core.yml` run 47654892146 (2026-12-06,
`main` at that dispatch),
`Unit fast subset`,
`1007 passed, 1 failed` before nextest stopped at the first failure;
368 tests never ran.
The same task passes in a checkout whose toolchain carries `rust-src`:
1376 tests run,
1376 pass,
three skipped,
and that is the state a developer machine is normally in,
because `mise run chromapm:install` applies the `rustComponents` row of `chromapm.lock.json`.

Nothing in the log says which component is missing:
the assertion compares a rule code and a line,
so the diagnostic's own text never reaches the log.
The text is in the finding,
and running the built linter against a workspace under the same toolchain prints it
(see "Verification").

## Root cause

The test loads a real Cargo workspace through the production semantic engine
(`src/rust_semantic_test_support.rs`,
`load_cargo_workspace`),
and the engine refuses to check a workspace without the standard-library source:

```rust
// package/linter/monochromatic-lint/src/rust_toolchain.rs:125-130, the check that refuses
let library: AbsPathBuf = sysroot.join("lib/rustlib/src/rust/library");
let core: AbsPathBuf = library.join("core/src/lib.rs");
let metadata: std::fs::Metadata = match std::fs::metadata(&core) {
    Ok(value) => value,
    Err(error) => return Err(SemanticError::new(format!("Cannot read the Rust standard-library source at {core}: {error}. Install the matching rust-src component with the toolchain manager, or configure this semantic rule off. The linter will not install components automatically.").as_str())),
};
```

The refusal is deliberate and documented (`package/linter/monochromatic-lint/README.md`,
"The semantic engine requires an existing Cargo workspace file and installed matching `rust-src`").
`run_check.rs:132` turns that error into one `core/processing-failure` finding at line 1,
which is what the test compared against the expected `rust/require-explicit-types@2`.

Which `rustc` the engine asked is decided by `discover_toolchain`:

```rust
// package/linter/monochromatic-lint/src/rust_toolchain.rs:89-95
let output: Output = match Command::new(program)
    .args(["--print", "sysroot"])
    .env(RUSTUP_INSTALLS_NOTHING, "0")
    .current_dir(directory)
    .output()
```

`rustc` is resolved on `PATH`,
so the toolchain that answers is the one rustup selects there:
`RUSTUP_TOOLCHAIN` when the environment sets it,
the nearest `rust-toolchain.toml` when there is one,
and the default toolchain otherwise.
A CI job has neither a pin file nor,
on `advisory-core.yml` as it stood,
a `RUSTUP_TOOLCHAIN`,
so `rustc` answered with the runner image's default toolchain.

Two toolchains were therefore in play,
and neither carries `rust-src`:

- the runner image's default,
  installed by the image's own script with the minimal profile and with only two components added
  (`actions/runner-images`,
  [`images/ubuntu/scripts/build/install-rust.sh`](https://github.com/actions/runner-images/blob/69c94f5be84ed1e804bbc11bc4c1b302db7dbb6f/images/ubuntu/scripts/build/install-rust.sh#L14-L20);
  both links were read in `agent-browser` at `69c94f5be84ed1e804bbc11bc4c1b302db7dbb6f`):

  ```bash
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --default-toolchain=stable --profile=minimal
  ...
  rustup component add rustfmt clippy
  ```

- the lock's nightly,
  which `advisory-core.yml` installed for itself in the same job,
  with `--profile minimal`,
  which installs no component at all.

The job's own install step is the second half of the cause:

```yaml
# .github/workflows/advisory-core.yml, before this record's fix
      - name: Install the pinned Rust toolchain
        id: rust_toolchain
        continue-on-error: true
        shell: bash
        run: |
          set -euo pipefail
          toolchain="$(jq --raw-output '.tools.rust.version' toolchain.lock.json)"
          rustup toolchain install "$toolchain" --profile minimal --no-self-update
```

It installed the toolchain nothing else in the job then selected,
and it added no component,
while `toolchain.lock.json`'s rust row does record the component the linter needs:

```json
// toolchain.lock.json, tools.rust.options
"rustComponents": ["clippy", "rust-src", "llvm-tools", "rustc-dev", "rustfmt"]
```

So `//package/linter/monochromatic-lint:test` is red in this job and green everywhere the lock's components were applied.
The linter's own behaviour is right,
and the test's expectation is right;
the job ran a toolchain the repository does not describe,
and asked no `rust-src` of it.

### Earlier readings that were wrong

- "The test pins a stale behaviour."
  It does not:
  at that dispatch the test passed on a machine whose toolchain carries `rust-src`
  (1376 tests run,
  1376 pass,
  three skipped),
  and the test was added in `b564c7ad15` with the directive filter it checks.
- "The failing rule is `rust/require-explicit-types`,
  so the semantic engine mis-read the fixture."
  The engine never ran a query:
  the finding at line 1 came from toolchain discovery,
  before `cargo metadata` is asked,
  which the test's own progress lines show when they are enabled:
  a run in the failing state prints none of the fixture's `semantic fixture: querying project metadata` lines,
  and a run in the passing state prints them.

## Verification

State used:
the branch that carries this record,
`monochromatic-lint` 0.5.2-alpha.31,
nightly-2026-12-06 of `toolchain.lock.json` (`rustc 1.102.0-nightly (522d96a57 2026-12-05)`),
and this machine's installed rustup toolchains,
whose component sets are read from disk.

A failing catalog and a working one,
with the production linter on one fixture:

```bash
# A fixture workspace and a configuration that selects the semantic rule
mkdir --parents fixture/src && cd fixture
printf '[package]\nname = "probe-fixture"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\nmembers = ["."]\n' > Cargo.toml
printf 'fn main() {\n    let value = 1_u16;\n}\n' > src/main.rs
printf '[{ "files": ["**/*.rs"], "rules": { "rust/require-explicit-types": { "severity": "error" } } }]\n' > monochromatic-lint.config.jsonc
cargo generate-lockfile --offline

# Fails: a toolchain that carries no rust-src, as the CI job's toolchain did
env -u DBUS_SESSION_BUS_ADDRESS RUSTUP_HOME=<the installed rustup home> \
  RUSTUP_TOOLCHAIN=nightly PATH=/usr/bin:/bin \
  monochromatic-lint src/main.rs
# Works: a toolchain that carries rust-src
env -u DBUS_SESSION_BUS_ADDRESS RUSTUP_HOME=<the installed rustup home> \
  RUSTUP_TOOLCHAIN=nightly-2026-12-06 PATH=/usr/bin:/bin \
  monochromatic-lint src/main.rs
```

The first prints one record and ends with status 2:

```json
{"message":"Cannot read the Rust standard-library source at …/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/lib.rs: No such file or directory (os error 2). Install the matching rust-src component with the toolchain manager, or configure this semantic rule off. The linter will not install components automatically.","code":"core/processing-failure","severity":"error","filename":"src/main.rs","labels":[{"span":{"offset":0,"length":0,"line":1,"column":1}}]}
```

The second prints the finding the test expects and the probe of the failing state cannot produce:

```json
{"message":"Missing explicit type annotation on variable binding.","code":"rust/require-explicit-types","severity":"error","filename":"src/main.rs","labels":[{"span":{"offset":20,"length":5,"line":2,"column":9}}]}
```

The test itself,
run under the same two states,
is the pair the failure and the fix were read from:

- `RUSTUP_TOOLCHAIN=nightly` (no `rust-src`) with `PATH=/usr/bin:/bin` and the machine's own rustup home:
  `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1249 filtered out; finished in 0.13s`,
  with `left: ["core/processing-failure@1"]`,
  which is run 47654892146's line verbatim;
  the same run under the toolchain's own selection takes 24 to 28 s,
  so the failing arm ends before the fixture asks `cargo metadata` at all;
- the machine's own selection (a toolchain with `rust-src`),
  as `//package/linter/monochromatic-lint:test`:
  `PASS [  24.388s] (1086/1376) monochromatic-lint run_directive_tests::semantic_findings_follow_the_same_directive_rules`,
  and the run's summary `1376 tests run: 1376 passed, 3 skipped`.

## Verified workarounds

- `components: rust-src` on `.github/actions/rust-toolchain-setup`,
  which adds the name to the toolchain the lock records and hands `RUSTUP_TOOLCHAIN` to the later steps,
  so the tests' own `rustc` is the toolchain installed for them.
  The step refuses a name `.tools.rust.options.rustComponents` does not declare,
  so a job cannot install a component the lock records nothing about.
  Tradeoff:
  the step downloads `rust-src` (tens of megabytes) and the linter's semantic tests then cost their own
  minutes on the runner,
  which is what running them at all costs.
- A developer machine needs nothing extra:
  `mise run chromapm:install` already applies the same row.
  A hand-installed toolchain without it fails the same way,
  with the message quoted in section `Verified workarounds`.

## What does not work

- Exporting `RUST_SRC_PATH` instead of installing the component:
  the linter passes `sysroot_src` explicitly from the compiler's own sysroot
  (`cargo_config` in `src/rust_workspace.rs`,
  pinned by `rust_workspace_tests::cargo_settings_name_the_checked_library_and_keep_cargo_offline_and_locked`),
  so its start-up reads every standard-library path from the compiler's own answer.
- Making the tests skip when `rust-src` is absent:
  the collection would then report green while the rule that decides most findings never ran,
  and a job that loses the component would keep quiet about it instead of failing on the next run.
- Trusting the runner's default toolchain:
  it carries `rustfmt` and `clippy` and no `rust-src`
  (the image's script above),
  and nothing in this repository chose it.

## Upstream filing decision

Nothing to file.

1. Is it upstream's fault?
   No. Both behaviours are documented and intended:
   the runner image installs a minimal toolchain,
   and the linter refuses to install components.
   The gap was this repository's job naming neither a component nor a toolchain.
2. Can upstream fix it?
   Not applicable:
   there is nothing to fix upstream.
3. Are they supporting this use case?
   The image documents the minimal profile;
   the linter documents the `rust-src` prerequisite.
4. Would the repository welcome a contribution?
   Not applicable.
5. Will they fix it?
   Not applicable.
6. Has a minimal fix been prototyped?
   Yes,
   in this repository:
   `.github/actions/rust-toolchain-setup` gained the `components` input,
   and `advisory-core.yml` passes `components: rust-src`.
