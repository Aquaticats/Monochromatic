/**
 The CachyOS image `cachyos-plain` starts from on a Beam container sandbox.

 `beam container create` takes no registry reference, only `--image-id` of an
 image `beam image build` made, so mvm writes one Containerfile and asks Beam to
 build it before the sandbox is made.

 The build is asked for through a Python handler mvm writes, never
 `--dockerfile`. `--dockerfile` leaves the client's default
 `python_version="python3"` with `ignore_python` false
 (`beta9/abstractions/image.py:156,381` of the installed `beam-client` 0.2.245),
 and Beam's builder then adds a step of its own that installs a Python with
 `apt-get` into an image that has none (`image.py:177-178`), which ends a
 CachyOS build with `apt-get: command not found` (a real build on 2026-12-23).
 The command has no flag for `ignore_python`; a handler sets it on the image, as
 the client does for images of any system (`beta9/abstractions/pod.py:249`,
 `beta9/cli/extraclick.py:392`, `beta9/cli/vm.py:96`).

 A build of the same Containerfile is how an image's ID is found
 again: `Image.build()` in the installed `beam-client` 0.2.245
 (`beta9/abstractions/image.py:741-751`) asks Beam `verify_image_build` first and
 answers the ID of the image that exists, building nothing. What Beam is asked
 holds `ignore_python`, the Containerfile's text and the ID of the synced context folder
 (`image.py:695-710`), and that ID follows from each file's relative name,
 content and mode (`beta9/sync.py:631-636`). So the folder holds the
 Containerfile alone, always at one mode.

 A new image needs a text Beam has not seen, and no layer of an earlier build may
 serve it. So the time of the ask stands inside the one `RUN` instruction: a
 comment or a later instruction would leave that instruction's text, and with it
 a builder's cached layer of old packages, as it was. Which time that is, is
 decided in `which-cachyos-build-beam-is-asked-for.ts`.

 @module
 */

import { CACHYOS_IMAGE_BY_LEVEL, } from '@monochromatic-dev/cachyos-image-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import {
  createHash,
  randomUUID,
} from 'node:crypto';
import {
  chmod,
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { CACHE_DIR, } from '../../config.ts';
import { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/pacman-hooks-in-a-container.ts';
import { BeamCreateFailureError, } from '../beam-failure.ts';
import { isRecord as isBeamRecord, } from '../plain-record.ts';
import {
  maskBeamText,
  runBeam,
} from '../beam-command-runner.ts';
import { storedImageAgeWords, } from '../stored-cloud-images/index.ts';
import {
  type BeamImageAsk,
  currentBeamImageAsk,
  recordBeamImageAnswer,
} from './which-cachyos-build-beam-is-asked-for.ts';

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
 Containerfile Beam builds for one ask. pacman is first set to run hooks without a
 network namespace of their own, which a Beam container cannot make either, so an
 install in the container runs them
 (`doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md`);
 `--disable-sandbox` covers the rest of its sandbox for this one install; the full
 upgrade is what pacman needs before it installs. The last command does nothing:
 `:` ignores its word, which only makes this `RUN` differ from every other ask's.

 @param askedAtMs - time of the ask

 @returns the Containerfile's text

 @example
 ```ts
 const text = containerfileAskedAt(Date.now());
 ```
 */
function containerfileAskedAt(askedAtMs: number,): string {
  return [
    `FROM ${BASE_IMAGE}`,
    `RUN ${PACMAN_HOOKS_IN_A_CONTAINER_COMMAND} && pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed ${
      GUEST_PACKAGES.join(' ',)
    } && rm --recursive --force /var/cache/pacman/pkg/* /var/lib/pacman/sync/* && : asked-at-${String(askedAtMs,)}`,
    '',
  ].join('\n',);
}

/**
 Containerfile Beam builds for a compiled program's exact base image: the
 base's own image alone, with an ask time inside its one RUN instruction so a
 new ask starts a fresh layer.

 @param baseImage - container image reference of the target base

 @param askedAtMs - time of the ask

 @returns the Containerfile's text

 @example
 ```ts
 const text = buildBaseContainerfileAskedAt('docker.io/library/ubuntu:26.04', Date.now());
 ```
 */
function buildBaseContainerfileAskedAt({
  askedAtMs,
  baseImage,
}: {
  readonly askedAtMs: number;
  readonly baseImage: string;
},): string {
  return [
    `FROM ${baseImage}`,
    `RUN : asked-at-${String(askedAtMs,)}`,
    '',
  ].join('\n',);
}

/**
 Folder under mvm's cache holding one numbered folder for each image asked for.
 */
const ASK_FOLDER: string = join(
  CACHE_DIR,
  'beam-container-cachyos-plain-images',
);

/**
 Folder inside a numbered folder that Beam syncs as the build context, holding
 the Containerfile alone.
 */
const CONTEXT_FOLDER_NAME = 'context';

/**
 Folder inside a numbered folder the handler stands in and `beam` is run from.
 It is not the context folder, because Python leaves its compiled copy of the
 handler beside it.
 */
const HANDLER_FOLDER_NAME = 'handler';

/**
 What a create says before it has Beam build.
 */
const HOW_LONG =
  'the create takes longer while Beam builds it (measured on 2026-12-23: 44 seconds for a create with the build, 3 without)';

/**
 File name of the handler, which Python imports by the name before `.py`.
 */
const HANDLER_NAME = 'mvm_beam_cachyos_plain_image.py';

/**
 Python handler `beam image build` imports. It is fixed text: nothing a person
 typed, and no path of this computer, is written into it. Its relative path is
 read from the folder `beam` is run from.
 */
const HANDLER: string = [
  'from beam import Image',
  '',
  'image = Image.from_dockerfile("../context/Containerfile")',
  'image.ignore_python = True',
  '',
].join('\n',);

/**
 Mode of both written files; the Containerfile's is part of what Beam tells
 images apart by.
 */
const FILE_MODE = 0o644;

//endregion Constants

//region Files

/**
 Writes one of mvm's files into its folder unless it already stands there. The
 new file is staged beside the folder, never inside it, so a build syncing the
 folder meanwhile sees only a whole file.

 @param folder - folder holding the file

 @param name - file name inside it

 @param text - whole content

 @example
 ```ts
 await writeOwnFile({ folder, name: 'Containerfile', text: CONTAINERFILE });
 ```
 */
async function writeOwnFile({
  folder,
  name,
  text,
}: {
  readonly folder: string;
  readonly name: string;
  readonly text: string;
},): Promise<void> {
  /**
   Path the file is read under.
   */
  const path = join(
    folder,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  try {
    if (await readFile(
      path,
      'utf8',
    ) === text) {
      await chmod(
        path,
        FILE_MODE,
      );
      return;
    }
  }
  catch (error) {
    if (!hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      throw error;
    tagged({
      tag: writeOwnFile.name,
      l,
    },)
      .debug(`no ${name} stands yet: ${caughtValueText(error,)}`,);
  }
  /**
   Name the whole file is written under before it moves into the folder.
   */
  const staged = `${folder}.part-${randomUUID()}`;
  await writeFile(
    staged,
    text,
  );
  await chmod(
    staged,
    FILE_MODE,
  );
  await rename(
    staged,
    path,
  );
}

//endregion Files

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
 Has Beam build the image of one ask, or find the one it built for it before.

 No deadline stops the build: no measurement says how long one takes.

 @param ask - which image

 @returns Beam's ID of the image

 @throws {@link BeamCreateFailureError} with Beam's own words when the build fails

 @example
 ```ts
 const imageId = await imageIdBeamAnswers(ask);
 ```
 */
async function imageIdBeamAnswers({
  ask,
  containerfile,
}: {
  readonly ask: BeamImageAsk;
  readonly containerfile: string;
},): Promise<string> {
  /**
   Folder the handler stands in.
   */
  const handlerFolder = join(
    ask.folder,
    HANDLER_FOLDER_NAME,
  );
  await writeOwnFile({
    folder: join(
      ask.folder,
      CONTEXT_FOLDER_NAME,
    ),
    name: 'Containerfile',
    text: containerfile,
  },);
  await writeOwnFile({
    folder: handlerFolder,
    name: HANDLER_NAME,
    text: HANDLER,
  },);
  /**
   What `beam image build` answered.
   */
  const answer = await runBeam({
    args: [
      'image',
      'build',
      `${HANDLER_NAME}:image`,
      '--format',
      'json',
    ],
    cwd: handlerFolder,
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

/**
 The plain CachyOS image a create starts from, under 24 hours old: the one this
 computer already had Beam build, or a new one Beam builds first. Says which, and
 how old or how long.

 @returns Beam's ID of the image

 @throws {@link BeamCreateFailureError} with Beam's own words when the build fails

 @example
 ```ts
 const imageId = await beamCachyosPlainImageId();
 ```
 */
export async function beamCachyosPlainImageId(): Promise<string> {
  /**
   Logger of this image.
   */
  const rl = tagged({
    tag: beamCachyosPlainImageId.name,
    l,
  },);
  /**
   Which image is asked for.
   */
  const ask = await currentBeamImageAsk({ askFolder: ASK_FOLDER, },);
  if (ask.imageId === '') {
    rl.info(
      `this computer has no plain CachyOS image under 24 hours old from Beam, so Beam is asked to build a new one from ${BASE_IMAGE}, the one for every x86-64 processor: ${HOW_LONG}`,
    );
  }
  else {
    rl.info(`using the plain CachyOS image ${ask.imageId} at Beam, which is ${
      storedImageAgeWords({
        image: {
          digest: '',
          madeAtMs: ask.askedAtMs,
          madeByMvm: true,
          name: ask.imageId,
        },
        nowMs: Date.now(),
      },)
    }`,);
  }
  /**
   When Beam was asked.
   */
  const startedMs = Date.now();
  /**
   Beam's ID of the image.
   */
  const imageId = await imageIdBeamAnswers({
    ask,
    containerfile: containerfileAskedAt(ask.askedAtMs,),
  },);
  /**
   Whole seconds Beam took.
   */
  const seconds = String(Math.round((Date.now() - startedMs) / MS_PER_SECOND,),);
  if (ask.imageId === '')
    rl.info(`Beam had the new plain CachyOS image ${imageId} ready after ${seconds} seconds`,);
  else if (imageId !== ask.imageId)
    rl.info(`Beam answered with another image, ${imageId}, after ${seconds} seconds, so it built a new one`,);
  await recordBeamImageAnswer({
    ask,
    imageId,
  },);
  return imageId;
}

/**
 Beam's ID of an image of one exact base image reference, under
 {@link STORED_IMAGE_LIFETIME_MS} old: the one this computer had Beam build for
 it, or a new one Beam builds first. Each base image reference keeps its own
 ask folder, so Ubuntu and each CachyOS processor level never share an image.

 @param baseImage - full container image reference of the target base

 @returns Beam's ID of the image

 @throws {@link BeamCreateFailureError} with Beam's own words when the build fails

 @example
 ```ts
 const imageId = await beamBaseImageId({ baseImage: 'docker.io/library/ubuntu:26.04' });
 ```
 */
export async function beamBaseImageId({
  baseImage,
}: {
  readonly baseImage: string;
},): Promise<string> {
  /**
   Logger of this image.
   */
  const rl = tagged({
    tag: beamBaseImageId.name,
    l,
  },);
  /**
   Folder holding this base's numbered asks, named by a digest of the image
   reference.
   */
  const askFolder = join(
    CACHE_DIR,
    'beam-container-base-images',
    createHash('sha256',)
      .update(baseImage,)
      .digest('hex',)
      .slice(
      0,
      16,
      ),
  );
  /**
   Which image is asked for.
   */
  const ask = await currentBeamImageAsk({ askFolder, },);
  if (ask.imageId === '') {
    rl.info(
      `this computer has no image under 24 hours old at Beam built from ${baseImage}, so Beam is asked to build one: ${HOW_LONG}`,
    );
  }
  else {
    rl.info(`using the ${baseImage} image ${ask.imageId} at Beam, which is ${
      storedImageAgeWords({
        image: {
          digest: '',
          madeAtMs: ask.askedAtMs,
          madeByMvm: true,
          name: ask.imageId,
        },
        nowMs: Date.now(),
      },)
    }`,);
  }
  /**
   When Beam was asked.
   */
  const startedMs = Date.now();
  /**
   Beam's ID of the image.
   */
  const imageId = await imageIdBeamAnswers({
    ask,
    containerfile: buildBaseContainerfileAskedAt({
      askedAtMs: ask.askedAtMs,
      baseImage,
    },),
  },);
  /**
   Whole seconds Beam took.
   */
  const seconds = String(Math.round((Date.now() - startedMs) / MS_PER_SECOND,),);
  rl.info(`Beam had the ${baseImage} image ${imageId} ready after ${seconds} seconds`,);
  await recordBeamImageAnswer({
    ask,
    imageId,
  },);
  return imageId;
}

//endregion Build
