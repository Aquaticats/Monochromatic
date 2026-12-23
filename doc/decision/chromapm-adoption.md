# Tool management with chromapm

## Current decision, 2026-12-14

Use `chromapm` for both project and account tools.
The owner selected this name,
requested pnpm-style commands and extended the upgrade to every worktree.
The active files are `chromapm.plan.jsonc`,
`chromapm.lock.json` and `chromapm.env.json`.
Use `chromapm add` for a new request,
`chromapm update <id>` for a selected refresh
and `chromapm install --frozen-lockfile` to apply the recorded versions.
The project and account use their own plan and lock.
Invoke the account operation with `--global`.

The executable uses the tools declared by the plan directly.
It has no package-manager passthrough or command alias for the retired program.
The package,
prebuilt artifacts and release tags use the name `monochromatic-chromapm`.
See the [installation guide](../../README.md#clone-and-bootstrap) and
[command reference](../../package/chromapm/cli/README.md).

## The folders in `.cache` carry its name

Recorded 2026-12-17T10:35:13-05:00.
The owner wrote:
"We should eliminate .cache/toolchain-* .
Because it should be called chromapm."

So `.cache/toolchain-bin`,
`.cache/toolchain-launchers` and the files of the daily update that begin with `toolchain-` go,
and their content stands under `.cache/chromapm-bin`,
`.cache/chromapm-launchers` and `.cache/chromapm-daily-update-*`,
the form the neighbours have (`.cache/cargo-shadow-bin`,
`.cache/pnpm-shadow-bin`).

It goes in two steps,
because running agents,
services and two AppArmor profiles reach their tools through the old folder:

1.  A release of chromapm writes the new folders and leaves the old names as links to them,
    and everything in the repository names the new ones.
2.  Once nothing that runs uses the old names,
    the next release removes the links and no longer knows them.

Step one landed on `main` on 2026-12-17;
step two is committed on branch `fix/chromapm-toolchain-folders-keep-their-own-names-issue-7025` on 2026-12-19,
removing the links and the code that knew the old names,
and the old names no longer stand there once it lands.
Once its release is installed,
`.cache/toolchain-launchers` is a link,
and AppArmor judges the path the link resolves to,
which the local rules of `git` and `gh` did not allow.
Asked whether the coordinating session may change them as root,
the owner answered "Add the lines (Recommended)",
whose text was:
keep a copy of today's `/etc/apparmor.d/local/git` and `local/gh` beside them,
add the `.cache/chromapm-launchers` lines beside the old ones,
reload both profiles,
and in step two remove the three old lines the same way,
once the checks between the steps showed nothing used the old names.
Those checks passed on 2026-12-19 and the old lines were removed at 22:01:03.
The lines were loaded at 2026-12-17T19:24:46-05:00
([record](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md#the-git-wrappers-launcher-in-the-chromapm-folder-loaded-2026-12-17t192446-0500)).
The same evening the owner wrote,
for the rest of that session:
"From now on this session,
apparmor is all pre-approved."

## Previous decisions

The dated material below explains how the workflow evolved.
The current commands and file names above supersede those recorded in the migration history.

Status:
accepted 2026-10-26 on the maintainer's direct instruction
("Migrate from Mise to <https://mpm.run> for the toolchain management part").
The earlier choice of package manager was superseded on 2026-12-14.
Amended 2026-10-29 by [`file-enforcer-rust-rewrite.md`](file-enforcer-rust-rewrite.md) (accepted):
`mpm.packages.toml` and `mpm.managers.toml` are deleted,
because a prototype against mpm 8.2.0 showed `mpm restore` ignoring their versions for Cargo and pnpm
and the managers overrides matching the direct `cargo binstall --version`
([`doc/research/file-enforcer-rust-rewrite-mpm-files-prototype.md`](../research/file-enforcer-rust-rewrite-mpm-files-prototype.md));
the typed policy moves to `toolchain.plan.jsonc`,
and `mpm-shadow`,
not file-enforcer,
writes and checks `toolchain.lock.json` and runs sync,
status,
and update.
The sections "Ownership split" and "Tool plan and generated artifacts" describe the state before this amendment;
each now carries an amendment note,
done at the Rust file-enforcer cutover (2026-10-31).

## Decision

Meta Package Manager (`mpm`,
the CLI behind [mpm.run](https://mpm.run),
[kdeldycke/meta-package-manager](https://github.com/kdeldyde/meta-package-manager)) becomes the owner of
toolchain management:
the tool manifest,
machine inventory,
outdated detection,
upgrade coordination,
release-age cooldown,
and SBOM export.
Mise keeps only task running,
`[env]`/`[vars]`,
and secret injection;
its `[tools]`,
`mise.lock`,
tool backends,
and tool settings are removed.

Exact-pin install mechanics that MPM's adapters cannot express stay with focused repository providers
driven by the typed tool plan,
because MPM restore does not forward per-entry versions to every manager
(`doc/troubleshooting/previous-tool-manager-manager-extensibility.md`).
This is the "MPM plus focused native providers" composition the vet recommended,
not a two-executable substitution.

## Authorizing request and evidence base

- Authorizing request:
 the maintainer instruction quoted in Status,
 2026-10-26.
 It is an action request that adopts MPM for this slice,
 following the `yuku-toolchain.md` precedent where a direct instruction waived further technology selection.
- Primary vet:
 [`doc/audit/tech-mpm-and-pnpm-as-a-mise-replacement-vet-2026-09-12.md`](../audit/tech-mpm-and-pnpm-as-a-mise-replacement-vet-2026-09-12.md),
 which found MPM plus focused providers a plausible architecture
 but left adoption conditional on a disposable pilot.
 The verification work in this migration is that pilot.
- Fresh capability confirmation:
 2026-10-26 source audit of `meta-package-manager` `v8.2.0`
 (commit `f095931a12eddc91a9f69104d4046ce998ec6887`),
 which supersedes the vet's `7.6.1` evidence.
 The `rustup` and `bin` adapters the vet recorded as unreleased 8.0 work are now released,
 and `bin` still declares no `install` operation.
 Research record:
 [`doc/research/mpm-run-capabilities.md`](../research/mpm-run-capabilities.md).
- Governing skill:
 `choosing-technology`,
 commit `37117e36397e30233062828581a5e38217da9458`,
 SHA-256 `552ac9955299b65a9f921a4e836b60a3fabc15d3477eeb8ec2bfb3f400647f9b`.
- Hard constraints:
 unchanged from the vet's frozen set
 (complete responsibility coverage or explicit retirement,
 inspectable open-source local execution,
 preserved task behavior,
 preserved pins and intentional floating requests,
 reviewable artifact provenance,
 supported local and CI platforms).
- Frozen soft criteria and weights:
 unchanged from the vet
 (separation of responsibilities 5;
 repository fit,
 human auditability,
 maintenance evidence,
 operational simplicity 1 each).
 No scoring run selects MPM;
 the maintainer instruction does.

## Adopted component

- `meta-package-manager` `8.2.0`,
 installed as the `mpm` CLI,
 consumed as an external executable whose lifecycle this repository does not own
 (`doc/decision/monorepo-manager-all-rust.md` records the same boundary for the future monorepo manager).
- Bootstrap:
 `mpm` is itself a prerequisite with a documented install path
 (standalone release binary or `uv tool install meta-package-manager`),
 pinned in the tool plan like any other tool.

## Ownership split

### Meta Package Manager owns

- The restore manifest in `mpm`'s own TOML dump format
 (`mpm.packages.toml`,
 generated from the typed tool plan).
 Superseded:
  the manifest and `mpm.managers.toml` are deleted,
  and `mpm-shadow` installs every locked tool itself.
- Machine inventory (`mpm installed`),
 outdated detection (`mpm outdated`),
 upgrade coordination (`mpm upgrade`),
 the release-age cooldown that replaces Mise's `minimum_release_age`,
 and SPDX/CycloneDX SBOM export.
- Package installs its managers can perform:
 the `pnpm`,
 `uv`,
 and `rustup` managers,
 through `mpm restore` and `mpm install`.
- For the standalone tools:
 the upstream `bin` CLI installs each from its source spec
 (the maintainer's chosen route),
 and MPM's `bin` manager then inventories,
 upgrades and removes them
 (`https://mpm.run/managers/bin/` documents that split;
 the manager itself declares no `install`).

### Focused repository providers own

The install mechanics MPM cannot express,
invoked by the toolchain sync command from the same typed tool plan:

- `cargo-binstall` installs for the `cargo:` tools
 (feature flags,
 OS filters,
 the `monochromatic-git-policy-cli` postinstall link).
- `rustup component add` and `rustup target add`,
 which the MPM `rustup` adapter deliberately does not model
 (its packages are toolchains only).
- The Android SDK cmdline-tools and `sdkmanager` component pins,
 exporting `ANDROID_HOME` through the tool env file instead of Mise's vfox plugin.
- The `archive` fallback,
 downloading locked artifacts with their recorded SHA-256,
 only for sources the `bin` CLI cannot fetch.

## Maintainer confirmations (2026-10-26)

The maintainer confirmed the migration forks after the capability research landed:

- Cutover:
 remove `[tools]` and `mise.lock` entirely.
 The cutover is a hard switch that follows a successful full sync;
 the earlier draft's "anything the new system fails to provision is missing
 until fixed" assumption was retracted on the maintainer's correction.
- This machine:
 converge the maintainer's machine onto the new toolchain as the final verification step.
- Old installs:
 leave the Mise installs in place;
 pruning is a later decision.
- Version policy:
 keep today's semantics (floating requests with committed resolutions).
- Archive tools:
 through MPM's `bin` manager
 (`https://mpm.run/managers/bin/`):
 the upstream `bin` CLI installs from source specs,
 and MPM's manager inventories and upgrades them,
 since the manager itself declares no `install` operation.
- Cargo tools:
 repository provider via `cargo-binstall`.
- npm and pipx tools:
 MPM's `pnpm` and `uvx` manager ids,
 with boundary installs at the locked versions wherever an adapter drops the version parameter.
- npm "latest" semantics (maintainer 2026-10-26):
 `toolchain:update` follows the registry's `latest` dist-tag,
 so a publisher rollback can move a tool down in the update diff;
 the alternative ("highest published version") was offered and declined.
- Update flow (2026-10-26):
 `toolchain:update`,
 the `pnpm update` analogue,
 is implemented and verified in a disposable tree.
 The committed lock still holds the migration-time resolutions
 (`--check` reported `16 updated` that day);
 the maintainer triggers the real re-resolution.
- Rust pieces:
 MPM's `rustup` adapter plus direct component and target calls.
- Android SDK:
 repository provider via the Android CLI's `android sdk install`
 (the `android` command in cmdline-tools),
 not a raw `sdkmanager` invocation.

The maintainer's "no pinning" wording is recorded as:
declarations carry no `@version` pin syntax and keep floating requests,
while `toolchain.lock.json` fixes the installed versions
(the `mise install` against `mise.lock` semantics),
so explicit pins install exactly.
Sync semantics follow pnpm (maintainer 2026-10-26):
the sync installs the locked versions the way `pnpm install` honors `pnpm-lock.yaml`,
and re-resolving versions is a separate update action.

### Mise keeps

- Task discovery and execution (`mise run`),
 task templates,
 and monorepo task namespacing.
- `[env]`,
 `[vars]`,
 and `.env.local.json` secret injection through rops.
- `mise watch` call sites until the watching row of `doc/planning/mise-removal-coverage.md` selects its owner.

From lines 49059 to 49066 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

### Tooling and repository policy

- Lockfiles are never hand-edited:
  "You're not meant to manually edit lockfiles!
  You're meant to fix the mpm set of tools we control and run it!
  And it is meant to follow pnpm!"
  (2026-11-03T05:15:12-05:00);
  `AGENTS.md` rule FOT and LFW.

From lines 49134 to 49142 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

mpm-shadow and crates outside this repository:
"mpm-shadow should still be able to compile tools that are not controlled by this repo."
then,
"It should still BE ABLE TO compile tools this repo doesn't control when needed."
with the question-tool picks "Rewrite CM7 (Recommended)" (`5f03ec99b3`) and "one flag,
our crates (Recommended)",
the second quoted in `package/mpm-shadow/cli/README.md`.

## Tool plan and generated artifacts

Amended at the cutover:
`mpm-shadow`,
not file-enforcer,
owns the toolchain policy and the lock.
People edit `toolchain.plan.jsonc` (repository root;
the machine-global one sits beside the global lock);
`mpm-shadow update` is the only writer of `toolchain.lock.json`,
`mpm-shadow install --lockfile-only --frozen-lockfile` is the offline drift gate,
and `mpm.packages.toml` and `mpm.managers.toml` are deleted
(`file-enforcer-rust-rewrite.md`,
"Toolchain (mpm-shadow)";
`package/mpm-shadow/cli/README.md`).
The TypeScript description that follows is the state before the cutover.

`file-enforcer` owned the typed toolchain policy
(the `doc/planning/mise-removal-coverage.md` file-enforcer provisioning row),
in `package/file-enforcer/core/src/toolchain/`:

- `toolchain.lock.json` (generated,
 committed):
 every tool with its stable id,
 floating-or-pinned request,
 resolved version,
 route,
 provider options,
 and per-platform artifact provenance.
 It replaces `mise.lock` as the pinned version record CI reads.
- `mpm.packages.toml` (generated,
 committed):
 the `mpm`-routed slice in `mpm dump` format,
 so `mpm restore` provisions it.
- `mpm.managers.toml` (committed):
 trusted local manager definitions for pinned manager-backed tools,
 where a definition can express the pin
 (`doc/troubleshooting/previous-tool-manager-manager-extensibility.md`).

The sync entry point was `toolchain:sync`
(with `bootstrap` and `prepare:android` kept as thin aliases so existing callers keep working);
it is now `toolchain:install`,
which runs `mpm-shadow install`.

## Migration

1. Land the tool plan,
 generators,
 providers,
 and `toolchain:sync` while Mise still declares `[tools]`.
2. Seed `toolchain.lock.json` from the current `mise.lock` resolutions,
 preserving every pin,
 floating request,
 URL and checksum.
3. Provision through `toolchain:sync` in a disposable home on Linux x64
 and run representative TypeScript,
 Rust,
 and lint tasks against the provisioned tools.
4. Remove `[tools]` and tool-install settings from `mise.no-env.toml`,
 regenerate `mise.toml` with file-enforcer,
 retire `mise.lock`,
 and repoint the `bootstrap` task.
 (Historical:
   since the Rust file-enforcer cutover `mise.no-env.toml` is the hand-written `mise.toml`
 and nothing generates it.)
5. Repoint CI version reads
 (`task-cli-setup` inputs and the `mise.lock` scrapers in release workflows) at `toolchain.lock.json`.
6. Update `AGENTS.md`,
 `CLAUDE.md`,
 `README.md`,
 and the `doc/planning/mise-removal-coverage.md` ownership rows.

## Machine-global scope (2026-10-28)

The maintainer extended this decision to the machine-global toolchain
(the `[tools]` slice of `~/.config/mise/config.toml`,
58 declarations):
"Migrate my global toolchain management off mise to mpm.run too".
The ownership split,
version policy,
and cutover semantics are unchanged;
only the file locations differ
(`doc/planning/chromapm-account-history.md` carries the shapes):

- The typed plan,
 `toolchain.lock.json`,
 and the mpm manifests live machine-locally
 (since the cutover:
  `toolchain.plan.jsonc` and `toolchain.lock.json`,
  no manifests;
  the owner converts the global plan) in `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/`,
 so no personal inventory is committed here.
 The repository still owns the tooling:
 providers,
 resolvers,
 and the `toolchain:*:global` entry points.
- Payloads install under `${XDG_DATA_HOME:-$HOME/.local/share}/monochromatic-dev/toolchain-global`,
 exposed through one farm directory on `PATH`
 (a `_.path` entry in the global Mise config).
- Old Mise installs stay as the rollback,
 pruned in a later decision.

From lines 49092 to 49103 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

global tool environment "Repository only (Recommended)";
the owner is "migrating away from mise soon TM"
(the hint fix of 2026-11-03 removed a mise task name from a user-facing remedy).
Mise is a task runner here,
not a package or tool manager;
the repository's package managers are pnpm,
Cargo,
Gradle,
uv,
Bun,
npm,
Zig and the `mpm-shadow` toolchain wrapper.

## Pruning the repository's own crates (2026-10-29)

The maintainer decided that for anything provisioned through mpm that originates from the repository itself,
meaning a package this repository owns,
stale versions are deleted immediately after a new version is provisioned.
This settles the "pruning is a later decision" note for those packages only;
third-party tools and the old Mise installs stay parked as the rollback.
The maintainer then chose a shadow of `mpm` written in Rust with clap,
following the `git` wrapper precedent,
as the single owner of the rule,
and removed the TypeScript prune from `toolchain:sync`.

- Owner:
 the crate `monochromatic-mpm-shadow` (`package/mpm-shadow/cli`,
  binary `mpm-shadow`).
 The artifact is deliberately not named `mpm`;
 the toolchain plan links it as `mpm` into a gitignored directory that comes first on PATH,
 the way `cli-git-native` is linked as `git`.
 Started as `mpm` it finds the real `mpm` (skipping every candidate that resolves to itself),
 runs it as a child with the arguments and streams untouched,
 prunes,
 and exits with mpm's status.
 `toolchain:sync` no longer prunes.
 A crate installed by `cargo binstall` through the sync alone is therefore not pruned until the next `mpm` run.
- Scope:
 every crate whose name starts with `monochromatic-` found in cargo's registry,
 whether or not the tool plan lists it.
- What is deleted:
 `cargo binstall` replaces the installed binary in place,
 so the stale copies are the earlier `.crate` archives in `registry/cache/<index>/`
 and the extracted trees in `registry/src/<index>/` under the cargo home
 (the shipped `cargo` manager's plain `cargo install`,
 which `mpm.packages.toml` routes these crates to,
 and local builds fill both).
 The kept version is the one cargo's install record (`.crates.toml`,
  which `cargo binstall` updates and `.crates2.json` does not) names as installed,
 or the newest cached version when the record does not name the crate
 (a library dependency such as `monochromatic-jsonc-edit`).
 A crate with a longer name that shares the prefix is a different crate and is judged on its own versions.
- When:
 after every `mpm` run that started,
 whatever its exit code and verb.
 The verb is hard to find when options come first,
 and `mpm upgrade --all` exits 0 when some managers fail,
 so neither the verb nor the exit code shows that something was provisioned;
 the rule is idempotent.
 A run that could not start prunes nothing.
- Why the shadow owns it:
 mpm 8.2.0 has no cleanup for `cargo` (its `cleanup` exists for `pnpm` and `uv` only)
 and removes no previous version on install or upgrade,
 so a plain `mpm restore` or `mpm upgrade` leaves these copies behind.
 The repo's manager definitions in `mpm.managers.toml` (deleted at the cutover) accepted `cleanup_cache`,
 but mpm runs it only on an explicit `mpm cleanup`,
 never after an install or upgrade.
- Tradeoff:
 a cached version that a project's `Cargo.lock` still pins is deleted too when it is not the kept one;
 cargo downloads it again on the next online build,
 but an offline build of that project fails until then.
- Not covered,
 and open for the maintainer:
 stale versions of third-party tools under `<toolchainRoot>/<id>/<version>`
 and their `downloads/` archives.
- Status (2026-10-29):
 `monochromatic-mpm-shadow` 0.1.0 is published,
  with Trusted Publishing configured,
 and released through CI as `monochromatic-mpm-shadow-v0.1.0` with Linux archives
 (`doc/runbook/publish-crate-first-time.md`,
  section on this crate).
 The plan entry `cargo:monochromatic-mpm-shadow` links it as `mpm` under `.cache/mpm-shadow-bin`,
 which `file-enforcer.config.ts` puts ahead of `.cache/toolchain-bin` on PATH.
 `mpm.managers.toml` carries the pinned extension manager `cargo-binstall-monochromatic-mpm-shadow`,
 and `mpm --config mpm.managers.toml --cargo-binstall-monochromatic-mpm-shadow install monochromatic-mpm-shadow`
 installs the release archive's binary through `cargo binstall`.
 Moved at the cutover (2026-10-31):
  the plan entry is now `mpm-shadow`,
  a release archive of this repository
 that floats (`@latest` with `options.tagPrefix`) so the lock records its SHA-256 for the bootstrap;
 `.config/mise/conf.d/20-env.toml` holds the `PATH` entries;
 `mpm.managers.toml` and the extension install command are gone (`mpm-shadow install` runs `cargo binstall` itself).

## Our seven tools install from GitHub release archives (2026-11-07)

- The seven locked tools of this repository (`monochromatic-lint`,
  `monochromatic-git-policy-cli`,
 `monochromatic-cargo-shadow`,
  `monochromatic-pnpm-shadow`,
  `monochromatic-search-shadow`,
 `monochromatic-file-enforcer-cli`,
  `monochromatic-nested-wayland-session`) moved from `cargo-binstall` to the
 `archive` route of this repository's GitHub releases,
  the way `mpm-shadow` already was
 (`"request": "github:Aquaticats/Monochromatic@latest"`,
  `"route": "archive"`,
  commit `c048f3a566`,
  2026-11-07T08:24:40-05:00).
 Reason:
  later releases carry `-alpha.N` and skip crates.io,
  so `cargo-binstall` could not find them
 (`doc/planning/crates-io-footprint.md`).
- Owner,
  2026-11-07,
  asked what this record should say now that the move is done,
  answered verbatim:
 "GitHub,
  but I'm still not seeing the research I asked you to do on some sort of workspace protocol.
 I know we can't use it as is because we cannot use cargo workspaces,
  but I'll need the research to make a decision on
 where to go after GitHub releases.
  I'm also wondering if pnpm's new rust management capabilities can help."
- So for these seven,
  GitHub release archives replace the 2026-11-04 answer recorded in
 `package/mpm-shadow/cli/README.md` ("The point of cargo-binstall is for us to not manually point to gh releases ourselves!").
 Other Cargo tools keep "Cargo tools:
  repository provider via `cargo-binstall`" (section "Ownership split").
- Where they go after GitHub releases was open:
  the owner decides after research on a `workspace:`-like protocol and on pnpm's Rust support (owner,
  2026-11-05:
  "The best solution is obviously a workspace:
  protocol or something.
 The second best solution is floating git.
  The third best solution is GitHub package registry.",
 `doc/planning/crates-io-footprint.md`).
- Answered 2026-11-07T09:32:48-05:00 after the research `doc/research/rust-workspace-protocol-and-pnpm-rust.md`
 (Cargo has the local half of `workspace:` as `path` plus `version`,
  and its publish half only through a registry that already holds each dependency;
  pnpr can be that registry,
  run end to end on a throwaway pnpr;
  pnpm's Cargo support links no independent crate roots and installs no tool;
  GitHub Packages holds no crates).
 Asked where the seven tools' program files come from once pnpr serves crates,
  the owner picked "GitHub releases (Recommended)" over "pnpr npm packages":
 the tools keep installing from each GitHub release's archives,
  and pnpr holds the crates other code depends on
 (the earlier answer "deploy all releases on pnpr" stands for crates).
 Asked which version of each tool the repository installs,
  the owner picked "Newest release (Recommended)" over "Checkout's version":
  the lock keeps `@latest` and the daily timer moves it.

## Distro package manager preference (2026-11-17T16:31:03-05:00)

The maintainer asked to prefer distribution packages on non-atomic systems.
[Issue 6316](https://github.com/Aquaticats/Monochromatic/issues/6316) covers both the links chromapm creates
and commands that pnpm or uv have already placed on `PATH`.

### Selection on 2026-12-14

A full `chromapm install` and `chromapm list` read the installed package index once per invocation.
This choice is local to the machine.
It changes neither the plan nor the lock.
Until 2026-12-19 the commands did no distribution package installation and needed no elevated privileges.
Since that day a row declaring `"options": { "systemPackage": "<package>" }` installs the distribution package itself,
as described under "Node comes from the distribution on 2026-12-19" below.
The smaller install that supports an `update` retry keeps its prerequisites in the managed store.

- On Linux,
  require a writable `/usr` and no OSTree boot or deployment marker.
  Read the ALPM version 9 local database,
  dpkg status and installed file lists,
  or the apk installed database.
  Unsupported systems and unreadable records use the managed installer unless a row declares `options.systemPackage`.
- Match the upstream version exactly after removing the packaging revision and any numeric epoch.
  Keep repack suffixes such as `+dfsg`.
  A row declaring `options.systemPackage` instead takes the named distribution package at any version,
  and its package name is data in the plan and lock rather than a code list.
  Require every primary executable under `/usr/bin` to belong to the same matching package.
  An alias uses its primary executable.
  Accept `fd` for `fd-find` and `harper` for `harper-cli`.
  A missing companion,
  an ambiguous owner or a dpkg diversion rules out the package for that tool.
- Keep the verified archives for project releases,
  and keep the locked archive for every tool on macOS and on immutable or read-only Linux.
  Keep the dedicated installers for SDKs,
  requested toolchain components,
  feature selections,
  environment definitions,
  bootstraps and postinstall commands.
- A `options.systemPackage` row on a mutable Linux never falls back to the locked archive.
  When its commands are missing,
  `chromapm install` installs the named package with the detected package manager:
  directly when chromapm was launched with `sudo` (when `SUDO_UID` and `SUDO_GID` are set),
  else when `sudo --non-interactive` works,
  else through the desktop authorization prompt such as `pkexec`,
  else prints the exact command to copy and stops.
  The desktop prompt is skipped inside an agent run or without a desktop session.
  Each command is named in the output before it runs.
  An install launched with `sudo` drops to that user for every link,
  cache,
  record and lock file,
  and returns to root only for the package install.
  The install's cleanup removes the managed copies of a row the distribution supplies.
- In both scopes,
  report stale or missing links even when a matching system package exists.
  A frozen install repairs them and can reuse an existing managed copy when the system version moves.
  A manager's earlier command on `PATH` produces a warning with both paths.
  The existing manager command and shell order stay under the user's control.

A private CachyOS checkout exercised `fd`,
`rg`,
`dprint`,
`hyperfine`,
`uv` and `uvx` against real installed packages.
All six links reached `/usr/bin` with no downloads.
The two input files and three competing executables kept their SHA-256 hashes.
The Ubuntu and Alpine checks used installed package records from local images and stand-in executables.
The [command reference](../../package/chromapm/cli/README.md#using-installed-linux-packages) describes repairs in both scopes.

### Node comes from the distribution on 2026-12-19

The owner wrote on 2026-12-19
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "Node comes from the distribution on a distribution that is not immutable"):
"Picking up system node rather than locked node is good behavior:
We're supposed to prefer system pms on non-immutable distros
and we aren't even supposed to install locked latest node at all
and we are supposed to remove it too."
The owner also said:
"We don't need npm and npx at all.
Like,
just think about it."
So the repository plan and lock list `node` alone in the `node` row,
and declare `"options": { "systemPackage": "nodejs" }` beside it.
On a mutable Linux the distribution's `nodejs` package supplies `node` at any version,
no locked archive is downloaded,
and the install's cleanup removes the managed copies under the toolchain folder.
macOS and immutable systems keep the locked archive.
When a mutable Linux has no system `node`,
chromapm installs `nodejs`,
without a silent fallback to the archive,
using the owner's order from the same record:
directly from an install launched with `sudo`,
else password-free `sudo`,
else the desktop authorization prompt outside an agent run and with a desktop session,
else printed commands to copy.
The install names each command before it runs it,
and an install launched with `sudo` does everything else as the user `SUDO_UID` and `SUDO_GID` name.
The new controls stand in `package/chromapm/cli/src/toolchain/system_packages_tests.rs`.

### Machine-wide Node selection verified at 2026-12-21T12:04:45-05:00

Codex checked the December 19 decision against the machine-wide plan.
It still listed `node`,
`npm` and `npx` without a system package.
The global installation during the December 21 daily update did not list Node among its system packages.
Later `chromapm list --global` reported Node absent and one tool out of sync.
The `npm` and `npx` links pointed into an absent managed Node folder.
This check did not establish which process removed the folder.
Pacman reported that `nodejs` owns `/usr/bin/node` and `npm` owns the other commands.

Codex applied the repository's Node declaration to the machine-wide plan
and ran the global install with `--offline --lockfile-only`.
The hash of the lock excluding the Node row and document digest did not change.
The frozen global install removed both unused links.
The distribution supplied Node and Kopia and `chromapm list --global` reported 60 tools in sync.
The scheduled Kopia backup after the daily update succeeded at 11:10:32.
The Pi refresh unit succeeded at 12:01:45.
This applied the owner's existing distribution decision without a new package selection.

### Earlier pnpm example

On 2026-11-17,
`pacman --sync --print pnpm` on CachyOS resolved to `cachyos-extra-znver4`'s `pnpm` `12.21.0-1.1`.
The upstream version matched the lock at the time.
The downloaded archive matched the sync database's SHA-256.
Its `usr/bin/pnpm --version` returned `12.21.0` with Node.js absent from `PATH`.
The npm copy in `~/.local/bin` took precedence over `/usr/bin`.
See the [pnpm launcher investigation](../troubleshooting/pnpm-node-launcher-fallback.md).

## Exit and rollback

- Every step lands as its own commit series,
 so `git revert` restores the Mise-owned toolchain
 (`[tools]`,
 `mise.lock`,
 and the CI scrapers) without touching task or secret behavior.
- `mpm` removal is `mpm`-side:
 delete the manifest,
 manager definitions and sync entry,
 then reinstall the tools through any manager.
- The exercised rollback path is recorded in
 `doc/troubleshooting/previous-tool-manager-toolchain-migration.md` alongside any migration workarounds.

## Revisited when

- MPM forwards restore versions to npm,
 pipx or Cargo installs
 (then the provider routes for those tools collapse into `mpm restore`).
- MPM's `bin` adapter grows an `install` operation
 (then verified standalone archives can restore through `mpm` too).
- The monorepo manager (meow) takes over task execution,
 at which point Mise removal becomes the `doc/planning/mise-removal-coverage.md` endpoint gate.
- The user separately resolves the floating-versus-exact-lock preference recorded there;
 this migration preserves today's semantics
 (floating requests with committed resolutions).

## Rejected alternatives

- Keeping Mise as the toolchain owner:
 rejected by the maintainer
 (documentation gap,
 2026-09-16;
 scope concentration,
 2026-09-29),
 recorded in `doc/planning/mise-removal-coverage.md`.
- MPM as a drop-in replacement with no repository providers:
 rejected because the research record shows MPM drops restore versions for npm,
 pipx,
 Cargo,
 and config-defined managers,
 and cannot express Rust components and targets,
 Cargo features,
 postinstall links,
 per-tool OS filters,
 release-tag pins,
 or Android SDK components.
- Keeping Mise for tools while MPM observes beside it
 (the composition the research record suggests as conservative):
 rejected because the authorizing request migrates toolchain management off Mise.
 MPM still observes the machine through its managers under this decision's design.
- A fork of MPM carrying full Python manager classes:
 immediate control,
 but this repository then owns rebases,
 security updates,
 and the complete adapter test surface
 (`doc/troubleshooting/previous-tool-manager-manager-extensibility.md`).
- pnpm 12.4+ runtime and pipeline ownership for Node,
 Bun and CLIs:
 still experimental upstream,
 and it would rebuild the scope concentration the maintainer rejected.
- metapac,
 pacdef,
 Topgrade:
 screened out in the vet's candidate ledger.

## Evidence limits

- The provisioning verification runs on Linux x64.
 macOS and Windows provisioning parity
 (the tool acquisition parity gate in `doc/planning/mise-removal-coverage.md`)
 is not exercised by this decision and remains open.
- MPM's own release attestation is not verified here;
 the adopted version is pinned by the tool plan and installed from its published release artifact
 (same posture as the vet's checksum-plus-isolation evidence).
