/**
 The image of a snapshot: its base image, its Containerfile, its build and the Git check.
 */
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { buildLimitArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

import {
  run,
  ScannerVerificationError,
} from './scanner-run.ts';
import {
  containerBounds,
  limits,
  podmanBuildEnvironment,
  scanner,
} from './snapshot-constants.ts';

/**
 Repository path of the resolver command that prints which CachyOS image this host's CPU runs, and the build argument a
 Containerfile reads it from.
 */
const resolverPath: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'test-harness',
  'core-matrix',
  'src',
  'bin',
  'cachyos-image.ts',
);

/**
 What the resolver names in its refusal when this host has no CachyOS image.
 */
const resolverImageName = 'forbidden-strings-cli-scanner-snapshot';

/**
 Build argument name a Containerfile reads its base from (`CACHYOS_IMAGE` in `package/cachyos-image/core`).
 */
const baseArgumentName = 'CACHYOS_IMAGE';

/**
 CachyOS image a Containerfile builds from without a build argument: the plain image every x86-64 CPU runs.
 */
const defaultBaseImage = 'docker.io/cachyos/cachyos:latest';

/**
 Every CachyOS image on its `latest` tag that the resolver may choose, one per CPU level.
 */
const cachyosLatestImages: ReadonlySet<string> = new Set([
  'docker.io/cachyos/cachyos-v4:latest',
  'docker.io/cachyos/cachyos-v3:latest',
  defaultBaseImage,
]);

/**
 Prefix of an image ID in `podman image inspect` output that is not part of the content-addressed ID.
 */
const digestPrefix = 'sha256:';

/**
 A base image this host holds and the arguments that hand its reference to a Containerfile.
 */
export type BaseImage = {
  /**
   Reference on the `latest` tag, such as `docker.io/cachyos/cachyos-v4:latest`.
   */
  readonly image: string;
  /**
   Content-addressed ID of the copy this host holds after the pull, without the `sha256:` prefix.
   */
  readonly id: string;
  /**
   `podman build` arguments that hand the reference to a Containerfile's `CACHYOS_IMAGE` argument.
   */
  readonly buildArguments: readonly string[];
};

/**
 A built image and the Git it carries.
 */
export type BuiltImage = {
  readonly image: string;
  readonly version: string;
};

/**
 Refuse a base image reference that is not a CachyOS image on its `latest` tag.

 `doc/decision/container-base-distro.md` forbids a base named by an image ID, a version tag or a digest: such a base
 builds only on the host that still holds that image, and an upstream update breaks us rather than a pin hiding it.

 @param base - the reference the resolver printed or a caller would start from

 @throws ScannerVerificationError when the reference is pinned or is not a CachyOS image

 @example
 ```ts
 assertCachyosLatestBaseImage('docker.io/cachyos/cachyos-v4:latest');
 ```
 */
export function assertCachyosLatestBaseImage(base: string): void {
  if (base.includes('@sha256:'))
    throw new ScannerVerificationError(`${base} carries a digest, and a base image carries no digest (doc/decision/container-base-distro.md).`);
  if (!cachyosLatestImages.has(base))
    throw new ScannerVerificationError(`${base} is not a CachyOS image on its latest tag; a base image carries no version tag or bare image ID (doc/decision/container-base-distro.md).`);
}

/**
 Ask the repository's resolver which CachyOS image this host's CPU runs, pull its `latest` tag, and report the reference,
 the ID this host holds and the build arguments that hand it to a Containerfile.

 A registry that cannot be reached is not a verdict on the copy this host already holds, so the build continues on that
 copy and says so; only a host that holds no copy at all is refused, which is the answer the linter's base helper
 (`package/linter/monochromatic-lint/bin/base-image.ts`) and the Git wrapper's gate base
 (`package/test-container/core/src/native-test-base.ts`) give for the same question.

 @returns the reference, the ID of this host's copy and the `--build-arg` argument a build reads it from

 @throws ScannerVerificationError when the resolver fails, answers a reference the record forbids, or the host holds no copy

 @example
 ```ts
 const base = await resolveBaseImage();
 ```
 */
export async function resolveBaseImage(): Promise<BaseImage> {
  /**
   The resolver's answer: the `CACHYOS_IMAGE=<reference>` argument, with its own trail on the error stream.
   */
  const resolved = await run({
    command: 'node',
    args: [
      resolverPath,
      '--image-name',
      resolverImageName,
      '--build-argument',
    ],
    capture: true,
    allowFailure: true,
  });
  if (resolved.status !== 0)
    throw new ScannerVerificationError(`The CachyOS image resolver failed (${String(resolved.status ?? 'no status')}): ${resolved.stderr}`);
  /**
   The one argument the resolver printed.
   */
  const argument = resolved.stdout
    .trim();
  /**
   Prefix the printed argument has to carry for a Containerfile to read it.
   */
  const prefix = `${baseArgumentName}=`;
  if (!argument.startsWith(prefix))
    throw new ScannerVerificationError(`The CachyOS image resolver printed "${argument}", not a ${prefix} argument.`);
  /**
   The CachyOS reference the resolver chose for this host's CPU level.
   */
  const image = argument.slice(prefix.length);
  assertCachyosLatestBaseImage(image);
  /**
   Result of the pull, which asks the registry for the tag's digest and downloads only a different image.
   */
  const pulled = await run({
    command: 'podman',
    args: [
      'pull',
      '--quiet',
      '--policy=newer',
      image,
    ],
    capture: true,
    allowFailure: true,
  });
  /**
   Answer of the host's own store, which is what the build reads.
   */
  const inspected = await run({
    command: 'podman',
    args: [
      'image',
      'inspect',
      image,
      '--format',
      '{{.Id}}',
    ],
    capture: true,
    allowFailure: true,
  });
  /**
   What the store's own answer held: the image's ID, or nothing when the host holds no copy.
   */
  const printed = inspected.status === 0
    ? inspected.stdout
      .trim()
    : '';
  /**
   The content-addressed ID of the copy this host holds, without the `sha256:` prefix.
   */
  const id = printed.startsWith(digestPrefix)
    ? printed.slice(digestPrefix.length)
    : printed;
  if (id === '') {
    if (pulled.status !== 0)
      throw new ScannerVerificationError(`Pulling ${image} failed (${String(pulled.status ?? 'no status')}) and this host holds no copy of it: ${pulled.stderr}`);
    throw new ScannerVerificationError(`podman image inspect printed no ID for ${image} after a successful pull (status ${String(inspected.status ?? 'no status')}): ${inspected.stderr}`);
  }
  if (pulled.status !== 0)
    console.warn(`Pulling ${image} failed (${String(pulled.status ?? 'no status')}); continuing with the copy this host holds, which may not be the registry's latest. ${pulled.stderr}`);
  return {
    image,
    id,
    buildArguments: [
      '--build-arg',
      argument,
    ],
  };
}

/**
 Write the Containerfile that bakes the copied sources, the vendored dependencies and the host tools.

 @param context - the build context

 @param additional - Containerfile lines for the host tools, placed after the base environment

 @param command - what the container runs

 @param fuzzing - true to start in the fuzz sidecar's directory

 @example
 ```ts
 await writeContainerfile({ context, additional: [], command: ['cargo', 'test'], fuzzing: false });
 ```
 */
export async function writeContainerfile({
  context,
  additional,
  command,
  fuzzing,
}: {
  readonly context: string;
  readonly additional: readonly string[];
  readonly command: readonly string[];
  readonly fuzzing: boolean;
}): Promise<void> {
  await writeFile(
    join(
      context,
      'Containerfile',
    ),
    [
      `ARG ${baseArgumentName}=${defaultBaseImage}`,
      `FROM \${${baseArgumentName}}`,
      '# --disable-sandbox: pacman hooks need a network namespace a rootless podman build cannot give them',
      '# (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md); the cache mount keeps packages outside the image.',
      'RUN --mount=type=cache,target=/var/cache/pacman/pkg,sharing=locked ["pacman", "--disable-sandbox", "--sync", "--refresh", "--sysupgrade", "--noconfirm", "--needed", "base-devel", "git", "rust", "util-linux"]',
      'COPY package /work/package',
      'COPY vendor /work/vendor',
      'COPY cargo-config /work/.cargo',
      'COPY forbidden-strings.append.txt clippy.toml /work/',
      'COPY .github /work/.github',
      'ENV PATH=/usr/local/cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin HOME=/tester-home CARGO_HOME=/tester-home/.cargo CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 RAYON_NUM_THREADS=2',
      ...additional,
      'RUN ["mkdir", "--parents", "/tester-home/.cargo"]',
      'RUN ["chown", "--recursive", "1000:1000", "/work", "/tester-home"]',
      'USER 1000:1000',
      `WORKDIR /work/${fuzzing ? `${scanner}.fuzz` : scanner}`,
      `CMD ${JSON.stringify(command)}`,
      '',
    ].join('\n'),
  );
}

/**
 Build the context into an image and check the Git it carries.

 @param context - the build context with its Containerfile

 @param name - the label of the image tag

 @param sourceSha256 - digest of the copied sources, which makes the tag content-addressed

 @param base - resolved base image and build arguments

 @returns the content-addressed ID of the image, and the Git version it reports

 @throws ScannerVerificationError when the image carries no Git version line

 @example
 ```ts
 const { image } = await buildImage({ context, name: 'test', sourceSha256, base });
 ```
 */
export async function buildImage({
  context,
  name,
  sourceSha256,
  base,
}: {
  readonly context: string;
  readonly name: string;
  readonly sourceSha256: string;
  readonly base: BaseImage;
}): Promise<BuiltImage> {
  /**
   File that receives the ID of the built image.
   */
  const imageFile = join(
    context,
    'image.id',
  );
  await run({
    command: 'podman',
    args: [
      'build',
      '--pull=never',
      ...base.buildArguments,
      ...buildLimitArguments(containerBounds),
      '--iidfile',
      imageFile,
      '--tag',
      `localhost/scanner-${name}:${sourceSha256}`,
      context,
    ],
    env: podmanBuildEnvironment(),
  });
  /**
   The content-addressed ID of the built image.
   */
  const image = (await readFile(
    imageFile,
    'utf8',
  )).trim();
  /**
   The Git version text the image reports.
   */
  const version = (await run({
    command: 'podman',
    args: [
      'run',
      '--rm',
      ...limits,
      image,
      '/usr/bin/git',
      '--version',
    ],
    capture: true,
  })).stdout
    .trim();
  if (!version.startsWith('git version '))
    throw new ScannerVerificationError(`No Git version line in scanner fixture: ${version}`);
  return {
    image,
    version,
  };
}
