/**
 What:  the base image this package's test images start from, and the rule its Containerfile has to meet.
 Why:   `doc/decision/container-base-distro.md` puts every container that builds a test environment on the newest CachyOS
        image the building host's CPU runs, always on the `latest` tag, and each Containerfile names that base through a
        build argument, so the resolver in `package/test-harness/core-matrix` picks the image and the file stays
        CPU-neutral. The rule that reads a Containerfile is the one the fuzz sidecars wrote
        (`package/test-container/core/src/native-fuzz-base-image.ts`), imported rather than written a second time, so one
        implementation decides the shape for every container of this repository that names a CachyOS base.
 */
import { resolve } from 'node:path';

import { runCaptured } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';

import {
  baseImageNameProblem,
  containerfileBaseProblem,
  NO_PROBLEM,
} from '@monochromatic-dev/test-container-core/ts/native-fuzz-base-image.ts';

//region Constants

/**
 Repository path of the resolver command that prints which CachyOS image this host's CPU runs, and the build argument a
 Containerfile reads it from; `package-paused/terminal/app/BUILD` asks it the same way.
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
 What the resolver names in its refusal when this host has no CachyOS image, so the failure names the image it was asked
 about rather than the resolver.
 */
const resolverImageName = 'linter-monochromatic-lint-test';

/**
 Build argument a Containerfile of this package reads its base from, spelled as
 `CACHYOS_IMAGE_BUILD_ARGUMENT_NAME` in `package/cachyos-image/core/src/cachyos-image.ts`.
 */
const baseArgumentName = 'CACHYOS_IMAGE';

/**
 Prefix of an image ID in `podman image inspect` output that is not part of the content-addressed ID.
 */
const digestPrefix = 'sha256:';

//endregion Constants

//region Shapes

/**
 The CachyOS image this host's CPU runs, on its `latest` tag, and the arguments a build is handed the reference with.
 */
export type TestBaseImage = {
  /**
   Reference on the `latest` tag, such as `docker.io/cachyos/cachyos-v4:latest`, which no Containerfile writes down.
   */
  readonly image: string;
  /**
   Content-addressed ID of the copy this host holds after the pull, without the `sha256:` prefix, recorded as evidence.
   */
  readonly id: string;
  /**
   `podman build` arguments that hand the reference to a Containerfile's `CACHYOS_IMAGE` argument.
   */
  readonly buildArguments: readonly string[];
};

/**
 A Containerfile of this package cannot name its base as the container base decision says, or the host holds no copy of
 the CachyOS image the resolver chose.

 Names the reference, the argument or the command's own answer, so the person reading it can change the file or the host.
 */
export class LinterTestImageError extends Error {
  /**
   @param message - what is wrong, naming the file, reference or command answer it is about
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'LinterTestImageError';
  }
}

//endregion Shapes

//region Rules

/**
 Refuse a Containerfile whose base is an image ID, a version tag or a digest instead of the build argument.

 @param containerfile - name the refusal reports, relative to its package

 @param text - the Containerfile text about to be built

 @throws LinterTestImageError when the file does not name its base through the argument alone

 @example
 ```ts
 refusePinnedBase({ containerfile: 'test.Containerfile', text: await readFile('test.Containerfile', 'utf8') });
 ```
 */
export function refusePinnedBase({
  containerfile,
  text,
}: {
  readonly containerfile: string;
  readonly text: string;
},): void {
  /**
   What the file does instead of naming the resolver's argument.
   */
  const problem = containerfileBaseProblem({
    containerfile,
    text,
  },);
  if (problem !== NO_PROBLEM)
    throw new LinterTestImageError(`${problem} (doc/decision/container-base-distro.md).`);
}

//endregion Rules

//region Resolution

/**
 Ask the resolver which CachyOS image this host's CPU runs, pull its `latest` tag, and report the reference, the ID this
 host holds and the arguments a build takes it with.

 A registry that cannot be reached is not a verdict on the copy this host already holds, so the build continues on that
 copy and says so; only a host that holds no copy at all is refused, which is the answer the Git wrapper's gate base
 (`package/test-container/core/src/native-test-base.ts`) gives for the same question.

 @returns the reference, the ID of this host's copy, and the `podman build` arguments that pass it to a Containerfile

 @throws LinterTestImageError when the resolver fails, answers something the record forbids, or this host holds no copy

 @example
 ```ts
 const base = await testBaseImage();
 ```
 */
export async function testBaseImage(): Promise<TestBaseImage> {
  /**
   The resolver's answer: the `CACHYOS_IMAGE=<reference>` argument, with its own trail on the error stream.
   */
  const resolved = await runCaptured({
    program: 'node',
    args: [
      resolverPath,
      '--image-name',
      resolverImageName,
      '--build-argument',
    ],
    capture: true,
  });
  if (resolved.status !== 0)
    throw new LinterTestImageError(`The CachyOS image resolver failed (${String(resolved.status ?? 'no status')}): ${resolved.stderr}`);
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
    throw new LinterTestImageError(`The CachyOS image resolver printed "${argument}", not a ${prefix} argument.`);
  /**
   The CachyOS reference the resolver chose for this host's CPU level.
   */
  const image = argument.slice(prefix.length,);
  /**
   What the reference does that the record forbids, which is nothing for one the resolver builds.
   */
  const problem = baseImageNameProblem({ base: image, },);
  if (problem !== NO_PROBLEM)
    throw new LinterTestImageError(`The base image resolved for ${resolverImageName} cannot be used: ${problem}.`);
  /**
   Result of the pull, which asks the registry for the tag's digest and downloads only a different image.
   */
  const pulled = await runCaptured({
    program: 'podman',
    args: [
      'pull',
      '--quiet',
      '--policy=newer',
      image,
    ],
    capture: true,
  });
  /**
   Answer of the host's own store, which is what the build reads.
   */
  const inspected = await runCaptured({
    program: 'podman',
    args: [
      'image',
      'inspect',
      image,
      '--format',
      '{{.Id}}',
    ],
    capture: true,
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
    ? printed.slice(digestPrefix.length,)
    : printed;
  if (id === '')
    throw new LinterTestImageError(`Pulling ${image} failed (${String(pulled.status ?? 'no status')}) and this host holds no copy of it: ${pulled.stderr}`);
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

//endregion Resolution
