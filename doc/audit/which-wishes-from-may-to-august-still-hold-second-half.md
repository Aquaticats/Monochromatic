# Which wishes from May to August still hold, second half

Status:
unapproved and non-final.
Written on 2026-12-17 by the coding agent of this run;
no owner accepted or rejected it and no reviewer checked it.
The task changed no code,
setting or issue.
Each issue was read whole with its comments;
the current tree,
`doc/decision/`,
`doc/handover/questions-for-the-owner.md` and the package READMEs were read,
and one package lint was run to settle issue 259.

## Issue 215: audit non-empty-string absence sentinels

**holds and large.**
The named `inference-canary-viewer` package is now paused at `package-paused/dev-script/inference-canary-viewer`,
but active packages still contain the runtime forms the audit names,
such as `?? 0`,
`?? -1`,
`=== -1` and `NaN`,
including source and test files.
Measured with `rg` over active `package/**/*.ts` excluding `node_modules` and `dist`,
587 files hold 1,061 lines matching `?? 0`,
`?? -1`,
`=== -1`,
`!== -1`,
`?? []` or `?? {}`.
The lint rules `no-nullish-union` and `no-optional-escape` at
`package/config/oxlint/src/rule/restriction.ts:106` and `:117` cover type syntax only,
not runtime defaults,
and `doc/handover/lint-sweep.md:297-310` defers this numeric and non-string audit.
No owner decision on the subject exists in `doc/decision/` or the questions file.
The owner must first decide whether the earlier ruling about `''`
extends to numeric and empty-container absence sentinels
and whether paused packages are in scope;
the per-site audit and conversion then span many packages.

## Issue 221: declare the forbidden-strings MSRV and fill crate metadata

**holds and large.**
`package/forbidden-strings/cli/Cargo.toml` still has no `rust-version`,
`authors` or `documentation` fields,
and `package/forbidden-strings/core/Cargo.toml` has authors and documentation
but no `rust-version`.
`doc/planning/rust-dependency-catalog.md:222` records that no crate declares `package.rust-version`.
The issue's triage comment records that choosing an MSRV floor was a maintainer policy decision that was missing,
so the owner must choose the floor and the supported-toolchain policy
before the fields and an MSRV CI job can be set.

## Issue 241: migrate the troubleshooting corpus to the new vocabulary and six constraints

**holds and large.**
`.agents/skills/troubleshooting-doc/SKILL.md:176`,
`:186` and `:797` now require `Upstream filing decision`,
`Upstream filing artifact` and the six-constraint check,
while `doc/troubleshooting` still carries the old headings and five-constraint walks;
examples are `doc/troubleshooting/morph-compact.md:387`,
`:406`,
`:457`,
`:465` and `:616`,
`doc/troubleshooting/markdownlint-cli2.md:442`,
`doc/troubleshooting/typescript.md:1099`,
`doc/troubleshooting/cli-bin.md:187`,
and the old cross-reference and heading at `doc/troubleshooting/oxlint-multi-fix-convergence.md:16` and `:611`.
No owner decision on the subject exists in `doc/decision/` or the questions file.
The vocabulary pass is mechanical,
but the issue requires a real per-document constraint-4 audit before renumbering;
the maintainer must first decide,
per document,
whether adding constraint 4 can change its filing decision,
then walk each document with evidence.

## Issue 244: ban nullish default masking and convert property readers

**holds and small.**
The TypeScript `getJsonProperty` and `getTomlProperty` readers no longer exist:
commit `e7b51304593` deleted `package/file-enforcer/core` and `file-enforcer.config.ts`,
following `doc/decision/file-enforcer-rust-rewrite.md`.
What survives is the lint wish.
No rule bans literal-default masking such as `?? '{}'` or `?? ''`;
`no-nullish-union` and `no-optional-escape` under
`package/oxlint-plugin/no-restricted-syntax/src/rule/` cover type syntax only,
and `typescript/no-unnecessary-condition` is off at `package/config/oxlint/src/rule/correctness.ts:44`.
The change would touch eight files:
a new rule under `package/oxlint-plugin/no-restricted-syntax/src/rule/`,
its import and registration in `package/oxlint-plugin/no-restricted-syntax/src/index.ts`,
the shared entry in `package/config/oxlint/src/rule/restriction.ts`,
the package `README.md`,
`package/oxlint-plugin/no-restricted-syntax/doc/lint-suppression-boundaries.md`,
the plugin unit test,
and valid and invalid fixture files under `package/test-fixture/oxlint-no-restricted-syntax/src/`.

## Issue 249: add a Windows CI smoke job that runs mise tasks

**overtaken by `doc/decision/mise-free-ci.md`.**
That decision says:
"Mise is no longer installed,
configured or invoked by any GitHub Actions workflow in this repository."
`doc/decision/pants-takes-over-the-tasks-and-agents-use-task-run-until-then.md`
then makes Pants the owner of the tasks and retires `task-run`.
The two `windows-latest` jobs in `.github/workflows/push-checks.yml`
run only the readonly semantic-bridge and fs-id host evidence,
not build,
test or lint tasks.
A Windows task smoke job would now be a new request against the Pants migration,
not a mise task job.

## Issue 259: track catalog-tighten lint cleanup separately

**done.**
The package moved to `package/dependency-catalog/cli-tighten`,
and `doc/handover/lint-fix-2026-06.md:61-63` records:
"The earlier `package/dev-script/catalog-tighten` skip is superseded.
The human said catalog-tighten work is finished and asked to fix all lint issues.
Issue #259 is historical context only now."
The lint was run today with `task-run //package/dependency-catalog/cli-tighten:lint`
and ended with "Found 0 warnings and 0 errors."
The package declares no build task,
so its artifact is source.

## Issue 260: catalog-tighten support for Bun catalogs

**holds and large.**
`package/dependency-catalog/cli-tighten/src/index.ts:117` reads only `pnpm-workspace.yaml`,
and `package/dependency-catalog/core-pnpm/README.md:46-47` says the package
"intentionally supports the pnpm workspace YAML format only.
Other catalog source formats are tracked separately by the manager-specific catalog-tighten issues."
`doc/handover/catalog-tighten-portability.md:228-234` records the phase "Pause after pnpm.
For Bun,
Yarn Berry,
Deno,
and vlt,
open one self-contained GitHub issue per manager carrying the source-format
and layout findings below as its spec,
instead of implementing."
The owner must decide whether to lift that pause and accept a Bun reader,
writer and matrix leg;
the work then spans the shared reader,
the tighten CLI,
its write-back and the matrix.

## Issue 261: catalog-tighten support for Yarn Berry catalogs

**holds and large.**
No Yarn Berry reader,
resolver or matrix leg exists in `package/dependency-catalog`;
`package/dependency-catalog/core-pnpm/README.md:46-47` limits the reader to pnpm,
and `doc/handover/catalog-tighten-portability.md:228-234` records
"Pause after pnpm" with one issue per manager instead of implementing.
The owner must first decide whether to lift that pause and provision Yarn in the matrix;
the work then adds a `.yarnrc.yml` reader and writer,
extends the PnP resolution path in `package/dependency-catalog/cli-tighten/src/version-pnp.ts`,
and adds matrix legs.

## Issue 262: catalog-tighten support for Deno catalogs

**holds and large.**
No Deno catalog support exists in `package/dependency-catalog`;
`package/dependency-catalog/core-pnpm/README.md:46-47` limits the reader to pnpm,
and `doc/handover/catalog-tighten-portability.md:228-234` records
"Pause after pnpm" and the choice to open issues instead of implementing.
The owner must first decide whether to lift that pause and provision Deno in the matrix;
the work then reads `deno.json` and `package.json`,
adds a `deno info` path for `nodeModulesDir: none`,
writes the holding file,
and adds matrix legs.

## Issue 263: catalog-tighten support for vlt catalogs

**holds and large.**
No vlt catalog support exists in `package/dependency-catalog`;
`package/dependency-catalog/core-pnpm/README.md:46-47` limits the reader to pnpm,
and `doc/handover/catalog-tighten-portability.md:228-234` records
"Pause after pnpm" with issues instead of implementation.
The issue itself says to gate this on whether the project actually adopts vlt,
so the owner must first decide whether vlt enters the toolchain;
if it does,
the work adds a `vlt.json` reader and writer,
handling of composed protocols,
and a matrix leg.

## Issue 275: build a remote MCP artifact materializer proxy

**holds and large.**
`package/mcp` holds only `mvm` and `stdio`;
no artifact materializer or configured proxy exists,
and `doc/troubleshooting/safari-mcp-stp-ssh-path.md` still records the manual `scp` copy of a screenshot from `m1`.
No entry in `doc/decision/` or the questions file decides this proxy;
the sentence at `doc/decision/codex-context-and-subagent-settings.md:112`
about experimental remote MCP placement governs Codex settings,
not this local stdio proxy.
The owner must decide whether to build and own a new MCP proxy package
(and where it lives) before the proxy,
path rules,
copy handling,
unit tests and integration test are written.

## Issue 276: absorb text-scan into purposeful packages

**holds and large.**
`package/agent-harness-shared/text-scan/README.md:5-8` says:
"This package lives under `package/agent-harness-shared/`
because current consumers are Pi and Claude Code plugin code paths.
It is a holding package for the DRY extraction in `doc/planning/dry-pi-plugins-claude-code-plugin.md`.
Long-term generic module splits are tracked in GitHub issue #276."
The held package still exists with its four source modules,
and its consumers are still the harness plugins and `session-discovery`.
The owner must decide whether the issue's trigger
(a non-harness consumer or a package that hides distinct concepts)
has arrived and which purposeful package names to create;
the split and consumer migration then span the new packages and the listed consumers.

## Issue 297: pin matrix runtime installers and container images

**holds and large.**
The installers are still unpinned:
`package/test-harness/core-matrix/src/runtime.ts:44-45` runs `curl -fsSL https://bun.sh/install | bash` and
`curl -fsSL https://deno.land/install.sh | sh`,
`container.ts:329` still appends `:latest` to an untagged distro,
and `distro.ts:86-107` runs current repository package updates.
For images the owner decided otherwise in `doc/decision/container-base-distro.md`:
"On pinning:
'Must be latest,
since if an upstream OS update breaks us,
we are doing something wrong and we'd have to fix it immediately.'
Base images carry no version tag and no digest;
a build an upstream update breaks is a bug to fix at once,
never a reason to pin."
That part of the issue is overtaken by that decision.
What remains is the Bun and Deno installer pinning and verification;
the owner must decide whether those runtime versions come from `chromapm.lock.json`
(`bun` is present there and `deno` is not) and approve their verification and rotation process,
then the install commands and tests change.

## Issue 372: Rust explicit returns for clippy::implicit_return = deny

**holds and large.**
The fleet still denies `implicit_return`:
45 crate `Cargo.toml` files carry `implicit_return = "deny"`,
including `package/music-player/desktop-app/Cargo.toml:12`,
and recent commits continue the migration,
such as `fd2b0f774c6` on 2026-12-16 and `fe4e25bfab5` on 2026-12-15.
`doc/planning/cargo-toml-file-enforcer.md:166-171` records the fleet-wide
enforcement and calls the migration a separate tracked task,
and the 2026-12-15 audit at
`doc/audit/open-issues-outside-the-review-of-2026-10-31-read-against-the-tree-2026-12-15/part-03-of-12.md:330-340`
still finds it open.
The owner must first decide whether the hard fleet-wide deny gate stays
while issue 469 settles its agent-facing policy,
and which crate and CI targets define completion;
the explicit-return pass then spans the remaining crates.

## Issue 398: define the repository idiom for .conformance sidecar packages

**holds and large,
with sidecar placement settled.**
The three conformance arrangements now all sit in sidecar packages:
`package/css/core-edit.conformance`,
`package/jsonc-edit/core-ts.conformance`
and `package/toml-edit/core.conformance`,
the last created on 2026-12-17 when the TOML adapters moved out of `package/toml-edit/core/src/conformance`.
Rule `SBS` settles the sidecar place;
`doc/planning/conformance-sidecars-today-and-what-to-equalize.md`
records what each package does today and what to equalize.
No idiom document exists in `doc/decision/`
and no entry in the questions file settles the remaining choices;
`doc/handover/css-edit.md:245` records that the idiom was undefined
and issue 398 was filed,
and the 2026-12-15 audit at
`doc/audit/open-issues-outside-the-review-of-2026-10-31-read-against-the-tree-2026-12-15/part-03-of-12.md:371-383`
found no idiom document at that date.
The owner must first decide the remaining open choices
(external corpus policy and divergence records,
fast-check amplification,
naming and task conventions,
and a coverage floor),
then align the parser packages.

## Issue 423: enable the extracted readonly effect rules after remediation

**holds and large.**
`package/config/oxlint/src/rule/restriction.ts:187`,
`:191` and `:195` still set `no-readonly-parameter-mutations`,
`no-opaque-parameter-effects` and `no-invalid-parameter-effect-contracts` to `off` with comments pointing at issue 423.
The owner's recorded decision in `doc/handover/prefer-readonly-diagnostic-split.md` says:
"The final shared Oxlint configuration must contain all three rule entries.
Only `prefer-readonly-parameter-types` remains enabled at `error` initially.
The projected-readonly-capability correctness rule and unresolved-effect audit rule must be set to `off`
because the full workspace is not ready for them."
That stands.
The issue's own dependencies remain open:
issue 427's observer-return retention and issue 453's remainder.
The owner must first settle whether extracted rules need no-disable guards
and approve the stable workspace fingerprint and any acceptance entries;
the remediation and severity flip then span the workspace and the shared config.

## Issue 427: foreign provenance through map callbacks and related defects

**holds and large.**
The investigation's implementation increments landed in commits `3ef6fed29`,
`b2078262d` and `f850dd98f`,
covering persisted omission identities,
structured writable-path ownership,
external declaration guidance,
local producer attribution,
position-aware foreign collection observers,
and cold,
warm and worker fingerprint parity.
The issue remains open for the remainder also recorded in issue 453:
`package/oxlint-plugin/prefer-readonly-parameter-type/src/prefer-readonly-parameter-types/`
at `effect-element-application.ts:123-135`
still records an observer's returned receiver state as opacity on the receiver,
so identity observers produce unnamed-call opacity diagnostics,
and `flat` lacks collection-specific guidance;
issue 423's rollout waits on the same work.
The rule maintainer must first settle the retention relation's shape
and its persisted provenance,
and the owner must confirm whether issue 423 waits for it;
the changes then span the summary model,
element applications,
cache serialization,
diagnostics and unit tests.

## Checks and commits

- `task-run //package/dependency-catalog/cli-tighten:build` was attempted
  before lint.
  `task-run` handed it to `mise run` because the package has no `task.ts`,
  and mise exited 1 with "no task //package/dependency-catalog/cli-tighten:build found".
  The package's `mise.toml` declares no build task,
  so no build exists to run;
  this is a check that did not run,
  not a failed build.
- `task-run //package/dependency-catalog/cli-tighten:lint` exited 0 and printed "Found 0 warnings and 0 errors."
  before any edit;
  the task made no code edit,
  so there is no after state.
  Its output is kept at `keep/cli-tighten-build-lint.log`.
- No code or test changed,
  so there was no before-and-after test run
  and no guard was removed to show red under rule GFP.
- The report is added by commits on the run's branch.
- The repository markdown linter first reported `markdown/semantic-line-breaks` errors and
  `markdown/semantic-line-breaks-at-no-boundary` warnings on the draft report;
  `monochromatic-lint --fix-content` edited the report and a rerun exited 0.
  Both logs and the before-fix copy are in `keep/`.
- No process or `systemd-run` scope started by this run is left.
- Left out:
  no issue comment was posted,
  no release was made,
  `doc/decision/` was not edited,
  paused packages were not audited for issue 215,
  no full clippy sweep was run for issue 372
  (recent commits and the 2026-12-15 audit were used),
  and the catalog-tighten container matrix was not run
  because it needs podman and network
  and the issue's status does not depend on it.
- Disagreement with the 2026-12-15 audit:
  issue 259 is settled as done because its lint now passes,
  issue 249 is overtaken by the mise-free CI decision rather than holding,
  issue 297's image pinning is overtaken by the owner's latest-image decision rather than merely holding in part,
  and issue 244's surviving wish is small because the named readers are gone.

## One line for each issue

- **215** holds and large audit blocked on owner ruling for numeric sentinels
- **221** holds and large no rust-version and owner must pick the MSRV floor first
- **241** holds and large old headings remain and maintainer re-audits constraint 4
- **244** holds and small readers gone and eight files add the literal-default masking rule
- **249** overtaken by mise-free CI decision and Pants takes the tasks
- **259** done cli-tighten lint passes and handover records the work finished
- **260** holds and large pnpm-only reader and owner must lift pause for Bun
- **261** holds and large no Yarn reader and owner must lift pause and provision Yarn
- **262** holds and large no Deno reader and owner must lift pause and provision Deno
- **263** holds and large no vlt support and owner must decide whether vlt enters the toolchain
- **275** holds and large no MCP artifact proxy and owner must decide whether to build it
- **276** holds and large README calls text-scan a holding package and trigger is unmet
- **297** holds and large owner requires latest images and installers stay unpinned
- **372** holds and large deny gate stays and owner must settle policy
- **398** holds and large sidecars stand at .conformance and owner must settle the remaining idiom choices
- **423** holds and large three rules still off and owner must settle guards and acceptance
- **427** holds and large increments landed and retention opacity remains under 453
