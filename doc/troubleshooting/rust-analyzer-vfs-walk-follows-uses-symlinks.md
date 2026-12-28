# rust-analyzer 0.0.358 follows the uses symlink tree during VFS loading and fills a CodeQL extractor's machine

## Symptom

A CodeQL Rust extraction of `package/git-policy/cli` prints
`INFO number of inputs: 3300`,

`INFO found manifests:`,
and

`ExtractionStep { action: FindManifests, file: None, ms: 78 }`,

and then prints no `LoadManifest`,
`Parse`,
or `Extract` step.
The `extractor` process grows continuously while `load_workspace_at` runs.
On a 128 GiB machine it reached 121.2 GiB total used and 116.0 GiB extractor RSS
at 361 s and was still rising;
the machine terminated it with exit 143 at about 375 s.

The trigger is a package root that contains tracked relative directory symlinks
under `*/uses/` pointing to sibling source folders,

as `package/git-policy/cli` does (2,827 links at commit `b15b0102b6d`,
with 305 source folders and 2,473 links whose chain count the crate's
`Cargo.toml` header records as 280,164,951 for one folder).
Removing those links removes the growth:
the same input list completes extraction with an extractor peak near 2.8 GiB.

## Root cause

CodeQL's Rust extractor calls `ra_ap_load_cargo::load_workspace_at` to load the
manifest:

[`rust/extractor/src/rust_analyzer.rs:81-95`](https://github.com/github/codeql/blob/ddc0325ff08acb437bfaf503904ab96360fb169a/rust/extractor/src/rust_analyzer.rs#L81-L95)

```rust
// github/codeql rust/extractor/src/rust_analyzer.rs:88 (codeql-cli/v2.27.7)
match load_workspace_at(manifest.as_ref(), config, load_config, &progress) {
```

The extractor's configuration has no option to stop the VFS directory walk or
to exclude a subdirectory:

[`rust/extractor/src/config.rs:49-79`](https://github.com/github/codeql/blob/ddc0325ff08acb437bfaf503904ab96360fb169a/rust/extractor/src/config.rs#L49-L79)

```rust
// github/codeql rust/extractor/src/config.rs:50-79 (codeql-cli/v2.27.7)
pub struct Config {
    pub scratch_dir: PathBuf,
    pub trap_dir: PathBuf,
    pub source_archive_dir: PathBuf,
    pub diagnostic_dir: PathBuf,
    pub cargo_target_dir: Option<PathBuf>,
    pub cargo_target: Option<String>,
    pub cargo_features: Vec<String>,
    pub cargo_cfg_overrides: Vec<String>,
    pub cargo_extra_env: FxHashMap<String, Option<String>>,
    pub cargo_extra_args: Vec<String>,
    pub cargo_all_targets: bool,
    pub logging_flamegraph: Option<PathBuf>,
    pub logging_verbosity: Option<String>,
    pub trap_compression: Compression,
    pub file_list: Option<PathBuf>,
    pub qltest: bool,
    pub qltest_cargo_check: bool,
    pub qltest_dependencies: Vec<String>,
    pub qltest_use_nightly: bool,
    pub qltest_edition: Option<String>,
    pub sysroot: Option<PathBuf>,
    pub sysroot_src: Option<PathBuf>,
    pub rustc_src: Option<PathBuf>,
    pub build_script_command: Vec<String>,
    pub extra_includes: Vec<PathBuf>,
    pub proc_macro_server: Option<PathBuf>,
    pub extract_dependencies_as_source: bool,
    pub force_library_mode: bool, // for testing purposes
}
```

`load_workspace_at` calls `ProjectWorkspace::load` and then `load_workspace`,
which builds `ProjectFolders` and asks the VFS loader to load the package roots.
In rust-analyzer commit `2ad81e72b7e978cb800dffe1bcce5c9f98032acf`
(`ra_ap_load-cargo 0.0.358`),
the VFS loader follows directory symlinks:

[`crates/vfs-notify/src/lib.rs:302-303`](https://github.com/rust-lang/rust-analyzer/blob/2ad81e72b7e978cb800dffe1bcce5c9f98032acf/crates/vfs-notify/src/lib.rs#L302-L304)

```rust
// rust-analyzer crates/vfs-notify/src/lib.rs:302-303
let walkdir =
    WalkDir::new(root).follow_links(true).into_iter().filter_entry(|entry| {
```

Its only cycle guard rejects links whose destination consists only of `..` or
whose path starts with the raw relative destination:

[`crates/vfs-notify/src/lib.rs:375-389`](https://github.com/rust-lang/rust-analyzer/blob/2ad81e72b7e978cb800dffe1bcce5c9f98032acf/crates/vfs-notify/src/lib.rs#L375-L389)

```rust
// rust-analyzer crates/vfs-notify/src/lib.rs:375-389
fn path_might_be_cyclic(path: &Path) -> bool {
    let Ok(destination) = std::fs::read_link(path) else {
        return false;
    };

    // If the symlink is of the form "../..", it's a parent symlink.
    let is_relative_parent =
        destination.components().all(|c| matches!(c, Component::CurDir | Component::ParentDir));

    is_relative_parent || path.starts_with(destination)
}
```

A `uses` link points to a sibling source folder such as
`../../../waits_logs_names_and_checksums_used_everywhere/...`,
so the destination has normal components and the guard accepts it.
The walker therefore follows sibling links repeatedly.
It yields each expanded path,
and `load_entry` in the same file keeps every
matching `.rs`,
`.toml`,
and `.md` entry and its contents in a `Vec`
(`crates/vfs-notify/src/lib.rs:319-360`).
Memory grows with the number of expanded paths before the extractor reaches
`LoadManifest` and long before any file is parsed or extracted.

## Verification

Version under test:
CodeQL CLI 2.27.7 from `codeql-bundle-v2.27.7`,
sha256 `3305b7323394d5a0e31b1804bdb6869ecb79417d14b8a7d1ae66e5fdc347ff60`,
and rust-analyzer commit `2ad81e72b7e978cb800dffe1bcce5c9f98032acf`.
Machines were Google Cloud spot VMs through
`mvm --backend gcloud run-commit` (n2-highmem-16,
128 GiB,
then n2-highmem-8,
64 GiB),
each destroyed by mvm at exit.
The config had `paths: package/git-policy/cli/**`,
`paths-ignore: "**/*_tests.rs"` and `"**/tests/**"`,
`threat-models: local`,
and `queries: - uses: security-extended`.

Clean pattern,
no uses links in the checkout:
moving the 2,984 tracked paths containing `/uses/` out of the checkout left
3,300 `.rs` inputs and 0 symlinks under `package/git-policy/cli`.
`codeql database create --language=rust --build-mode=none --codescanning-config=... --threads=4 --ram=60467`
exited 0 in 207.28 s.
It logged `LoadManifest` 1,
`Parse` 3,308,
`Extract` 3,308,
`LoadSource` 3,300,
and 29,825 extraction steps in all.
The extractor reached 2.78 GiB RSS at 151 s;
the create step peaked at 11.83 GiB total used in its finalize `java` process.
The log is `~/temp/agent/ci-codeql-git-policy-scratch/keep/measure-run.log`.

Failing pattern,
uses links present:
with the same config and unmodified checkout,
the 128 GiB machine printed
`number of inputs: 3300` and `FindManifests`,
then no extraction step.
Extractor RSS went from 9.2 GiB at 121 s to 116.0 GiB at 361 s;
total used reached 121.2 GiB before exit 143 at about 375 s.
The log is
`~/temp/agent/ci-codeql-git-policy-scratch/keep/measure-run-attempt2-oom128g.log`.

## Verified workarounds

Move the uses symlinks out of the ephemeral checkout before CodeQL init.
`.github/workflows/codeql.yml` does this in its `git-policy-cli` part with
Python `os.walk` and `os.rename`,
preserving each link under
`$RUNNER_TEMP/uses-links/<relative path>`.
No regular file is removed,
and the CodeQL input list stays 3,300 `.rs` files.
Tradeoff:
the checkout after this step no longer has the `uses/` layout links,
so any later step in the same job that expects them would fail;
the GitHub runner is ephemeral,
and the CodeQL input list never contained those
link paths.
The analysis step on the pruned checkout completed with 181 findings in 30 min
22 s on the 64 GiB machine.

## What does not work

- Swap on GitHub's 16 GiB runner cannot hold the unpruned checkout:
  more than 121 GiB was used at 361 s and still rising,
  while the runner has
  14 GB of disk.
- Fewer files at a time cannot help the unpruned crate:
  RSS grows inside the single `LoadManifest` call before any `Parse` or
  `Extract` step,
  and any remaining `.rs` input still discovers the manifest,
  so rust-analyzer walks the whole package root.
- Excluding `**/uses/**` through CodeQL `paths-ignore` cannot help:
  that filters the input list,
  and rust-analyzer's VFS walk reads the
  filesystem directly.
- A larger machine for the unpruned checkout would have to hold an exponential
  number of followed link chains;
  the crate's own manifest records about
  280 million chains for one folder alone.

## Upstream filing decision

Nothing is filed upstream.
This record is the durable artifact,
and the consumer-side step at our workflow
boundary solves the task.
`.out-of-scope/` was checked and holds no exclusion for rust-analyzer.
Constraint 1 holds because rust-analyzer's `WalkDir::follow_links(true)` and its
narrow cycle guard cause the growth;
constraint 2 holds because a cycle-aware walk or not following links is a
possible change;
constraint 3 is unverified (no rust-analyzer documentation or test was checked
for this symlink shape);
constraint 4 was not checked (no rust-analyzer tracker or contribution search
was run);
constraint 5 was not checked;
constraint 6 is not met because no minimal rust-analyzer patch was prototyped.
Under the default of not filing upstream,
no issue or comment draft is kept.
