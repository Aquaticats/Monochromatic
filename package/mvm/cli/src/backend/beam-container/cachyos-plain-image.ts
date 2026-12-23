/**
 The CachyOS image `cachyos-plain` starts from on a Beam container sandbox.

 `beam container create` takes no registry reference, only `--image-id` of an
 image `beam image build --dockerfile` made, so mvm writes one Containerfile and
 asks Beam to build it before the sandbox is made.

 mvm keeps no image ID. A build of the same Containerfile is how the ID is found
 again: `Image.build()` in the installed `beam-client` 0.2.245
 (`beta9/abstractions/image.py:741-751`) asks Beam `verify_image_build` first and
 answers the ID of the image that exists, building nothing. What Beam is asked
 holds the Containerfile's text and the ID of the synced context folder
 (`image.py:695-710`), and that ID follows from each file's relative name,
 content and mode (`beta9/sync.py:631-636`). So the folder holds the
 Containerfile alone, always at one mode.

 @module
 */

import { CACHYOS_IMAGE_BY_LEVEL, } from '@monochromatic-dev/cachyos-image-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import { randomUUID, } from 'node:crypto';
import {
  chmod,
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { CACHE_DIR, } from '../../config.ts';
import { BeamCreateFailureError, } from '../beam/failure.ts';
import { isRecord as isBeamRecord, } from '../beam/records.ts';
import {
  maskBeamText,
  runBeam,
} from '../beam/runner.ts';

//region Constants

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 The CachyOS image the sandbox starts from: the one built for every x86-64
 processor. Beam runs a sandbox on a processor nobody chose, so this computer's
 own x86-64 level says nothing about it, and the `-v3` and `-v4` images could
 stop on an instruction that processor lacks.
 */
const BASE_IMAGE: string = CACHYOS_IMAGE_BY_LEVEL.plain;

/**
 Packages mvm runs inside a sandbox, by their pacman names: a shell, coreutils,
 `git`, `flock` (in `util-linux`), `curl` and `tar`. `--needed` leaves the ones
 the base image already holds as they are.
 */
const GUEST_PACKAGES: readonly string[] = [
  'bash',
  'coreutils',
  'curl',
  'git',
  'tar',
  'util-linux',
];

/**
 Containerfile Beam builds. `--disable-sandbox` because pacman's hook sandbox
 needs a network namespace a container build may not give
 (`doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md`); the full
 upgrade is what pacman needs before it installs.
 */
const CONTAINERFILE: string = [
  `FROM ${BASE_IMAGE}`,
  `RUN pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed ${
    GUEST_PACKAGES.join(' ',)
  } && rm --recursive --force /var/cache/pacman/pkg/* /var/lib/pacman/sync/*`,
  '',
].join('\n',);

/**
 Folder Beam syncs as the build context, holding the Containerfile alone.
 */
const CONTEXT_FOLDER: string = join(
  CACHE_DIR,
  'beam-container-image-cachyos-plain',
);

/**
 Mode of the Containerfile, part of what Beam tells images apart by.
 */
const CONTAINERFILE_MODE = 0o644;

//endregion Constants

//region Containerfile

/**
 Writes the Containerfile into its context folder unless it already stands
 there. The new file is staged beside the folder, never inside it, so a build
 syncing the folder meanwhile sees only a whole Containerfile.

 @returns path of the Containerfile

 @example
 ```ts
 const path = await writeContainerfile();
 ```
 */
async function writeContainerfile(): Promise<string> {
  /**
   Path Beam is given.
   */
  const path = join(
    CONTEXT_FOLDER,
    'Containerfile',
  );
  await mkdir(
    CONTEXT_FOLDER,
    { recursive: true, },
  );
  try {
    if (await readFile(
      path,
      'utf8',
    ) === CONTAINERFILE) {
      await chmod(
        path,
        CONTAINERFILE_MODE,
      );
      return path;
    }
  }
  catch (error) {
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      throw error;
    tagged({
      tag: writeContainerfile.name,
      l,
    },)
      .debug(`no Containerfile stands yet: ${caughtValueText(error,)}`,);
  }
  /**
   Name the whole file is written under before it moves into the folder.
   */
  const staged = `${CONTEXT_FOLDER}.part-${randomUUID()}`;
  await writeFile(
    staged,
    CONTAINERFILE,
  );
  await chmod(
    staged,
    CONTAINERFILE_MODE,
  );
  await rename(
    staged,
    path,
  );
  return path;
}

//endregion Containerfile

//region Build

/**
 Reads the image ID out of a successful `beam image build --format json` answer.

 @param stdout - JSON text the command printed

 @returns the image ID

 @throws Error when the answer holds no successful build with an image ID

 @example
 ```ts
 imageIdOfBuildAnswer('{"success":true,"image_id":"i-1"}'); // 'i-1'
 ```
 */
function imageIdOfBuildAnswer(stdout: string,): string {
  try {
    /**
     Parsed JSON value.
     */
    const parsed: unknown = JSON.parse(stdout,);
    if (isBeamRecord(parsed,) && (parsed.success === true)) {
      /**
       Image ID field.
       */
      const id = parsed.image_id;
      if (((typeof id) === 'string') && (id !== ''))
        return id;
    }
  }
  catch (error: unknown) {
    throw new Error(
      `beam image build answered unreadable JSON: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
  throw new Error('beam image build answered no successful build with an image_id',);
}

/**
 Has Beam build the plain CachyOS image, or find the one it built before.

 No deadline stops the build: no measurement says how long one takes.

 @returns Beam's ID of the image

 @throws {@link BeamCreateFailureError} with Beam's own words when the build fails

 @example
 ```ts
 const imageId = await beamCachyosPlainImageId();
 ```
 */
export async function beamCachyosPlainImageId(): Promise<string> {
  /**
   Containerfile Beam builds.
   */
  const path = await writeContainerfile();
  tagged({
    tag: beamCachyosPlainImageId.name,
    l,
  },)
    .info(
    `asking Beam for a CachyOS image from ${BASE_IMAGE}, the one for every x86-64 processor; the first build takes a while`,
    );
  /**
   What `beam image build` answered.
   */
  const answer = await runBeam({
    args: [
      'image',
      'build',
      '--dockerfile',
      path,
      '--format',
      'json',
    ],
  },);
  if (answer.status !== 0) {
    throw new BeamCreateFailureError({
      kind: 'malformed-config',
      message: `beam image build of the CachyOS image exited ${String(answer.status ?? 'without a status',)}, so no sandbox was made: ${
        maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),)
      }`,
    },);
  }
  return imageIdOfBuildAnswer(answer.stdout,);
}

//endregion Build
