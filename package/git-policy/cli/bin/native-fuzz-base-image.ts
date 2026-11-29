/**
 The base image of the Rust fuzz sidecars, named as `doc/decision/container-base-distro.md` decides.

 A container this repository builds starts from the newest CachyOS image the building host's CPU can run, always on the
 `latest` tag, and each Containerfile names that base through a build argument so the resolver in
 `package/test-harness/core-matrix` picks the image. So nothing here writes an image ID, a version tag or a digest: an
 image ID names nothing the local store keeps once a later build replaces the image that carried it, and the fuzz
 sidecars are two of the places that broke when such an ID left the store (issue 6694).

 Both sidecars build pacman-based Containerfiles with no Alpine variant, so a host that is not x86-64 is refused with the
 resolver's own refusal instead of a build that could never run.
 */
import {
  CACHYOS_IMAGE_BY_LEVEL,
  CACHYOS_IMAGE_BUILD_ARGUMENT_NAME,
  resolveBaseImage,
} from '@monochromatic-dev/test-harness-core-matrix/ts';

import { NativeVerificationError, runCommand } from './native-verification-process.ts';

//region Shapes

/**
 The CachyOS image a fuzz campaign starts from, and how its Containerfiles take it.

 One value per campaign: the two images of a campaign start from the same base, and the resolver and its pull run once.
 */
export type FuzzBaseImage = {
  /**
   Reference the resolver chose for this host's CPU level, on its `latest` tag.
   */
  readonly image: string;
  /**
   Content-addressed ID of the copy the host holds after the pull, without the `sha256:` prefix, recorded as evidence.
   */
  readonly id: string;
  /**
   `podman build` arguments that hand the reference to a Containerfile's `CACHYOS_IMAGE` argument.
   */
  readonly buildArguments: readonly string[];
};

//endregion Shapes

//region Naming rules

/**
 Digits of a bare image ID, which podman reads as a repository name once the store no longer holds that image.
 */
const imageIdDigits = 64;

/**
 Characters an image reference may not carry when the store is asked for it by name, so a digest is refused here instead
 of at the build.
 */
const digestMarker = '@sha256:';

/**
 Instructions that name a stage's base, which every fuzz Containerfile must write from the build argument.
 */
const fromInstruction = 'FROM ';

/**
 Instruction that declares the argument the resolver fills, which must come before the stage that reads it.
 */
const baseArgumentInstruction = `ARG ${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}`;

/**
 Containerfile instructions that name a fuzz image's base through the resolver's build argument.

 @returns the `ARG` and `FROM` instructions, in the order a Containerfile reads them, with the plainest CachyOS image as
   the argument's default so a build without the argument still names the latest tag of every x86-64 CPU

 @example
 ```ts
 const instructions = baseImageInstructions();
 ```
 */
export function baseImageInstructions(): readonly string[] {
  return [
    `${baseArgumentInstruction}=${CACHYOS_IMAGE_BY_LEVEL.plain}`,
    `${fromInstruction}\${${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}}`,
  ];
}

/**
 What is wrong with a resolved base image reference, or nothing when the record allows it.

 @param base - the reference a sidecar would name

 @returns a sentence naming what the reference does that the record forbids, or `undefined` for one of the resolver's
   CachyOS `latest` references

 @example
 ```ts
 const problem = baseImageNameProblem({ base: 'docker.io/cachyos/cachyos-v4:latest' });
 ```
 */
export function baseImageNameProblem({ base }: { readonly base: string; }): string | undefined {
  /**
   Whether the reference is exactly a bare image ID, which is neither a name nor a tag.
   */
  const bareId = new RegExp(`^[0-9a-f]{${String(imageIdDigits)}}$`, 'u').test(base);
  if (bareId)
    return `${base} is a bare image ID, which names nothing a later sweep keeps and which podman refuses once the store no longer holds that image`;
  if (base.includes(digestMarker))
    return `${base} carries a digest, and a base image carries no digest`;
  /**
   Every reference the resolver may return on this host's CPU level, which are the only ones the record allows.
   */
  const allowed = Object.values(CACHYOS_IMAGE_BY_LEVEL);
  if (!allowed.includes(base))
    return `${base} is not one of the CachyOS images the resolver names on the latest tag (${allowed.join(', ')})`;
  return undefined;
}

/**
 What is wrong with a Containerfile's base instructions, or nothing when the file takes its base from the build argument.

 The whole text is read, so a second stage whose base is written out is refused as well: one file has one base, and the
 resolver chooses it.

 @param containerfile - name the refusal reports, relative to its package

 @param text - the Containerfile text about to be written

 @returns a sentence naming what the file does wrong, or `undefined` when it names its base through the argument alone

 @example
 ```ts
 const problem = containerfileBaseProblem({ containerfile: 'Containerfile', text });
 ```
 */
export function containerfileBaseProblem({
  containerfile,
  text,
}: {
  readonly containerfile: string;
  readonly text: string;
}): string | undefined {
  /**
   Instructions that start a stage or declare the base argument, in the order the file writes them.
   */
  const baseInstructions = text.split('\n')
    .filter(function namesABase(line): boolean {
      return line.startsWith(fromInstruction) || line.startsWith(baseArgumentInstruction);
    });
  /**
   The instructions the record's shape has: the argument, then the one stage that reads it.
   */
  const [expectedArgument, expectedStage] = baseImageInstructions();
  if (baseInstructions.length === 0)
    return `${containerfile} names no base at all, so the resolver cannot choose its image`;
  if (baseInstructions.length > 2)
    return `${containerfile} writes ${String(baseInstructions.length)} base instructions, and a fuzz image has one stage reading ${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}: ${baseInstructions.join('; ')}`;
  if (baseInstructions[0] !== expectedArgument)
    return `${containerfile} does not name its base with ${expectedArgument}: ${String(baseInstructions[0])}`;
  if (baseInstructions[1] !== expectedStage)
    return `${containerfile} does not start from the ${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME} argument on its latest tag: ${String(baseInstructions[1])}`;
  if (text.includes(digestMarker))
    return `${containerfile} carries a digest, and a base image carries no digest`;
  /**
   A run of exactly the digits of an image ID, which a pinned base writes.
   */
  const pinnedId = new RegExp(`(?<![0-9a-z])[0-9a-f]{${String(imageIdDigits)}}(?![0-9a-z])`, 'u').test(text);
  if (pinnedId)
    return `${containerfile} holds a bare image ID, which names nothing a later sweep keeps`;
  return undefined;
}

/**
 Refuse a Containerfile that does not take its base from the build argument.

 @param containerfile - name the refusal reports, relative to its package

 @param text - the Containerfile text about to be written

 @throws NativeVerificationError when the file pins its base, names a second one, or names none

 @example
 ```ts
 refusePinnedContainerfile({ containerfile: 'Containerfile', text });
 ```
 */
export function refusePinnedContainerfile({
  containerfile,
  text,
}: {
  readonly containerfile: string;
  readonly text: string;
}): void {
  /**
   What the file does instead of naming the resolver's argument.
   */
  const problem = containerfileBaseProblem({
    containerfile,
    text,
  });
  if (problem !== undefined)
    throw new NativeVerificationError(`${problem} (doc/decision/container-base-distro.md).`);
}

//endregion Naming rules

//region Resolution

/**
 The image a fuzz campaign starts from: the CachyOS image this host's CPU runs, on its `latest` tag, pulled so the
 Containerfile's `FROM` finds it.

 A registry that cannot be reached is not a verdict on the copy this host already holds, so the campaign continues on
 that copy and says so; only a host that holds no copy at all is refused.

 @param imageName - image the resolver's refusal names, so a host without a usable CachyOS image names the sidecar

 @returns the reference, the ID of the local copy, and the build arguments that hand it to a Containerfile

 @throws NativeVerificationError when the host has no CachyOS image, the resolver answers something the record forbids, or
   the host holds no copy after the pull

 @example
 ```ts
 const base = await fuzzBaseImage({ imageName: 'git-policy-cli-fuzz' });
 ```
 */
export async function fuzzBaseImage({ imageName }: { readonly imageName: string; }): Promise<FuzzBaseImage> {
  /**
   What the resolver chose for this host's CPU level.
   */
  const resolution = await resolveBaseImage({
    imageName,
    alpineVariant: false,
  });
  /**
   What the resolved reference does that the record forbids, which is nothing for a reference the resolver builds.
   */
  const problem = baseImageNameProblem({ base: resolution.image, });
  if (problem !== undefined)
    throw new NativeVerificationError(`The base image resolved for ${imageName} cannot be used: ${problem}.`);
  /**
   Result of the pull, which asks the registry for the tag's digest and downloads only a different image.
   */
  const pulled = await runCommand({
    command: 'podman',
    args: [
      'pull',
      '--quiet',
      '--policy=newer',
      resolution.image,
    ],
    capture: true,
    allowFailure: true,
  });
  /**
   The ID of the copy the host holds after the pull, which is empty when it holds none.
   */
  const id = (await runCommand({
    command: 'podman',
    args: [
      'image',
      'inspect',
      resolution.image,
      '--format',
      '{{.Id}}',
    ],
    capture: true,
    allowFailure: true,
  })).stdout
    .trim()
    .replace(
      /^sha256:/u,
      '',
    );
  if (id === '')
    throw new NativeVerificationError(`Pulling ${resolution.image} failed (status ${String(pulled.status ?? 'none')}) and the host holds no copy. ${pulled.stderr}`);
  if (pulled.status !== 0)
    console.warn(`Pulling ${resolution.image} failed (status ${String(pulled.status ?? 'none')}); continuing with the copy the host holds, which may not be the registry's latest. ${pulled.stderr}`);
  console.log(`Base image ${resolution.image} (${id}): ${resolution.reason}`);
  return {
    image: resolution.image,
    id,
    buildArguments: [
      '--build-arg',
      `${CACHYOS_IMAGE_BUILD_ARGUMENT_NAME}=${resolution.image}`,
    ],
  };
}

//endregion Resolution
