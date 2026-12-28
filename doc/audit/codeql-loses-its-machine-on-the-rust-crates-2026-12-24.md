# CodeQL loses its machine on the Rust crates

A record of 2026-12-24,
kept as the investigating agent wrote it.
Section 5 records a later measurement on 2026-12-27.
Written by a Pi run on the writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What is done about it stands in [the CI defect register](../handover/ci-defects-and-the-work-that-fixes-them.md).
Scratch files it names are gone.
A correction by the session:
the first attempt lost its runner after 15 minutes,
and GitHub closed the job when its 45 minutes were over.

## CodeQL loses its machine while it reads this repository's Rust

Scope:
branch `fix/ci-every-workflow-follows-the-repository-rules` at `3c27a82512c1a096c5de5ff6d2f5abd8848c0dc9`,
CodeQL CLI 2.27.7,
`ubuntu-26.04` runner version `20261214.36.1` (`~/temp/agent/ci-overhaul-evidence-2026-12-24/codeql-rust.log:17-20`).
No repository file was changed and no workflow was started.
Scratch and kept files:
`~/temp/agent/ci-investigate-codeql-rust-scratch`,
with measurements in `keep/measure-crates.tsv`,
`keep/measure-crates.json`,
the proposed workflow and diff in `keep/proposed-codeql.yml` and `keep/proposed-codeql.diff`,
copied evidence logs in `keep/evidence/`,
and the measurement script in `keep/scripts/measure_crates.py`.

## 1. Order, loading and freeing in the Rust extractor

Sources read:
`github/codeql` tag `codeql-cli/v2.27.7`,
commit `ddc0325ff08acb437bfaf503904ab96360fb169a` (cloned at `scratch/codeql-2.27.7`),
and the rust-analyzer sources used by `ra_ap_load-cargo 0.0.358`,
commit `2ad81e72b7e978cb800dffe1bcce5c9f98032acf` (fetched into `scratch/ra`),
plus `github/codeql-action` commit `43823006c2d6e078f030f23b810e689de02a1268` (cloned at `scratch/codeql-action`).

### 1.1 What files the extractor is given

`rust/autobuild/src/main.rs:8-11` builds the file list from `.rs` files only,
excluding `**/.git`:

    autobuilder::Autobuilder::new("rust", PathBuf::from(database))
        .include_extensions(&[".rs"])
        .exclude_globs(&["**/.git"])
        .size_limit("5m")

The run's log prints `INFO number of inputs: 13615` (`codeql-rust.log:1204`).
At commit `3c27a82512c` the tracked repository has exactly 13,615 paths ending in `.rs` (`git ls-tree -r --name-only 3c27a82512c | grep '\.rs$' | wc -l`),
so the extractor's input list is all tracked Rust files,
including files under `doc/` and test fixtures.

### 1.2 How manifests and workspaces are found

`rust/extractor/src/rust_analyzer.rs:274-305` sends every input file path to `ProjectManifest::discover_all` (lines 284-285),
resolves an enclosing Cargo workspace with `find_workspace` (line 288) and collects the results in a `HashSet`:

    let discovered = ra_ap_project_model::ProjectManifest::discover_all(&abs_files);
    let mut ret = HashSet::new();
    let mut reader = TomlReader::new();
    for manifest in discovered {
        let workspace = find_workspace(&mut reader, &manifest).unwrap_or(manifest);
        ret.insert(workspace);
    }

`ProjectManifest::discover` walks parent directories for `Cargo.toml` (`crates/project-model/src/lib.rs:131-165`;
fetched copy `scratch/ra/fetch-lib.rs:131-165`).
`find_workspace` (`rust_analyzer.rs:227-272`) replaces a manifest with an enclosing workspace only when the child itself has no `[workspace]` and the parent's `members` glob matches its directory and `exclude` does not.

At `3c27a82512c` the tree has 86 tracked `Cargo.toml` files;
80 contain `[workspace]`.
The other six are the `size_with`,
`size_without` and `harness` members of the two `doc/audit/.../measuring-program/rust/Cargo.toml` workspaces,
so those six collapse into two manifests and the extractor has 80 workspaces.
That matches the log's `found manifests:` list of ten paths followed by `and 70 more` (`codeql-rust.log:1205-1216`).

The order in the `found manifests:` log is not the extraction order:
`ret` is a `HashSet`,
iterated at `rust_analyzer.rs:291-303`,
and the log's ten paths are in hash order.
The 80 workspaces go next into `Extractor::group_files`,
whose return type is written at `rust/extractor/src/main.rs:204-212`:

    fn group_files<'b>(
        &mut self,
        manifests: &'b [ProjectManifest],
        files: &'b [PathBuf],
    ) -> BTreeMap<&'b Path, (&'b ProjectManifest, Vec<&'b Path>)> {
        let mut workspaces: BTreeMap<&Path, (&ProjectManifest, Vec<&Path>)> = manifests
            .iter()
            .map(|manifest| (manifest_parent(manifest), (manifest, Vec::new())))
            .collect();

The key is the manifest's parent directory (`configuration.rs:14-16`),
so `workspaces.values()` at `main.rs:315` walks workspace directories in ascending path order.
`Path` orders by components;
for these 80 directories component order equals plain string order (checked with Python `PurePosixPath.parts`).
The diagnostic-bearing crates in the log appear in that same order:
`package/async-prompt/cli` is workspace 7,
`chromapm/cli` 13,
`desktop-notification/core-rust` 19,
`drive-unmount-notice/core-rust` 22,
`file-manager/app` 25,
`file-manager/variant-qt` 27 (warning timestamps at `codeql-rust.log:1284-1287`,
`1288-1289`,
`1290-1314`,
`1315-1319`,
`1320-1321`,
`1322`).
Files that match no manifest at all are extracted immediately without semantics in `main.rs:214-225`;
the log shows eleven such `no manifest found` warnings,
all from `doc/` or fixture directories with no ancestor `Cargo.toml`.

### 1.3 How a crate is loaded, and whether it is freed

`main.rs:129-140` calls `RustAnalyzer::load_workspace`,
which calls rust-analyzer's `load_workspace_at` (`rust_analyzer.rs:81-95`).
In `ra_ap_load-cargo 0.0.358` (`crates/load-cargo/src/lib.rs:55-79`,
copy at `scratch/ra/load-cargo-lib.rs:55-79`):

    pub fn load_workspace_at(
        root: &Path,
        cargo_config: &CargoConfig,
        load_config: &LoadCargoConfig,
        progress: &(dyn Fn(String) + Sync),
    ) -> anyhow::Result<(RootDatabase, vfs::Vfs, Option<ProcMacroClient>)> {
        ...
        let mut workspace = ProjectWorkspace::load(root, cargo_config, progress)?;

        if load_config.load_out_dirs_from_check {
            let build_scripts = workspace.run_build_scripts(cargo_config, progress)?;
            ...
            workspace.set_build_scripts(build_scripts)
        }

        load_workspace(workspace, &cargo_config.extra_env, load_config)
    }

The extractor always sets `load_out_dirs_from_check: true`,
`num_worker_threads: 1`,
`proc_macro_processes: 1` and `prefill_caches: false` (`rust/extractor/src/config.rs:234-240`).
`run_build_scripts` (`crates/project-model/src/workspace.rs:642-665`,
copy `scratch/ra/workspace.rs`) calls `WorkspaceBuildScripts::run_for_workspace` (`crates/project-model/src/build_dependencies.rs:76-97`,
copy `scratch/ra/build_dependencies.rs`),
which executes (`build_dependencies.rs:454`,
`499`,
`522`,
`539-542`;
copy lines match):

    cmd.args(["check", "--quiet", "--workspace", "--message-format=json"]);
    ...
    cmd.arg("--all-features");        // CargoFeatures::All is the default
    ...
    cmd.arg("--keep-going");
    ...
    cmd.arg("--compile-time-deps");   // when cargo >= 1.89
    cmd.arg("--all-targets");

`CargoConfig.extra_args` also contains `--ignore-rust-version` (`config.rs:188-196`).
The cargo target directory defaults to `scratch_dir/target` (`config.rs:83-95`),
shared between workspace loads inside one job,
and `--all-features` is the default because `cargo_features` is empty and `cargo_features()` returns `CargoFeatures::All` (`config.rs:168-183`).
That `cargo check` runs once per `load_manifest` call;
when a job's file set has more than one workspace,
each manifest that owns dependency files is loaded a second time in the dependency loop (`main.rs:353-390`).

`load_workspace` creates a new `RootDatabase` and starts one proc-macro server process (`scratch/ra/load-cargo-lib.rs:81-92`,
`111-134`).
The macro client returned by `load_workspace_at` is discarded by the extractor at `rust_analyzer.rs:88-89`:

    match load_workspace_at(manifest.as_ref(), config, load_config, &progress) {
        Ok((db, vfs, _macro_server)) => Some((db, vfs)),

Dropping that client drops the `ProcMacroServerProcess` pool;
its child is held in `stdx::JodChild`,
whose `Drop` calls `kill` and `wait` (`crates/stdx/src/lib.rs:298-318`,
copy `scratch/ra/stdx-lib.rs:298-318`).
The `RootDatabase`,
`Vfs` and `Semantics` live only inside the loop body (`main.rs:315-338`):

    for (manifest, files) in workspaces.values() {
        if let Some((db, vfs)) =
            extractor.load_manifest(manifest, &cargo_config, &load_cargo_config)
        {
            ...
            for file in files {
                match extractor.load_source(file, &semantics, &vfs) {
                    Ok(()) => extractor.extract_with_semantics(file, &semantics, &vfs, source_mode),
                    Err(e) => extractor.extract_without_semantics(file, source_mode, e),
                }
            }
            // Fast path when there is no ambiguity in dependency extraction.
            if dependency_extraction_ambiguity {
                for (_, file) in dependency_files(&db, &vfs, &source_files) {
                    extractor.extract_with_semantics(file, &semantics, &vfs, library_mode);
                }
            } else {
                dependencies.add_manifest(manifest, &semantics, &vfs, &source_files);
            }
        } else {
            ...
        }
    }

So the extractor does free each workspace's analysis database and proc-macro server before loading the next one:
it does not keep every loaded crate alive.
What it does retain across workspaces is smaller state:
`ExtractionStep` records,
one per parse and extract and manifest load (`diagnostics.rs:92-156`,
pushed at `main.rs:64-65` and `106-107`;
the vector is only consumed at `main.rs:407`),
the input path vectors and `source_files` set (`main.rs:282-307`),
and,
importantly here,
`DependencyFiles` is filled in the first loop because `dependency_extraction_ambiguity = workspaces.len() == 1` (`main.rs:313`) is false for 80 workspaces.
Each workspace's `add_manifest` iterates all dependency source files in its loaded VFS and stores a candidate path,
cfg option set and manifest reference per file (`configuration.rs:60-75`,
`119-152`,
`190-211`),
then the second loop reloads each manifest and extracts the selected dependency files (`main.rs:353-390`).
That is accumulated across workspaces until the second loop drains it,
and it means every multi-workspace job loads every manifest at least twice.
Rust's allocator may keep freed address space as high-water RSS,
which is an inference,
not a measured fact.

### 1.4 Where the machine was when it stopped

What the logs confirm:
attempt 1 ended at `22:35:33` with `##[error]The runner has received a shutdown signal` (`codeql-rust.log:1322-1324`),
ten minutes after its last extractor line at `22:25:44`,
a warning about `package/file-manager/variant-qt/src/cxxqt_object.rs:15:3: macro expansion failed for '$crate::private::type_id'` (`codeql-rust.log:1322`).
Attempt 2 ended at `23:57:40`,
fifteen minutes after the same warning at `23:42:43` (`codeql-rust-2.log:1325-1326`).
Attempt 2's orphan cleanup lists two still-running `codeql` and two `java` processes (`codeql-rust-2.log:1328-1331`),
so the CLI and extractor had not exited.
The API record for run 51677196341 (`https://api.github.com/repos/Aquaticats/Monochromatic/actions/runs/51677196341`) shows attempt 1's job marked cancelled with annotation `The job has exceeded the maximum execution time of 45m0s`,
while attempt 2's job completed as failure at `23:57:43`.

What the source and measurements show:
the default verbosity is `Some("progress")` (`codeql-rust.log:1183-1185`),
which prints diagnostics and findings,
not one line per workspace.
There is no per-crate progress line unless verbosity is raised to debug or higher,
because `ExtractionStep::new` logs each step only with `debug!` (`diagnostics.rs:107`) and the full manifest list's tail is logged only with `debug!` (`rust_analyzer.rs:300-303`).
Therefore the last printed line does not identify the running crate.

The measured workload gives a much better candidate than `variant-qt`.
The first 27 workspaces produced 635,032 lines of Rust in 308 seconds from extraction start (`22:20:36` to `22:25:44`,
`codeql-rust.log:1205`,
`1322`),
about 2,062 lines per second.
Workspaces 28 through 39 are small (about 96,800 lines in total).
Workspace 40 is `package/git-policy/cli`,
with 5,015 Rust files,
1,688,834 Rust lines,
2,085 `#[derive(...)]` attributes and 349 packages in its `Cargo.lock`;
at the observed pace its source alone takes about 14 minutes.
Many files in workspaces 28 through 50 load as modules and emit no diagnostic;
one definite later diagnostic source is workspace 51,
`package/linter/monochromatic-lint-closure`:
its `tests/ui/*.rs` and `tests/outside/generated.rs` files are not Cargo targets and are not modules of any target (`src/ui_tests.rs` names the directory as test data),
so they would print the `semantic analyzer unavailable (not included as a module)` INFO line when reached,
and no such line appears after `variant-qt` in either log.
A nine-to-fifteen minute silence after `variant-qt` is therefore fully consistent with the extractor being inside `git-policy/cli` or the later heavy crates,
with no log line.
It is also consistent with a long macro expansion inside `variant-qt`,
so the exact process and crate remain unproven.

`variant-qt` has only 9 `.rs` files and 1,827 lines and 155 locked packages,
but it is the only crate in the repository with a `#[cxx_qt::bridge]` attribute (`package/file-manager/variant-qt/src/cxxqt_object.rs:15`),
two hand-written `.cpp` files and a `build.rs` that builds a Qt QML module (`package/file-manager/variant-qt/build.rs:55-66`).
Its `Cargo.lock` has `cxx 1.0.206`,
`cxx-qt 0.10.0`,
`cxx-qt-lib` with the `full` feature,
`cxx-qt-build 0.10.0`,
`cxx-qt-macro`,
`cxx-qt-gen`.
The runner image software list has no Qt entry (searched `https://github.com/actions/runner-images/blob/ubuntu26/20261214.36/images/ubuntu/Ubuntu2604-Readme.md`,
the image named at `codeql-rust.log:19`).
Without Qt,
`cxx-qt-build 0.10.0`'s `CxxQtBuilder::build` calls `.expect("Could not find Qt installation")` (cxx-qt-build source line 1251-1252 in the crate archive fetched to `scratch/crates/cxx-qt-build`),
and rust-analyzer only logs a failed build script at debug level (`scratch/ra/load-cargo-lib.rs:68-74`),
so that failure does not stop extraction.
The warning at `cxxqt_object.rs:15:3` is emitted by `translate/base.rs:461-471` when `expand_macro_call` returns `None`;
the path it names,
`$crate::private::type_id`,
comes from the cxx crate's `type_id` macro used by cxx-qt-lib,
so macro machinery from the cxx/cxx-qt dependency graph was involved.

## 2. Measurements at `3c27a82512c`

Method:
extracted the tree with `git archive 3c27a82512c` to `scratch/tree-3c27a82512c`;
`scratch/scripts/measure_crates.py` counted every tracked workspace directory's `.rs` files and newline bytes,
every `Cargo.lock`'s `[[package]]` entries,
dependency entries in `[dependencies]`,
`[build-dependencies]`,
`[dev-dependencies]` and `[workspace.dependencies]`,
presence of `build.rs`,
`#[derive(` occurrences,
`macro_rules!` occurrences,
and `.cpp`/`.h` files.
The full 80-workspace data is in `keep/measure-crates.tsv`.
Paths are relative to the repository root.

The workspace immediately after `variant-qt` is `package/file-read-ahead/core-rust` (workspace 28 in ascending order).
It is light:
5 `.rs` files,
2,033 lines,
one direct dependency (`tracing`),
9 packages in its `Cargo.lock`,
no `build.rs`,
no `.cpp`/`.h`.
The ten workspaces that follow `variant-qt` (rows 27 to 37,
including `variant-qt` for comparison) are:

```text
workspace                                                      rs_files rs_lines lock_pkgs direct_deps build_deps build_rs derive_attrs macro_rules cpp/h
package/file-manager/variant-qt                                       9     1827       155           6          1        1            1           0     2/0
package/file-read-ahead/core-rust                                     5     2033         9           1          0        0            4           0     0/0
package/fix-packages-after-copying-a-folder/core-rust                54    16146        52           7          0        0           32           0     0/0
package/forbidden-strings/cli                                        95    20387       137          11          1        1           27           0     0/0
package/forbidden-strings/cli.fuzz                                   11     1774       146           4          0        0            8           0     0/0
package/forbidden-strings/core                                       77    21729        17           6          0        1           16           1     0/0
package/forbidden-strings/core.bench                                 21     3840       139           6          0        0            0           0     0/0
package/forbidden-strings/core.fuzz                                  10     1037        31           4          0        0            4           0     0/0
package/fs-id/c-library                                               4      487        21           1          0        0            0           0     0/0
package/fs-id/cli                                                    6     1730        42           2          0        0            1           0     0/0
package/fs-id/core-rust                                             14     3974        20           2          0        0           10           0     0/0
```

The ten heaviest workspaces by Rust lines are:

```text
workspace                                        rs_files rs_lines lock_pkgs direct_deps build_deps build_rs derive_attrs macro_rules
package/git-policy/cli                              5015  1688834       349          27          0        0         2085          12
package/git-policy/cli.container-tests              1774   424095       359          12          0        0         1099          15
package/git-policy/cli.e2e                           789   245309       360          11          0        0          603           1
package/cargo-shadow/cli                             485   220121       119          15          0        0          202           0
package/music-player/desktop-app                     569   198265       730          29          1        1          302           1
package/chromapm/cli                                 440   165504       130          16          0        0          189           0
package/ide/app                                      564   134999       668          23          1        1          243           1
package/async-prompt/cli                             213   104492       150          13          0        0           84           0
package/linter/monochromatic-lint                    347    97208       288          20          0        0          155           4
package/mutation-test/cli-cargo-mutants              346    68148        89          10          0        0          151           0
```

The ten heaviest workspaces by locked packages are a different list:
`music-player/desktop-app` 730,
`ide/app` 668,
`terminal/app` 575,
`browser-selector/desktop-app` 562,
`windows-firewall/pop-up-app` 534,
`git-policy/cli.fuzz` 365,
`git-policy/cli.e2e` 360,
`git-policy/cli.mutation` 360,
`git-policy/cli.container-tests` 359,
`git-policy/cli.bench` 354.
Totals over all 80 workspaces are 13,605 Rust files inside workspaces (13,615 inputs including eleven files with no manifest and one file counted in both a nested workspace and its parent directory),
4,212,511 Rust lines and 10,115 `Cargo.lock` package entries.
So `variant-qt` is not heavy by files,
lines or locked packages;
it is heavy by what it makes rust-analyzer and cargo do (cxx-qt/C++ bridge and full Qt bindings),
while the largest raw extraction target is `git-policy/cli` much later in the order.

## 3. What can make it fit

### 3.1 The extractor's own options

The Rust extractor reads configuration through figment from two environment prefixes (`rust/extractor/src/config.rs:97-122`):

    .merge(Env::prefixed("CODEQL_EXTRACTOR_RUST_"))
    .merge(Env::prefixed("CODEQL_EXTRACTOR_RUST_OPTION_"))
    ...
    figment.extract().context("loading configuration")

The fields of `Config` are at `config.rs:49-79`;
figment lowercases environment names so `CODEQL_EXTRACTOR_RUST_OPTION_LOGGING_VERBOSITY` sets `logging_verbosity`.
The documented options are declared in `rust/codeql-extractor.yml:19-91` and reported by `codeql resolve languages` in the log (`codeql-rust.log:348-408`):
`CODEQL_EXTRACTOR_RUST_OPTION_TRAP_COMPRESSION` (`none`,
`gzip`,
`zstd`),
`CODEQL_EXTRACTOR_RUST_OPTION_CARGO_TARGET_DIR` (path),
`CODEQL_EXTRACTOR_RUST_OPTION_CARGO_TARGET` (triple),
`CODEQL_EXTRACTOR_RUST_OPTION_CARGO_FEATURES` (list,
default all),
`CODEQL_EXTRACTOR_RUST_OPTION_CARGO_CFG_OVERRIDES` (list,
`-name` disables),
`CODEQL_EXTRACTOR_RUST_OPTION_LOGGING_VERBOSITY` (`off`,
`errors`,
`warnings`,
`info` or `progress`,
`debug` or `progress+`,
`trace` or `progress++`,
`progress+++`),
`CODEQL_EXTRACTOR_RUST_OPTION_LOGGING_FLAMEGRAPH` (path),
and `CODEQL_EXTRACTOR_RUST_OPTION_EXTRACT_DEPENDENCIES_AS_SOURCE` (`false`,
`true`).
The same fields also accept a few source-declared names that the CLI schema does not list,
because the extractor reads the environment itself;
integration tests use two of them:
`rust/ql/integration-tests/rust-version/test_rust_version.py:9` sets `CODEQL_EXTRACTOR_RUST_OPTION_CARGO_EXTRA_ARGS`,
and `rust/ql/integration-tests/hello-project/test_project.py:29` sets `CODEQL_EXTRACTOR_RUST_OPTION_TRAP_COMPRESSION`.
The relevant undeclared field is `CODEQL_EXTRACTOR_RUST_OPTION_PROC_MACRO_SERVER` (`none`,
`sysroot`,
or a path;
`config.rs:157-166`).
The action has no input that forwards `--extractor-option`;
environment variables set on the Analyze step reach the CLI because `runTool` passes the action's environment (`codeql-action/src/actions-util.ts:366-378`),
and the CLI passes its environment to the extractor.

What each option leaves unread,
and its source:

- `CODEQL_EXTRACTOR_RUST_OPTION_PROC_MACRO_SERVER=none`:
  `proc_macro_server_choice` maps `Some("none")` to `ProcMacroServerChoice::None` (`config.rs:157-166`);
  `load_workspace_into_db` then records `ProcMacroLoadingError::Disabled` (`scratch/ra/load-cargo-lib.rs:133`) instead of starting the server.
  Macro expansion returns `None`,
  producing `macro expansion failed for ...` warnings (`translate/base.rs:461-471`),
  so derive-generated impls,
  attribute macros and `macro_rules!` expansions are unread.
  Source files themselves are still parsed and translated syntactically.
  This is the lever most likely to stop a cxx-qt/cxx macro blowup,
  at the cost of all macro-generated code.
  The current log's `proc_macro_server: None` (`codeql-rust.log:1200`) is the field default,
  which selects `Sysroot` (`config.rs:164`),
  not disabled mode.
- `CODEQL_EXTRACTOR_RUST_OPTION_CARGO_FEATURES=default`:
  `cargo_features()` returns `CargoFeatures::All` when the list is empty or contains `*`;
  a non-empty list without `*` enables only those features,
  with `default` special (`config.rs:168-183`).
  `build_dependencies.rs:499` then no longer passes `--all-features`.
  Feature-gated modules and optional dependencies of every workspace are left unloaded or excluded by `should_be_excluded` (`translate/base.rs:108-141`).
  Features requested inside a dependency's own `[dependencies]` entry,
  such as `cxx-qt-lib = { features = ["full"] }` in `variant-qt/Cargo.toml`,
  are not changed by this option.
- `CODEQL_EXTRACTOR_RUST_OPTION_CARGO_CFG_OVERRIDES=-test`:
  the extractor currently always inserts the `test` cfg globally (`to_cfg_overrides`,
  `config.rs:256-278`,
  line 258),
  so `#[cfg(test)]` modules load as modules.
  Removing it makes those files fail `file_to_module_def` and extracts them without semantics with `not included as a module` info (`main.rs:154-168`),
  leaving their semantics and macro expansions unread while still parsing the files from the input list.
- `CODEQL_EXTRACTOR_RUST_OPTION_CARGO_EXTRA_ARGS=--jobs=1`:
  these arguments are appended to the `cargo check` command (`build_dependencies.rs:455`) and limit concurrent rustc processes.
  Nothing is left unread;
  it trades time for lower peak memory during cargo check.
  `--offline` is also accepted by this field but fails on a fresh runner with no crate cache and would make `load_manifest` return failure,
  leaving every file of that workspace extracted without semantics.
- `CODEQL_EXTRACTOR_RUST_OPTION_EXTRACT_DEPENDENCIES_AS_SOURCE=true`:
  dependencies switch from `SourceKind::Library` to `SourceKind::Source` (`main.rs:297-301`);
  library mode skips function bodies (`translate/base.rs:572-573`),
  so the default `false` leaves dependency function bodies unread while full source mode reads them at higher cost.
- `CODEQL_EXTRACTOR_RUST_OPTION_TRAP_COMPRESSION=none|gzip|zstd`,
  `CODEQL_EXTRACTOR_RUST_OPTION_LOGGING_FLAMEGRAPH`,
  `CODEQL_EXTRACTOR_RUST_OPTION_CARGO_TARGET_DIR`,
  `CODEQL_EXTRACTOR_RUST_OPTION_CARGO_TARGET`:
  compression,
  profiling and cache/target choice;
  nothing is left unread.
  Changing `CARGO_TARGET` changes cfg for another target and leaves host-target code unread;
  the default is the host (`codeql-extractor.yml:42-47`).
- `CODEQL_EXTRACTOR_RUST_OPTION_LOGGING_VERBOSITY=debug` or `progress+` prints the full manifest list tail (`rust_analyzer.rs:300-303`) and one `ExtractionStep` debug line per step (`diagnostics.rs:107`);
  `trace` or `progress++` also prints rust-analyzer progress (`rust_analyzer.rs:86`).
  Nothing is left unread;
  it makes the trial printable.

### 3.2 `paths` and `paths-ignore` in the CodeQL configuration file

The Rust extractor has no `paths` field and never reads a CodeQL configuration file;
the filtering happens before the extractor is invoked,
in the CodeQL CLI's file list and source archive.
The repository has an integration test proving this for Rust:
`rust/ql/integration-tests/file-exclusions/codeql-config.yml` contains

    paths-ignore:
      - '/src/maybe_ignore'
      - '**/tests'

and `test_file_exclusion.py:9-13` creates a database with that config;
`source_archive.with_config.expected` contains only `src/lib.rs`,
while `source_archive.default.expected` has `src/lib.rs`,
`src/maybe_ignore/a_source.rs`,
`src/maybe_ignore/mod.rs` and `tests/integration.rs`.
The extractor archives each file it is given (`main.rs:55-56`,
`archive.rs:11-26`),
so excluded files never reached the extractor's input list.
The CLI documentation says `paths` and `paths-ignore` are supported for compiled languages analyzed without building,
and the docs variable for that list includes Rust (`content/code-security/reference/code-scanning/workflow-configuration-options.md:490`;
`data/variables/code-scanning.yml`,
`no_build_support` includes `Rust`;
`paths` and `paths-ignore` schema in `codeql-action/src/config/db-config.ts:63-68`).
Pattern rules:
`?`,
`+`,
`[`,
`]`,
`!` are literal;
`**` may stand at the start or end or between slashes,
not mixed with other characters (`workflow-configuration-options.md:493-504`).

Consequences for loading:
`find_project_manifests` only receives the post-filter `.rs` paths (`rust_analyzer.rs:279-284`).
If all `.rs` files under a crate directory are excluded,
none of that crate's paths are in `abs_files`,
so its `Cargo.toml` is never discovered and the crate is not loaded or `cargo check`ed at all.
If only some of a crate's files are excluded,
the remaining `.rs` path still finds its manifest,
the whole workspace is loaded,
its full dependency graph is still checked with `cargo check`,
and only the excluded files are left unparsed and untranslated.
So `paths`/`paths-ignore` are obeyed before loading at crate granularity,
but they do not prevent the expensive workspace load for a partially included crate,
and they do not filter dependency source files loaded through cargo metadata.

### 3.3 `source-root` per group of crates with its own `category`

The init action has a `source-root` input described as a path relative to `$GITHUB_WORKSPACE` (`codeql-action/init/action.yml:120-122`).
The run passes it to `codeql database init --source-root=/home/runner/work/Monochromatic/Monochromatic` (`codeql-rust.log:1120`).
If `source-root` is set to a group's directory,
the CLI scans only that directory and only files under it enter the input list,
so every crate outside that directory is not discovered and not loaded in that job.
Because `source-root` is one directory path,
not a list or glob,
a group must be a contiguous subtree;
to group unrelated crate directories in one job,
use `paths` in the configuration instead while leaving the source root at the repository root.
Keeping the source root at the repository root also avoids any ambiguity about how SARIF locations and the repository root are related for a subdirectory source root.

The analyze action's `category` input (`codeql-action/analyze/action.yml:62`) must be distinct for each job that analyzes part of the same language.
GitHub's documentation says to use `category` to distinguish multiple analyses for the same tool and commit performed on different languages or different parts of the code (`content/code-security/reference/code-scanning/workflow-configuration-options.md:220-242`),
and the CLI analysis documentation warns that a missing category makes each upload overwrite the previous results (`content/code-security/tutorials/customize-code-scanning/analyze-code.md:51-58`).
What each group leaves unread is every file outside its `source-root`;
the union of groups covers the repository only when the groups partition it.
Each extra group also costs another checkout,
initialization,
query execution and upload on another machine,
which counts against the fixed concurrent machine count and billed minutes.

### 3.4 Fewer threads

The init action's `threads` and `ram` inputs become `CODEQL_THREADS` and `CODEQL_RAM` (`codeql-action/init-action.ts:621-633`;
observed values 4 and 14569 at `codeql-rust.log:1156-1157`;
inputs documented at `codeql-action/init/action.yml:123-136`).
The Rust extractor does not read `CODEQL_THREADS`:
the only helper using it is `shared/tree-sitter-extractor/src/options.rs:1-8`,
which has no caller in `rust/extractor`,
and the Rust extractor hardcodes `num_worker_threads: 1` and `proc_macro_processes: 1` (`config.rs:238-239`) while its workspace loop is sequential (`main.rs:315`).
`CODEQL_THREADS` also sizes CLI query evaluation;
lowering it only makes query analysis slower.
The parallel part of extraction is `cargo check`,
whose job count comes from cargo's own default or `CARGO_BUILD_JOBS`;
`CODEQL_EXTRACTOR_RUST_OPTION_CARGO_EXTRA_ARGS=--jobs=1` is the direct way to lower that concurrency.
Fewer threads leaves nothing unread,
and therefore cannot by itself remove a per-workspace or total workload limit.

### 3.5 Leaving out test and fuzz crates

Of the 80 workspaces,
15 are test,
bench,
fuzz,
e2e or mutation workspaces (`package/forbidden-strings/cli.fuzz`,
`core.bench`,
`core.fuzz`,
`package/fy/cli-rust/tests/runner-registry-prefetch`,
`package/git-policy/cli.bench`,
`cli.container-tests`,
`cli.e2e`,
`cli.fuzz`,
`cli.mutation`,
`package/jsonc-edit/core-rust.bench`,
`core-rust.fuzz`,
`package/linter/monochromatic-lint.fuzz`,
`package/music-player/truepeak-core.bench`,
`package/xml-edit/core-rust.fuzz`,
`package/zfs/request-to-openzfs-kernel-device.fuzz`).
Together they hold 2,900 `.rs` files,
745,940 Rust lines and 2,511 `Cargo.lock` package entries.
Excluding those directories with `paths-ignore` (for example listing the directories as the Rust integration test does with `'/src/maybe_ignore'`,
or excluding `package/**/tests` for embedded test files) leaves all of their code unread,
including their `cargo check` loads if no `.rs` file under them remains.
That removes the five very large `git-policy` test crates (about 714,000 lines and 1,800 locked packages) and every `libfuzzer-sys` build,
but it does not touch `package/git-policy/cli` itself (1,688,834 lines,
349 locked packages),
nor `variant-qt`.
It also removes alerts in test and fuzz code,
which is a reduction in scope that should be a recorded decision,
not a side effect.

## 4. The first try

I would try two Rust jobs split at the `package/git-policy` subtree,
with a distinct category per Rust job and debug logging enabled for the trial.
It uses five matrix jobs in total:
the existing `actions`,
`c-cpp`,
`javascript-typescript`,
plus `rust/git-policy` and `rust/rest`.
This adds one machine at a time at most,
gives each Rust process a fresh address space and at most six or seventy-four workspaces,
and puts the largest single block of Rust extraction (the six `package/git-policy` workspaces,
2,415,509 Rust lines and 2,142 locked packages) in its own job instead of behind 39 earlier workspaces.
It reads every one of the 80 crates;
no crate is excluded.
The cost is one extra checkout,
init,
query run and upload,
plus duplicated extraction of path-dependency crates that cross the split (`package/git-policy/cli` alone has path dependencies on `zfs`,
`jsonc-edit`,
`parallel-work-within-a-budget`,
`starting-and-watching-programs`,
`fix-packages-after-copying-a-folder`,
`dependent-version-bump-check`,
`catalog-specifier`,
`forbidden-strings`,
`linter`,
`disposable-test-folders`,
and `cli.e2e`/`cli.fuzz`/`cli.mutation` also have path dependencies outside `package/git-policy`;
those crates are loaded as library dependencies in the `git-policy` job and as source in the `rest` job).
The split is deliberately coarse because it needs one pattern pair,
not an 80-path list.
If the `rust/rest` job still approaches the timeout or loses its runner,
its debug log will show the last completed `LoadManifest` and the per-step milliseconds,
and the next move is either a third group or leaving out the measured test and fuzz workspaces;
if either job still fails inside one workspace,
the log identifies that workspace and only a per-crate remedy (for example `PROC_MACRO_SERVER=none` or excluding it) can address it.

Exact change on top of `3c27a82512c` (`keep/proposed-codeql.yml` and `keep/proposed-codeql.diff`):

```yaml
--- a/.github/workflows/codeql.yml
+++ b/.github/workflows/codeql.yml
@@ -15,7 +15,7 @@
 
 jobs:
   analyze:
-    name: Analyze (${{ matrix.language }})
+    name: Analyze (${{ matrix.label }})
     runs-on: ubuntu-latest
     # The longest of the 25 newest passed runs took 22.3 minutes on 2026-12-24, for javascript-typescript.
     timeout-minutes: 45
@@ -28,14 +28,32 @@
       fail-fast: false
       matrix:
         include:
-        - language: actions
+        - label: actions
+          language: actions
           build-mode: none
-        - language: c-cpp
+          category: /language:actions
+        - label: c-cpp
+          language: c-cpp
           build-mode: none
-        - language: javascript-typescript
+          category: /language:c-cpp
+        - label: javascript-typescript
+          language: javascript-typescript
           build-mode: none
-        - language: rust
+          category: /language:javascript-typescript
+        - label: rust/git-policy
+          language: rust
           build-mode: none
+          category: /language:rust/git-policy
+          extra-config: |
+            paths:
+              - package/git-policy/**
+        - label: rust/rest
+          language: rust
+          build-mode: none
+          category: /language:rust/rest
+          extra-config: |
+            paths-ignore:
+              - package/git-policy/**
 
     steps:
     - name: Checkout
@@ -53,8 +71,11 @@
           threat-models: local
           queries:
             - uses: security-extended
+          ${{ matrix.extra-config }}
 
     - name: Analyze
       uses: github/codeql-action/analyze@ff2f1c621b7f889edc0d3c761ac2e6a3f8cdb0dd
+      env:
+        CODEQL_EXTRACTOR_RUST_OPTION_LOGGING_VERBOSITY: debug
       with:
-        category: /language:${{ matrix.language }}
+        category: ${{ matrix.category }}
```

The `extra-config` matrix field is a multiline YAML string whose lines begin at column zero after the block-scalar expression is substituted in `config:`;
for the non-Rust entries the expression is empty and leaves only a blank line in the config YAML.
The debug environment is for the trial;
after the trial shows every crate,
removing that `env:` block returns logs to normal volume.
The action already sets `fail-fast: false`,
so one group failing does not cancel the other.

What the trial run must print to show that every crate was read,
with expected counts at `3c27a82512c`:

- In each Rust job's Analyze log,
  the extractor configuration must show `logging_verbosity: Some("debug")` (cf. `codeql-rust.log:1183-1185`),
  proving the environment reached the extractor.
- `rust/git-policy` must print `INFO number of inputs: 7799` and `INFO found manifests:` with the six `package/git-policy/.../Cargo.toml` paths (all printed because the count is at most the log limit of 10,
  `rust_analyzer.rs:277`,
  `292-293`).
- `rust/rest` must print `INFO number of inputs: 5816`,
  ten manifest paths,
  `and 64 more`,
  and,
  because verbosity is debug,
  `rest of the manifests found:` followed by the other 64 `Cargo.toml` paths (`rust_analyzer.rs:300-303`).
  The two jobs' distinct `Cargo.toml` paths together must be the 80 workspaces of the branch.
- Each job must print a debug line of the form `ExtractionStep { action: LoadManifest, file: Some(".../Cargo.toml"), ms: N }` for each of its manifests (`diagnostics.rs:107`),
  six distinct paths in the first job and seventy-four in the second;
  each manifest can appear more than once because of the dependency-loop reload (`main.rs:353-390`).
  There must be no `failed to load workspace for` error from `rust_analyzer.rs:91` and no `semantic analyzer unavailable (unable to load manifest)` warning from `main.rs:340-346`.
- Each job must print a debug `ExtractionStep { action: Parse, file: ..., ms: N }` line and an `action: Extract` line for every input file;
  across the two logs those counts must total 13,615 each (the 7,799 plus 5,816 inputs),
  with `ParseLibrary` and `ExtractLibrary` lines ignored because they are dependency files.
- Each job must end with the final `INFO total duration (...)` lines and `INFO total duration: ...` from `diagnostics.rs:245-247`,
  which are emitted only after the first loop,
  the dependency loop and the builtins loop finish (`main.rs:315-407`),
  and both jobs must complete without the shutdown signal.
  The `extraction.jsonc` telemetry file also records `number_of_manifests: 80` and `number_of_files`,
  but it is written inside the temporary database (`diagnostics.rs:276-286`),
  not into the Actions log,
  so the debug step lines are the printable evidence.

Measured cost comparison for this first try:
the current single Rust job made it through 27 of 80 workspaces in about five minutes of extraction and then lost its machine;
the `rust/git-policy` job has 6 workspaces and 2.42 million Rust lines,
and `rust/rest` has 74 workspaces,
1.80 million Rust lines and 7,973 locked packages before dependency extraction.
Both jobs run the same `cargo check` and query pipeline on their own runner;
the extra minutes are one additional checkout (the evidence run's Checkout step ran `22:19:38Z` to `22:20:19Z`,
`~/temp/agent/ci-overhaul-evidence-2026-12-24/codeql-detail.txt:30-31`),
one additional init (about 13 s),
and duplicate query execution and upload.
If the account's fixed machine count is four,
the fifth job queues rather than running beside the others;
queued time does not add billed minutes,
but it lengthens wall clock.

## Confirmed against inferred

Confirmed from source and repository files:
the input list is `.rs` files only (`rust/autobuild/src/main.rs:8-11`);
manifests are discovered by parent walk and collapsed into enclosing workspaces (`rust_analyzer.rs:227-305`,
`project-model/src/lib.rs:131-165`);
the extraction order is ascending manifest-parent path in a `BTreeMap` (`main.rs:204-212`,
`315`),
matching the warning sequence in the log;
each workspace load runs `cargo check --quiet --workspace --message-format=json --all-features ...` (`build_dependencies.rs:454-542`) with one proc-macro process and one worker (`config.rs:234-240`);
the extractor drops each `RootDatabase`/`Vfs` and kills the proc-macro client at the end of each loop iteration (`main.rs:315-348`,
`rust_analyzer.rs:88-89`,
`stdx/src/lib.rs:313-318`),
while retaining steps and,
for multi-workspace jobs,
the accumulated dependency candidates (`main.rs:313`,
`337`,
`configuration.rs:119-211`) and reloading manifests in a second loop (`main.rs:353-390`);
`paths`/`paths-ignore` filter files before the extractor sees them (Rust integration test `file-exclusions`,
plus the 13,615 input count matching tracked `.rs` count);
the option names and values are read through figment (`config.rs:97-122`,
`rust/codeql-extractor.yml:19-91`);
the runner image has no Qt entry;
`variant-qt` is the only crate with `cxx_qt::bridge`,
has 9 `.rs` files and 1,827 lines,
and `git-policy/cli` has 5,015 `.rs` files and 1,688,834 lines.

Inferred,
not measured:
which crate the machine was executing when it received the shutdown signal (the default log prints no per-crate progress,
and both `variant-qt` macro expansion and the later `git-policy/cli` workload fit the observed nine-to-fifteen minute silence);
whether the shutdown was caused by host memory exhaustion,
a per-workspace memory peak,
allocator high-water retention,
or the job timeout machinery;
the exact memory footprint of any crate (no CodeQL run was permitted,
and no process was started);
and whether the two-job split fits within 45 minutes per job,
which the trial's per-step debug timings will measure.

## 5. Measurement of the Git wrapper's crate, 2026-12-27T18:42:04+00:00

A later session measured CodeQL CLI 2.27.7 on rented Google Cloud machines with
`mvm --backend gcloud run-commit` (one machine at a time,
destroyed by mvm at exit),
using the bundle the pinned action resolves for github.com (`codeql-bundle-v2.27.7`,
sha256 `3305b7323394d5a0e31b1804bdb6869ecb79417d14b8a7d1ae66e5fdc347ff60`),
and the workflow's exclusions:
`paths: package/git-policy/cli/**`,
`paths-ignore: - "**/*_tests.rs"` and `- "**/tests/**"`,
`threat-models: local`,
`queries: - uses: security-extended`.
At `b15b0102b6d` the crate has 5,261 tracked `.rs` files and 1,788,417 lines;
after those exclusions 3,300 `.rs` files and 819,336 lines remain.
The kept logs and measurement scripts are in
`~/temp/agent/ci-codeql-git-policy-scratch/keep`.
The symlink behaviour itself is recorded in
[the troubleshooting page](../troubleshooting/rust-analyzer-vfs-walk-follows-uses-symlinks.md).

### 5.1 Unpruned checkout, 128 GiB machine

`mvm --backend gcloud run-commit --vcpus 16 --memory 128` gave n2-highmem-16,
with `CODEQL_RAM=121751`,
`CODEQL_THREADS=16`,
`CARGO_BUILD_JOBS=4`.
`codeql database create` printed `INFO number of inputs: 3300` and `FindManifests`
finished in 78 ms,
then printed no `LoadManifest`,
`Parse`,
or `Extract` step.
The extractor process grew during `load_workspace_at` while loading the crate:

- 121 s from create start:
  total used 11.4 GiB,
  extractor RSS 9.2 GiB.
- 151 s:
  total used 24.9 GiB,
  extractor RSS 22.7 GiB.
- 211 s:
  total used 52.0 GiB,
  extractor RSS 49.8 GiB.
- 271 s:
  total used 78.6 GiB,
  extractor RSS 76.4 GiB.
- 331 s:
  total used 105.3 GiB,
  extractor RSS 103.0 GiB.
- 361 s:
  total used 118.3 GiB,
  extractor RSS 116.0 GiB.

At about 375 s the machine terminated the extractor (exit 143) after total used
reached 121.2 GiB and extractor RSS 116.0 GiB,
still rising linearly.
The analysis step was never reached.

Source cause,
read in rust-analyzer commit `2ad81e72b7e978cb800dffe1bcce5c9f98032acf`:
`crates/vfs-notify/src/lib.rs:302-303` builds `WalkDir::new(root).follow_links(true)`,
and `path_might_be_cyclic` at `:375-389` only rejects a link whose destination is
all `..` components or whose path starts with the raw relative destination.
At `b15b0102b6d` `package/git-policy/cli` has 2,827 tracked `*/uses/*` symlinks
(2,991 tracked symlinks across the repository),
and its `Cargo.toml` header records 305 source folders and 2,473 links leaving one
folder reachable by 280,164,951 chains of links.
The VFS walker follows those sibling-directory links and loads every `.rs`,
`.toml`,
and `.md` file under every expanded path,
so the memory grows before any file extraction.

### 5.2 Checkout without the uses links, 64 GiB machine

The second measurement used a fresh machine from the same template after moving
every tracked symlink whose relative path contains `/uses/` out of the checkout
to `/root/pruned-uses-links`:
2,984 links moved,
0 left under
`package/git-policy/cli`.
No canonical source file was removed;
the CodeQL input list stayed 3,300 `.rs`
files.
The machine was n2-highmem-8 (8 vCPU,
64 GiB),
with `CODEQL_RAM=60467`,
`CODEQL_THREADS=4`,
`CARGO_BUILD_JOBS=4`.

`codeql database create /root/codeql-db --overwrite --language=rust --build-mode=none --source-root=$PWD --codescanning-config=... --no-calculate-baseline --threads=4 --ram=60467`
exited 0 in 207.28 s.
It produced these extraction steps:
`FindManifests` 1,
`LoadManifest` 1,
`CrateGraph` 1,
`LoadSource` 3,300,
`Parse` 3,308,
`Extract` 3,308,
`ParseLibrary` 9,953,
`ExtractLibrary` 9,953,
29,825 steps in all.
The extractor process reached 2.78 GiB RSS at t=151 s (total used about 4.83 GiB);
the create step's peak total used was 11.83 GiB at t=200.81 s,
from the finalize
`java` process at 10.19 GiB (`child_max_rss_kb` 10,706,824,
10.21 GiB).

`codeql database analyze /root/codeql-db --format=sarif-latest --output=/root/results.sarif --threads=4 --ram=60467 --expect-discarded-cache --sarif-category=/language:rust/git-policy-cli --sarif-add-baseline-file-info --sarif-codescanning-config=...`
exited 0 in 1,822.32 s (30 min 22 s).
The `java` query evaluator reached 33.07 GiB RSS (`child_max_rss_kb` 34,681,432);
sampled total used peaked at 34.71 GiB.
The first 39 of 40 queries finished by 3 min 26 s;
`codeql/rust-queries/queries/summary/SummaryStats.ql` alone took 30 min 8 s.
The SARIF held 181 results:
`rust/path-injection` 168,
`rust/log-injection` 7,
`rust/command-line-injection` 4,
`rust/unsafe-deserialization` 1,
`rust/hard-coded-cryptographic-value` 1.

The mvm run report for the whole 2,033.67 s command records 38.33 GiB peak memory
and 0.0301 USD at the spot rate.

### 5.3 What `CODEQL_RAM`, `CODEQL_THREADS`, and the extractor options do

The init action exports `CODEQL_RAM` as total memory minus 1 GiB and 5% of the
amount above 8 GiB (`codeql-action/src/init-action.ts:588-604`,
`src/util.ts:238-290`),
and `CODEQL_THREADS` as the smallest of the CPU count and the cgroup CPU limits
(`src/util.ts:272-318`).
The Rust extractor does not read either value for its own memory:
`rust/extractor/src/config.rs:49-79` has no such fields,
`rust/extractor/src/config.rs:237-239` hardcodes `num_worker_threads: 1` and
`proc_macro_processes: 1`,
and `rust/extractor/src/main.rs:315` walks workspaces sequentially.
`CODEQL_THREADS` is used only by `shared/tree-sitter-extractor/src/options.rs`,
which the Rust extractor does not call;
it sizes query evaluation in the CLI.
`CODEQL_RAM` reaches the CLI import and query evaluator as `--ram`
(`codeql database trace-command --help` says the extractor option is only a
suggestion),
and the extractor reads none of it.
Cargo's job count comes from `CARGO_BUILD_JOBS` or cargo's own default;
`CODEQL_EXTRACTOR_RUST_OPTION_CARGO_EXTRA_ARGS=--jobs=1` is the extractor option
that lowers that concurrency.
The other extractor options change what is read (`PROC_MACRO_SERVER=none`,
`CARGO_FEATURES`,
`CARGO_CFG_OVERRIDES`) or cache writes
(`CARGO_TARGET_DIR`,
`TRAP_COMPRESSION`),
and none of them stops the VFS walk
over the uses symlinks.

### 5.4 Which of the four choices applies

Swap cannot hold the unpruned crate on GitHub's 16 GiB machine:
total used was
121.2 GiB at 361 s and still rising,
while the standard runner has 14 GB of disk.
Fewer files at a time cannot help:
the memory grows inside the single
`LoadManifest` call before any `Parse` or `Extract` step,
and `paths` and `paths-ignore` filter only the input list while rust-analyzer
walks the whole package root.
A larger machine for the unpruned checkout would have to hold an exponential
number of followed link chains and is not a practical route.
The measured route that works is taking the uses links out of the ephemeral
checkout before CodeQL init;
the workflow does that in its `git-policy-cli` part.
Against the 16 GiB GitHub runner,
the measured create peak of 11.83 GiB fits in
RAM;
the analysis peak of 33.07 GiB came from a 60 GiB `CODEQL_RAM` allowance,
while the action on the 16 GiB runner sets `CODEQL_RAM` to about 14,569 MB,
which caps the query evaluator there.

### 5.5 The run on GitHub's own machine

Run 52160610096 on 2026-12-27 read the crate on `ubuntu-latest` without the links and without swap,
in 59 minutes 22 seconds.
It took the threat model `file` in place of `local`,
so that the command line and the environment of the person who runs the program are no source:
88 findings were left of 181.
All 181 were read by hand on the same day.
What was worth a change is among the 88,
and the workflow leaves the crate's test support out since then,
which held 11 of them.
