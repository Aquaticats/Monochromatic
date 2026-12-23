#!/usr/bin/env node

/**
 Stand-in for `podman` and `systemd-run` in this package's README recordings.

 It answers only the image lookups and tags of the sample image registry and
 the unit starts the scenarios ask for, says `stand-in` on standard error of
 every answer, and refuses any other request with an error naming it.
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  basename,
  join,
} from 'node:path';

/**
 Program name the stand-in was invoked under.
 */
const PROGRAM = basename(
  process.argv[1]
    ?? '',
);

/**
 Arguments after the program name.
 */
const ARGS = process.argv
  .slice(2,);

/**
 Path of the sample image-tag registry read and written by the podman mode.
 */
const REGISTRY_PATH = join(
  homedir(),
  'stand-in',
  'podman-images.json',
);

/**
 Exit status Podman reports when an image reference names no image.
 */
const IMAGE_NOT_KNOWN_STATUS = 125;

/**
 Exit status for a request the stand-in does not answer.
 */
const UNEXPECTED_REQUEST_STATUS = 2;

/**
 Image IDs known to the stand-in podman, by reference.
 */
type Registry = Record<string, string>;

/**
 Check parsed JSON is a map from image references to full image IDs.

 @param value - parsed registry text

 @returns whether the value is a registry
 */
function isRegistry(value: unknown,): value is Registry {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,))
    && Object.values(value,)
      .every(function isImageId(entry,): boolean {
        return (typeof entry) === 'string';
      },);
}

/**
 Report a request the stand-in does not answer and end.

 @param detail - what cannot be answered
 */
function fail(detail: string,): never {
  process.stderr
    .write(`${PROGRAM} (stand-in): ${detail}\n`,);
  process.exit(UNEXPECTED_REQUEST_STATUS,);
}

/**
 Write the sample image registry back as JSON.

 @param registry - image references and IDs to write
 */
async function writeRegistry(registry: Registry,): Promise<void> {
  await writeFile(
    REGISTRY_PATH,
    `${JSON.stringify(
      registry,
      null,
      2,
    )}\n`,
    'utf8',
  );
}

/**
 Answer the podman image lookup and tag calls of the recordings.
 */
async function runPodman(): Promise<void> {
  /**
   Parsed sample registry before shape validation.
   */
  const parsed: unknown = JSON.parse(
    await readFile(
      REGISTRY_PATH,
      'utf8',
    ),
  );
  if (!isRegistry(parsed,))
    fail('podman-images.json must map image references to IDs',);
  /**
   Image IDs by reference.
   */
  const registry = parsed;
  /**
   First three arguments after the program name.
   */
  const [first, second, third] = ARGS;
  if ((first === 'image')
    && (second === 'inspect')
    && (third !== undefined)) {
    /**
     Reference the launcher looks up.
     */
    const reference = third;
    /**
     Full image ID of that reference, if the sample registry holds it.
     */
    const image = registry[reference];
    if (image === undefined) {
      process.stderr
        .write(`Error: ${reference}: image not known (stand-in)\n`,);
      process.exit(IMAGE_NOT_KNOWN_STATUS,);
    }
    process.stderr
      .write(`podman (stand-in): sample image ${reference}\n`,);
    process.stdout
      .write(`${image}\n`,);
    return;
  }
  if ((first === 'tag')
    && (second !== undefined)
    && (third !== undefined)) {
    /**
     Full image ID the source argument names, by reference or by ID.
     */
    const source = registry[second]
      ?? (Object.values(registry,)
        .includes(second,)
        ? second
        : undefined);
    if (source === undefined) {
      process.stderr
        .write(`Error: ${second}: image not known (stand-in)\n`,);
      process.exit(IMAGE_NOT_KNOWN_STATUS,);
    }
    registry[third] = source;
    await writeRegistry(registry,);
    process.stderr
      .write(`podman (stand-in): sample tag ${third}\n`,);
    return;
  }
  fail(`unexpected podman request ${ARGS.join(' ',)}`,);
}

/**
 Answer a transient unit start, refusing the unit named by
 `STAND_IN_REFUSE_UNIT` when that variable is set.
 */
function runSystemdRun(): void {
  /**
   The `--unit=` argument of the start request.
   */
  const unitArgument = ARGS
    .find(function isUnitArgument(argument,): boolean {
      return argument.startsWith('--unit=',);
    },);
  if (unitArgument === undefined)
    fail(`unexpected systemd-run request ${ARGS.join(' ',)}`,);
  /**
   Unit name the launcher asked to start, without its `.service` suffix.
   */
  const unit = unitArgument
    .slice('--unit='.length,);
  /**
   Unit name this recording asks the stand-in to refuse, when set.
   */
  const refusedUnit = process.env
    .STAND_IN_REFUSE_UNIT;
  if (refusedUnit === unit) {
    process.stderr
      .write('Failed to start transient service unit: the stand-in was asked to refuse this start\n',);
    process.exit(1,);
  }
  process.stderr
    .write(`systemd-run (stand-in): sample start of ${unit}\n`,);
  process.stdout
    .write(`Running as unit: ${unit}.service (stand-in)\n`,);
}

if (PROGRAM === 'podman')
  await runPodman();
else if (PROGRAM === 'systemd-run')
  runSystemdRun();
else
  fail(`unexpected program name ${PROGRAM}`,);
