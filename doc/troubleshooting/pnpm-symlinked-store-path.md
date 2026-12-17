# pnpm 12.16.1: symlinked shared store breaks DSH Advisor's proper-lockfile import

Note 2026-12-16T23:25:58-05:00:
`package/agent-harness-shared/model-selection/src/pi-coding-agent.ts` left the tree on 2026-11-05 in `54cb3ef443`.
`package/mpm-shadow/cli/src/toolchain/install_managers.rs` is now `package/chromapm/cli/src/toolchain/install_managers.rs`,
moved 2026-12-14 in `a0f1e99ce6`.
`package/mpm-shadow/cli/src/toolchain/observe/what_a_program_prints.rs` is now `package/chromapm/cli/src/toolchain/observe/what_a_program_prints.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

## Symptom

DSH `0.2.1-rc.5` cannot activate `@monochromatic-dev/dsh-plugin-advisor`:

```text
Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'proper-lockfile'
imported from .../@earendil-works/pi-coding-agent/dist/core/settings-manager.js
```

The installed Pi package is `@earendil-works/pi-coding-agent@1.5.0`.
Directly importing its `dist/core/settings-manager.js` with Node `26.13.0` reproduced the same diagnostic without DSH.

## Root cause

The workspace intentionally replaces `proper-lockfile` with
`package/pnpm-override/shim-proper-lockfile` through a `link:` override.
The [shim decision](../decision/proper-lockfile-removal.md) still applies.
The shim file exists;
its installed dependency link is broken.

The shared store setting expands `$HOME` to `/home/user`,
while the physical directory is `/var/home/user`.
Reading the installed dependency link and resolving its relative contents from its physical parent produced
`/var/var/home/user/Monochromatic/package/pnpm-override/shim-proper-lockfile`.
That path does not exist.

The source explanation is in [`pnpm/crates/fs/src/symlink_dir.rs:118`][link-source],
at release commit `c7b46aedef7b81c07816cb551187449a3dd81792`:

```rust
// pnpm/crates/fs/src/symlink_dir.rs:118
fn relative_target_for(original: &Path, link: &Path) -> PathBuf {
    let parent = link.parent().unwrap_or_else(|| Path::new(""));
    crate::relative_path(parent, original)
}
```

The parent is taken from the supplied path spelling.
The filesystem follows the parent symlink before interpreting the stored relative target,
so the number of parent traversals can be wrong.
The source text was confirmed in `agent-browser` through its raw-source page.
The same calculation remains in upstream commit `b4a2abfcb7cd17692ea90cea15ce7457fa7b4260`.

The corresponding reuse check also joins stored relative contents to the supplied parent spelling:

```rust
// pnpm/crates/fs/src/symlink_dir/reuse.rs:43
link.parent()
    .unwrap_or_else(|| Path::new(""))
    .join(existing_link_string)
```

That can mark a broken link as reusable.
Its [source selection][reuse-source] was also confirmed in `agent-browser`.

[link-source]: https://raw.githubusercontent.com/pnpm/pnpm/c7b46aedef7b81c07816cb551187449a3dd81792/pnpm/crates/fs/src/symlink_dir.rs#:~:text=crate%3A%3Arelative_path(parent%2C%20original)
[reuse-source]: https://raw.githubusercontent.com/pnpm/pnpm/c7b46aedef7b81c07816cb551187449a3dd81792/pnpm/crates/fs/src/symlink_dir/reuse.rs#:~:text=existing_symlink_up_to_date

## Verification

Verification recorded at 2026-11-05T09:54:59-05:00.

A disposable project used `is-odd@3.0.1`,
a local `is-number` shim,
`virtualStoreType: global`,
and a store reached through a symlink to a deeper directory.
Both installs used pnpm `12.16.1` through a fixture Mise task.

- Symlinked store spelling:
  installation succeeded,
  the transitive link pointed into a nonexistent directory,
  and the consumer failed with `Cannot find module 'is-number'`.
- Canonical spelling of the same store with `install --force`:
  the transitive link resolved to the shim,
  and `require('is-odd')(3)` printed `true`.

The fixture directory was `~/temp/agent/advisor-store-path-krq2xQ`.
The runner was `~/temp/agent/advisor-store-path-probe.ts`.
These scratch paths are evidence locations,
not durable test dependencies.

### Public reproduction and CI evidence at 2026-11-05T10:37:09-05:00

The initial completion claim was premature:
the required standalone reproduction repository and inspected CI evidence were missing.
The user explicitly requested a public repository.
The durable artifact is now [`Aquaticat/pnpm-symlinked-store-repro`][public-repro].

It creates an ESM consumer and a local `proper-lockfile` shim from synthetic fixtures,
packs the consumer locally,
and installs offline into disposable stores.
It needs no DSH installation or Monochromatic checkout.
Node and pnpm downloads are pinned and SHA-256 verified.

The corrected harness was run twice at commit `8c84d48f8c36ba3729a3e2f1fc982cf950f7e268`:

- [Run 42055610522][repro-run].
- [Run 42056201476][repro-repeat].

Both runs' job steps and diagnostic logs were read.
The affected jobs fail only at `Assert the symlinked store resolves its dependency`;
provisioning,
the real-store control,
the aliased-store install,
and the canonical-path workaround all pass.
The failing log contains both `ERR_MODULE_NOT_FOUND` for `proper-lockfile`
and the emitted diagnostic `targetExists: false`.

Measured affected cases:

- Linux with pnpm `12.16.1`,
  `12.18.0`,
  and `11.28.11`.
- macOS and Windows with pnpm `12.18.0`.
- Node `26.13.0` in every case.

The `10.34.9` case imports successfully,
but its logged consumer path is under `project/node_modules/.pnpm`.
It does not exercise the shared virtual store with this configuration.
That result is not a claim that v10 has a corrected shared-store implementation.
This initial result is superseded by the corrected CI-mode check in the
[completed filing assessment](../planning/pnpm-symlinked-store-filing.md).

The earlier latest-release claim was wrong:
the release-list API showed `12.18.0` and `11.28.11`,
although the latest-release endpoint had returned `12.16.1`.
The CI matrix uses the release-list evidence.

The initial Windows harness failed with GNU tar's `Cannot connect to D: resolve failed` before pnpm ran.
Selecting Windows' native `System32/tar.exe` repaired the harness.
The linked evidence runs pass extraction and reproduce the actual import failure.

[public-repro]: https://github.com/Aquaticat/pnpm-symlinked-store-repro
[repro-run]: https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42055610522
[repro-repeat]: https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42056201476

## Verified local workaround

`.config/mise/conf.d/20-env.toml` supplies `PNPM_CONFIG_STORE_DIR`
using Mise's `canonicalize` filter on the existing home directory.
The rest of the shared store path remains unchanged.
The environment override takes precedence over the workspace YAML spelling.
Canonicalizing home allows a fresh installation where the store does not yet exist.

This retains the approved shared virtual store and the existing lockfile shim.
It requires the repository's Mise environment;
a caller outside that environment must supply a canonical `--store-dir` itself.
Additional symlinks inside `.local/share/pnpm/store` are not covered by canonicalizing home alone.

Commit `bfeeffe65a` records the automatic environment workaround.
The existing dependency tree was regenerated with its owner:

```sh
# Repository root
mise run prepare:pnpm:install -- --force --frozen-lockfile --ignore-scripts
```

Pnpm completed successfully with no lockfile changes.
The original `settings-manager.js` import then printed `SettingsManager: function`.
No store symlink was edited by hand.

The consumer probe is runnable from this repository:

```sh
# Repository root
node --input-type=module -e 'const m = await import("./package/dsh-plugin/advisor/node_modules/@earendil-works/pi-coding-agent/dist/core/settings-manager.js"); console.log("SettingsManager:", typeof m.SettingsManager);'
```

A disposable `DSH_HOME` copied the installed web profile and plugin files,
without the real session or credential stores.
The DSH web app started successfully.
Its Plugins page listed Advisor with `Enable Advisor` checked;
`agent-browser eval` read `advisorEnabled: "true"` from that switch.
The browser error check was empty.
This verifies import and activation;
no model inference request was made.

## Advisor import coupling and removal at 2026-11-05T13:24:07-05:00

The import was avoidable coupling in our Advisor implementation.
DSH did not require Advisor to load the Pi coding SDK.
The original missing-package error also reproduced in plain Node,
as recorded in the symptom section.

### Why Advisor reached the lockfile package

`package/dsh-plugin/advisor/src/transcript.ts:91` supplies the shared estimator to its transcript port:

```ts
// package/dsh-plugin/advisor/src/transcript.ts:91
estimateInputTokens: estimateAdvisorInputTokens,
```

Before commit `54cb3ef443`,
`package/agent-harness-shared/model-selection/src/pi-coding-agent.ts:7` imported the SDK's root entry:
the file moved to `src/token-estimate.ts` in that package on 2026-11-05.

```ts
// Former package/agent-harness-shared/model-selection/src/pi-coding-agent.ts:7
import { estimateTokens, } from '@earendil-works/pi-coding-agent';
```

The built Advisor retained this external import.
An instrumented Node import recorded that edge,
then `proper-lockfile` imports from Pi's settings,
authentication,
trust,
and package-manager modules.
No Advisor model request or lock operation was needed to reach module resolution.

Pi `1.5.0`,
at source commit `f9a26365568127461c47a07a37dcb42c140a3ac5`,
exports both the estimator and settings management from
[`packages/coding-agent/src/index.ts:39` and `:321`][pi-entry-source].
The settings export includes:

```ts
// Pi packages/coding-agent/src/index.ts:321
SettingsManager,
type SettingsManagerCreateOptions,
type TuiMode,
} from "./core/settings-manager.ts";
```

That module imports the lockfile package at
[`packages/coding-agent/src/core/settings-manager.ts:7`][pi-settings-source]:

```ts
// Pi packages/coding-agent/src/core/settings-manager.ts:7
import lockfile from "proper-lockfile";
```

The source was cloned at the release tag,
and both linked selections were confirmed in `agent-browser`.
The pnpm link defect made this unnecessary dependency fail to resolve.
Repairing pnpm's link did not remove our coupling.

[pi-entry-source]: https://raw.githubusercontent.com/earendil-works/pi/f9a26365568127461c47a07a37dcb42c140a3ac5/packages/coding-agent/src/index.ts#:~:text=SettingsManager
[pi-settings-source]: https://raw.githubusercontent.com/earendil-works/pi/f9a26365568127461c47a07a37dcb42c140a3ac5/packages/coding-agent/src/core/settings-manager.ts#:~:text=import%20lockfile

### Why the other plugins differed

Fresh Node processes installed a resolver hook rejecting `proper-lockfile` before importing each built entry.
The unchanged Advisor and model-selection entries failed at Pi's `settings-manager.js`.
NeuralWatt and Cost Dismissal imported successfully,
exported `apply` functions,
and requested neither the Pi coding SDK nor `proper-lockfile`.
These are import-boundary probes;
they do not claim to exercise every later plugin operation.

Search and Fetch has a different boundary.
`package/search-fetch/dsh-plugin/cordis.patch.yml:25` mounts the host's MCP client:

```yaml
# package/search-fetch/dsh-plugin/cordis.patch.yml:25
name: '@deepseek-ai/dsh-mcp-client'
```

The configuration-only bundle does not import the Advisor estimator.
Its separate MCP process was not an arm of the standalone import comparison.
A direct Node import of the installed Rewind plugin instead failed to resolve the host peer `@deepseek-ai/dsh-llm`.
That is the already recorded [standalone fixture-scope limitation](dsh-rc5-profile-startup.md),
not evidence about the original `proper-lockfile` failure.

### Owned repair and remaining dependency boundary

`package/agent-harness-shared/model-selection/src/token-estimate.ts:63` now implements the text estimate directly.
It reads string lengths,
includes the `\n\n` separator,
and rounds up once using the exported character-per-token policy.
The measured cases preserve the old wrapper's behavior for empty input,
rounding boundaries,
surrogate pairs,
non-Latin text,
and embedded line breaks.
This is a budgeting heuristic,
not a model-specific tokenizer.

Model selection no longer declares Pi runtime,
peer,
or development dependencies.
DSH Advisor no longer declares `@earendil-works/pi-coding-agent`.
The package-manager-generated lockfile diff removes only the corresponding dependency rows.

`package/agent-harness-shared/advisor/src/advisor-client.ts:17`
retains narrower supported Pi AI imports for the existing provider protocol:

```ts
// package/agent-harness-shared/advisor/src/advisor-client.ts:17
import { getSupportedThinkingLevels, } from '@earendil-works/pi-ai/models';
import { normalizeContext, } from '@earendil-works/pi-ai/utils/transcript';
```

Pi AI types also remain in that provider boundary.
The Pi adapter retains its own host transcript and rendering integrations.
This change does not grant Pi a high-trust clearance.
The owner's instruction to minimize Pi dependencies,
including in Pi and DSH integrations,
is recorded in 35 related package READMEs.
The inventory covers integration categories,
direct dependency declarations,
and Pi/DSH-specific source and documentation;
the generic dependency updater's sample Pi diagnostic is excluded.
All added guidance was checked in rendered CommonMark output.

### Verification and fixture repairs

The committed model-selection import regression was run before the repair and failed with:

```text
Model selection attempted to load Pi dependency: @earendil-works/pi-coding-agent
```

After rebuilding,
both import regressions passed with their exact test names visible in verbose output:

```sh
# Repository root; each task rebuilds before checking the built entry.
MONOCHROMATIC_VERBOSE=true \
  mise run //package/agent-harness-shared/model-selection:buildAndTest -- \
  src/runtime-dependencies.unit.test.ts
MONOCHROMATIC_VERBOSE=true \
  mise run //package/dsh-plugin/advisor:buildAndTest -- \
  src/runtime-dependencies.unit.test.ts
```

The final direct import probe also loaded Advisor with `proper-lockfile` blocked,
observed `apply: function`,
and recorded no Pi coding-agent or lockfile import requests.
The model-selection,
shared Advisor,
DSH Advisor,
and Pi Advisor unit suites passed.
All affected packages passed TypeScript checks.

The real Pi host verifier passed `serial-credit`,
`explicit-credit`,
`collect`,
`straggler`,
`slash`,
and `slash-error`.
It needed an explicit disposable log directory:
the initial fixture emitted the logger warning `No ancestor node_modules directory was found`
and failed its empty-stderr assertion.
The verifier now supplies `MONOCHROMATIC_LOG_DIRECTORY` under its fixture root,
with the assertion retained.
The extension verifier also needed `truncated: false`
in its empty `ExecResult` fixture to satisfy Pi `1.5.0`'s current type.
Its registration and lifecycle checks then passed.

The copied DSH web profile also activated the rebuilt plugin.
The Plugins page exposed `Enable Advisor` with `aria-checked="true"`,
and `agent-browser errors` returned no errors.
No live model request was made in that fixture.
Its bounded server and both owned browser sessions were stopped after verification.
The initial browser launches hit their task limits;
the measured [browser recovery](agent-browser-eagain.md) records those counters and the replacement limits.

Model selection,
shared Advisor,
and DSH Advisor reported zero lint findings.
The Pi adapter's whole-package lint had a separate TypeScript native-worker crash
while processing the task-file scope,
despite a zero-findings summary.
The added `verify:source-lint` task passed all 17 source files with the same 489 rules
and no worker failure.
It excludes the package's task and bundler configuration files from that supplemental check,
without changing the ordinary lint task or disabling rules.
The [semantic-bridge record](oxlint-typescript-semantic-bridge-epipe-teardown.md)
preserves the crash and the verification boundary;
the whole-package summary is not evidence of complete semantic checking.

The pnpm store-path workaround remains necessary for other consumers of the workspace shim.
This repository repair does not install the upstream pnpm prototype.
There is no new upstream filing for the removed Advisor coupling;
it belonged to this repository.

## Permanent fix status

Automatic canonicalization is a workaround,
not the permanent package-manager fix.
The user's follow-up explicitly challenged stopping at a real-path workaround.
Pnpm should interpret both new and existing relative links from their physical parent directory.
Its reuse check must also recognize and replace links made with the old calculation.

A disposable upstream clone at `b4a2abfcb7cd17692ea90cea15ce7457fa7b4260`
contains a source prototype and a filesystem regression test.
Before the source change,
`unix_links_under_symlinked_parent_remain_resolvable` failed with `NotFound`
when resolving the newly created link.
The [saved source patch](pnpm-symlinked-store-path.patch) fixes creation and reuse together.
It resolves existing parent directories through pnpm's `realpath_missing` helper,
while preserving the target symlink itself so later retargeting remains visible.

Post-change Nextest output:

```text
Starting 19 tests across 8 binaries (211 tests skipped)
PASS pnpm-fs symlink_dir::tests::unix_links_under_symlinked_parent_remain_resolvable
Summary: 19 tests run: 19 passed, 211 skipped
```

The new regression exercises direct creation,
creation with missing parent directories,
target-alias retargeting,
reuse of a correct link,
and replacement of a planted broken link.
The existing symlink tests cover stale occupants,
relative paths,
scoped aliases,
and retry boundaries.

The test ran through the upstream sanitizing runner in a disposable container:

```sh
# Disposable upstream checkout at b4a2abfcb7cd17692ea90cea15ce7457fa7b4260
node pnpm/scripts/run-rust-tests.mjs --package pnpm-fs --filter-expr 'test(symlink_dir::)'
```

The outer Mise task ran Podman with `--cpus 2 --memory 8g --pids-limit 512 --blkio-weight 10`.
The container received only the disposable checkout,
with no host credential directories or writable mount of this repository.
`TMPDIR` pointed inside that checkout.
The initial `pnpm run test:rust` attempt triggered its automatic dependency install;
the completed test used the same Node runner directly to avoid that unrelated installation.

Limits:
the full pnpm CLI was not rebuilt,
the source patch's tests ran on Linux,
and the added filesystem lookup cost was not benchmarked.
The stock CLI reproduction now covers Windows,
macOS,
and v11 as recorded in the public-reproduction section.
The saved source patch targets the Rust implementation;
it does not claim to fix every affected pnpm implementation.

The [public source-patch workflow][prototype-run] also passed.
Its inspected logs show the unchanged-source regression failing with `NotFound`,
then all 19 symlink tests passing after the production patch is applied.
It downloads a checksum-pinned Nextest,
checks out the exact upstream commit,
and runs the same upstream sanitizing test runner.

[prototype-run]: https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42055609601

The prototype is not installed as the host's pnpm.
The workaround must stay until a tested pnpm release or explicitly adopted build includes the fix.

## What does not work

Adding another shim dependency to Advisor would leave Pi's broken dependency link in place.
Removing the shim would violate the runtime contract recorded in the shim decision.
Changing DSH's loader cannot repair a failure reproduced by direct Node import.
Hand-editing the store symlink would leave the next install able to recreate it incorrectly.

## Upstream filing decision

### Completed assessment at 2026-11-05T16:34:41+00:00

Recommend filing a new issue with the public reproduction and an accompanying draft PR for the verified prototype.
The [filing assessment](../planning/pnpm-symlinked-store-filing.md) records the completed checks and ranking.
Filing remains the poster's decision;
overstating an agent-authored prototype risks maintainer time and the poster's credibility.
The candidate must remain a draft with its limits disclosed.

The earlier turn stopped at artifact delivery while a mandatory filing verdict remained.
That was a completion error,
not an external blocker.
The remaining assessment has now been carried through to a recommendation.

The audit also closed an actual test gap:
pnpm v10 disables the global virtual store when `CI=true`,
even when it was requested.
Its initial green job therefore did not exercise the reported condition.
The fixture now sets `CI=false` for its child processes and asserts the consumer's physical location in the shared store.
At commit `3f9f3ce8a5b2e56865fa5278c220e550375668ad`,
[run 42063180350][filing-run] and [repeat 42063626526][filing-repeat]
both reproduce the same missing-package failure on v10,
v11,
and v12 with successful install,
real-store control,
and workaround steps.
Their step conclusions and diagnostic logs were inspected.

The deciding v10 source was fetched and its text confirmed in `agent-browser`:

```ts
// config/config/src/index.ts:636 at v10.34.9
if (pnpmConfig.ci) {
  pnpmConfig.enableGlobalVirtualStore = false
}
```

[v10 source selection][v10-ci-source].
The earlier v10 scope limit is superseded by this verified result.

[filing-run]: https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42063180350
[filing-repeat]: https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42063626526
[v10-ci-source]: https://raw.githubusercontent.com/pnpm/pnpm/v10.34.9/config/config/src/index.ts#:~:text=pnpmConfig.enableGlobalVirtualStore%20%3D%20false

- Upstream fault:
  reproduced in pnpm `10.34.9`,
  `12.16.1`,
  `12.18.0`,
  and `11.28.11`,
  supported by the public CI runs and the failing source regression.
- Fixable upstream:
  yes;
  the saved prototype passes the targeted Linux symlink tests.
- Supported use case:
  the installed CLI accepts `link:` overrides with `virtualStoreType: global` in both fixture arms.
  The real-directory control succeeds with the same manifest;
  path spelling is the measured difference.
- Contribution policy:
  the checked-out `CONTRIBUTING.md` permits AI-assisted contributions,
  requires disclosure and contributor understanding,
  and warns against unreviewed agent output.
  No external contribution was submitted.
- Maintainer intent and duplicates:
  the earlier empty CLI searches were insufficient.
  Fresh searches found related issues,
  including 17448,
  14286,
  and 9618;
  their inputs and source boundaries were checked against this fixture.
  The planning assessment records why this store-path case warrants its own report.
  All 202 open PRs were examined for changes in the relevant paths;
  the only matching draft reformats imports.
- Prototype:
  verified at the filesystem-library boundary on Linux,
  both locally and in public CI.
  The prototype's scope is the Rust implementation;
  the release matrix separately establishes affected CLI versions and platforms.

The filing assessment and recommendation are now complete.
The earlier absence of a rebuild of the entire CLI was not a requirement for publishing a minimal reproduction;
it must not be used to stop that work.
No upstream issue or pull request has been sent.
Any later submission remains the poster's decision:
unreviewed agent output can consume maintainer time and harm the poster's reputation.

### Local report draft

Title:
`pnpm 12.18.0 creates broken dependency links when the global store traverses a directory symlink`.

The body follows the checked bug-report form's field order.
Its optional pnpm-version field is left blank because the primary reproduction uses the latest major release.
The repro commands are the literal commands used by the public workflow in a fresh checkout.
Every field is backed by the recorded commands or CI logs;
no human verification is claimed.

~~~md
### Verify latest release

- [x] I verified that the issue exists in the latest pnpm release

### pnpm version

### Which area(s) of pnpm are affected? (leave empty if unsure)

Store;
Operating System (Windows, MacOS, Linux).

### Link to the code that reproduces this issue or a replay of the bug

https://github.com/Aquaticat/pnpm-symlinked-store-repro

### Reproduction steps

Use a checkout of the reproduction repository with `PNPM_VERSION=12.18.0`.
The workflow provisions checksum-pinned Node and pnpm.
It then runs these commands from the repository root:

```sh
# Reproduction repository root
node provision.ts
node reproduce.ts prepare control
node reproduce.ts assert control
node reproduce.ts prepare symlinked
node reproduce.ts assert symlinked
```

Both installs succeed.
The real-directory control imports its dependency successfully.
The final assertion fails with `ERR_MODULE_NOT_FOUND` for `proper-lockfile`.
No DSH installation,
private repository,
registry package,
or credentials are needed.

### Describe the Bug

The synthetic consumer declares a dependency replaced by a local `link:` override.
With the global virtual store reached through a directory symlink,
pnpm writes a relative dependency link that resolves to a nonexistent directory.
The same install through the physical directory works.

The dependency-import assertion fails in both inspected CI runs:

- https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42063180350
- https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42063626526

Provisioning,
the real-directory control,
and the aliased-directory install pass in the affected jobs.
Reinstalling with the canonical store path makes the import pass.
Linux also reproduces on 10.34.9,
11.28.11,
and 12.16.1.
The fixture explicitly verifies that the consumer uses the global virtual store;
it disables pnpm's CI-mode shortcut for that test.

Related pnpm/pnpm#17448 and its fix concern symlinked project `node_modules`.
This fixture uses an ordinary project directory and an aliased store,
and still fails on the latest release after that fix.
It also differs from pnpm/pnpm#9618:
the dependency is declared and its installed link is dangling.

Verification was performed by Codex automation;
no separate human rerun is claimed.

The repository includes a Rust source prototype.
Its new regression fails on unchanged source,
then all 19 Linux symlink tests pass with the patch:
https://github.com/Aquaticat/pnpm-symlinked-store-repro/actions/runs/42055609601

This prototype is not a claim that every affected implementation is already fixed.

### Expected Behavior

The installed consumer can import its declared dependency with either spelling of the same store directory.

### Which Node.js version are you using?

26.13.0.

### Which operating systems have you used?

- [x] macOS
- [x] Windows
- [x] Linux

### If your OS is a Linux based, which one it is? (Include the version if relevant)

Ubuntu on GitHub's `ubuntu-latest` runner.
The other jobs use `macos-14` and `windows-latest`.

### Contributing a fix

- [x] I am working on a fix

Written by an agent (Codex, GPT-6).
~~~

## Global installs: `toolchain:install:global` and `toolchain:list:global` disagree

Recorded at 2026-11-07T10:55:00-05:00 by the `mpm-shadow` fix branch
`fix/mpm-shadow-cli-global-list-sees-npm-installs`.

Note 2026-12-15T18:54:01-05:00:
`toolchain.lock.json` is today `chromapm.lock.json`,
`toolchain:install:global` is today `chromapm:install:global`,
and `toolchain:list:global` is today `chromapm:list:global`
(renamed 2026-12-14 in `f6f0e0ef8b`).
This record keeps the names of its time.

### Symptom

`mise run toolchain:list:global` printed `drift ... observed=(absent)` for eleven npm-routed tools
(`mpm-shadow 0.2.7-alpha.1`,
sixty-two tools in the global lock),
while `toolchain:install:global` reported them installed.
The handover counted twelve;
one run of the list measured eleven.
The twelfth is unexplained (a guess:
a tool a later hand-run `pnpm add --global` repaired).

### Root cause

Neither task reads the wrong place.
Both ask the same `pnpm list --global --depth=0 --json` (`package/mpm-shadow/cli/src/toolchain/observe/what_a_program_prints.rs`),
and `pnpm add --global` (`install_managers.rs`) exited 0.
The group directories under `~/.local/share/pnpm/global/v11` existed with the right `package.json`,
but each group's `node_modules/<package>` link was written with ten `..` components followed by `var/home/user/...`.
Read from the physical parent directory (`/var/home/user/...`,
eleven components deep),
ten `..` end in `/var`,
so the link points at `/var/var/home/user/...`,
which does not exist.
The groups that `pnpm list --global` did see carry the short in-tree form.

This is the mechanism of the sections in section `Root cause`,
reached through the global scope:
`mpm-shadow` gave pnpm `HOME=/home/user` (taken from `$HOME`,
`scope.rs`) and never set `PNPM_HOME`,
so the pnpm home was spelled through the `/home` link,
while the shared store came from `PNPM_CONFIG_STORE_DIR`,
which mise canonicalizes to `/var/home/...`.
pnpm computes the relative link from the home's spelling to the store's spelling.

### Probes

Each probe ran `pnpm add --global is-odd@3.0.1` with pnpm `12.18.0`,
a disposable `PNPM_HOME` and,
except the first,
a disposable store,
then `pnpm list --global --depth=0 --json`.
The scratch directory itself sits behind a symbolic link,
so it has a logical and a physical spelling.

- Logical home,
  default store under that home:
  listed.
- Logical home,
  store spelled physically:
  add exit 0,
  listing empty.
- Physical home,
  store spelled physically:
  listed.
- Logical home,
  store spelled logically:
  listed.

Adding the same package again with a physical `PNPM_HOME` to the home that held the dangling links
wrote fresh links and `pnpm list --global` then listed it.
The first probe ran before the store was disposable and added `is-odd` to the shared store once.

### Fix

`mpm-shadow` runs every pnpm child with `PNPM_HOME` set to the physical spelling of the pnpm home
(`runner.rs`,
`pnpm_env`;
the spelling comes from `layout.rs`,
`physical_pnpm_home`) and puts that home's `bin` directory first on `PATH`,
because pnpm refuses a global bin directory that `PATH` holds in another spelling than `PNPM_HOME`
(`ERR_PNPM_GLOBAL_BIN_DIR_NOT_IN_PATH`,
observed in the first probe).

### Effect on a machine with broken groups

`list` keeps reading the broken groups as absent until `install --global` runs again;
that run observes the tools absent,
runs `pnpm add --global` for each with the physical home,
and the links are rewritten,
after which `list` agrees.
The abandoned group directories of the earlier installs were expected to stay on disk;
the measurement in section `Effect on a machine with broken groups` says pnpm removed them.

### Status at 2026-11-07T11:31:39-05:00

The machine was repaired with one `mise run toolchain:install:global` run of `mpm-shadow` 0.2.7-alpha.2
(`toolchain install: 11 installed, 51 unchanged, 0 failed`).
Before it,
`toolchain:list:global` printed `11 of 62 tools drifted`,
all eleven `npm:` tools observed `(absent)`;
after it,
`62 tools in sync with toolchain.lock.json`,
and each of the eleven at its locked version.
The twelfth tool of the handover was not found:
one list run before the repair printed eleven drifted rows,
and so did the next.

The group directories under `~/.local/share/pnpm/global/v11` were listed before and after.
The eleven that held the dangling links (named `20842b-...` to `2089ef-...`) are gone,
and the hash links that named them now name new directories:
pnpm removed a group when it re-added the package into a new one.
Afterwards the directory holds one hash link for each group directory,
no link dangles,
and no group has a `node_modules` link that fails to resolve,
so no abandoned group directory is left to report.
The before and after listings are in `~/temp/agent/mpm-shadow-alpha2/groups-before.txt` and `groups-after.txt`.
This was measured once,
with the pnpm of the toolchain lock;
another pnpm release may keep what it replaced.

### What changed afterwards

`install` no longer trusts pnpm's exit status for the `mpm-pnpm` route:
after `pnpm add --global` it reads the package back with the same `pnpm list --global --depth=0 --json` that `list` uses
(`install_managers.rs`,
`install_mpm_pnpm`),
and a package that is absent or listed at another version fails the install with the package,
the locked version and the observed state.
A different pnpm link defect therefore surfaces at `install` and not at the next `list`.
The tests are `an_npm_tool_that_pnpm_added_but_does_not_list_is_a_failed_install`,
`an_npm_tool_that_pnpm_lists_at_another_version_is_a_failed_install`
and the positive control `an_npm_tool_that_pnpm_lists_at_the_locked_version_is_installed` in `install_tests.rs`;
the fix shipped in 0.2.7-alpha.2 (`doc/planning/one-release-each-batch-2026-11.md`,
"Release record:
`monochromatic-mpm-shadow` 0.2.7-alpha.2").

### The same read reaches the `uv` route (2026-11-08)

The `uv tool install` route (`install_mpm_uvx`) trusted the exit status of `uv` when this file was written.
No defect of that kind had been observed for `uv`,
and the route was left as it was.
It now reads the tool back with the same `uv tool list` that `list` reads
(`read_back_installed_uv_tool` in `package/mpm-shadow/cli/src/toolchain/install_managers.rs`),
on both the requirement and the wheel branch,
and a tool that is absent or listed at another version fails the install naming the package,
the locked version,
what the listing said,
and the directory `uv tool dir` names.
The tests are `a_python_tool_that_uv_installed_but_does_not_list_is_a_failed_install`,
`a_python_tool_that_uv_lists_at_another_version_is_a_failed_install`,
the positive controls `a_python_tool_that_uv_lists_at_the_locked_version_is_installed` and
`a_wheel_bootstrap_is_downloaded_verified_and_only_then_handed_to_uv`
(all in `install_tests.rs`),
and `sync_warns_before_replacing_a_different_installed_version` (`sync_tests.rs`),
whose fake `uv tool list` now answers the locked version after the install.
No release was dispatched from the branch that carries it.

## A linked worktree reuses the store instance built for the main checkout (2026-11-08T17:23:50-05:00)

A second worktree of this repository saw the same missing `proper-lockfile`
after its own `mise exec -- pnpm install --offline --frozen-lockfile` reported `Already up to date`:

```text
Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'proper-lockfile'
imported from .../pi-coding-agent/dist/core/settings-manager.js
```

The installed dependency link was

```text
../../../../../../../../../../../../../var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/pi-pi-guardrail-denies-real-git/package/pnpm-override/shim-proper-lockfile
```

from
`/var/home/user/.local/share/pnpm/store/v11/links/@earendil-works/pi-coding-agent/1.5.0/5a60a4ca.../node_modules/`.
Thirteen parent traversals reach `/var`,
so the target resolved to the nonexistent `/var/var/mnt/...`,
the shape recorded in section `A linked worktree reuses the store instance built for the main checkout (2026-11-08T17:23:50-05:00)` for `/var/var/home/...`.

The instance was created for the main checkout,
whose `link:` target sits at a shallower depth,
and the reuse check above accepted it for a deeper worktree path.
The worktree's install neither rewrote nor reported the link.

The recorded workaround repaired it,
and this run is the measured evidence for a linked worktree:

```sh
# Worktree root
mise run prepare:pnpm:install -- --force --frozen-lockfile --ignore-scripts
```

Pnpm added 627 packages in 2 minutes 20 seconds with no lockfile change,
rewrote the same link to thirteen parent traversals plus
`mnt/encrypted/repository/Monochromatic/.claude/worktrees/pi-pi-guardrail-denies-real-git/package/...`,
and importing the package then printed `imported function`:

```sh
# Package root
node --input-type=module-typescript -e 'const m = await import("@earendil-works/pi-coding-agent"); console.log("imported", typeof m.createAgentSession)'
```

Two consumers needed that import in the same worktree:
`package/pi-plugin/guardrail/src/mise.verify-extension.ts`,
which had failed before the repair,
and the package's new `verify:pi-runtime` task,
which drives a real Pi session through `createAgentSession`.
The observable before the repair was `mise run //package/pi-plugin/guardrail:verify:extension`
failing at the same `proper-lockfile` error;
after it,
that task printed `pi guardrail extension verified: event:tool_call`.

## The store spelling decides a link's climb count, measured 2026-11-08T18:58:00-05:00

A third worktree (`pi-guardrail-runtime-verifier`) hit the same missing `proper-lockfile`,
and the existing workaround was not what had failed.
This section records the measurements that separate the store spelling from the reuse check.

### What the two paths resolved to

The package's own dependency link resolved the instance the Pi package ran from:

```text
package/pi-plugin/guardrail/node_modules/@earendil-works/pi-coding-agent
  -> ../../../../../../../../../../../../home/user/.local/share/pnpm/store/v11/links/
     @earendil-works/pi-coding-agent/1.5.0/c1d76576.../node_modules/@earendil-works/pi-coding-agent
```

That link resolved.
The override link inside the instance did not:

```text
.../links/@earendil-works/pi-coding-agent/1.5.0/c1d76576.../node_modules/proper-lockfile
  -> ../../../../../../../../../../../../../var/mnt/encrypted/repository/Monochromatic/
     .claude/worktrees/pi-guardrail-runtime-verifier/package/pnpm-override/shim-proper-lockfile
```

Thirteen parent traversals are written and the link's parent directory is fourteen components deep,
so the climb reaches `/var` and the remaining `var/mnt/...` becomes `/var/var/mnt/...`.
The target itself exists at `/var/mnt/...`.

The instance list shows how widespread that shape is,
measured over the 269 instances of this one version:

- 234 have a `proper-lockfile` link that does not resolve.
- The 35 that do resolve name a target under `/var/home/user/Monochromatic` or the main checkout,
  whose paths happen to survive the misplaced climb.

Every worktree gets its own instance because the `link:` override target is that worktree's own directory,
so a broken instance is created per worktree rather than shared from the main checkout.

### Which spelling produces which link

Two fixtures,
each a workspace with one dependency replaced by a `link:` override,
`virtualStoreType: global`,
one disposable store per measurement,
and pnpm `12.18.0`:

- Store spelled through `/home/user/...` (the `${HOME}` spelling this repository's `pnpm-workspace.yaml` gives):
  thirteen climbs over a fourteen-deep physical parent,
  and the kernel resolves the link to `/var/var/...`,
  which does not exist.
- Store spelled through the physical `/var/home/user/...`:
  the climb count matches the physical depth,
  the remainder starts at the first component the climb did not consume,
  and the kernel resolves the link.

The same pair was measured with the workspace under `/var/mnt` and under the home directory with the same result,
so the workspace location is not the deciding input;
the store spelling is.

The repository's own environment reproduces the second arm:
a fixture workspace below `/var/mnt` whose `pnpm-workspace.yaml` spells the store `${HOME}/.local/...`
and whose child environment carries `PNPM_CONFIG_STORE_DIR` at the physical spelling
(the way `.config/mise/conf.d/20-env.toml` supplies it) installs a link that resolves.

`.modules.yaml` records the store directory as spelled,
not canonicalized,
which is how the install that wrote it can be told apart:

```text
pnpm store path                  -> /home/user/.local/share/pnpm/store/v11
mise exec -- pnpm store path     -> /var/home/user/.local/share/pnpm/store/v11
```

The worktree's `.modules.yaml` recorded the physical spelling while its instance link carried the
thirteen-climb shape the `${HOME}` spelling produces,
so the instance was written by an install outside this repository's mise environment,
and a later mise install reconciled `node_modules` and `.modules.yaml` without touching the instance,
which is the reuse check recorded in section `Which spelling produces which link`.

### Repair and the check that now guards it

`mise exec -- pnpm install --offline --frozen-lockfile` answered `Already up to date` in 7.6 s
and left the link as it was.
`mise run prepare:pnpm:install -- --force --frozen-lockfile --ignore-scripts` rewrote it:

```text
.../node_modules/proper-lockfile -> ../../../../../../../../../../../../../mnt/encrypted/repository/Monochromatic/
  .claude/worktrees/pi-guardrail-runtime-verifier/package/pnpm-override/shim-proper-lockfile
```

That link resolves,
`pnpm install --force` added 627 packages in 1 m 28 s with no lockfile change,
and no store link was edited by hand.

The new `mise run prepare:pnpm:store-links` task reads every `link:` override name from `pnpm-workspace.yaml`,
collects the store instances this workspace's dependency links point into,
and reports every override link inside those instances that does not resolve.
When it finds one it runs the forced install itself,
checks again,
and fails if a link is still dangling.
`prepare:pnpm` runs it between the install and the `prepare:pnpm:others:*` fan-out.

Measured controls:

- The repaired worktree printed `148 store instance(s) checked`,
  then named the five override names every one of those instances resolves.
- A disposable fixture holding one dangling `link:` override and a stub `pnpm` on `PATH`:
  the task printed `store link does not resolve: .../instance/node_modules/proper-lockfile`,
  reported `/nowhere/shim-proper-lockfile` as the path the climb reached,
  and threw `1 store link(s) still do not resolve after a forced install`.

The check covers the `link:` overrides this workspace declares.
It does not repair links for another workspace that shares the store,
and it cannot run for an install started outside mise,
which is the install that creates the broken shape.

### What the real-session verifier printed after the repair

`mise run //package/pi-plugin/guardrail:verify:pi-runtime` failed before the repair at
`Cannot find package 'proper-lockfile'` imported from the store instance.
After it:

```text
refused "denied absolute-path commit" through /usr/bin/git; ran "/usr/bin/git" status --short;
landed "commit through the PATH wrapper" through the PATH wrapper;
refused "denied PATH-assignment commit" with "/usr/bin" ahead on PATH
Finished in 5.56s
```

The denial text itself reached the model twice,
once for the absolute path and once for the `PATH` assignment added by commit `55089a1ad5`,
and the run left exactly one commit behind.

## A container resolves a link from where it mounts the checkout (2026-12-06)

Recorded by the run that made the env-local-json reader container matrix pass again.
Unapproved and non-final:
the fix has been measured on this machine and not yet on a GitHub runner.

### Symptom

The `container` job of `.github/workflows/env-local-json.yml`,
and its `env-local-json-container` job in `.github/workflows/push-checks.yml`,
failed from run 42371181449 (2026-11-07T12:08:53Z) to run 47676427553 (2026-12-06T17:00:17Z).
GitHub no longer serves the logs of the workflow's earlier runs,
so 42371181449 is the oldest failure that can be read,
and every run read from it onwards carried the same error.
Note 2026-12-06T15:32:00-05:00:
`.github/workflows/env-local-json.yml` was deleted this day,
when `.github/workflows/push-checks.yml` replaced it.
Its `container` job is the `env-local-json-container` job of that workflow,
whose tasks are the same two:
`//package/env-local-json/core:build` and `//package/env-local-json/core:test:container`,
under the same `CONTAINER_LIMIT_DISK_WEIGHT: 'off'`.
The runs before 2026-12-06 are the deleted workflow's own.

Both matrix cells failed the same way,
after 25 to 33 seconds:

```text
[matrix] [container:ubuntu / root / node] [FAIL]
  Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'p-limit'
  imported from /workspace/package/test-harness/core/src/describe.ts
```

The cell ran
`podman run --rm --memory=2g --cpus=2 --pids-limit=2048 --security-opt label=disable -v '<checkout>:/workspace'`
and then the store mount at the path this machine's links name:
`--volume '<home>/.local/share/pnpm/store:<home>/.local/share/pnpm/store:ro'`.
The first failing run,
42371181449,
mounted only the checkout,
with `-v '/home/runner/work/Monochromatic/Monochromatic:/workspace:Z'`:
the store mount was added the next day and left this defect in place.

The change that started it is `70af0c823b`
(`chore(pnpm): use the global virtual store (virtualStoreType: global)`,
2026-11-02T23:45:09-05:00),
which replaced the in-tree `node_modules/.pnpm` copies with links into the home store.
Run 42371181449 is the first run of the workflow after that commit,
and no run of the workflow exists between the commit and that run,
so that commit is the earliest cause the readable record can carry.
The runs before it answer HTTP 410,
so "no failure before that run" is not something this record shows.

### Root cause

pnpm writes a fresh install's `node_modules` entries as symbolic links whose target is relative to that entry's own
directory (`pnpm/crates/fs/src/symlink_dir.rs`,
`relative_target_for`,
as read for section `Root cause`).
The runner's checkout and this machine's main checkout both carry that shape;
the worktree this run edited carries absolute targets instead,
because a worktree add relinks them.
From an entry under the home directory the target is therefore a run of `..` components that reaches the home
directory,
followed by `.local/share/pnpm/store/v11/links/...`.

The number of `..` components is fixed when pnpm runs,
from the depth of the entry on the host that installed.
A container sees the same tree at another path:
the matrix mounts the checkout at `/workspace`,
one component deep instead of the runner's five
(`/home/runner/work/Monochromatic/Monochromatic`).
The link still climbs as many components as the runner's depth asked for,
so the climb runs past the container's root,
the kernel keeps `/` for every remaining `..`,
and the entry resolves to `/.local/share/pnpm/store/...`.
The mounted store at `/home/runner/.local/share/pnpm/store` is not on that path,
and nothing points at it.

Measured on this machine,
with the matrix's own podman shape and the main checkout,
whose links pnpm wrote as relative paths at its own depth:

```text
link /workspace/package/test-harness/core/node_modules/p-limit
  -> ../../../../../.local/share/pnpm/store/v11/links/@/p-limit/7.3.3/.../node_modules/p-limit
  | resolves to /.local/share/pnpm/store/v11/links/@/p-limit/7.3.3/.../node_modules/p-limit
FAILED: ERR_MODULE_NOT_FOUND Cannot find package 'p-limit' imported from
  /workspace/package/test-harness/core/src/describe.ts
```

The runner's own install printed the same relative spelling in every failing run read:

```text
Packages are copied from the content-addressable store to the virtual store.
  Content-addressable store is at: /home/runner/.local/share/pnpm/store/v11
  Virtual store is at:             ../../../.local/share/pnpm/store/v11/links
```

### Why the mount added on 2026-11-08 did not fix it

Commit `ab79139c48` mounted the store read-only at the spelling `$HOME/.local/share/pnpm/store`,
and `doc/handover/container-limits-everywhere.md` recorded the workload passing
(`mise run //package/env-local-json/core:test:container`,
2026-11-09T01:32:39Z,
both combinations).
That pass was real and did not reach this defect:
in that worktree each entry points at the store by absolute path
(`readlink package/test-harness/core/node_modules/p-limit` printed `/home/user/.local/share/pnpm/store/v11/links/...`),
so it resolves wherever the tree is mounted,
whereas a fresh `pnpm install` writes a relative target,
which the main checkout here and the runner's checkout both carry.
The record's own wording carries the mistake:
it says a checkout mounted at `/workspace` makes the links "climb past the filesystem root and land on
`/home/user/.local/share/pnpm/store`".
A climb past the root drops the home directory with it,
so the landing point is `/.local/share/pnpm/store`.

### Fix

`pnpmStoreMountArguments()` in `package/test-harness/core-matrix/src/pnpm-store-mount.ts` now also mounts the store
below the container's root,
at `STORE_DIRECTORY_BELOW_CONTAINER_ROOT`,
which is `/` followed by the `storeDir` setting's home-relative spelling.
Every container that takes the mount therefore resolves both shapes:
a checkout mounted at its host path through the same-path mount,
and one mounted at a single folder such as `/workspace` or `/work` through the below-root mount.
The limit follows from the arithmetic:
a link's climb is fixed when pnpm writes it,
so a checkout mounted at some third depth resolves to neither spelling.
Mounting `node_modules` at `/work/checkout` for instance lands the same entry on `/work/.local/share/pnpm/store`,
and a mount deeper than the host path lands it under that deeper prefix.
Neither shape is covered,
and no container this repository starts mounts the checkout either way.

The same rule governs the Playwright tasks in `mise.toml` and `package/test-harness/core/mise.toml`,
which mount the checkout at `/work` and take the same arguments.

Measured with the built module's own mounts over the same relative-link checkout:

```text
store mounts from the built module:
  --volume /home/user/.local/share/pnpm/store:/home/user/.local/share/pnpm/store:ro
  --volume /home/user/.local/share/pnpm/store:/.local/share/pnpm/store:ro
RESOLVED: describe.ts and its p-limit import loaded
```

Four cases in `package/test-harness/core-matrix/src/pnpm-store-mount.unit.test.ts`
fail (`[FAIL]`) when the below-root mount is removed from the built artifact,
and pass with it:
`mounts the store below the container root, where a link of a /workspace mount lands`,
`reads the mount below the container root from the physical spelling, where the host gave one`,
`reads the physical spelling from the environment when a caller names none`,
and `spells each host spelling the same on both sides, so a link that keeps the host depth lands on the store`.
A fifth case holds the arithmetic rather than the mount list:
it resolves two link targets read out of this machine's main checkout,
one written for a `node_modules` at the checkout root and one for a package's,
and expects both to land on `STORE_DIRECTORY_BELOW_CONTAINER_ROOT`.

### What is not verified

No run of either workflow has been observed with this fix:
the coordinating session dispatches nothing.
No container mounts the checkout at a third depth today.
One that did would need a mount at the path its own climb lands on,
which the helper cannot name because it is not told the container's mount point.
`/work`,
where the Playwright tasks mount the checkout,
resolves through the same below-root mount as `/workspace`.
