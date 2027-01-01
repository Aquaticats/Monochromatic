# @monochromatic-dev/test-harness-core-matrix

Test matrix runner.
Runs test files across a cartesian product of OS,
user context,
and JS runtime using podman containers or directly on the host.

## Usage

```ts
import { matrix, } from '@monochromatic-dev/test-harness-core-matrix';

await matrix({
  os: ['container:cachyos', 'container:ubuntu',],
  user: ['root', 'user',],
},);
```

This replaces manual container orchestration loops with a single function call.
The package handles container lifecycle,
prerequisite installation,
runtime setup,
user creation,
and result collection via `describe`/`it` from `@monochromatic-dev/test-harness-core`.

## API

### `matrix(options)`

Generates a cartesian product of `files x os x user x runtime`,
filters out excluded combinations,
and executes each via the appropriate backend.

All combinations run concurrently by default.
Each cell runs in its own container or host process.
Host cells run as the current user in the checkout.
Container cells bind-mount the monorepo read-only at `/workspace`,
so no cell can change the tree it started from;
each container has its own writable filesystem,
including `/tmp` and `$HOME`,
for fixtures and runtime installs.

**Parameters:
**

- **`os`** (required):
   array of OS specifications with protocol prefix.
  - `container:`:
     podman container (e.g. `'container:ubuntu'`,
     `'container:cachyos'`)
  - `host:`:
     run directly on the host,
     no container (e.g. `'host:'`)
  - `vm:`:
     reserved for mvm,
     not yet implemented

- `files`:
   array of file paths to execute inside each environment.
  Defaults to discovering `*.unit.matrix.test.ts` recursively below the current directory.

- `user`:
   array of user contexts.
   `'root'` runs as root,
  `'user'` creates a non-root user named `testuser` with passwordless sudo.
  Defaults to `['root']`.

- `runtime`:
   array of JS runtimes to install.
  Supported:
   `'bun'`,
   `'deno'`,
   `'node'`.
   Defaults to `['bun']`.
  `'deno'` runs cells with `--allow-all`,
  granting full filesystem,
  network,
  and process permissions,
  on host cells as well as in containers.
  `'node'` is installed from the artifact row the repository's lock records for the host's platform,
  checked against that row's SHA-256,
  so the version comes from the lock at run time.
  The lock is read from `chromapm.lock.json`.

- `exclude`:
   array of partial match objects to exclude from the cartesian product.
  All specified fields must match for a combination to be excluded.
  Each field accepts an exact value or a predicate function.

- `concurrency`:
   maximum number of combinations to run concurrently within one file's suite.
  Defaults to `4`.
   It is passed to each per-file `describe`;
   the root `describe` caps concurrent file suites
   at `DEFAULT_CONCURRENCY` from `@monochromatic-dev/test-harness-core`,
   so simultaneous executions can exceed `concurrency` across files.
   Must be a positive integer.

  Set to `1` to run each file's combinations sequentially.

- `timeout`:
   maximum number of milliseconds one combination's process may run before it is killed.
  Defaults to no time bound.
   A cell that outlives the bound is killed with `SIGKILL` and fails the matrix with an error naming the bound.
   Must be a positive integer when set.

## Concurrency

All combinations launch concurrently (one podman container or host process each).
`concurrency` (default 4) is passed to each per-file `describe`,
whose `p-limit` cap from `@monochromatic-dev/test-harness-core` bounds that file's cells;
the root `describe` caps concurrent file suites
at its own `DEFAULT_CONCURRENCY` from `@monochromatic-dev/test-harness-core`,
so executions can exceed `concurrency` across files.
Host cells run as the current user in the checkout.
Container cells share its read-only view at `/workspace`
and write only inside their own container filesystem.

For large matrices,
increase or decrease `concurrency` to match available resources:

```ts
await matrix({
  os: ['container:cachyos', 'container:ubuntu', 'container:alpine',],
  user: ['root', 'user',],
  runtime: ['bun', 'deno', 'node',],
  concurrency: 8,
},);
```

## Protocols

### `container:`: podman containers

Runs test files inside ephemeral podman containers.
Handles prerequisite installation,
runtime installation,
and user creation.

```ts
await matrix({
  os: ['container:cachyos', 'container:ubuntu',],
  user: ['root', 'user',],
  runtime: ['bun',],
},);
```

To run a Node package's `*.unit.matrix.test.ts` files,
select the `node` runtime:

```ts
await matrix({
  os: ['container:cachyos', 'container:ubuntu',],
  user: ['root', 'user',],
  runtime: ['node',],
},);
```

The node runtime changes to `/workspace`
and installs the release the mounted repository's lock records for the host's platform:
`jq` reads that platform's `linux-<arch>` artifact row out of the lock,
the archive is fetched and its SHA-256 checked against the same row,
and it is extracted under `$HOME/node`.
The lock is `chromapm.lock.json`.
this package hardcodes no Node version.

Test files execute as `$HOME/node/bin/node --import=<preload> <file>`,
with no package manager in the path.
The preload is `package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts` of the mounted checkout,
so a node cell fails when its test file ends with status 0 without having run a test.
Bun and deno cells,
and `host:` cells,
do not load it.

Node's official Linux builds require glibc and `libatomic`.
Before installing Node the runner installs the distro's atomic library and `jq`
(`libatomic1` and `jq` on apt,
`libatomic` and `jq` on dnf,
`gcc-libs` and `jq` on pacman,
which covers both Arch and CachyOS).
Alpine is rejected for the node runtime
because its musl libc cannot load the glibc Node builds.

The runner installs only Node;
package-specific tests install tools such as `sops` and `age` themselves,
from the release each one's row of the mounted lock records,
checking the archive against that row's SHA-256.
A checkout without `chromapm.lock.json` fails the install at the `jq` read
rather than fetching a version it resolved ad hoc.

### `host:`: direct execution

Runs test files directly on the host machine.
No container,
no prerequisite installation,
no user creation.
The specified runtime must already be installed and available on PATH.

The `user` axis still generates combinations (for labeling and matrix completeness) but does not affect execution;
the process runs as the current user.
Use `exclude` to filter out inapplicable user combinations.

```ts
await matrix({
  os: ['host:',],
  user: ['root', 'user',],
  runtime: ['bun',],
  exclude: [
    {
      os: 'host:',
      user: function notUser(user,): boolean {
        return user !== 'user';
      },
    },
  ],
},);
```

### Mixing protocols

Container and host entries can coexist in the same matrix:

```ts
await matrix({
  os: ['host:', 'container:cachyos', 'container:ubuntu',],
  user: ['root', 'user',],
  runtime: ['bun',],
  exclude: [
    {
      os: 'host:',
      user: function notUser(user,): boolean {
        return user !== 'user';
      },
    },
  ],
},);
```

This runs 5 combinations:
1 host (user/bun) + 4 container (2 OS x 2 users).

## Supported distros

The package manager is detected from the distro name:

- apt:
   ubuntu,
   debian
- dnf:
   fedora,
   centos,
   rhel,
   rocky,
   alma
- apk:
   alpine
- pacman:
   arch,
   cachyos

### Container images

A distro name becomes the image reference `<distro>:latest`
(`ubuntu` runs `ubuntu:latest`,
`fedora:39` runs `fedora:39`).
`cachyos` is the exception:
it runs the CachyOS image for the host CPU level,
chosen once when `matrix()` starts (see "CachyOS base image selection").
`cachyos:<tag>` is an explicit choice:
it runs `docker.io/cachyos/cachyos:<tag>`,
the plain image,
and skips the CPU-level choice.

`cachyos` is the repository's primary matrix target:
list `'container:cachyos'` first in the `os` array,
and keep the other distros to test portability.

```ts
await matrix({
  os: ['container:cachyos', 'container:ubuntu',],
  user: ['root', 'user',],
},);
```

Fedora was dropped from the repository's own matrices on 2026-10-29 (its package mirrors were too slow to test against).
The `fedora` and other `dnf` distro mappings stay,
so an explicit `'container:fedora'` still resolves to `fedora:latest` and `dnf`.

The package picks no default `os`:
the option is required,
so each consumer chooses its own list.

A `container:cachyos` cell is a pacman test,
so on a host that is not x86-64 `matrix()` throws `NoAlpineVariantError` before running anything.
List `container:alpine` explicitly in the portability rows instead.

## CachyOS base image selection

Per the owner's 2026-10-29 decision (`doc/decision/container-base-distro.md`),
containers this repository builds start from the most optimized CachyOS image the host CPU runs,
unpinned.
`resolveBaseImage` picks it:

- `docker.io/cachyos/cachyos-v4:latest` when the glibc loader reports `x86-64-v4 (supported, searched)`
- `docker.io/cachyos/cachyos-v3:latest` when it reports `x86-64-v3 (supported, searched)` and not v4
- `docker.io/cachyos/cachyos:latest` otherwise,
  including when the loader is missing or prints no levels
  (the reason is logged at warn level)
- `docker.io/library/alpine:latest` when `process.arch` is not `x64`
  and the caller says its image has an Alpine variant;
  without one,
  `NoAlpineVariantError` names the image and says no Alpine variant exists

Docker Hub has no v2 image.
The package writes no Alpine Containerfiles:
a caller that passes `alpineVariant: true` owns its Alpine build.

```ts
import {
  cachyosBuildArguments,
  resolveBaseImage,
} from '@monochromatic-dev/test-harness-core-matrix/ts';

// \{ image: 'docker.io/cachyos/cachyos-v4:latest', kind: 'cachyos-v4', reason: '...' \}
const resolution = await resolveBaseImage({ imageName: 'terminal', alpineVariant: false, },);

// ['--build-arg', 'CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest']
const args = await cachyosBuildArguments({ imageName: 'terminal', alpineVariant: false, },);
```

A Containerfile declares `ARG CACHYOS_IMAGE` before its `FROM ${CACHYOS_IMAGE}`.
`resolveBaseImage`,
`detectCachyosLevel` and `readLoaderOutput` take injected architecture,
loader output and logger,
so every branch is testable without depending on the host.

Shell callers use the `cachyos-image` bin:

```sh
podman build --build-arg "$(cachyos-image --image-name terminal --build-argument)" --tag terminal .
cachyos-image --image-name terminal --alpine-variant
```

It prints the image (or `CACHYOS_IMAGE=<image>` with `--build-argument`) on stdout,
sends the logged reasoning to stderr,
and exits 1 when no base image exists for the host,
2 for a usage error.

### How the CPU level is detected

The loader report comes from `/lib64/ld-linux-x86-64.so.2 --help`
(then `/lib/ld-linux-x86-64.so.2`),
the method of the [CachyOS repository installer][cachyos-repo-script]
(`check_supported_isa_level` greps `x86-64-v4 (supported, searched)` in the loader's `--help`),
which the [CachyOS wiki's optimized repositories page][cachyos-wiki-repos] documents as
`/lib/ld-linux-x86-64.so.2 --help | grep supported`.
The installer chooses its v4 repository on that line alone and its v3 repository otherwise.

The wiki page also warns that Intel 12th generation and newer CPUs may report v4 support
yet "cannot run AVX-512 instructions",
and says to treat them as v3.
The installer script does not act on that warning,
and neither does this package:
it follows the loader's report and adds no CPU model check,
so a host whose loader wrongly reports v4 would build and run the v4 image and fail at run time.

[cachyos-repo-script]: https://mirror.cachyos.org/cachyos-repo.tar.xz
[cachyos-wiki-repos]: https://wiki.cachyos.org/features/optimized_repos/

## Container builds that follow `chromapm.lock.json`

Containerfiles in this repository declare the tools they install themselves as build arguments with no default,
and their callers read the values from the lock through three commands that run from any directory below the lock.

These commands read `chromapm.lock.json` from the nearest enclosing project.
A malformed or unreadable lock stops the build.

- `locked-rust-toolchain --build-argument` prints `RUST_TOOLCHAIN=<name>`.
- `locked-tool-build-arguments zig` prints `ZIG_ARCHIVE_URL=<url>` and `ZIG_ARCHIVE_SHA256=<hash>` for the host's architecture;
  `locked-tool-build-arguments cargo-about` prints `CARGO_ABOUT_VERSION=<version>`;
  `locked-tool-build-arguments cargo-nextest` prints `NEXTEST_VERSION=<version>`.
  A missing lock,
  an unknown tool,
  or a host architecture with no Zig archive exits 1 and says so.
- `container-image-build-if-inputs-changed --image <name> --containerfile <file> [--base-image <name>]...
  [--bounding-flag=<flag>]... [--force] -- <podman build arguments>` builds the image when it is missing or its label
  `dev.monochromatic.image-build-inputs-sha256` differs from the digest of the build arguments and the ids of the base images.
  `--force` builds regardless,
  and `--bounding-flag` passes a CPU or memory limit that stays out of the digest.
  Exit status is 0 when the image is current or built,
  1 when the build fails,
  2 for a malformed command line.
  The build mounts a `pacman` wrapper at `/usr/local/bin/pacman`.
  When a mirror hands out a database list whose signature is invalid,
  or answers 404 or 572 for a package file or its signature,
  it moves the first `Server` line of each `/etc/pacman.d/*mirrorlist` file after the last one,
  adds two `--refresh` flags so the retry reads every database again from the new mirror,
  and retries up to `PACMAN_MIRROR_RETRY_COUNT` times,
  printing a line that says so.
  It leaves `SigLevel` alone and does not retry a full disk,
  a conflict,
  a target no repository holds,
  or any failure whose output names no mirror HTTP refusal;
  see [pacman mirror retry](../../../doc/troubleshooting/pacman-refresh-invalid-database-signature-does-not-try-another-mirror.md).

## Mounting the shared pnpm store

This repository installs with `storeDir` and `virtualStoreType: global` in `pnpm-workspace.yaml`,
so every entry in a `node_modules` folder is a symbolic link into `${HOME}/.local/share/pnpm/store`.
A container that mounts this checkout and nothing else cannot follow those links and fails every import of an installed
package with `ERR_MODULE_NOT_FOUND`,
which is why every container run of a JavaScript tool against the checkout takes
`pnpmStoreMountArguments()` and `--security-opt label=disable`.

- `pnpmStoreMountArguments({ home?, physicalStoreDirectory? })` returns one `['--volume', '<store>:<store>:ro']` pair
  per spelling of the store the checkout's links can name,
  and then one pair that puts the store below the container's root,
  at `/.local/share/pnpm/store` (`STORE_DIRECTORY_BELOW_CONTAINER_ROOT`),
  where a link of a `/workspace` or `/work` mount lands;
  at the host path the links land on the store as the host spells it
  ([the container note](../../../doc/troubleshooting/pnpm-symlinked-store-path.md#a-container-resolves-a-link-from-where-it-mounts-the-checkout-2026-12-06)
  explains why the two land in different places).
  A runner writes those relative links on every fresh install,
  so a cell that mounts the checkout at `/workspace` and only the home spelling resolves nothing:
  the env-local-json matrix failed every such run with
  `Cannot find package 'p-limit' imported from /workspace/package/test-harness/core/src/describe.ts`
  from 2026-11-07 to 2026-12-06.
  On a host whose home directory is a symbolic link the store also has a physical spelling,
  which the helper computes by resolving symbolic links in the home directory;
  equal spellings collapse to one mount;
  [the decision](DECISION.synchronous-canonical-home-in-pnpm-store-mount.md#context)
  says why the physical spelling needs a mount of its own.
- `STORE_DIRECTORY_BELOW_CONTAINER_ROOT` names where a link of a shallow mount lands,
  `/` followed by `STORE_DIRECTORY_FROM_HOME`,
  and names no home directory,
  so the cell's user does not decide whether it resolves.
- `pnpmStoreDirectory({ home? })` returns the home-relative spelling.
- `STORE_DIRECTORY_FROM_HOME` mirrors the `storeDir` setting,
  which this module cannot read without a synchronous filesystem call;
  `src/pnpm-store-mount.unit.test.ts` reads `pnpm-workspace.yaml` and fails when the two disagree.
- Locally imported task bodies take it by path,
  `package/test-harness/core-matrix/src/pnpm-store-mount.ts`,
  as they already take `package/container-limit/core/src/index.ts`.

## Supported runtimes

- bun:
   in containers,
   installed via `curl -fsSL https://bun.sh/install | bash`;
   on host,
   must be on PATH
- deno:
   in containers,
   installed via `curl -fsSL https://deno.land/install.sh | sh`;
   on host,
   must be on PATH
- node:
   in glibc containers,
   installed from the artifact row the mounted repository's lock records for the host's platform
   (`chromapm.lock.json`),
   with the archive checked against that row's SHA-256;
   on host,
   must be on PATH.
   Alpine is rejected because Node's official Linux builds are glibc-only.

## What the package handles per combination

### Container combinations

1. Detect package manager from distro name (cachyos becomes pacman)
2. `podman run --rm ... --security-opt label=disable -v ${monorepoRoot}:/workspace:ro ... ubuntu:latest sh -c "..."`
3. Inside the container:
   - Install prerequisites (curl,
      unzip,
      optionally sudo and bash)
   - Install runtime system libraries (for node:
     the distro's atomic library)
   - If `user` context:
      create non-root user with passwordless sudo
   - Install the selected runtime
   - Execute each file with the runtime
   - Fixtures and temporary files go in the container's own filesystem (`$HOME`,
     `/tmp`),
     never in `/workspace`
4. Report pass/fail through `describe`/`it` from `module-test`

### Host combinations

1. Spawn the runtime binary with the test file path
2. Report pass/fail through `describe`/`it` from `module-test`

## Errors

- `matrix()` throws when an axis (`os`,
   `user`,
   `runtime`) or an explicit `files` list is empty,
   when `concurrency` or `timeout` is not a positive integer,
   or when excludes leave no combination to run.
- `discoverTestFiles` throws `"No matrix test files (*.unit.matrix.test.ts) found in ${cwd}"`
  when no files match the default discovery glob and no explicit `files` option was provided.
- `matrix()` throws `"vm: protocol not yet implemented"` when any `os` entry uses the `vm:` protocol.
- `parseOs` throws when the OS specification is missing a protocol prefix or uses an unknown protocol.
- `detectPackageManager` throws when the distro name does not match any known distro.
- `runtimeDependencyCommand` throws for the `node` runtime on an `apk` (Alpine) image,
  naming the glibc requirement and the remedy (exclude node combinations or use a glibc distro).

## File naming convention

Inner test files are named `*.unit.matrix.test.ts`.
The standard `test.unit` Pants target discovers `*.unit.test.*` and skips these.
Test orchestrators discover them via the `files` option or default glob.

## Consumer example

Before (218-line orchestrator):

```ts
// mise.container-test.ts -- manual matrix, podman args, result collection
const MATRIX = [
  { image: 'ubuntu:latest', asRoot: true, preInstall: '...', },
  // ... 4 entries with duplicated install commands
];
for (const entry of MATRIX) {
  // build command, spawn podman, collect results...
}
```

After:

```ts
import { matrix, } from '@monochromatic-dev/test-harness-core-matrix';

await matrix({
  os: ['container:cachyos', 'container:ubuntu',],
  user: ['root', 'user',],
},);
```

## Excluding combinations

### Exact match

```ts
await matrix({
  os: ['container:cachyos', 'container:ubuntu', 'container:alpine',],
  user: ['root', 'user',],
  exclude: [
    { os: 'container:alpine', user: 'user', },
  ],
},);
```

This runs 5 combinations instead of 6,
excluding Alpine with non-root user.

### Predicate functions

Each field in an exclude entry accepts a function predicate
that returns `true` when the combination should be excluded:

```ts
await matrix({
  os: ['host:', 'container:ubuntu',],
  user: ['root', 'user',],
  exclude: [
    {
      os: 'host:',
      user: function notUser(user,): boolean {
        return user !== 'user';
      },
    },
  ],
},);
```

## Dependencies

- `@monochromatic-dev/test-harness-core`:
   `describe`/`it` for execution and reporting
- `@monochromatic-dev/logger-core`:
   tagged logger
- `nano-spawn`:
   process execution (podman and host runtimes)
- `@monochromatic-dev/fs-path-core`:
   Git checkout root detection
