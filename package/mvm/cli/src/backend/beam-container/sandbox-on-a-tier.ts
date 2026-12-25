/**
 Asking Beam for a container sandbox on a capacity tier.

 `beam container create` has no flag for the tier, and a sandbox made without one
 runs on the account's default, `performance`, at almost eight times the spot
 price. Beam's Python `Sandbox` takes the tier. mvm starts no Python of its own,
 so it hands the `beam` command a handler, the way the plain CachyOS image is
 built: `beam image build` imports the handler, which makes the sandbox on import
 and then answers with the image the sandbox starts from, which Beam has already.
 (`doc/troubleshooting/beam-container-create-has-no-flag-for-the-cpu-tier.md`)

 Beam answers a create before the sandbox runs, and one waiting for spare
 capacity says nothing. So the handler runs one command in it, and a sandbox that
 has not run it in time is ended and counted as refused for lack of room.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { CACHE_DIR, } from '../../config.ts';
import type { BeamTier, } from '../beam-configuration.ts';
import { isRecord as isBeamRecord, } from '../plain-record.ts';
import { runBeam, } from '../beam-command-runner.ts';

//region Constants

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Milliseconds the whole ask may take before mvm stops the `beam` command.
 */
export const ASK_TIMEOUT_MS = 300_000;

/**
 Seconds a sandbox gets to run its first command. Beam's own answers of
 2026-12-25 took 1.2 to 3.4 seconds from the ask to the end of that command, on
 spot and on shared; ten times the longest leaves room for a slow moment and
 still lets the next offer be asked soon.
 */
const START_SECONDS = 34;

/**
 Folder under mvm's cache holding one folder for each ask, removed after it.
 */
const ASKS_FOLDER: string = join(
  CACHE_DIR,
  'beam-container-asks',
);

/**
 File name of the handler, which Python imports by the name before `.py`.
 */
const HANDLER_NAME = 'mvm_beam_container.py';

/**
 File the handler reads what to make from.
 */
const ASK_NAME = 'ask.json';

/**
 File the handler writes its answer to: the sandbox's identifier as soon as it
 has one, and what went wrong.
 */
const ANSWER_NAME = 'answer.json';

/**
 Python handler `beam image build` imports. It is fixed text: what a caller asks
 for reaches it as JSON in a file, never as Python.
 */
const HANDLER = `import json
import threading
from pathlib import Path

from beam import Image, Sandbox

here = Path(__file__).parent
ask = json.loads((here / "${ASK_NAME}").read_text())
answer = {}


def tell():
    (here / "${ANSWER_NAME}").write_text(json.dumps(answer))


image = Image.from_id(ask["image_id"]) if ask["image_id"] else Image(python_version="python3.11")
try:
    sandbox = Sandbox(
        image=image,
        name=ask["name"],
        cpu=ask["cpu"],
        memory=ask["memory_mib"],
        keep_warm_seconds=ask["ttl_seconds"],
        cpu_tier=ask["tier"],
    ).create()
    answer["container_id"] = sandbox.container_id
    tell()
    started = threading.Event()

    def first_command():
        if sandbox.process.exec("true").wait() == 0:
            started.set()

    threading.Thread(target=first_command, daemon=True).start()
    if not started.wait(ask["start_seconds"]):
        sandbox.terminate()
        answer["error"] = "no_spare_capacity: the container did not start in time"
except Exception as error:
    answer["error"] = str(error)
tell()
`;

//endregion Constants

//region Answer

/**
 What asking for a sandbox came to: its identifier, or Beam's words when none
 stands.
 */
export type SandboxAnswer =
  | {
    readonly kind: 'made';
    readonly containerId: string;
  }
    | {
      readonly kind: 'refused';
      readonly said: string;
      readonly timedOut: boolean;
    };

/**
 Reads the handler's answer file.

 @param path - path of the file

 @returns the fields it holds, empty when the handler never wrote it

 @throws Error when the file holds something else than a JSON record

 @example
 ```ts
 const { containerId, error } = await handlerAnswer(join(folder, 'answer.json'));
 ```
 */
async function handlerAnswer(path: string,): Promise<{
  readonly containerId: string;
  readonly error: string;
}> {
  /**
   Text the handler wrote, or an empty record.
   */
  const text = await (async function textOrEmpty(): Promise<string> {
    try {
      return await readFile(
        path,
        'utf8',
      );
    }
    catch (error: unknown) {
      if (!hasErrorCode({
        code: 'ENOENT',
        error,
      },))
        throw error;
      tagged({
        tag: handlerAnswer.name,
        l,
      },)
        .debug(`the handler left no answer: ${caughtValueText(error,)}`,);
      return '{}';
    }
  })();
  /**
   Parsed answer.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isBeamRecord(parsed,))
    throw new Error(`the sandbox handler answered something else than a record: ${text}`,);
  return {
    containerId: ((typeof parsed.container_id) === 'string') ? parsed.container_id : '',
    error: ((typeof parsed.error) === 'string') ? parsed.error : '',
  };
}

//endregion Answer

//region Ask

/**
 Makes one sandbox on one tier and waits until it runs commands.

 @param imageId - Beam's ID of the image it starts from, or empty text for Beam's default image

 @param memoryMiB - memory in mebibytes

 @param name - full sandbox name

 @param tier - capacity tier

 @param ttlSeconds - lifetime in seconds

 @param vcpus - virtual CPUs

 @returns the sandbox's identifier, or what Beam refused with; after a refusal no sandbox of this ask stands

 @example
 ```ts
 const answer = await sandboxOnATier({ imageId: '', memoryMiB: 8192, name: 'mvm-dev-01', tier: 'spot', ttlSeconds: 900, vcpus: 4 });
 ```
 */
export async function sandboxOnATier({
  imageId,
  memoryMiB,
  name,
  tier,
  ttlSeconds,
  vcpus,
}: {
  readonly imageId: string;
  readonly memoryMiB: number;
  readonly name: string;
  readonly tier: BeamTier;
  readonly ttlSeconds: number;
  readonly vcpus: number;
},): Promise<SandboxAnswer> {
  await mkdir(
    ASKS_FOLDER,
    { recursive: true, },
  );
  /**
   Folder of this ask, which no other ask shares.
   */
  const folder = await mkdtemp(join(
    ASKS_FOLDER,
    'ask-',
  ),);
  /**
   Removes the folder when this ask ends, however it ends.
   */
  await using _folder = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  await Promise.all([
    writeFile(
      join(
        folder,
        HANDLER_NAME,
      ),
      HANDLER,
    ),
    writeFile(
      join(
        folder,
        ASK_NAME,
      ),
      JSON.stringify({
        cpu: vcpus,
        image_id: imageId,
        memory_mib: memoryMiB,
        name,
        start_seconds: START_SECONDS,
        tier,
        ttl_seconds: ttlSeconds,
      },),
    ),
  ],);
  /**
   What the `beam` command that ran the handler answered.
   */
  const answer = await runBeam({
    args: [
      'image',
      'build',
      `${HANDLER_NAME}:image`,
      '--format',
      'json',
    ],
    cwd: folder,
    deadlineMs: ASK_TIMEOUT_MS,
  },);
  /**
   What the handler wrote.
   */
  const {
    containerId,
    error,
  } = await handlerAnswer(join(
    folder,
    ANSWER_NAME,
  ),);
  if ((containerId !== '')
    && (error === '')
    && (!answer.timedOut)) {
    return {
      containerId,
      kind: 'made',
    };
  }
  if (containerId !== '') {
    // The handler ends a sandbox that did not start; this ends one whose handler was cut off, and finds none otherwise.
    await runBeam({
      args: [
        'container',
        'stop',
        containerId,
      ],
      deadlineMs: ASK_TIMEOUT_MS,
    },);
  }
  return {
    kind: 'refused',
    said: (error === '')
      ? `${answer.stderr}${answer.stdout}`.trim()
      : error,
    timedOut: answer.timedOut,
  };
}

//endregion Ask
