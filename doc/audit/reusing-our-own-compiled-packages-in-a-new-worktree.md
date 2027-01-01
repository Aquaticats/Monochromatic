# What keeps our own packages from being reused in a new worktree's build folder

**Written by Claude**.
Unapproved and non-final.
Decided by none.
No owner acceptance,
edit or rejection yet.
Read on 2027-01-01 at commit `8a736efc1c5`.
Toolchain:
`cargo 1.103.0-nightly (02e765c49 2026-12-25)`,
`commit-hash: 02e765c49a633093da82bc47b357e958fe0e7137`.
No package code changed in this task.

Cargo's source cited here is `rust-lang/cargo` at that `commit-hash`,
cloned to the run's scratch folder and read there.
Each citation names the path and line in that checkout.

## The answer in plain words

No supported Cargo setting makes a build folder filled from another checkout
both reuse our unchanged packages and rebuild our changed ones,
when the two checkouts stand at different paths.
Two different things stop it,
and either alone is enough:

- `cargo-shadow`'s filling deliberately throws away every local package's build folder
  (workspace members and path packages alike) before it publishes the copy.
- Cargo's own key for a package outside the workspace root,
  `unit_id`,
  is a hash of that package's absolute path,
  so a copied folder is filed under a different hash in every checkout anyway.

For a workspace member Cargo's key is path-relative,
and then freshness is the wall:
by default freshness compares file modification times,
and a fresh checkout is newer than the main checkout's fingerprint files.
`-Zchecksum-freshness` replaces that comparison with a content checksum,
and then Cargo does reuse an unchanged member from a filled folder,
but three things still go wrong:

- a build script's `cargo:rerun-if-changed` is always compared by modification time,
  so packages with build scripts rebuild;
- `env!("CARGO_MANIFEST_DIR")`,
  `env!("OUT_DIR")` and absolute paths in debug data keep the path of the checkout that compiled the artifact,
  so a reused test binary reads the wrong checkout;
- the filling's own clean removes the members on purpose.

The line of source that decides the hash question is `src/workspace/source_id.rs:577-600` of Cargo:
a path package strips the workspace root,
and a path package outside it hashes its absolute URL
unless `trim_paths` is set;
`src/compiler/build_runner/compilation_files.rs:860` passes `trim_paths = false`
for the unit identity that names the build folder,
so even `trim-paths` does not equalize the folder name for our `../../x/core-rust` dependencies.

## What follows from it: nothing is built

**Written by Claude** on 2027-01-01,
after the ranking at the end of this page.

The only way that reused a package and gave the right answer is the first of the ranking:
the worktree is laid over the main checkout's path in a mount namespace,
and freshness is judged by content.
It is not built,
because Git stops working in it.
A worktree's `.git` is a file that names a folder of the main checkout,
`<main checkout>/.git/worktrees/<name>`.
With the worktree laid over the main checkout that path lies inside the worktree and names nothing.
Tried with Git 2.98.0 on a throwaway repository and a worktree of it:

```text
fatal: gitfile does not point to a valid repository: <scratch>/main/.git
```

So every test and every build script that asks Git fails there,
and `package/git-policy/cli`,
whose own crate is the one that takes the time,
is full of them.
Messages and backtraces would also name files of the main checkout while the worktree's are meant,
and the IDE would gain nothing.

What is left to shorten is the compiling itself:
`package/git-policy/cli` is one crate,
and a crate is compiled as a whole.
Each part that becomes a package of its own is compiled beside the others.

## What is known before this page

- `cargo-shadow` fills a new worktree's build folder from the main checkout's at the first build of a package
  (`doc/decision/a-build-folder-is-copied-at-the-first-build-of-its-package.md`,
  branch `origin/feat/cargo-shadow-cli-a-build-folder-is-filled-from-the-main-checkout-at-the-first-build`).
- Measured on 2027-01-01 for the tests of `package/git-policy/cli` in a fresh worktree with unchanged sources:
  298 packages compiled without the filling and 35 with it,
  and the time stayed at 118 to 130 s
  because about 110 s of it is the Git program's own crate,
  which compiles again although none of its files differs
  (given in the task;
  not remeasured here).

## Why one package compiles again: Cargo's own source

### The unit's hash and `-C metadata`

Cargo gives each unit of the build two different hashes
(`src/compiler/build_runner/compilation_files.rs:52-125`):

- `c_metadata`,
  passed to `rustc -C metadata=...`
  (`src/compiler/mod.rs:1573-1578`) and used for symbol mangling;
- `unit_id`,
  which names the unit's folder under the build directory
  (`Metadata::pkg_dir` returns `unit_id`);
  `-C extra-filename` uses that hash too.

Both start from a shared hash of features,
profile,
compile mode,
target name and kind,
rustc version,
definitions' metadata and so on,
and then mix in the package identity through `hash_metadata`
(`src/compiler/build_runner/compilation_files.rs:953-958`).
`hash_metadata` calls `PackageId::stable_hash` (`src/workspace/package_id.rs:177-183`),
which calls `SourceId::stable_hash` (`src/workspace/source_id.rs:577-600`):

- a path package under the workspace root hashes its relative path:
  `if let Ok(p) = ...strip_prefix(workspace)` then `p.to_str().unwrap().hash(into)`;
- a path package outside the workspace root hashes its absolute URL:
  `_ => (&self).inner.url.as_str().hash(into)`;
- only with `trim_paths` does an outside package stop hashing its path at all
  (`if trim_paths { self.inner.kind.hash(into); return; }`).

Whether `trim_paths` reaches which hash is fixed by four lines:
`src/compiler/build_runner/compilation_files.rs:846-860`:

- `c_metadata` is hashed with the profile's `trim_paths` setting:
  `hash_metadata(ws_root, trim_paths, &mut c_metadata_hasher, unit);`;
- `unit_id` is always hashed with `false`:
  `hash_metadata(ws_root, false, &mut unit_id_hasher, unit);`.

Measured (tiny packages,
section "The tiny packages and the ways tried"):
the same package at `fixture-a/outside/outer` got unit folder `20c9cc90ce071caa`,
at `fixture-b/outside/outer` it got a different folder,
and the filling's copy still had only the first folder,
so Cargo reported `failed to read .../build-b1/debug/build/outer/<new hash>/fingerprint/lib-outer`.
The same holds for our `package/git-policy/cli/Cargo.toml:142-184`
path dependencies such as `../../jsonc-edit/core-rust`:
they lie outside the package's workspace root
(`package/git-policy/cli/Cargo.toml:357` holds the `[workspace]` table),
so their unit folders are keyed by the absolute checkout path.

### What freshness compares

Cargo loads each unit's fingerprint from its copy under the build folder
and compares it with the freshly computed one
(`src/compiler/fingerprint/mod.rs:593-690` and `1250-1348`).
The local part for a normal crate is a dep-info reference and a method
(`src/compiler/fingerprint/mod.rs:1593-1607`):

- without `-Zchecksum-freshness`,
  `FingerprintMethod::Mtime`;
- with `-Zchecksum-freshness`,
  the configured `build.fingerprint`
  (`FingerprintMethod::Content` when the config says `content`,
  otherwise still `Mtime`);
  `src/compiler/mod.rs:221-224` warns "ignoring `build.fingerprint = "content"` without `-Zchecksum-freshness`".

In the `Mtime` branch (`src/compiler/fingerprint/mod.rs:2189-2225`),
each input file's time is compared with the dep-info file's time:
`if path_mtime <= reference_mtime { continue; }`,
and a newer input gives `StaleItem::ChangedFile`.
The dep-info stores paths relative to the package or workspace root when the file lies inside them,
and absolute otherwise (`src/compiler/fingerprint/dep_info.rs:354-380`),
and turns them absolute again against the *current* checkout when read
(`make_absolute_path`,
`src/compiler/fingerprint/dep_info.rs:518-535`).
A dependency that became stale makes dependents stale too by time comparison
`if dep_mtime > mtime` (`src/compiler/fingerprint/mod.rs:1318-1335`).

In the `Content` branch (`src/compiler/fingerprint/mod.rs:2144-2186`):

- a file with no stored checksum is `StaleItem::MissingChecksum`
  (`let Some((file_len, prior_checksum)) = prior_checksum else { ... MissingChecksum }`),
  so a folder built without the option cannot be reused with it;
- size differs -> `FileSizeChanged`;
- checksum differs -> `ChangedChecksum`;
- equal checksum -> fresh.

`-Zchecksum-freshness` also makes Cargo pass `-Z checksum-hash-algorithm=blake3` to rustc
(`src/compiler/mod.rs:934-945`),
and Cargo's module doc says "Only nightly rustc will emit the needed metadata at the time of writing"
(`src/compiler/fingerprint/mod.rs:36-40`).

Build scripts do not get the checksum method:
`LocalFingerprint::RerunIfChanged` always calls `find_stale_file`
with `FingerprintMethod::Mtime` (`src/compiler/fingerprint/mod.rs:1009-1015`).
Measured:
a package with a build script declaring `cargo:rerun-if-changed=build.rs`
still recompiled with `-Zchecksum-freshness` on and an unchanged source,
because the fresh checkout's `build.rs` was newer than the copied fingerprint.

### What the compiler puts into the result

`rustc` is given the source argument and working directory chosen by `path_args` (`src/util/workspace.rs:130-149`):
relative to the workspace root when the source lies inside it,
and the absolute path otherwise.
Debug information therefore names the absolute checkout path by default.
Two environment variables carry absolute paths into compilation:

- `cmd.env("CARGO_MANIFEST_DIR", pkg.root())`
  (`src/compiler/compilation.rs:455-456` for crates,
  `src/compiler/custom_build.rs:366-367` for build scripts);
  `env!("CARGO_MANIFEST_DIR")` becomes a string literal in the binary;
- `OUT_DIR`,
  whose value is deliberately not tracked in dep-info:
  "if you write a binary that does `println!("{}", env!("OUT_DIR"))`
  we won't recompile that if you move the target directory" (`src/compiler/fingerprint/dep_info.rs:334-338`).

`--remap-path-prefix` only shifts paths the compiler itself carries:
Cargo merely stops hashing RUSTFLAGS into `unit_id` when any remap flag is present
(`has_remap_path_prefix`,
`src/compiler/build_runner/compilation_files.rs:903-908`),
and it changes neither the absolute path hashed by `SourceId::stable_hash`
nor the string an `env!` expands to.

`trim-paths` (stable since 1.101,
`src/workspace/features.rs:568-569`) passes `--remap-path-scope=<trim-paths>` and one `--remap-path-prefix` per rule
(`src/compiler/trim_paths.rs:65-77`),
whose table maps the workspace root to `.`,
an outside path dependency to `/cargo/deps/<name>-<version>`,
and the build dir to `/cargo/build-dir` (`src/compiler/trim_paths.rs:88-101`,
`package_remap` at `src/compiler/trim_paths.rs:202-231`).
It also makes the fingerprint's `path` field hash the remapped path
(`src/compiler/fingerprint/mod.rs:1685-1705`) and stops `c_metadata` from hashing the outside path,
but as shown it leaves `unit_id` and `env!` strings alone.
Measured:
under `trim-paths = "all"`,
`strings` of the copied `outer` rlib showed `/cargo/deps/outer-0.1.0`,
while the test binary of the package with `env!("CARGO_MANIFEST_DIR")` still held `<scratch>/fixture-q/ws/manifestdir`.

### What the filling throws away on purpose

The filling lives in `package/cargo-build-folder-copy/core-rust`
and its caller in `package/cargo-shadow/cli`.
For each thing it leaves out or cleans,
the reason it writes is:

- Every `incremental` folder of a profile is left out of the clone,
  and every `<profile>/build/<package>` folder of a local package,
  the members and the path packages that `cargo metadata` lists without a source:
  "A new worktree has another path,
  and a unit of a local package carries the path in its hash
  (or is older than the fresh checkout's files),
  so no build there uses a copy of it"
  (`package/cargo-build-folder-copy/core-rust/src/copying_a_build_folder/what_the_clone_leaves_out.rs:1-30`,
  rule applied at lines 176 and 191,
  path package names read at lines 218-255).
  A package folder whose name the worktree's `Cargo.lock` no longer lists is left out too
  (line 194),
  because "a build folder whose package the lock no longer names cannot be reused".
- Older unit folders of the same unit are left out when rustc,
  deps,
  config or rustflags differ from the newest one,
  and folders of a package version the lock dropped are left out,
  because "Two folders of one key are the same unit" and an older result is unusable
  (`package/cargo-build-folder-copy/core-rust/src/copying_a_build_folder/newest_unit_folders.rs:1-25`,
  selection at lines 317 and 344).
- After cloning,
  `cargo clean --offline --locked --package <member>` runs on the copy
  (`clean_arguments.rs:64-95`):
  one `--package` per member removes the members' artifacts and keeps registry and git dependencies,
  and `--locked` keeps the clean from rewriting the worktree's tracked `Cargo.lock`.
  The reason for the clean is written at
  `package/cargo-build-folder-copy/core-rust/src/copying_a_build_folder/build_folder_filling.rs:180-188`:
  "The source's own artifacts name the source's paths,
  so they must not reach the worktree,
  while the dependency builds hold nothing path-specific and are the reason the copy exists."
- A cloned `CMakeCache.txt` that names another folder is removed,
  because "CMake refuses to configure a build tree when `CMakeCache.txt`
  names a directory other than the one holding it"
  (`package/cargo-build-folder-copy/core-rust/src/copying_a_build_folder/tree_clone_cmake_cache.rs:1-18`).
- The `Cargo.lock` bytes the clean wrote are put back without replacing a newer person's file
  (`restore_only_the_cleans_own`,
  `cargo_lock.rs:150-200`).

So even if Cargo's own rules allowed reuse,
the filling drops both the members' and the outside path packages' unit folders,
and then the clean removes the members again.
The Git program's crate is a member of `package/git-policy/cli`'s workspace,
and its path dependencies are outside that workspace,
so both filters hit it.

## The tiny packages and the ways tried

The fixture stood in the run's scratch folder,
never on the owner's `~/.cargo/build`.
Three packages:

- `app`,
  a workspace member,
  with a binary,
  a feature `flip`,
  and dependencies on the two below;
- `manifestdir`,
  a workspace member with `env!("CARGO_MANIFEST_DIR")`,
  and a test `manifest_dir_is_this_checkout` that compares that constant
  with the test's `current_dir` (this is the user boundary for a reused test binary);
- `builder`,
  a workspace member with `build.rs` declaring
  `cargo:rerun-if-changed=build.rs` and `cargo:rerun-if-env-changed=BUILDER_TAG`,
  and `include!(concat!(env!("OUT_DIR"), "/gen.rs"))`;
- `outer`,
  outside the workspace root,
  reached as `path = "../../outside/outer"`,
  mirroring our `../../x/core-rust` dependencies.

Each try built the fixture in checkout A,
copied A's build folder with `cp -a` to a second build dir (the stand-in for the filling),
copied the checkout to B with `cp -r`,
and ran Cargo in B with `CARGO_BUILD_BUILD_DIR` and `CARGO_HOME` inside the scratch folder
and `CARGO_NET_OFFLINE=true`.
The stand-in does not apply `cargo-shadow`'s filters or clean,
so these tries measure Cargo's behaviour alone;
the filters are read from source in the previous section.

### Way 1: `-Zchecksum-freshness` with `CARGO_BUILD_FINGERPRINT=content`

- Unchanged package reused:
  yes for a member without a build script.
  With the folder built in A,
  B's `cargo build -v --workspace` printed `Fresh manifestdir [...]`,
  and `cargo test -v --workspace` reused its test binary without compiling it.
- Changed package compiled again:
  yes for content and features and dependency content.
  - Same size and same modification time,
    one character changed (`value() -> u32 { 1 }` to `7`,
    360 bytes both,
    mtime `2027-01-01 02:38:23.306787366` both):
    Cargo compiled and the binary printed the new answer `12`.
  - `--features flip` on `app`:
    `app` compiled and printed `flipped=true`.
  - Changed `outer`'s body (2 to 20):
    Cargo compiled `outer` and `app` and printed `answer=24`.
- Wrong reuse:
  yes,
  from the checkout path in the artifact.
  `manifestdir`'s test binary stayed `Fresh` and failed with
  `compiled ".../fixture-a/ws/manifestdir" cwd ".../fixture-f/ws/manifestdir"`.
  Under this option the test binary is a reuse of an unchanged package,
  and it is wrong because `env!("CARGO_MANIFEST_DIR")` is the old path.
- Build scripts:
  `builder` compiled again on an unchanged source
  because its `rerun-if-changed` is still mtime-compared.
- Outside path package:
  `outer` compiled again under a new unit hash,
  even with checksums on.
- A folder built without the option cannot be reused with it:
  the first B build under the option reported `MissingChecksum` and compiled everything.
- What it changes for a person and the IDE:
  nobody has to move a checkout or change a manifest;
  it is an unstable Cargo flag (`-Zchecksum-freshness`) and a config value
  (`build.fingerprint = "content"`),
  which without the flag is warned about and ignored,
  so every caller must pass the flag
  (rust-analyzer passes its own flags,
  so it would not get reuse unless configured).
  A person sees stale paths in debug info and in tests that print `CARGO_MANIFEST_DIR`.
- Cost:
  hashing every input file for each fresh check,
  plus nightly-only flags today,
  plus still no reuse for build-script packages and outside path packages.

### Way 2: one Cargo workspace for the repository

A fixture with the root `[workspace]` at the checkout root holding all four packages,
so `outer` is inside the workspace root and its path is workspace-relative.

- Unit keys become equal across checkouts:
  `outer` got the same unit folder `9fbc4ce0df9be691`
  and `app` the same `f96695cac67219ab` and `c49a8b6dbe2606d5` in A,
  B and the copy.
- With default freshness,
  everything still compiled:
  the trace gave `StaleItem(ChangedFile { ... stale: ".../fixture-m-b/ws/manifestdir/src/lib.rs" })`,
  and similarly for `builder/build.rs` and `outer/src/lib.rs`.
- With `-Zchecksum-freshness` and `build.fingerprint = "content"`:
  `Fresh outer`,
  `Fresh manifestdir`,
  `Compiling builder` (its build script is mtime-compared),
  `Compiling app` (its dependency `builder` reran).
- Wrong reuse remained:
  `manifestdir`'s test binary was `Fresh` and failed with
  `compiled ".../fixture-m/ws/manifestdir" cwd ".../fixture-m-e/ws/manifestdir"`.
- What it changes for a person and the IDE:
  one lockfile,
  one profile and one feature-unification graph for the whole repository;
  every package's manifest and `Cargo.lock` layout changes,
  and the IDE loads one much larger workspace.
  It is a real repository-wide design change,
  not a build option.
- Cost:
  the migration of every manifest and lock,
  the risk of feature unification across all packages,
  plus still needing checksum freshness for mtime,
  plus the build-script and `env!` problems.

### Way 3: the same path for every checkout in a private mount namespace

`cargo-shadow` already makes a private user and mount namespace for local Cargo commands:
`package/cargo-shadow/cli/src/private_build_home.rs:1-21`
says its mounts keep "the shared home's paths ... the ones Cargo sees,
so the shared build folder keeps its fingerprints",
and `private_build_home_mount_calls.rs:257-265` binds a live shared build folder into a private tmpfs Cargo home.
That namespace exists to keep the Cargo home private;
it does not put another checkout at the workspace's path.

Tried with `unshare --user --map-root-user --mount --propagation private`
and `mount --bind fixture-n fixture-a` over the path A was built at,
then Cargo run in `fixture-a`:

- Default freshness:
  everything compiled again (same `ChangedFile` trace as Way 2).
- With `-Zchecksum-freshness` and `build.fingerprint = "content"`:
  `Fresh manifestdir`,
  `Fresh outer`,
  `Compiling builder` (build script rerun-if-changed),
  `Compiling app`.
  The `outer` package outside the workspace root was reused,
  because its absolute path string was identical inside the namespace.
- Wrong reuse with `env!("CARGO_MANIFEST_DIR")`:
  gone.
  The reused test binary of `manifestdir` ran `test tests::manifest_dir_is_this_checkout ... ok`,
  because its compiled path and its working directory were both `.../fixture-a/ws/manifestdir`.
- What it changes for a person and the IDE:
  inside the namespace every path printed,
  every debug path and every `env!` names the main checkout's path,
  so stack traces and error messages from the worktree point at the main checkout;
  a person running `cargo` without `cargo-shadow` and rust-analyzer (outside the wrapper) do not enter the namespace,
  so the IDE gets no reuse and files edited in the worktree are compiled by the IDE from the worktree path.
  Path dependencies outside the package directory (`../../x`) only match if the whole
  repository's shared parent is covered by the bind mounts,
  and all build dir paths differ per worktree,
  so `env!("OUT_DIR")` still names the main checkout's build dir
  (`dep_info.rs:334-338` says Cargo does not track that).
- Cost:
  one more bind mount set per Cargo invocation in the namespace `cargo-shadow` already creates,
  the semantic confusion of two checkouts sharing one path in one process tree,
  and every other absolute path a test derives from `CARGO_MANIFEST_DIR`
  (writes included) landing in the overlaid worktree rather than the main checkout,
  which is correct only if the whole tree is overlaid.

### Way 4: path remapping with `--remap-path-prefix`

Built A with `RUSTFLAGS=--remap-path-prefix=<A>=/cargo/checkout`
and B with `--remap-path-prefix=<B>=/cargo/checkout`,
both copies of the same fixture,
both with `-Zchecksum-freshness`:

- Unchanged package reused:
  no.
  `outer` got a new unit folder (`436b1e040c6e23d4` in A,
  `7d143c66b4ca53b3` in B),
  and all packages compiled.
- Changed package compiled again:
  yes,
  but only because nothing is reused.
- Why:
  `SourceId::stable_hash` hashes the absolute path of a package outside the workspace
  (`src/workspace/source_id.rs:596-600`),
  and `--remap-path-prefix` only changes what rustc writes,
  not that hash.
  It also has to differ per checkout (`<A>` versus `<B>`),
  which is exactly when `has_remap_path_prefix` stops Cargo hashing RUSTFLAGS into `unit_id`.
- What it changes for a person and the IDE:
  paths in debug info and `file!()` become `/cargo/checkout/...`;
  the IDE must pass the same RUSTFLAGS or its builds do not match.
- Cost:
  flags in every invocation,
  confusing debug paths,
  no reuse for outside path packages.

### Way 5: `trim-paths` in the profile

Workspace `[profile.dev] trim-paths = "all"` in both A and B,
with `-Zchecksum-freshness` and `build.fingerprint = "content"`:

- Unchanged package reused:
  yes for `manifestdir` and `builder` in the test-profile copy
  (`Fresh manifestdir`,
  `Fresh builder`),
  but not for `outer`.
- Why `outer` still compiled:
  `unit_id` hashes the outside path with `trim_paths = false`
  (`compilation_files.rs:860`),
  and `Compiling outer` created a new unit folder `bcd68d4783005842` beside A's `e31c67932d2f4661`.
- Why `env!` still wrong:
  `trim-paths` remaps paths rustc knows,
  not the string from `env!("CARGO_MANIFEST_DIR")`;
  the test binary of `manifestdir` still held the old absolute path,
  stayed `Fresh`,
  and failed with `compiled ".../fixture-q/ws/manifestdir" cwd ".../fixture-r/ws/manifestdir"`.
- What it changes for a person and the IDE:
  debug info and symbols become path-free (`/cargo/deps/outer-0.1.0`,
  `.`),
  which helps reproducibility and shared caches generally,
  but changes how backtraces read and forces a full rebuild of every profile that sets it;
  root units also gain `.trim-paths.json` unremap files beside their outputs.
- Cost:
  a profile change in every manifest that needs it,
  a full rebuild once,
  and still no reuse for outside path packages,
  build scripts,
  or packages embedding `env!("CARGO_MANIFEST_DIR")`.

### Way 6 (rejected): trusting modification times or touching fingerprint times

The default mtime rule already reused a changed artifact when size and time matched:
changing `manifestdir`'s body with the same size and same mtime
gave `Fresh manifestdir` and the binary printed `answer=6` instead of `12`.
Making copied fingerprints or sources look older only widens that hazard,
so a filling must not touch times to force freshness,
and this way is rejected without a build.

## Ranking

1. Way 3 + Way 1 (same path in `cargo-shadow`'s namespace with `-Zchecksum-freshness`),
   then Way 2 + Way 1 (one workspace with `-Zchecksum-freshness`),
   then Way 1 alone,
   then Way 5,
   then Way 4.
   Ranking:
   Way 3+1 > Way 2+1,
   because Way 3 also makes `env!("CARGO_MANIFEST_DIR")` correct
   while Way 2 leaves a reused test binary reading the old checkout,
   measured as a red test in both cases.
2. Way 2+1 > Way 1 alone,
   because Way 1 alone does not even reuse an unchanged package outside the workspace root,
   which is where our `../../x/core-rust` dependencies live.
3. Way 1 alone > Way 5,
   because Way 5 adds a profile change and debug-info rewrites yet still fails
   to reuse the outside path packages and still reuses a wrong `env!` string,
   while Way 1 alone needs only flags.
4. Way 5 > Way 4,
   because Way 5 at least makes debug paths stable and reuses workspace members,
   while Way 4 reuses nothing measured and still needs per-checkout flags.

Rejected outright:
Way 6,
wrong reuse;
and any way that keeps Cargo's defaults,
because the filling's own clean removes members and outside path packages are never found.

No way is safe today without also changing the filling:
`what_the_clone_leaves_out.rs:176-194` and the clean in `build_folder_filling.rs:180-188`
remove exactly the folders Cargo would need,
and their written reason is the same path and freshness problem found here.

## What would have to be measured on the real package before anybody builds it

- Whether `package/git-policy/cli`'s members and path dependencies contain any build script,
  and which of them declare `cargo::rerun-if-changed`,
  since those packages would still recompile under checksum freshness
  (`rg --files package/git-policy/cli | rg 'build\.rs'` found none in that package,
  but the path dependencies like `package/cargo-build-folder-copy/core-rust` were not checked).
- How many test files read `env!("CARGO_MANIFEST_DIR")`:
  `rg 'env!\("CARGO_MANIFEST_DIR"\)' package/git-policy/cli/src` hits
  `package/git-policy/cli/src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_replay_tests.rs:578`,
  `package/git-policy/cli/src/reading_what_a_commit_would_save/scanning_those_bytes_for_forbidden_strings/candidate_consumer_tests.rs:110`,
  `package/git-policy/cli/src/linux_file_and_disk_calls/which_disk_a_folder_is_on/mounted_disks_and_their_options_tests.rs:95`,
  `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_catalog_specifiers_tests.rs:61,126,681`,
  `package/git-policy/cli/src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/config_repository_tests.rs:53`,
  `package/git-policy/cli/src/checking_the_source_tree_against_the_rules/a_name_a_document_names_is_one_a_release_file_defines_tests.rs:228`,
  and `package/git-policy/cli/src/checking_the_source_tree_against_the_rules/the_zfs_compatibility_gate_folder_is_gone_tests.rs:202`,
  so Way 2+1 and Way 1 alone would make those test binaries read the main checkout's path
  when reused from its build folder.
- The time saved on `package/git-policy/cli`'s tests by Way 3+1 on a real fresh worktree,
  and whether the crate `cargo-shadow` builds (the Git program) has build scripts or `env!` uses.
- Whether `unshare --user --map-root-user --mount` works over ZFS or Btrfs worktrees on this
  machine for the repository's parent directory,
  and whether `cargo-shadow`'s namespace already has the capabilities it needs
  in its second stage after dropping capabilities with `setpriv`
  (`private_build_home.rs:428-484`).
- Whether `rust-analyzer` in the IDE can be told `-Zchecksum-freshness` and
  `build.fingerprint = "content"` through its cargo settings,
  and what its own check builds.
- Whether the filling,
  if it kept local packages,
  would still pay the per-entry cost of cloning their unit folders and whether its stale-unit filter
  (`newest_unit_folders.rs:344`) keeps the right unit when files change between checkouts.

## What was not tried, and limits of these measurements

- The tries used `cp -a` copies,
  not `cargo-shadow`'s own filling;
  the filling's filters and clean were read from source only.
- No package of this repository was compiled for these tries;
  only the tiny packages in scratch were compiled here.
- No combination of `trim-paths` with a single workspace was measured.
- No build-script package whose script does not use `rerun-if-changed` was measured.
- The same-path namespace try built into a different build-directory path than A,
  so it did not test whether `env!("OUT_DIR")` stays correct there.
- No timing was measured for the tiny packages other than their build logs;
  the 118 to 130 s and 298 to 35 figures are the task's own 2027-01-01 measurement,
  not repeated here.

Every observation named in this page comes from the commands and source lines stated with it;
the log files of the try runs stay in the run's scratch `keep/` folder.
