# pnpm 12.23.0: `dedupeDirectDeps` leaves a package's own link out for a dependency the root also declares, and "Already up to date" is the right answer

This record is unapproved and non-final.
Measured on 2026-12-01 between 07:26:39-05:00 and 08:51:16-05:00,
against the pnpm this workstation has installed,
in throwaway workspaces under the run's own scratch folder,
and in a depth-1 clone of pnpm's source.
What is open is listed under "Not verified".

A package's own `node_modules` may hold no link for a dependency its manifest declares.
Under `dedupeDirectDeps: true`,
that is the setting at work,
while the workspace root declares the same dependency.
pnpm links it once,
in the root `node_modules`,
and an import from the package resolves through the root's link.
The setting's own page says so
([`pnpm/docs/settings/other.md:332-337`][setting-is-documented]):

```markdown
# pnpm/docs/settings/other.md
### dedupeDirectDeps

* Default: **false**
* Type: **Boolean**

When set to `true`, dependencies that are already symlinked to the root `node_modules` directory of the workspace will not be symlinked to subproject `node_modules` directories.
```

Two records beside this one cover the cases that are not this one.
[A deleted link that no install repairs](pnpm-missing-workspace-link-repeat-install-fast-path.md)
is the same symptom under other settings,
and is a defect.
[pnpm pack and deduplicated dependencies](pnpm-pack-dedupe-direct-deps.md)
is what the same setting costs a package being published.

## Symptom

A merge lands two files together:
the package's `package.json` gains `"<alias>": "workspace:*"`,
and `pnpm-lock.yaml`'s importer entry for that package gains the matching `specifier`,
and `version: link:<path>`.
In the record's first case that entry reads
(the recipe under "Harness" prints it):

```text
# pnpm-lock.yaml
  package/group/beta:
    dependencies:
      '@repro/alpha':
        specifier: workspace:*
        version: link:../alpha
```

The next install exits 0 and prints:

```text
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date
Done in 19ms using pnpm v12.23.0
```

and the package still holds nothing for the alias:

```text
--- the sibling holds: no entry, and no node_modules folder at all
```

That absence is what a person reads as a failed install,
and on 2026-12-01 one did:
issue 6801 was filed on that reading,
and closed as not planned,
with the setting's own sentence quoted in the closing comment.

### What the absence does not mean

It does not mean the install failed.
The install exits 0 and changed nothing,
which is what it reports;
a failed install exits nonzero and says why.

It does not mean the dependency is unresolvable.
An import from the package lands on the dependency through the root's link.
Measured in the same case,
the sibling's import lands at `package/group/alpha/index.js`.
Measured in this repository's own tree,
from `package/pi-shared/subagent-driver`,
which holds no link for `@monochromatic-dev/logger-core`,
`import.meta.resolve("@monochromatic-dev/logger-core")` answers
`file://<the worktree>/package/logger/core/dist/final/node/index.mjs`.

It does not mean the tree is incomplete,
as long as the root declares the same dependency.
Where the root does not,
the package gets its own link and the install says so
(the second case under "The three cases").

Nothing follows either way from `Already up to date`.
That line has two producers in pnpm,
and neither of them reports links
(section `The same line has a second producer`).
Measured:
an install that created a link printed `Already up to date`.
Its `dependencies:` block named `+ @repro/alpha <- package/group/alpha  package/group/beta`.
An install that removed a link printed the same line.
Its block named `- @repro/alpha  package/group/beta`.

## Root cause

Two decisions in pnpm meet,
and a third producer makes the output look the same in every shape.

### The linker leaves the entry out when the workspace root links the same target

A map of what the root links is built once per install,
and its own comment says what it is for
([`symlink_direct_dependencies.rs:257-274`][the-dedupe-map-is-built-only-for-non-root-importers]):

```rust
# pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs
    /// `dedupeDirectDeps` short-circuits when there is no root importer
    /// or only one importer total; there's nothing to dedupe against.
    fn root_dedupe_targets(&self, keys: &[&str]) -> Option<BTreeMap<String, PathBuf>> {
        let dedupe = self.context.config.dedupe_direct_deps
```

The root importer itself is left unfiltered
([`symlink_direct_dependencies.rs:314-317`][the-dedupe-map-is-not-used-for-the-root-importer]):

```rust
# pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs
        // Only non-root importers get deduped against root: the
        // root project is linked unfiltered, then each sibling's
        // list is trimmed against what root links.
        let dedupe_against = root_targets.filter(|_| importer_id != ".");
```

and every other importer's list is filtered against that map
([`symlink_direct_dependencies.rs:531-548`][the-trim-itself]):

```rust
# pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs
// Absolute target paths make lexical equality sufficient; deduped entries also lose their bins.
fn dedupe_resolved_entries<'a>(
    entries: Vec<ResolvedEntry<'a>>,
    dedupe_against: Option<&BTreeMap<String, PathBuf>>,
) -> Vec<ResolvedEntry<'a>> {
    if let Some(root_targets) = dedupe_against {
        entries
            .into_iter()
            .filter(|entry| {
                root_targets
                    .get(&entry.name_str)
                    .is_none_or(|root_target| root_target != &entry.target)
            })
            .collect()
    } else {
        entries
    }
}
```

The filter runs before any link is made for that importer
([`symlink_direct_dependencies.rs:577`][the-trim-is-applied-before-any-link]):

```rust
# pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs
    let entries = dedupe_resolved_entries(entries, dedupe_against);
```

The comparison is by the directory each entry resolves to,
not by the alias,
so a `workspace:` link to the same package the root links is dropped wherever both name it.
What remains is linked,
and each link made is reported
([`symlink_direct_dependencies.rs:515-528`][a-link-made-is-reported-a-link-trimmed-is-not]):

```rust
# pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs
        let outcome = symlink_package(target, &modules_dir.join(name_str))
            .map_err(|source| SymlinkDirectDependenciesError::SymlinkPackage {
                importer_id: importer_id.to_string(),
                name: name_str.clone(),
                source,
            })?;

        if outcome.reused {
            return Ok(());
        }
    }

    emit_root_added::<Reporter>(entry, graph, prefix.to_owned());
```

That report is the `+ <alias> <- <target>  <prefix>` line under pnpm's `dependencies:` heading,
and a trimmed entry never reaches it.
So the absence of that line for a dependency is pnpm reporting that it made no link there,
which is why the first case prints no line for the alias while the other two cases do.
An entry also takes the package's `bin` shims with it,
which the trim's comment names
([`symlink_direct_dependencies.rs:531`][the-trim-itself]);
that is not measured here.

### The repeat-install check counts the absence as healthy

An install may return before any linking,
and then it is this function that prints the line
([`fast_path.rs:67-105`][the-fast-path-verdict]):

```rust
# pnpm/crates/package-manager/src/install/run/fast_path.rs
pub(super) fn repeat_install_verdict(
    check: &UpToDateCheck<'_>,
    repeat_install: RepeatInstallCheck,
) -> Result<RepeatInstallVerdict, InstallError> {
```

`--force` disqualifies that path
(`!check.workspace.config.force` in the same function),
so a forced install runs the whole pipeline and reaches the linker above.

The check that looks at direct links is `direct_dependency_link_dangling`.
Its doc comment says a missing entry counts only for a `workspace:` or `link:` spec,
and only when the lockfile confirms it
([`direct_links.rs:32-44`][the-missing-entry-contract]):

```rust
# pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs
/// A missing entry counts only for a `workspace:` or `link:` spec of a
/// project in `held_project_dirs` (every project when `None`), only when the
/// linker symlinks direct dependencies ([`links_local_dependencies`]), and
/// only when [`local_link_missing`] confirms it against the lockfile.
/// A registry dependency may be absent because it is an excluded or skipped
/// optional one, and a healthy entry costs one `stat`, so it stays out of
/// that check.
```

The loop asks about each declared alias
([`direct_links.rs:60-71`][the-check-that-finds-a-missing-entry]):

```rust
# pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs
                .any(|(alias, spec)| {
                    let own_entry = entry_state(&modules_dirs[0].join(alias));
                    own_entry == EntryState::Dangling
                        || modules_dirs[1..]
                            .iter()
                            .any(|modules_dir| {
                                entry_state(&modules_dir.join(alias)) == EntryState::Dangling
                            })
                        || (own_entry == EntryState::Missing
```

and the answer for a `Missing` entry is `local_link_missing`,
whose own doc comment names the deduplicating setting
([`direct_links.rs:105-113`][the-dedupe-is-named-in-the-check]):

```rust
# pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs
/// The hoisted linker may place a sibling's dependency in the root modules
/// directory, and under `dedupeDirectDeps` a shared-lockfile install links
/// the root's entry in place of a sibling's to the same target, so a root
/// entry counts when it resolves to that target.
```

and the function does exactly that
([`direct_links.rs:114-135`][the-answer-that-absence-is-healthy]):

```rust
# pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs
    let is_root = lexical_normalize(root_dir) == lexical_normalize(check.workspace_root);
    let shares_root_modules_dir = !is_root
        && (check.layout.node_linker == NodeLinker::Hoisted
            || (check.config.dedupe_direct_deps && check.config.shared_workspace_lockfile));
    let root_entry = check.config.modules_dir.join(alias);
    if shares_root_modules_dir
        && declared_link_target(check, project_dirs_by_name, root_dir, (alias, spec))
            .is_some_and(|target| resolves_to(&root_entry, &target))
    {
        return false;
    }
```

`shares_root_modules_dir` is true exactly when the linker trims,
so the setting that left the entry out is the setting that answers the absence is healthy,
and the shortcut stands.
That loop is closed:
nothing an install writes changes the answer,
because the absence is what the setting produces.

The repeat-install check is a documented setting of its own,
`optimisticRepeatInstall`,
on by default
([`other.md:339-348`][repeat-install-setting-is-documented]):

```markdown
# pnpm/docs/settings/other.md
### optimisticRepeatInstall

* Default: **true**
* Type: **Boolean**

When enabled, a fast check will be performed before proceeding to installation. This way a repeat install or an install on a project with everything up-to-date becomes a lot faster.
```

### The same line has a second producer, and neither producer reports links

The `Unchanged` verdict returns before the pipeline,
and the function it calls is the fast path's own
([`execution.rs:72-78`][what-each-verdict-continues-to]):

```rust
# pnpm/crates/package-manager/src/install/run/execution.rs
        scope.project_scripts_current = match self.traced_repeat_install_verdict(&scope).await? {
            RepeatInstallVerdict::Unchanged => {
                return Ok(report_already_up_to_date::<Reporter>(self.workspace.prefix));
            }
            RepeatInstallVerdict::UnchangedFrozen => true,
            RepeatInstallVerdict::Changed => false,
        };
```

`UnchangedFrozen`,
the verdict a `--frozen-lockfile` install gets,
continues into the pipeline,
so a frozen install reaches the linker and makes no link,
and its line comes from somewhere else.
That somewhere is the reporter,
which prints `Already up to date` when the packages it counted as added,
and as removed,
are both zero
([`progress.rs:195-207`][the-reporters-own-already-up-to-date]):

```rust
# pnpm/crates/default-reporter/src/state/progress.rs
    pub(super) fn render_stats(&mut self) {
        let added = self.install.stats_added.take().unwrap_or(0);
        let removed = self.install.stats_removed.take().unwrap_or(0);
        if added == 0 && removed == 0 {
            let mut slot = std::mem::take(&mut self.install.stats_slot);
            self.display.frame.emit(
                &mut slot,
                "Already up to date".to_string(),
                BlockPlacement::Scrolling,
            );
            self.install.stats_slot = slot;
            return;
        }
```

The counts it compares are the wanted and current lockfile snapshots
([`pipeline.rs:130-135`][what-the-stats-count]):

```rust
# pnpm/crates/deps-restorer/src/create_virtual_store/pipeline.rs
    /// `pnpm:stats added` fires one event per project once the downloads have settled.
    /// The value is the *delta* between current and wanted lockfile, computed as the post-skip-filter snapshot count less the optional snapshots whose fetch failed, so a warm reinstall against an unchanged lockfile reports `added: 0` and a skipped optional package is not counted.
```

The wrapping above is this record's;
every word is the comment's.

A workspace whose dependencies are all workspace packages has such a delta of zero,
so the reporter's line reports no link work either way.
It prints only once one count has arrived
([`summary.rs:75-80`][one-stats-count-is-enough-for-the-line]):

```rust
# pnpm/crates/default-reporter/src/state/summary.rs
    pub(super) fn on_summary(&mut self, log: &SummaryLog) {
        if log.prefix == self.rendering.cwd
            && (self.install.stats_added.is_some() || self.install.stats_removed.is_some())
        {
            self.render_stats();
        }
```

and in a throwaway workspace a frozen install that changes nothing emits no count at all,
so a `--frozen-lockfile` install prints no such line there.
Measured:
in the two cases whose package holds its own link,
the frozen shape printed `Lockfile is up to date, resolution step is skipped` and `Done in`,
and no `Already up to date`.
In the deduplicated case it printed that line instead,
which is one measurement this record does not explain:
see "Not verified".

The tell apart from all of that is the other line.
An install that prints `Lockfile is up to date, resolution step is skipped` ran the pipeline,
and one that prints only `Already up to date` short-circuited.
That line is materialization's own
([`scope.rs:232-236`][the-line-only-materialization-prints]):

```rust
# pnpm/crates/package-manager/src/install/materialize/scope.rs
    let message = if importing_only {
        "Importing packages to virtual store"
    } else {
        "Lockfile is up to date, resolution step is skipped"
    };
```

### The setting is part of what a later install compares

`dedupeDirectDeps` is recorded in the install state,
and a recorded value that differs from the live one makes the next install run in full
([`settings.rs:157-161`][the-setting-is-part-of-the-recorded-install-state]):

```rust
# pnpm/crates/package-manager/src/install_state/settings.rs
        return_drift_if!(
            self,
            "dedupeDirectDeps",
            recorded.dedupe_direct_deps != live.dedupe_direct_deps
        );
```

Upstream tests the layouts both values produce,
and their module comment states the intent
([`dedupe_direct_deps.rs:1-13`][upstreams-tests-say-the-dep-must-not-appear]):

```rust
# pnpm/crates/cli/tests/suite/dedupe_direct_deps.rs
//! When the workspace root provides the same `(alias → resolution)` a non-root project depends on, the dep must not appear under that project's `node_modules/`, and a project whose direct deps are entirely deduped must not have a `node_modules/` created at all.
```

The wrapping above is this record's;
every word is the comment's.

The first of those tests asserts the layout this record describes
([`dedupe_direct_deps.rs:36-110`][the-first-test-of-that-shape]).
Its frozen-lockfile test asserts that a frozen install reaches the same layout
([`dedupe_direct_deps.rs:172-176`][a-frozen-install-dedupes-too]).
A later one records a release pnpm shipped that the setting broke
([`dedupe_direct_deps.rs:258-272`][the-release-failure-the-setting-caused]):

```rust
# pnpm/crates/cli/tests/suite/dedupe_direct_deps.rs
/// The release installs through the frozen-lockfile path and then runs `pnpm publish` on `@pnpm/exe`, which rewrites the `workspace:*` devDependency on `@pnpm/jest-config` by reading `exe/node_modules/@pnpm/jest-config/package.json`.
/// The root also depends on `@pnpm/jest-config`; when pacquet defaulted `dedupeDirectDeps` to `true` it dropped the per-importer symlink, so publish failed with `ERR_PNPM_CANNOT_RESOLVE_WORKSPACE_PROTOCOL`.
```

The wrapping above is this record's;
every word is the comment's.

### Three readings this record replaces

The install did not honour the lockfile,
so the install failed.
It honoured the lockfile's target and declined to repeat a link the root already holds,
which is the setting's documented effect.

A package whose new dependency the root does not also declare would fail to resolve it.
That sentence,
from the issue,
is withdrawn,
and the second case under "The three cases" shows why:
where the root does not declare the dependency,
the same install makes the package's link,
and prints `+ @repro/gamma <- package/group/gamma  package/group/beta`.

Every `Already up to date` line in this state is the fast path's verdict,
so nothing ran and nothing was linked.
A withdrawn round of 2026-12-01 read it that way,
and its draft of this record says the reporter prints the line in both arms regardless.
Only some of the shapes measured here print it from the fast path.
The forced,
frozen and from-nothing installs run the pipeline.
Where a count reaches the reporter,
they print the line from there.
The deduplicated case's frozen install printed it,
and the other two cases' frozen installs printed nothing of the kind.

## Verification

### Version under test

pnpm 12.23.0,
the release tag `v12.23.0` of `pnpm/pnpm`,
whose commit is `2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e`
(commit date 2026-11-22T13:02:17+01:00,
read from a depth-1 clone of that tag).

The binary under test is the one this workstation has installed:
`/home/user/.local/share/monochromatic-dev/toolchain/bin/pnpm`.
It is an ELF 64-bit executable,
so the running code is the Rust implementation under `pnpm/crates/`,
not the TypeScript tree.
`pnpm --version` prints `12.23.0`.
The file's `sha256sum` is:
`7bcda7cb0dceafa61d36b9921055f3d7443a6414d8454aaefd343e0d09d39d55`.
Every source citation in section `Version under test` is that tag's tree,
at the line its link names,
and each link was opened and checked against that text.

### Harness

A throwaway workspace of four projects,
written by a script kept under the run's scratch folder,
with a `HOME` of its own per case,
no registry traffic
(every dependency is a workspace package),
and no state of this project.
Its shape:

- the workspace root `ws-root` declares `@repro/alpha` as `workspace:*`;
- `package/group/alpha` is `@repro/alpha`,
  and `package/group/gamma` is `@repro/gamma`;
- `package/group/beta` is `@repro/beta`,
  and it is the sibling that gains a dependency;
- `pnpm-workspace.yaml` sets `nodeLinker: isolated`,
  `hoist: false`,
  and the case's `dedupeDirectDeps`.

Per case it installs the workspace before the merge,
writes the two files a merge lands by installing a second copy that already declares the dependency,
copies that copy's `pnpm-lock.yaml` and the sibling's `package.json` over the first workspace,
and then runs each install shape and reads what stands.
Set `REPORTER=ndjson` to have the same script print pnpm's log events.
The default reporter's frames are then absent.

The script is 130 lines of `sh`,
and this is what it does to each case,
quoted from its own body:

```sh
# the state before the merge, and the install that writes the merged lockfile
write_workspace "$workspace" "$setting" "$shared" does-not-declare
install "$workspace" 'before the merge, the seed install'
write_workspace "$generator" "$setting" "$shared" declares
install "$generator" 'the install that writes the merged lockfile'
cp "$generator/pnpm-lock.yaml" "$workspace/pnpm-lock.yaml"
cp "$generator/package/group/beta/package.json" "$workspace/package/group/beta/package.json"

install "$workspace" 'the merge landed, a plain install'
printf -- '--- the sibling holds: %s\n' "$(stands "$workspace" "$shared")"
printf -- '--- an import from the sibling lands at: %s\n' "$(resolves "$workspace" "$shared")"
install "$workspace" 'a second plain install'
install "$workspace" 'a forced install' --force
install "$workspace" 'a frozen install' --frozen-lockfile

# Every node_modules moved aside, so the next install builds from nothing.
mv "$workspace/node_modules" "$workspace/node_modules.moved-aside"
```

Its `install` helper runs `pnpm install --offline` in the workspace,
and prints `exit <code>` when the status is not 0.
Its `stands` helper answers with the link's target,
or with which kind of absence is there.
Its `resolves` helper runs `import.meta.resolve` from the sibling's folder.

A second harness ran the same three cases and wrote each install's exit code,
both streams,
the link's target,
whether the sibling's `node_modules` is there,
and the import's resolution to JSON,
so a run can be read without the terminal's formatting.

### The three cases

Case 1,
`dedupeDirectDeps: true` and the root declares the dependency,
printed 2026-12-01T08:51:16-05:00:

```text
=== the merge landed, a plain install: pnpm install
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date
Done in 19ms using pnpm v12.23.0
--- the sibling holds: no entry, and no node_modules folder at all
--- an import from the sibling lands at: package/group/alpha/index.js

=== a second plain install: pnpm install
Scope: all 4 workspace projects
Already up to date
Done in 4ms using pnpm v12.23.0
--- the sibling holds: no entry, and no node_modules folder at all

=== a forced install: pnpm install --force
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date
Done in 12ms using pnpm v12.23.0
--- the sibling holds: no entry, and no node_modules folder at all

=== a frozen install: pnpm install --frozen-lockfile
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date
Done in 15ms using pnpm v12.23.0
--- the sibling holds: no entry, and no node_modules folder at all

=== every node_modules moved aside, a plain install: pnpm install
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date
Done in 12ms using pnpm v12.23.0
--- the sibling holds: no entry, and no node_modules folder at all
--- an import from the sibling lands at: package/group/alpha/index.js
```

Every one of those five shapes exits 0,
and the sibling holds no entry after any of them.
The tree the last shape builds is complete:
the import resolves,
through the root's link.
An install that built the tree from nothing still made no link for the alias,
so the absence is the setting working as documented,
not a lost update.

Case 2,
`dedupeDirectDeps: true` and the root does not declare the dependency
(the same run,
the section headed `a-dependency-the-root-does-not-declare`):

```text
=== the merge landed, a plain install: pnpm install
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date

dependencies:
+ @repro/gamma <- package/group/gamma  package/group/beta

Done in 84ms using pnpm v12.23.0
--- the sibling holds: a link to ../../../gamma
--- an import from the sibling lands at: package/group/gamma/index.js
```

The forced,
frozen and from-nothing shapes all keep that link.
So the absence is specific to the case the root explains,
and the install does make a `workspace:` link it has no reason to trim.

Case 3,
`dedupeDirectDeps: false` and the root declares the dependency
(the same run,
the section headed `the-setting-off`):

```text
=== the merge landed, a plain install: pnpm install
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date

dependencies:
+ @repro/alpha <- package/group/alpha  package/group/beta

Done in 11ms using pnpm v12.23.0
--- the sibling holds: a link to ../../../alpha
--- an import from the sibling lands at: package/group/alpha/index.js
```

The `+` line is here,
and absent in case 1,
for the same merge,
the same pnpm and the same folders,
so it is the setting that decides.

### A link a person makes by hand

Made in case 1's workspace after the last shape above,
where the setting has no room for the entry:

```text
--- the sibling holds, after a link made by hand: a link to ../../alpha

=== a plain install after the hand-made link: pnpm install
Scope: all 4 workspace projects
Lockfile is up to date, resolution step is skipped
Already up to date

dependencies:
- @repro/alpha  package/group/beta

Done in 53ms using pnpm v12.23.0
--- the sibling holds: no entry, and the folder is there
```

The install ran the pipeline:
its `Lockfile is up to date, resolution step is skipped` line is one only materialization prints.
It removed the link,
reporting the removal with its own `-` line.
A second probe of the same thing,
in a workspace of its own,
made the link by hand,
ran a plain install,
and found the entry gone,
then ran `pnpm install --force`,
and found it still gone.
So a link put there by hand survives only until the next install that runs the pipeline,
and the empty `node_modules` folder it needed stays.

### What this tree holds

Counted 2026-12-01T07:49:26-05:00 at commit `245e8d789e`,
by `the-count-one-liner.sh`,
which reads `pnpm-lock.yaml` (618,680 bytes),
and asks `stat` about each entry it names;
its command line is:

```sh
node --input-type=module --eval '
import { readFileSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { parse } from "yaml";

const groups = ["dependencies", "devDependencies", "optionalDependencies"];
const linksOf = (snapshot) =>
  groups.flatMap((group) =>
    Object.entries(snapshot?.[group] ?? {})
      .filter(([, spec]) => typeof spec?.version === "string" && spec.version.startsWith("link:"))
      .map(([alias, spec]) => [alias, spec.version.slice("link:".length)])
  );
const stands = (path) => {
  try {
    statSync(path);
    return true;
  } catch {
    return false;
  }
};

const lock = parse(readFileSync("pnpm-lock.yaml", "utf8"));
const rootTargets = new Map(linksOf(lock.importers["."]).map(([alias, target]) => [alias, resolve(target)]));
let entries = 0;
let present = 0;
let absent = 0;
let explainedByTheRoot = 0;
for (const [importer, snapshot] of Object.entries(lock.importers)) {
  for (const [alias, target] of linksOf(snapshot)) {
    entries += 1;
    if (stands(join(importer, "node_modules", alias))) {
      present += 1;
      continue;
    }
    absent += 1;
    if (rootTargets.get(alias) === resolve(join(importer), target)) explainedByTheRoot += 1;
  }
}
console.log({ importers: Object.keys(lock.importers).length, entries, present, absent, explainedByTheRoot });
'
```

Run from the checkout root,
that prints this line:

```text
{ importers: 249, entries: 1707, present: 1348, absent: 359, explainedByTheRoot: 359 }
```

So:

- 249 importers,
  the root among them;
- 1707 `link:` entries the lockfile names,
  1681 of them outside the root;
- 1348 entries stand,
  and 359 do not;
- every one of the 359 absent entries is for an alias the root also links,
  and to the same directory,
  so the setting explains all of them and none is left over;
- `package/pi-shared/subagent-driver` holds five links of its own,
  all for packages the root does not declare,
  and none for `@monochromatic-dev/logger-core`;
  an import from that folder resolves through the root's link,
  to `package/logger/core/dist/final/node/index.mjs`.

The setting and its reason stand beside it in the repository's own `pnpm-workspace.yaml:217-223`,
committed 2026-12-01T07:14:47-05:00 as `05d74c24b9`.

### Not verified

- Any install over this repository's own tree.
  No round installs in a worktree,
  so the counts in section `Not verified` read the lockfile and the disk and nothing else;
  the shapes were measured in throwaway workspaces only.
- The `bin` shims a trimmed entry loses.
  The trim's comment says they go with it;
  the fixtures here declare no bins.
- A filtered install (`--filter`),
  a `--lockfile-only` install,
  and the hoisted linker.
  The setting's own tests cover the hoisted case
  (`removes_a_project_link_the_root_starts_providing`,
  `dedupe_under_shamefully_hoist`);
  none of them was run here.
- What any pnpm release other than 12.23.0 does.
- Whether `pnpm pack` still fails on this setting and this release.
  [The pack record](pnpm-pack-dedupe-direct-deps.md) reached that failure on earlier releases,
  and its own later section says pnpm 12 dropped the command-line override that first fixed it.
- Why a frozen install in the deduplicated case printed the reporter's line,
  while the same shape in the other two printed none.
  Both were measured;
  the difference is not explained here.

## Verified workarounds

### Leave the folder as it is

This is what the project does,
and it costs nothing at build or run time:
the root's link answers every import,
as the resolution probe in section `Leave the folder as it is` shows.

Its tradeoff is the one this record exists for.
A person reading the folder sees a dependency missing from the package that declares it,
and no line of output says otherwise.
The reason beside the setting in `pnpm-workspace.yaml:217-222` is the sentence to read.

The check that tells this apart from a real problem,
in order:

1. Read the setting:
   `rg --line-number 'dedupeDirectDeps' pnpm-workspace.yaml`.
1. Read the alias in the package's own `package.json`,
   and in the root's.
   When both name it,
   and the root's entry resolves to the package the package's entry names,
   the absence is the setting's.
1. Ask what the build asks,
   from the package folder:

   ```sh
   node --input-type=module --eval 'console.log(import.meta.resolve("@monochromatic-dev/logger-core"))'
   ```

   A path under the repository is the root's link answering.
   `ERR_MODULE_NOT_FOUND` is a real problem,
   and its cause is then something else.
1. Read pnpm's account of what it did.
   `Already up to date`,
   with no `Lockfile is up to date, resolution step is skipped` above it,
   means the install short-circuited and looked at nothing.
   With that line in section `Leave the folder as it is` it,
   the install ran and made no link.
   Neither says anything about a link,
   so the `dependencies:` block is where a link that was made or removed is named.

### Turn `dedupeDirectDeps` off for one command

For a command that needs the package's own link,
the repository's own packing task already does this:
`package/git-policy/cli/mise.toml`'s `pack:npm` runs a forced install of the package.
That install sets the setting off,
before `pnpm pack`
([the pack record](pnpm-pack-dedupe-direct-deps.md),
"Verified workaround").
The override is command-local,
and leaves the workspace's setting alone.

Its tradeoffs are that record's to state.
The pack task relinks the filtered dependency graph before every tarball,
`--force` is needed so existing links are replaced,
and on pnpm 12 the `--config.` spelling of the override is dropped by the CLI's allow-list,
so the environment variable is what reaches the config.

### Turn `dedupeDirectDeps` off for the workspace

That is a choice this project has not made,
and section `Turning dedupeDirectDeps off, a choice this project has not made` is what it would cost.

## Turning `dedupeDirectDeps` off, a choice this project has not made

The setting is `true` in `pnpm-workspace.yaml:223`,
and lines 217-222 beside it record what it leaves out.
**This record does not change it,
and no round has been asked to.**
What follows is what the two arms measure,
so a decision could be made from evidence rather than from a folder that looks wrong.

Measured here,
in the fixtures:

- With the setting off,
  the package holds its own link,
  and its own `node_modules` folder,
  for the same merge.
  The install names the link it made:
  `+ @repro/alpha <- package/group/alpha  package/group/beta`.
- In this tree that would be 359 of the 1707 `link:` entries the lockfile names,
  across 249 importers (the census in section `Turning dedupeDirectDeps off, a choice this project has not made`):
  one link each,
  and one folder for each package whose every entry was trimmed.

Not measured here,
and why:

- The one-time relink,
  and each arm's install timing.
  Both need an install over this repository's tree,
  which no round may do in a worktree,
  and a four-project fixture cannot show them.
  Its installs run in 3 to 19 ms,
  which shows no separation by arm.
  Their run-to-run spread was not measured either,
  so no arm may be compared with another from them.
- The withdrawn round of 2026-12-01 measured a generated workspace of 249 projects in both arms,
  and is the only measurement of that shape this project has.
  It counted 1778 `link:` entries in the setting-off arm,
  against 1484 standing and 294 absent in the setting-on arm,
  every absent one a name the root also declares.
  A repeat install printed `Already up to date` in 15 to 21 ms in both arms.
  A one-time full install had a median pairwise ratio of 1.09 over six interleaved rounds,
  the arms' ranges overlapping.
  Those numbers are **the withdrawn round's**,
  not this round's:
  its reading of the setting as a defect was withdrawn,
  and its measurement was not re-run here.

One cost of the setting being on is recorded elsewhere,
and is not this symptom.
A package whose `workspace:` dependency was trimmed cannot be packed.
Its `pack` rewrite of `workspace:*` reads `node_modules/<alias>/package.json` inside that package,
and the trim is what leaves that path out.
Upstream's own test records a release it shipped that failed exactly that way
([`dedupe_direct_deps.rs:258-272`][the-release-failure-the-setting-caused]),
and [this repository's pack record](pnpm-pack-dedupe-direct-deps.md) reached the same failure,
and works around it for the packing job.
An owner weighing the setting has that on one side,
and the visible absences on the other.

## What does not work

- `pnpm install --force`.
  It disqualifies the fast path and runs the pipeline,
  and the trimmed entry is still trimmed.
  Case 1's forced install exits 0,
  prints `Lockfile is up to date, resolution step is skipped` and then `Already up to date`,
  and the package holds no entry.
- `pnpm install --frozen-lockfile`.
  The same,
  from a different verdict:
  it continues into the pipeline,
  reaches the linker,
  and makes no link.
  In the two cases whose package holds its own link it prints no line about packages at all.
- Every `node_modules` deleted,
  and the tree installed from nothing.
  Measured in case 1:
  the tree is rebuilt,
  the import resolves,
  the entry is still absent.
- A second plain install,
  or a hundredth.
  The recorded state matches,
  so the fast path answers before any linking,
  and its answer is the same.
- `pnpm install --lockfile-only` first.
  The lockfile was never wrong:
  its importer entry names the link in every shape above.
  Not run here;
  the copied lockfile's entry is the evidence.
- Making the link by hand.
  Measured in section `What does not work`:
  the next install that runs the pipeline removes it,
  and reports the removal.
- A check that counts absent importer links and fails an install.
  It would fail this tree today:
  359 entries are absent,
  and the setting explains every one,
  so it would fire on a healthy tree and say nothing about a broken one.
- Reading `Already up to date` as evidence about links.
  Measured twice:
  the same line is printed by an install that created a link (case 3),
  and by one that removed a link (the hand-made one).

## Upstream filing decision

### Duplicate search and work in progress

Searched 2026-12-01 with `gh search issues --repo pnpm/pnpm 'dedupeDirectDeps' --limit 20`:

- [pnpm/pnpm#9566](https://github.com/pnpm/pnpm/issues/9566) (closed):
  `ERR_PNPM_CANNOT_RESOLVE_WORKSPACE_PROTOCOL` when `dedupeDirectDeps=true` when publishing.
  The publishing cost "Turning `dedupeDirectDeps` off" names.
- [pnpm/pnpm#13775](https://github.com/pnpm/pnpm/issues/13775) (closed):
  a project's symlink that becomes redundant is not removed on a later install.
  The removal side of the same setting.
- [pnpm/pnpm#17485](https://github.com/pnpm/pnpm/issues/17485) (closed):
  `pnpm install` reports `Already up to date` and leaves a declared `workspace:` link missing.
  The record beside this one,
  and a defect in a different place:
  that link was deleted or never made under settings where the linker makes it.
- [pnpm/pnpm#6843](https://github.com/pnpm/pnpm/issues/6843) (closed):
  a `node_modules/.bin` file in a subproject under the setting.

None of them asks for a deduplicated link to be created,
and none is this report.
The query `gh search issues --repo pnpm/pnpm 'dedupe direct deps subproject symlink missing' --limit 20`
returned nothing.

Work in progress was not searched this round:
no pull request list,
no branch list,
and no maintainer-churn read was run,
because nothing is being filed.

### The out-of-scope list

Read 2026-12-01;
its entries are `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
and `typescript-project-references.md`.
None names pnpm's linker,
so no exemption applies.

### The six constraints

1. Is it really upstream's fault?
   No.
   The behaviour is the documented effect of a setting
   ([`other.md:332-337`][setting-is-documented]),
   pnpm's own tests assert the layout it produces
   ([`dedupe_direct_deps.rs:36-110`][the-first-test-of-that-shape]),
   and the install's report of what it did is accurate.
   Only the wording is contestable,
   and only because a person can read `Already up to date` as a claim about the tree.
1. Can upstream fix it?
   It could change the default or the wording,
   and needs neither:
   the setting is off by default upstream,
   this project turns it on,
   and nothing is broken to repair.
1. Are they supporting this use case?
   Yes,
   as the designed one,
   which is what fails this constraint for a filing.
1. Would the repo welcome our contribution?
   Not read this round.
   [The fast-path record](pnpm-missing-workspace-link-repeat-install-fast-path.md) read pnpm's
   `CONTRIBUTING.md` on 2026-10-29,
   and found a section on AI-assisted contributions that welcomes them with a disclosure footer,
   and no ban.
1. Will they likely fix it?
   No signal either way,
   and nothing to fix:
   the tracker's dedupe issues are about removal and about packing,
   not about a link the setting deliberately does not make.
1. Have we prototyped a minimal fix compatible with their architecture?
   No,
   and none is wanted:
   a prototype would be a change to a setting whose current effect upstream tests on purpose.

### What is filed

**Nothing is filed,
and nothing was posted anywhere.**
The walk stops at constraints 1,
2,
3 and 6:
this is documented behaviour that upstream tests,
not a defect,
so there is no missing link to report and no fix to prototype.
Filing would also put a person's account in front of strangers,
for a report a maintainer would close by quoting the setting's own page,
which is what happened to issue 6801.

Should the owner ever want the wording of `Already up to date` raised,
that is a different report with its own duplicate search,
and it belongs to whoever owns the account.

[setting-is-documented]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/docs/settings/other.md#L332-L337
[repeat-install-setting-is-documented]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/docs/settings/other.md#L339-L348
[the-dedupe-map-is-built-only-for-non-root-importers]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs#L257-L274
[the-dedupe-map-is-not-used-for-the-root-importer]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs#L314-L317
[the-trim-itself]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs#L531-L548
[the-trim-is-applied-before-any-link]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs#L577
[a-link-made-is-reported-a-link-trimmed-is-not]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-restorer/src/symlink_direct_dependencies.rs#L515-L528
[the-missing-entry-contract]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs#L32-L44
[the-check-that-finds-a-missing-entry]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs#L60-L71
[the-dedupe-is-named-in-the-check]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs#L105-L113
[the-answer-that-absence-is-healthy]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/optimistic_repeat_install/modules_dirs/direct_links.rs#L114-L135
[the-fast-path-verdict]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/install/run/fast_path.rs#L67-L105
[what-each-verdict-continues-to]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/install/run/execution.rs#L72-L78
[the-reporters-own-already-up-to-date]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/default-reporter/src/state/progress.rs#L195-L207
[one-stats-count-is-enough-for-the-line]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/default-reporter/src/state/summary.rs#L75-L80
[the-line-only-materialization-prints]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/install/materialize/scope.rs#L232-L236
[what-the-stats-count]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/deps-restorer/src/create_virtual_store/pipeline.rs#L130-L135
[the-setting-is-part-of-the-recorded-install-state]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/package-manager/src/install_state/settings.rs#L157-L161
[upstreams-tests-say-the-dep-must-not-appear]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/cli/tests/suite/dedupe_direct_deps.rs#L1-L13
[the-first-test-of-that-shape]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/cli/tests/suite/dedupe_direct_deps.rs#L36-L110
[a-frozen-install-dedupes-too]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/cli/tests/suite/dedupe_direct_deps.rs#L172-L176
[the-release-failure-the-setting-caused]: https://github.com/pnpm/pnpm/blob/2939f3827a5cfc0de8d1c4b678c7fae58a04cb9e/pnpm/crates/cli/tests/suite/dedupe_direct_deps.rs#L258-L272
