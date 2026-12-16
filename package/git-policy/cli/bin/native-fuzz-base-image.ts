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

import {
  CommandStoppedAtItsDeadlineError,
  NativeVerificationError,
  runCommand,
} from './native-verification-process.ts';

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
 Characters a bare image ID may not touch: a run of them beside an ID makes the run part of another word.
 */
const lowercaseAlphanumerics = 'abcdefghijklmnopqrstuvwxyz0123456789';

/**
 Characters an image ID is written with, which is lower-case hexadecimal.
 */
const hexadecimalDigits = '0123456789abcdef';

/**
 What a naming rule answers when the reference or the Containerfile breaks none of it.

 A question this module answers has two kinds of answer, `this is wrong, and here is the sentence` and `nothing is wrong`,
 and the second one travels onward to a caller that refuses only on the first. `undefined` would say it, but this
 repository models absence without nullish unions, so the absence is a symbol of its own: a sentence a person reads is
 always a `string`, and every caller narrows with `!==` before it reads the sentence.
 */
export const NO_PROBLEM: unique symbol = Symbol(
  'reference or Containerfile that breaks none of the naming rules',
);

/**
 Whether one character is a lower-case letter or a digit.

 @param character - one character, as `String#charAt` gives it, or the empty string past either end

 @returns whether the character is one of {@link lowercaseAlphanumerics}
 */
function isLowercaseAlphanumeric(character: string,): boolean {
  return (character.length === 1) && lowercaseAlphanumerics.includes(character,);
}

/**
 Whether one character is a digit an image ID is written with.

 @param character - one character, as `String#charAt` gives it, or the empty string past either end

 @returns whether the character is one of {@link hexadecimalDigits}
 */
function isHexadecimalDigit(character: string,): boolean {
  return (character.length === 1) && hexadecimalDigits.includes(character,);
}

/**
 Whether a reference is exactly a bare image ID, which names nothing a later sweep keeps.

 @param reference - the reference to read

 @returns whether every character is a hexadecimal digit and there are exactly {@link imageIdDigits} of them

 @example
 ```ts
 isABareImageId('3f4a'); // false, too short
 ```
 */
export function isABareImageId(reference: string,): boolean {
  if (reference.length !== imageIdDigits)
    return false;
  for (let index = 0; index < reference.length; index += 1) {
    if (!isHexadecimalDigit(reference.charAt(index,),))
      return false;
  }
  return true;
}

/**
 Whether a text holds a bare image ID anywhere in it, which is what a pinned base writes.

 The ID is a run of exactly {@link imageIdDigits} hexadecimal digits that touches no lower-case letter or digit on either
 side: a longer run carries another word's characters, and a run beside one is part of that word. The scan reads each
 character once, so what it costs is the length of the text.

 @param text - the text to read, one line of a source or a whole Containerfile

 @returns whether the text holds a run of exactly that many hexadecimal digits, touching no other word character

 @example
 ```ts
 holdsABareImageId('COPY bin /fuzz/bin'); // false
 ```
 */
export function holdsABareImageId(text: string,): boolean {
  /**
   The first character of the word this scan reads next, which advances past every run it has read.
   */
  for (let start = 0; start < text.length;) {
    if (!isHexadecimalDigit(text.charAt(start,),)) {
      start += 1;
      continue;
    }
    /**
     The first character after the run of hexadecimal digits that begins at `start`.
     */
    let after = start;
    while ((after < text.length) && isHexadecimalDigit(text.charAt(after,),))
      after += 1;
    if (((after - start) === imageIdDigits)
      && (!isLowercaseAlphanumeric(text.charAt(start - 1,),))
      && (!isLowercaseAlphanumeric(text.charAt(after,),)))
      return true;
    // Every character of this run has been read, so the scan goes on after it and reads each character once.
    start = after;
  }
  return false;
}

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

 @returns a sentence naming what the reference does that the record forbids, or {@link NO_PROBLEM} for one of the
   resolver's CachyOS `latest` references

 @example
 ```ts
 const problem = baseImageNameProblem({ base: 'docker.io/cachyos/cachyos-v4:latest' });
 ```
 */
export function baseImageNameProblem({ base }: { readonly base: string; }): string | typeof NO_PROBLEM {
  if (isABareImageId(base,))
    return `${base} is a bare image ID, which names nothing a later sweep keeps and which podman refuses once the store no longer holds that image`;
  if (base.includes(digestMarker))
    return `${base} carries a digest, and a base image carries no digest`;
  /**
   Every reference the resolver may return on this host's CPU level, which are the only ones the record allows.
   */
  const allowed = Object.values(CACHYOS_IMAGE_BY_LEVEL);
  if (!allowed.includes(base))
    return `${base} is not one of the CachyOS images the resolver names on the latest tag (${allowed.join(', ')})`;
  return NO_PROBLEM;
}

/**
 What is wrong with a Containerfile's base instructions, or nothing when the file takes its base from the build argument.

 The whole text is read, so a second stage whose base is written out is refused as well: one file has one base, and the
 resolver chooses it.

 @param containerfile - name the refusal reports, relative to its package

 @param text - the Containerfile text about to be written

 @returns a sentence naming what the file does wrong, or {@link NO_PROBLEM} when it names its base through the argument
   alone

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
}): string | typeof NO_PROBLEM {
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
  if (holdsABareImageId(text,))
    return `${containerfile} holds a bare image ID, which names nothing a later sweep keeps`;
  return NO_PROBLEM;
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
  if (problem !== NO_PROBLEM)
    throw new NativeVerificationError(`${problem} (doc/decision/container-base-distro.md).`);
}

//endregion Naming rules

//region Deadlines

/**
 Milliseconds the pull of the base image may take before it and everything it started are stopped.

 Measured as both campaigns run it, on 2026-11-29, with `podman pull --quiet --policy=newer
 docker.io/cachyos/cachyos-v4:latest`, the reference this host's CPU resolves to: into a store that held nothing the pull
 took 12,222 ms and downloaded the one layer the registry's manifest names (423,793,231 bytes), and with the registry's
 current copy already on the host it took 449 ms and downloaded nothing, because the digest it read there matched the
 copy's own config digest `f13681d171c4`.

 Ten times that cold pull leaves room for a link ten times slower than this host's, and the bound stays under the
 campaign's own fuzzing allowance: the git-policy campaign asks for 30 s on each of its 16 targets (480 s) and the
 linter's for 30 s on each of its 6 (180 s), so a pull its deadline ends cannot outlast the fuzzing the campaign asked
 for. It is deliberately no share of that allowance: the allowance counts fuzzing seconds, never the registry's time.
 */
export const baseImagePullDeadlineMilliseconds = 120_000;

/**
 Milliseconds the read of the pulled copy's ID may take before it is stopped.

 Measured the same day as the pull, with `podman image inspect docker.io/cachyos/cachyos-v4:latest --format '{{.Id}}'`:
 25 ms with this host's store and 26 ms with the store the cold pull had just filled, and it downloads nothing either
 way.

 The bound is no multiple of that read, because the read has no work of its own to be slow at: it reads the store's own
 files, which answer in a millisecond or two, and the one thing that can hold it is a store another session is writing,
 which is why the gate spends a minute on its own `podman` query. A campaign whose ID read is ended stops instead of
 naming a copy it never read.
 */
export const baseImageInspectDeadlineMilliseconds = 60_000;

//endregion Deadlines

//region Resolution

/**
 How the pull of the base image ended: what it answered, or that its deadline ended it.

 `status` is absent when a signal ended the pull and present when it exited by itself, as `CommandOutcome` says.
 */
type BaseImagePull = {
  /**
   Whether the pull's own deadline ended it, which is no verdict on the registry and leaves nothing the pull said.
   */
  readonly endedAtItsDeadline: boolean;
  readonly status?: number;
  readonly stderr: string;
};

/**
 How reading the ID of the copy the host holds ended: the ID it printed, which is empty when it holds no copy, or that
 its deadline ended the read.
 */
type BaseImageIdRead = {
  /**
   Whether the read's own deadline ended it, so no ID was read at all.
   */
  readonly endedAtItsDeadline: boolean;
  readonly id: string;
};

/**
 Prefix `podman image inspect` prints before an image ID's digits, which is no part of the hash.
 */
const imageIdPrefix = 'sha256:';

/**
 The digits of an image ID, without the prefix the client prints.

 @param printed - what a `podman image inspect` line holds, trimmed

 @returns the digits a record keeps, or the text unchanged when it carries no prefix

 @example
 ```ts
 const digits = imageIdDigitsOf({ printed: 'sha256:4872c09919c69a45df3b604ebb2792bb6c5e67ba9004e948bbf40626b1235d78' });
 ```
 */
function imageIdDigitsOf({ printed }: { readonly printed: string; },): string {
  return printed.startsWith(imageIdPrefix,)
    ? printed.slice(imageIdPrefix.length,)
    : printed;
}

/**
 Pull the resolved base image, under {@link baseImagePullDeadlineMilliseconds}.

 The pull runs as both campaigns run it: `--quiet` keeps its words to the ID, and `--policy=newer` asks the registry for
 the tag's digest and downloads only a copy the host does not hold. A pull the deadline ends is reported as that and never
 as a registry's refusal, so the caller can say which of the two it is looking at.

 @param image - the reference the resolver chose

 @param environment - environment the client runs in

 @returns how the pull ended, and what it said when it answered

 @throws NativeVerificationError when `podman` could not start or its output could not be read

 @example
 ```ts
 const pulled = await pullBaseImage({ image: 'docker.io/cachyos/cachyos-v4:latest', environment: process.env });
 ```
 */
async function pullBaseImage({
  image,
  environment,
}: {
  readonly image: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<BaseImagePull> {
  try {
    /**
     The pull, captured so its words reach the sentence a person reads and not only the terminal.
     */
    const outcome = await runCommand({
      command: 'podman',
      args: [
        'pull',
        '--quiet',
        '--policy=newer',
        image,
      ],
      capture: true,
      allowFailure: true,
      deadlineMilliseconds: baseImagePullDeadlineMilliseconds,
      env: environment,
    },);
    return {
      endedAtItsDeadline: false,
      ...(outcome.status === undefined ? {} : { status: outcome.status, }),
      stderr: outcome.stderr,
    };
  }
  catch (error) {
    // Only the bound this caller gave the pull answers this way: a command that could not start is no deadline's doing,
    // and it still fails the campaign.
    if (error instanceof CommandStoppedAtItsDeadlineError)
      return {
        endedAtItsDeadline: true,
        stderr: '',
      };
    throw error;
  }
}

/**
 Read the ID of the copy the host holds, under {@link baseImageInspectDeadlineMilliseconds}.

 @param image - the reference the resolver chose

 @param environment - environment the client runs in

 @returns the ID it printed, which is empty when the host holds no copy, or that its deadline ended the read

 @throws NativeVerificationError when `podman` could not start or its output could not be read

 @example
 ```ts
 const idRead = await readBaseImageId({ image: 'docker.io/cachyos/cachyos-v4:latest', environment: process.env });
 ```
 */
async function readBaseImageId({
  image,
  environment,
}: {
  readonly image: string;
  readonly environment: NodeJS.ProcessEnv;
},): Promise<BaseImageIdRead> {
  try {
    /**
     What `podman image inspect` printed, captured so a missing copy's refusal is read and never printed.
     */
    const outcome = await runCommand({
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
      deadlineMilliseconds: baseImageInspectDeadlineMilliseconds,
      env: environment,
    },);
    /**
     What the client printed, without the newline it ends the line with.
     */
    const printed = outcome.stdout
      .trim();
    return {
      endedAtItsDeadline: false,
      id: imageIdDigitsOf({ printed, },),
    };
  }
  catch (error) {
    // The read's own bound, told apart from a start that was refused, so the campaign names which one stopped it.
    if (error instanceof CommandStoppedAtItsDeadlineError)
      return {
        endedAtItsDeadline: true,
        id: '',
      };
    throw error;
  }
}

/**
 The sentence a campaign stops with when the host holds no copy of its base image.

 @param image - the reference the resolver chose

 @param pulled - how the pull ended

 @returns the sentence the refusal carries, which says whether a deadline or the registry ended the pull

 @example
 ```ts
 const sentence = noCopySentence({ image: 'docker.io/cachyos/cachyos-v4:latest', pulled });
 ```
 */
function noCopySentence({
  image,
  pulled,
}: {
  readonly image: string;
  readonly pulled: BaseImagePull;
},): string {
  if (pulled.endedAtItsDeadline)
    return `Pulling ${image} was ended at its ${String(baseImagePullDeadlineMilliseconds)} ms deadline, and the host holds no copy to continue from.`;
  return `Pulling ${image} failed (status ${String(pulled.status ?? 'none')}) and the host holds no copy. ${pulled.stderr}`;
}

/**
 The warning that says a campaign goes on from the copy the host holds, naming the image, that copy's ID and the deadline a
 pull ran into.

 @param image - the reference the resolver chose

 @param id - the ID of the copy the host holds

 @param pulled - how the pull ended

 @returns the warning a person reads before the campaign's containers start

 @example
 ```ts
 console.warn(continuedOnTheHostCopySentence({ image: 'docker.io/cachyos/cachyos-v4:latest', id, pulled }));
 ```
 */
function continuedOnTheHostCopySentence({
  image,
  id,
  pulled,
}: {
  readonly image: string;
  readonly id: string;
  readonly pulled: BaseImagePull;
},): string {
  if (pulled.endedAtItsDeadline)
    return `Pulling ${image} was ended at its ${String(baseImagePullDeadlineMilliseconds)} ms deadline, so the campaign continues from the copy the host holds (${id}), which may not be the registry's latest.`;
  return `Pulling ${image} failed (status ${String(pulled.status ?? 'none')}); continuing with the copy the host holds, which may not be the registry's latest. ${pulled.stderr}`;
}

/**
 The image a fuzz campaign starts from: the CachyOS image this host's CPU runs, on its `latest` tag, pulled so the
 Containerfile's `FROM` finds it.

 A registry that cannot be reached, or a pull its own deadline ends, is not a verdict on the copy this host already
 holds, so the campaign continues on that copy and says so; only a host that holds no copy at all is refused.

 @param imageName - image the resolver's refusal names, so a host without a usable CachyOS image names the sidecar

 @param environment - environment both `podman` calls run in, which defaults to this process's and which a control hands
 a stand-in's own search path in

 @returns the reference, the ID of the local copy, and the build arguments that hand it to a Containerfile

 @throws NativeVerificationError when the host has no CachyOS image, the resolver answers something the record forbids, a
 pull or an ID read its own deadline ended and the host holds no copy to go on from, or the pull failed and the host holds
 no copy

 @example
 ```ts
 const base = await fuzzBaseImage({ imageName: 'git-policy-cli-fuzz' });
 ```
 */
export async function fuzzBaseImage({
  imageName,
  environment = process.env,
}: {
  readonly imageName: string;
  readonly environment?: NodeJS.ProcessEnv;
},): Promise<FuzzBaseImage> {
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
  if (problem !== NO_PROBLEM)
    throw new NativeVerificationError(`The base image resolved for ${imageName} cannot be used: ${problem}.`);
  /**
   Result of the pull, which asks the registry for the tag's digest and downloads only a different image, under the bound
   its own measurement sizes.
   */
  const pulled = await pullBaseImage({
    image: resolution.image,
    environment,
  },);
  /**
   How reading the ID of the copy the host holds ended, under a bound of its own.
   */
  const idRead = await readBaseImageId({
    image: resolution.image,
    environment,
  },);
  if (idRead.endedAtItsDeadline)
    throw new NativeVerificationError(`Reading the ID of ${resolution.image} was ended at its ${String(baseImageInspectDeadlineMilliseconds)} ms deadline, so the campaign holds no ID to record for the base image it starts from.`);
  /**
   The ID of the copy the host holds after the pull, which is empty when it holds none.
   */
  const { id, } = idRead;
  if (id === '')
    throw new NativeVerificationError(noCopySentence({
      image: resolution.image,
      pulled,
    },));
  if (pulled.endedAtItsDeadline || (pulled.status !== 0))
    console.warn(continuedOnTheHostCopySentence({
      image: resolution.image,
      id,
      pulled,
    },));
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
