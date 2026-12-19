# pnpm 12.29.0: the global virtual store hash folder differs between checkouts of one lockfile

## Symptom

With `virtualStoreType: global` and workspace `link:` overrides,
two checkouts of the same commit and lockfile resolve the same package to different
`<store>/links/<name>/<version>/<hash>/node_modules/<name>` directories.

Observed on 2026-12-19 for `@earendil-works/pi-coding-agent@1.10.0`:

- `/home/user/Monochromatic` resolved it under hash `4a9ea67a...`.
- The main checkout's committed `sandbox-deps.json` held `c3d73f5c...`,
  written by an agent worktree in commit `2f92e0e4426`;
  the commit before held `7b6a2b00...`.
- The scratch worktree resolved it under `f881513b...`.

The same package files had identical SHA-256 hashes in every slot.
Only the slot's sibling `node_modules/proper-lockfile` symlink differed:
it pointed into the checkout that installed that slot.
Ancestors such as `@deepseek-ai/dsh-settings` changed hash too,
because the recursive graph hash carries its changed descendants.

`node package/monorepo-task/pants-build/src/generate.ts --check` therefore read
`sandbox-deps.json` as differing in every checkout,
and each merge into `main` rewrote it to the merging worktree's hashes.

## Root cause

pnpm 12.29.0 computes the third path segment,
the graph hash,
from one lockfile snapshot's recursive dependency graph.
The installed binary names these source files:
`pnpm/crates/graph-hasher/src/global_virtual_store_path.rs`,
`pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs`,
and `pnpm/crates/deps-path/src/create_peer_dep_graph_hash.rs`.
Read at upstream commit `cff245c75d3edaa1f49a7bf036d6289e9848f7c9`
(tag `v12.29.0`):

[`pnpm/crates/graph-hasher/src/global_virtual_store_path.rs:50-56`][gvs-hash]:

```rust
/// The output is the `hash` segment that
/// [`format_global_virtual_store_path`] places after `<name>/<version>/`.
/// Two snapshots that resolve to the same package contents (identical
/// `fullPkgId`s and identical recursive children) hash to the same
/// value and therefore share one directory under
/// `<store>/links/<name>/<version>/`, which is how pnpm and pacquet
/// avoid re-extracting the same tarball once per peer-context.
```

[`pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs:44-47`][graph-link-doc]:

```rust
/// Resolved `link:` targets become leaf nodes whose identity is the
/// absolute target path. Modeling them as children makes the target
/// participate in every ancestor's recursive hash while keeping slots
/// shared between projects that resolve the link to the same directory.
```

[`pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs:125-141`][graph-child]:

```rust
pub(super) fn child_graph_key(
    alias: &pnpm_lockfile::PkgName,
    dep_ref: &pnpm_lockfile::SnapshotDepRef,
    lockfile_dir: Option<&Path>,
) -> Option<String> {
    if let Some(snapshot_key) = dep_ref.resolve(alias) {
        return Some(snapshot_key.to_string());
    }
    // A link into the package itself is covered by the package's own
    // integrity, and a path under the project would tie the hash to it.
    if dep_ref.package_root_link_target().is_some() {
        return None;
    }
    let link_target = dep_ref.as_link_target()?;
    let resolved = pnpm_fs::lexical_normalize(&lockfile_dir?.join(link_target));
    Some(format!("link:{}", resolved.to_string_lossy()))
}
```

`lockfile_dir` is the checkout root.
The workspace `link:` overrides (`proper-lockfile`,
`readable-stream`,
`katex`,
`node-domexception`,
`@ungap/structured-clone`) resolve under
that checkout's `package/pnpm-override`,
so each checkout's graph contains
a different `link:` node identity.
`GvsHasher::suffix` hashes that graph at
[`graph_hash.rs:372-388`][graph-suffix] and formats
`<name>/<version>/<hash>` with
[`global_virtual_store_path.rs:236-239`][gvs-format].

This is pnpm's modeled identity for an external link,
not a random or timestamped value.
The store therefore has many hash folders for one package version,
one for every distinct resolved link path.

## Verification

Version under test:
pnpm `12.29.0`,
tag `v12.29.0` at
`cff245c75d3edaa1f49a7bf036d6289e9848f7c9`.

On 2026-12-19 at 00:55 (-05:00),
four slots for
`@earendil-works/pi-coding-agent@1.10.0` were inspected under
`~/.local/share/pnpm/store/v11/links/@earendil-works/pi-coding-agent/1.10.0/`:
`4a9ea67a...`,
`c3d73f5c...`,
`7b6a2b00...` and `f881513b...`.
Each had the same `package.json` and `dist/index.js` hashes,
and each had a `node_modules/proper-lockfile` symlink to a different checkout's
`package/pnpm-override/shim-proper-lockfile`.
The test fixtures in
`package/monorepo-task/pants-build/src/generator.unit.test.ts`
write two checkouts whose links point at two synthetic hash folders;
the new test fails on the old generator and now produces identical
`sandbox-deps.json` files.

## Verified workarounds

The repository's generator now records only lockfile-decided data in
`sandbox-deps.json`:
for each importer direct dependency,
a `workspace` entry stores its target path and a `store` entry stores its
lockfile version,
never the hash folder or a package bin map.
`sandbox-setup.ts` resolves the installed slot when a sandbox task starts,
under `PNPM_STORE_DIR` or `~/.local/share/pnpm/store/v11/links`,
by package name and base version,
skips candidate slots whose external
workspace links dangle,
and reads the package bin map from the resolved slot.

Tradeoff:
the manifest no longer names a specific slot.
Slot lookup scans the package version folder once per task and shares one
chosen slot across the task's importer packages.
The slot chosen for a workspace-linked graph is one whose external links
resolve;
its package payload and regular dependency links are equivalent
for the lockfile's one resolved graph per package version.

## What does not work

- Recording the resolved store path in `sandbox-deps.json` records a
  checkout-dependent hash and makes every checkout differ.
- Looking up only the package version without checking workspace links
  can select an old slot whose `proper-lockfile` symlink points at a removed worktree.
- Making the writer depend on installed `node_modules` fails in the Git wrapper's
  merge scratch folder,
  which has no installed packages and reports
  `cannot find installed @fastly/cli@17.2.0`.

## Upstream filing decision

No upstream filing.
The source documents the behavior as intentional:
an external `link:` is identified by its resolved path so slots are shared
only between projects that resolve the link to the same directory
(`graph_hash.rs:44-47`),
and `global_virtual_store_path.rs:9-10`
states that an external `link:` carries its resolved path through every ancestor.
The fix belongs at this repository's manifest boundary,
not in the pnpm hash.

[gvs-hash]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/graph-hasher/src/global_virtual_store_path.rs#L50-L56
[graph-link-doc]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs#L44-L47
[graph-child]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs#L125-L141
[graph-suffix]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/deps-restorer/src/virtual_store_layout/graph_hash.rs#L372-L388
[gvs-format]: https://github.com/pnpm/pnpm/blob/cff245c75d3edaa1f49a7bf036d6289e9848f7c9/pnpm/crates/graph-hasher/src/global_virtual_store_path.rs#L236-L239
