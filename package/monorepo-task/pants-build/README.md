# @monochromatic-dev/monorepo-task-pants-build

Writes and checks `sandbox-deps.json`,
the manifest Pants sandbox setup reads to link workspace packages and store packages into a sandbox `node_modules`.

The committed Pants `BUILD` files are the repository's task definitions.
This package no longer compiles task files into `BUILD` files;
it keeps only the small manifest writer and checker that Pants sandbox tasks still need.

## What it does

The recordings use an invented workspace at `~/Projects/sandbox-demo` with the invented package `@invented/widget`.
The command typed in these recordings is `pants-build`,
the package's bin for `dist/final/node/generate.mjs`.

Rewrite `sandbox-deps.json` from `pnpm-lock.yaml`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/write-repaired-manifest-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/write-repaired-manifest-in-zsh-still-light.svg">
<img src="asset/readme/write-repaired-manifest-in-zsh-animated-light.svg" width="1024" alt="pants-build --write repairs the workspace path in sandbox-deps.json and a check then matches pnpm-lock.yaml.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/write-repaired-manifest-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/write-repaired-manifest-in-bash-still-light.svg">
<img src="asset/readme/write-repaired-manifest-in-bash-animated-light.svg" width="1024" alt="In bash: pants-build --write repairs the workspace path in sandbox-deps.json and a check then matches pnpm-lock.yaml.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/write-repaired-manifest-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/write-repaired-manifest-in-fish-still-light.svg">
<img src="asset/readme/write-repaired-manifest-in-fish-animated-light.svg" width="1024" alt="In fish: pants-build --write repairs the workspace path in sandbox-deps.json and a check then matches pnpm-lock.yaml.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/write-repaired-manifest-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/write-repaired-manifest-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/write-repaired-manifest-in-pwsh-still-light.svg">
<img src="asset/readme/write-repaired-manifest-in-pwsh-animated-light.svg" width="1024" alt="In PowerShell: pants-build --write repairs the workspace path in sandbox-deps.json and a check then matches pnpm-lock.yaml.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

Check that `sandbox-deps.json` matches the manifest built from `pnpm-lock.yaml`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/check-stale-manifest-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-stale-manifest-in-zsh-still-light.svg">
<img src="asset/readme/check-stale-manifest-in-zsh-animated-light.svg" width="1024" alt="pants-build --check reports that sandbox-deps.json differs from the manifest built from pnpm-lock.yaml and exits 1.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/check-stale-manifest-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-stale-manifest-in-bash-still-light.svg">
<img src="asset/readme/check-stale-manifest-in-bash-animated-light.svg" width="1024" alt="In bash: pants-build --check reports that sandbox-deps.json differs from the manifest built from pnpm-lock.yaml and exits 1.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/check-stale-manifest-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-stale-manifest-in-fish-still-light.svg">
<img src="asset/readme/check-stale-manifest-in-fish-animated-light.svg" width="1024" alt="In fish: pants-build --check reports that sandbox-deps.json differs from the manifest built from pnpm-lock.yaml and exits 1.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/monorepo-task/pants-build/asset/readme/check-stale-manifest-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/check-stale-manifest-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/check-stale-manifest-in-pwsh-still-light.svg">
<img src="asset/readme/check-stale-manifest-in-pwsh-animated-light.svg" width="1024" alt="In PowerShell: pants-build --check reports that sandbox-deps.json differs from the manifest built from pnpm-lock.yaml and exits 1.">
</picture>
</a>

</details>

## Commands

```sh
# write sandbox-deps.json from pnpm-lock.yaml
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps
node package/monorepo-task/pants-build/src/generate.ts --write --sandbox-deps-only

# compare sandbox-deps.json with the manifest built from pnpm-lock.yaml
pants --no-pantsd run //package/monorepo-task/pants-build:check.builds
node package/monorepo-task/pants-build/src/generate.ts --check
```

`--root <path>` selects another repository root.
`write` and `check` are also accepted as the first word.
`--all` is accepted for compatibility with older callers and changes nothing.
`check` exits 1,
names `sandbox-deps.json` when it is missing or differs from the manifest built from the lockfile,
and names the task that writes it.

`builtFiles` in `monochromatic-git-policy-cli.config.jsonc` names
`write:sandbox-deps` for `/sandbox-deps.json` so the wrapper can rebuild the manifest after a merge conflict.

The built command is `dist/final/node/generate.mjs` (`pants-build`).

## The sandbox setup

`src/sandbox-setup.ts` is the first program of every sandboxed Pants step.
It links the dependencies `sandbox-deps.json` lists and then runs the step's command.

A store dependency is linked to the folder the checkout's own pnpm install links,
so the setup never lists the shared store,
where one package version can have thousands of folders
([why](../../../doc/troubleshooting/pnpm-global-virtual-store-keeps-an-entry-for-every-checkout-behind-a-link-override.md)).

### A package the install does not have

The install has a dependency when it links a folder for it,
and holds it,
with everything it depends on,
as the sandbox's `pnpm-lock.yaml` names it.
One it does not have is not linked,
and never replaced by another folder of the store.
The step goes on,
after one line on standard error:

```text
# what a step prints after a merge that brought a package, before its own output
sandbox setup: not linked, because the install of <checkout> does not have them as pnpm-lock.yaml names them: <name@version, ...>; run pnpm install in <checkout>
```

A step that loads such a package fails at its import.
Where a folder above an importer links another version of the name,
the importer gets a folder of that name that only throws,
so that the other version is not used in its place.
A step that succeeds without the package is cached like any other.
A checkout with no install at all refuses the step.

### Finding the checkout

The sandbox holds no path back to its checkout,
so the setup asks `/proc` for the working folder of the processes that led to it,
and takes the first build root among them that is not the sandbox.
It therefore needs Linux,
and a step started through `pants` from inside the checkout;
elsewhere the step is refused with those words.
No job on a macOS or Windows runner runs a sandboxed step,
and a test of `core-exec` keeps it so
([`no-mac-or-windows-job-runs-a-sandboxed-pants-step.unit.test.ts`](../core-exec/src/no-mac-or-windows-job-runs-a-sandboxed-pants-step.unit.test.ts)).

### What a step is cached by

No lockfile entry changes when the folder behind a `link:` override changes,
so `sandbox_root_inputs` of the root `BUILD` file lists the files of `package/pnpm-override`.
`src/sandbox-setup.unit.test.ts` fails when a package of the lockfile loads a file those patterns leave out.
The same test file counts,
under `strace`,
what the setup opens over a store with many folders of one package and over a store with one.

## BUILD task guards

Since 2026-12-19 the committed `BUILD` files are the task source and the task generator retired
([owner answer](../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md)).
The unit tests in `src/build-cache-scope.unit.test.ts` guard the committed targets:
every checkout-writing build,
Cargo,
generator and build-chain target must not use a cross-checkout `cache_scope="success"`,
and a stand-in package in two checkouts must write its built file in both.
The same test checks the committed targets whose responses stay cached across checkouts.

`src/pants-takes-no-file-that-a-build-writes.unit.test.ts` guards that Pants is given no file a build step writes
([decision](../../../doc/decision/pants-takes-no-file-that-a-build-writes.md)).
`pants_ignore` of the root `pants.toml` hides every `dist` folder,
and a list leaves out what a generator writes elsewhere.

- A task that runs in a sandbox takes a built folder from a step that copies it after the build,
  named like `dist_final_node_after_build`.
- A task that runs in the checkout reads the built file there.
  It keeps `cache_scope="success"` only when it builds that file first.
  A type check or Oxlint task builds nothing,
  so it has `cache_scope="session"` when its package imports a built file,
  and Pants answers it anew in every run.

The test names the list or the task,
the built file and what to do.
A new kind of build step is taken to write its package's whole `dist`
until `src/what-a-step-writes-fixture.ts` says otherwise.

`src/a-test-task-builds-what-its-tests-read.unit.test.ts` guards that every package whose unit tests import a file of its own build
runs a step in its `test.unit` task that writes that file first.
A finding names the package,
the test file and the line to add.
A package that cannot run its whole `build` target before its tests
is listed with its reason in `src/tests-that-read-their-own-build-fixture.ts`.

The root `BUILD`'s `external_inputs_package_<path with / as _>` targets are kept by hand too.
The push-checks `package-test-kinds` check
([`package-test-kinds-foreign-reads.ts`](../core-exec/src/package-test-kinds-foreign-reads.ts))
refuses a TypeScript unit test that names an undeclared tracked file of another package,
or an undeclared relative folder URL outside its package,
and prints the line to add to that package's target;
a path only named stands in `FOREIGN_READ_EXEMPTIONS` with its reason,
and a test that only names sample paths stands there as a test with the reason
`hands made-up changes to a selection`.
An excused test is still refused for a literal passed directly to a file-reading call.
A test that reads much of the repository stays in the unit suite;
its wide reads are not declared,
and it is named in `WIDE_REPOSITORY_READ_TESTS` with what it reads and who notices meanwhile:
each start of the suite and the nightly run,
which runs everything.
The `package-test-kinds` quick check runs only `repository-document-claims.unit.test.ts` on every push
([`package-test-kinds-quick-checks.ts`](../core-exec/src/package-test-kinds-quick-checks.ts)),
which takes under a second there and under three seconds with all tests moved there.

The root `//:check.files` target runs `file-enforcer check --outputs committed`,
so its gate judges only tracked generated outputs and ignores gitignored local outputs.
The gitignored files (the skill mirrors)
are per-checkout state,
written by `//:sync.files`,
the login watch and the session-start hooks.
A merge in a linked worktree therefore leaves the gate green without writing them,
while a drifted tracked generated file still fails the gate.

## The manifest

`sandbox-deps.json` records each lockfile importer's direct dependencies:

- a workspace dependency holds `kind: "workspace"` and its repository-relative target path;
- a store dependency holds `kind: "store"` and its locked version.

The manifest is built from `pnpm-lock.yaml` alone,
so it does not depend on an installed `node_modules` folder or on a store graph hash.
Pants sandbox setup reads the manifest,
links the packages,
and runs the wrapped task with the workspace bin folders on `PATH`.

`write:sandbox-deps` writes the manifest,
and the daily update's dependency group
runs it after the lock and install are final so the file lands in the same commit
as the lock.

## Checks

```sh
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:build
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:test.unit
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:lint.oxlint
pants --no-pantsd export-codegen //package/monorepo-task/pants-build:lint.types
```

## A check starts the builds it needs

Pants runs everything a check depends on before it asks whether the check has to run at all.
So a check depends on the files its builds read,
and its command begins with `src/build-what-a-check-needs.ts`
(`src/what-a-check-is.py` writes that for `needs=[":build"]`).
That program lets Pants run the build,
once for each run of Pants however many checks ask,
and prints nothing unless the build fails.

- The answers of a run lie in `$XDG_RUNTIME_DIR/builds-of-pants-runs/<process>-<start time>/`:
  for each build its output,
  its status and the lock that the one who builds holds (`flock`).
  The next run removes the folders of runs that are over.
- A build that failed is not tried again in the same run.
  One whose process was killed is.
- On 2027-01-02 eleven checks of four packages took 34 seconds when they had to run,
  and 2.6 when nothing had changed.

## Every check on one rented machine

`src/rent-a-machine-that-runs-every-check.ts` is the one step of `.github/workflows/checks-through-pants-test.yml`.
It fetches the results stored so far,
rents one large machine at Google with `mvm run-commit`,
hands it the results,
stores what comes back,
also after a red check,
and ends with the status of the checks.

On the machine `src/run-every-check-with-the-stored-results.ts` first installs what the checks need
(`package/monorepo-task/core-exec/src/give-a-machine-what-the-checks-of-all-packages-need.ts`,
from the lists of today's jobs)
and fetches the large files.
Then it lets Pants run every check whose files have changed since it last passed.

A push leaves out the checks marked `at_night`:
fuzz runs,
tests in containers and the tests of our safeguards,
each of which took up to an hour.
The run of each night starts them,
and it runs everything without the stored results.

## Lint suppressions

The runtime manifest helpers and their tests use scoped oxlint disable directives
for variable TSDoc,
per-line call formatting and method-signature style.
These files follow the earlier generator pattern:
a single-pass filesystem helper
whose local values are named by their role beside the code,
and the directives keep the source at the repository's 1000-line ceiling without changing what it does.
The type check and tests run without those directives.

The sandbox setup and the modules it imports make synchronous file calls
(`no-restricted-syntax/no-sync` is disabled in them):
the setup is one pass that has to finish before the step's command starts,
with nothing to run beside it.

Status:
unapproved and non-final;
updated for step 5 of [`doc/planning/the-end-of-mise.md`](../../../doc/planning/the-end-of-mise.md) and issue 7129.
