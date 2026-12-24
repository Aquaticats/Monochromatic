# `@monochromatic-dev/config-pnpr`

Deployment of the private pnpr npm registry at `https://pnpr.c.aquati.cat/`,
which serves `@monochromatic-dev` workspace packages that are not public-release quality.
Design and rationale:
[`doc/decision/private-npm-registry.md`](../../../doc/decision/private-npm-registry.md).

## Install from the registry

Reads are anonymous.
Route only the scope to pnpr;
every other package keeps coming from npmjs,
because pnpr proxies nothing.

```ini
# .npmrc
@monochromatic-dev:registry=https://pnpr.c.aquati.cat/npm/~monochromatic-dev/
```

That route is the `0.1.0-alpha.16` surface
(moved 2026-10-21 from `@monochromatic-dev:registry=https://pnpr.c.aquati.cat/~monochromatic-dev/`,
the `0.1.0-alpha.11` root surface);
see "To move to a newer pnpr" and
[`doc/troubleshooting/pnpr-base-move.md`](../../../doc/troubleshooting/pnpr-base-move.md).

pnpm 11 and later hold back versions younger than `minimumReleaseAge`,
so exclude the scope or a fresh publish stays uninstallable for a day:

```yaml
# pnpm-workspace.yaml
minimumReleaseAgeExclude:
  - '@monochromatic-dev/*'
```

`@monochromatic-dev/config-typescript` sets `types: ["node"]`,
so a project extending it also installs `@types/node`;
without it `tsc` stops with `TS2688: Cannot find type definition file for 'node'`.

Through this route,
versions that exist only on npmjs (older `module-logger` and `module-fs-path` releases,
`@monochromatic-dev/mcp-nvim`) are not installable.

## Files

- `Containerfile`:
   starts from the digest-pinned upstream `ghcr.io/pnpm/pnpr:0.1.0-alpha.17` image,
   bakes in `config.yaml`,
   and disables the install-accelerator surface.
   Alpha.17 includes the GitHub Actions discovery fix that previously required the `ghcr.io/aquaticat/pnpr` fork.
   The isolated GitHub workload check passed in run `41941248129`.
- `compose.yaml`:
   the Coolify Docker Compose resource.
   It publishes `127.0.0.1:7677` for the host's Caddy,
   requires `PNPR_SECRET` from Coolify,
   and keeps storage in `pnpr-readable-registry-storage`.
   The previous `pnpr-registry-storage` volume stays declared and untouched for rollback.
   Recovery follows the owner's choice to rebuild and republish current versions.
- `config.yaml`:
   generated and checked by this package
   (`src/generated-config-sync.ts`,
  command line `src/generate-config.ts`).
   Run `pants --no-pantsd export-codegen //package/config/pnpr:generate.config` after adding,
    removing,
    or changing the entry points of a workspace package;
   file-enforcer does not write this file.
   `pants --no-pantsd export-codegen //package/config/pnpr:check.config` writes nothing and exits non-zero,
   naming the file and every package that differs,
   when the checked-in file is not what the generator renders.
   Never edit it by hand.
- `src/build-image.ts`:
   builds the local registry image with the bounded podman arguments from
   `src/container-arguments.ts`.
   The Pants `build.image` target starts this script:
   `pants --no-pantsd export-codegen //package/config/pnpr:build.image`.
- `src/start-image.ts`:
   runs the locally built image on `127.0.0.1:17677` with the bounded resources;
   `start:image` depends on `build:image` and starts this script.

## Which packages publish

`generatePnprConfig` (selection in `selectPnprPublishedNames`,
`src/generated-config-selection.ts`,
entry analysis in `src/generated-config-entry-points.ts`) lists every workspace package that:

- is outside `package/test-fixture/`,
- still has something to import or run after publishing:
  pnpm hoists `publishConfig` overrides for entry fields (`exports`,
  `bin`,
  `main`,
  `module`) onto the packed manifest,
  so selection reads those effective fields,
  `./ts` export subpaths are stripped,
  and each remaining export entry is judged by its targets rather than its key:
  a target that is not TypeScript source is loadable,
  while a TypeScript source target counts only when stripping its types leaves no runtime code
  (a type-only module TypeScript can still consume from `node_modules`),
  with `main`,
  `module`,
  or `bin` used when no such export remains,
- and is not in `PNPR_EXCLUDED_PACKAGES` (`src/generated-config-settings.ts`),
   the reviewed exclusion list with one reason per package.

A package with export entries that leave only runtime TypeScript source does not publish,
and selection logs a warning naming the package and each such entry with its targets.

`PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS` in the same file records the reviewed packages that still publish
without TypeScript-source commands they name,
each with its command words and reason.
A dropped command missing from that record refuses the publish,
and a record entry that no longer fits its package fails the package's unit suite.

The list doubles as pnpr's OIDC trust list,
because pnpr accepts only exact package names for workload publishing.
The reviewed exclusions include `@monochromatic-dev/intellij-plugin-islands-black`,
a JetBrains theme JAR that no workspace package imports and whose manifest entry points exist only
so its own unit tests read the built bundle.
This package has no entry points,
so it never publishes itself.

## Publishing

`.github/workflows/pnpr-publish.yml` runs `pants --no-pantsd export-codegen //package/config/pnpr:publish`
on pushes to `main` that change a manifest,
`config.yaml`,
the script,
or the workflow.
An enabled `mono/changed-package-version-bump` policy writes raised versions into registry package manifests on `main`,
which triggers this same workflow,
so no separate automatic-version path is needed.
The concurrency group keeps one publish running and lets a newer push replace an older queued run;
the latest run reads every manifest and publishes every missing version.
`src/publish-missing-versions.ts` then:

1.   reads the trusted names from `config.yaml`,
2.   reads each package's published versions anonymously,
3.   probes each missing package name in the running registry before any build:
      a malformed publish body with a workload credential answers HTTP 400 for a name the loaded
      `config.yaml` trusts and HTTP 403 for one it does not,
      so a refused name is reported before the first build,
      the other missing versions publish first,
      and the refused name is retried until the redeploy window closes without building or packing
      it (a dry run has no credential and skips the probe),
4.   builds (`pants --no-pantsd export-codegen //<dir>:build` when the committed `BUILD` declares `build`;
      the `BUILD` file is read as Starlark to decide that,
      so a package whose `BUILD` does not parse fails with a diagnostic
      instead of publishing a tarball without its `dist`,
      as does a package whose manifest points at built files while `BUILD` declares no build target),
      packs with pnpm,
      rewrites the packed manifest for every missing version in dependency order
      (refusing before upload when every command in `bin` names TypeScript source and none would remain,
      unless the package and every dropped command are in `PNPR_PUBLISHED_WITHOUT_TYPESCRIPT_COMMANDS`,
      naming the package,
      its commands,
      the built file the manifest should name,
      and that record as the second way out;
      and printing each command dropped when another command remains or that record accepts going without it),
      and inspects the rewritten archive:
      a tarball whose packed manifest names an absent `exports`,
      `main`,
      `module`,
      `types`,
      `typings`,
      or `bin` target,
      or whose packed manifest still exports the `./ts` source subpaths,
      fails before upload,
5.   runs the package's own tests (see "Tests before upload"),
6.   publishes each tarball with a fresh OIDC workload token,
      moving `latest` only forward (older versions get `backfill`).

A failed package fails the run and blocks its dependents.
The job sets `pnpm_config_dedupe_direct_deps=false`,
because pnpm 12.3.4 ignores the `--config.` form
(`doc/troubleshooting/pnpm-pack-dedupe-direct-deps.md`).
After packing and before upload,
`.github/workflows/npm-publish.yml` runs `pants --no-pantsd export-codegen //package/config/pnpr:inspect.tarballs`,
so a public release refuses the same missing entry target,
and then runs `pants --no-pantsd export-codegen //package/config/pnpr:smoke.tarballs`,
which installs every packed tarball into a disposable consumer outside the workspace,
imports each runtime export subpath,
and runs each bin with `--help`,
so a tarball that cannot be consumed from outside the workspace fails before upload.

Run a named subset from **Actions**,
**pnpr-publish**,
**Run workflow**,
with a comma-separated **only** input.
Locally,
`PNPR_REGISTRY_ORIGIN`
and `PNPR_PUBLISH_ONLY` point the same script at a test registry;
`PNPR_PUBLISH_TOKEN` is read from the environment or the repository's encrypted `.env.local.json`
through `@monochromatic-dev/env-local-json-core`;
`pants --no-pantsd export-codegen //package/config/pnpr:publish.dry-run` builds,
packs and tests without publishing or probing trust.

The workflow's `rebuild_check` input runs that same build,
pack and test path against an empty disposable registry.
Its `verify_image` input tests a digest-pinned image with real GitHub workload credentials
and an isolated trust configuration.
That check also exercises anonymous-write refusal,
off-target workload refusal,
and exact archive download.
Neither mode publishes to production.

These rewritten workflow lines have not run in GitHub Actions yet,
so the next real release tries them:
`pants --no-pantsd export-codegen "//package/$NPM_PACKAGE:build"`,
`pants --no-pantsd export-codegen "//package/$NPM_PACKAGE:test.unit"`,
`pnpm --filter "./package/$NPM_PACKAGE" pack --pack-destination "$NPM_PACK_DIR"`,
`pants --no-pantsd export-codegen //package/config/pnpr:inspect.tarballs`,
`pants --no-pantsd export-codegen //package/config/pnpr:smoke.tarballs`,
`npm publish "$NPM_PACK_DIR"/*.tgz --access public --provenance --registry=https://registry.npmjs.org`,
`pants --no-pantsd export-codegen //package/config/pnpr:publish`,
and `pants --no-pantsd export-codegen //package/config/pnpr:publish.dry-run`.
Locally,
the build,
test,
pack,
inspect and smoke invocations ran for `fs-path/core`;
the npm publish line and the pnpr publish and dry-run lines were not run,
because they publish or build against a registry.

## Tests before upload

A version is uploaded only after the package's own tests pass on the files just built.
Only packages about to be published are tested.

-   The task is `test.unit` in the package's `BUILD`,
    or `test` when there is no `test.unit`.
    Other test targets (`test.integration`,
    `test.container`,
    `test.browser` and the like) do not run here.
-   An `adhoc_tool` target runs with `pants export-codegen` and a `run_shell_command` target with `pants run`,
    because `export-codegen` on the second kind runs nothing and exits 0.
    A test target of any other kind holds its package back.
-   A test task builds nothing itself,
    so the publisher first builds what the tests need from other workspace packages:
    the runtime dependencies the package's built files load,
    and the dependencies its sources reach by a relative path into their `dist`.
-   A package whose tests fail is not published.
    Neither is any package depending on it through `dependencies`,
    `peerDependencies` or `optionalDependencies`:
    installing that one would ask the registry for a version it does not have.
    Every other package still publishes,
    and the run ends red,
    naming each held-back package and each failing test.
-   A package that declares no test,
    or whose test task runs no test file,
    is published,
    with a warning starting `<package name>: untested:`.
-   The next run publishes a held-back version once its tests pass.
    A push starts a run only when it changes a manifest,
    `config.yaml`,
    the publisher or the workflow;
    after a fix that changes none of these,
    start the workflow by hand.

## Pants task environment declarations

`package/config/pnpr/package.json` lists the environment names Pants copies into the package's tasks,
because a generated `BUILD` target receives only its `extra_env_vars` names.
`inspect:tarballs` and `smoke:tarballs` declare `NPM_PACK_DIR` and `RUNNER_TEMP`
for the packed-tarball locations the workflow and runner provide.
`publish` and `publish:dry-run` declare `PNPR_PUBLISH_ONLY`,
`PNPR_REGISTRY_ORIGIN`
and `pnpm_config_dedupe_direct_deps`
for the workflow's filters,
registry origin and pnpm setting.
`FORBIDDEN_STRINGS_RULES`,
`PNPM_CONFIG_STORE_DIR`,
`SLINT_EMIT_DEBUG_INFO`
and `SLINT_ENABLE_EXPERIMENTAL_FEATURES` are repository task settings that the existing package tasks already declare.
`PNPR_PUBLISH_TOKEN` is not in that list:
`src/publish-steps.ts` reads it from the environment or the repository's encrypted `.env.local.json`
through `@monochromatic-dev/env-local-json-core`.
`ACTIONS_ID_TOKEN_REQUEST_TOKEN` comes from the GitHub Actions job minting an OIDC request bearer
for its `id-token: write` permission,
so no stored copy exists in `.env.local.json` for the program to read.
`ACTIONS_ID_TOKEN_REQUEST_URL` comes from the GitHub Actions job assigning its OIDC request endpoint
beside that bearer,
so no stored copy exists in `.env.local.json` for the program to read.

## Deploy and operate

Deployment steps live in [`doc/runbook/deploy-pnpr-registry.md`](../../../doc/runbook/deploy-pnpr-registry.md).
Coolify watches `config.yaml`,
`Containerfile`,
and `compose.yaml` under `package/config/pnpr/`.
Changes to those files on `main` trigger deployment.
If `pnpr-publish` answers a package name that `config.yaml` lists with HTTP 403 `E403`,
the running registry still holds an earlier `config.yaml` or its deployment failed:
[the redeploy runbook](../../../doc/runbook/redeploy-pnpr-registry-after-config-change.md)
checks the deployment and republishes the missing version,
and [the diagnosis](../../../doc/troubleshooting/pnpr-config-change-not-redeployed.md) records why.

The alpha.17 upgrade keeps the existing `/npm/~monochromatic-dev/` consumer URL.
It changes the generated registration field from `max_users` to `maxUsers`
and uses a fresh store because alpha.17 cannot read alpha.16's package paths.
The alpha.16 `upgrade-storage` command is absent from alpha.17.
The historical procedure in the runbook applies only to the alpha.11-to-alpha.16 move.

The owner selected repairing publishing and rebuilding current versions before this cutover.
The old volume remains available with the old image for rollback.
Rebuilt archives can differ from archives recorded in existing consumer lockfiles;
archive preservation was not the selected recovery path.
The upgrade assessment and verification record live in
[`doc/planning/pnpr-alpha17-upgrade.md`](../../../doc/planning/pnpr-alpha17-upgrade.md).

Future image changes require reviewing the release's configuration and storage format,
testing the pinned image with `verify_image`,
and verifying the selected storage transition before deployment.
Alpha.17 leaves public metrics disabled unless explicitly configured,
so the old `/-/metrics` version probe is not a deployment health check.

## Local check

```bash
# package/config/pnpr
pants --no-pantsd export-codegen //package/config/pnpr:start.image
curl http://127.0.0.1:17677/-/ping
```

A local container cannot complete an OIDC publish,
because GitHub issues workload tokens only inside Actions;
unauthenticated and malformed-token publishes return HTTP 401.
The local registry container and its image build take their memory,
CPU,
process and disk-weight limits from `@monochromatic-dev/container-limit-core` through `src/container-arguments.ts`;
the disk weight is left out with a note on standard error where the machine's control groups offer no `io.weight`.
