/**
 Controls for `cachyos-plain` on Beam, through the built `mvm` and the stand-in
 `beam` command.

 No provider is asked anything: what the stand-in answers rests on no claim
 about what Beam really answers.

 @module
 */

import { CACHYOS_IMAGE_BY_LEVEL, } from '@monochromatic-dev/cachyos-image-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  type BeamWorld,
  prepareBeamWorld,
  readBeamWorld,
} from '../beam/fixture.beam-world.ts';

//region Helpers

/**
 Longest one case may take.
 */
const CASE_TIMEOUT_MS = 120_000;

/**
 Runs built `mvm` commands, one after another, against one stand-in world.

 @param commands - argument lists, each starting at `--backend`

 @param scenario - what the stand-in answers

 @param standingContainerfile - text already standing where mvm writes its Containerfile

 @param standingHandler - text already standing where mvm writes its handler

 @returns each command's result, every `beam` call and the world afterwards

 @example
 ```ts
 const ran = await runAtBeam({ commands: [['--backend', 'beam-container', 'create', 'dev-01']] });
 ```
 */
async function runAtBeam({
  commands,
  scenario = {},
  standingContainerfile,
  standingHandler,
}: {
  readonly commands: readonly (readonly string[])[];
  readonly standingContainerfile?: string;
  readonly standingHandler?: string;
  readonly scenario?: Omit<BeamWorld, 'machines'>;
},) {
  await using sandbox = await createSandbox({},);
  /**
   State directory of this case's stand-in.
   */
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
    scenario,
  },);
  if ((standingContainerfile !== undefined) || (standingHandler !== undefined)) {
    /**
     Numbered folder as an earlier create of today would have left it.
     */
    const askFolder = join(
      sandbox.home,
      '.cache',
      'mvm',
      'beam-container-cachyos-plain-images',
      '1',
    );
    await mkdir(
      join(
        askFolder,
        'context',
      ),
      { recursive: true, },
    );
    await mkdir(
      join(
        askFolder,
        'handler',
      ),
    );
    await writeFile(
      join(
        askFolder,
        'ask.json',
      ),
      JSON.stringify({
        askedAtMs: Date.now(),
        imageId: '',
        seenAtMs: Date.now(),
      },),
    );
    if (standingContainerfile !== undefined) {
      await writeFile(
        join(
          askFolder,
          'context',
          'Containerfile',
        ),
        standingContainerfile,
      );
    }
    if (standingHandler !== undefined) {
      await writeFile(
        join(
          askFolder,
          'handler',
          'mvm_beam_cachyos_plain_image.py',
        ),
        standingHandler,
      );
    }
  }
  /**
   Each command's result in order.
   */
  const results: Awaited<ReturnType<typeof runCli>>[] = [];
  for (const args of commands) {
    // oxlint-disable-next-line no-await-in-loop -- a later command reads what an earlier one left
    results.push(await runCli({
      args,
      backendWords: [],
      env: beamEnv({ state, }),
      sandbox,
    },),);
  }
  /**
   Calls without the two global flags every call starts with.
   */
  const calls = (await beamCalls({ state, },)).map(function ownWords(call,) {
    return call.filter(function isOwn(word,) {
      return (word !== '--no-input') && (word !== '--json');
    },);
  },);
  return {
    calls,
    results,
    world: await readBeamWorld({ state, },),
  };
}

/**
 Words creating a Beam container from one image.

 @param image - image named

 @param name - machine name

 @returns the argument list

 @example
 ```ts
 createWords({ image: 'cachyos-plain', name: 'dev-01' });
 ```
 */
function createWords({
  image,
  name,
}: {
  readonly image: string;
  readonly name: string;
},): readonly string[] {
  return [
    '--backend',
    'beam-container',
    'create',
    '--image',
    image,
    name,
  ];
}

//endregion Helpers

await describe({
  name: 'cachyos-plain at Beam',
  children: [
    it({
      name: 'builds the image for every x86-64 processor with what mvm runs inside, and starts the container from it',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'cachyos-plain',
            name: 'dev-01',
          },),],
        },);
        expect(ran.results[0]?.exitCode,).toBe(0,);
        const [build,] = ran.world
          .imageBuilds
          ?? [];
        const [from, run,] = (build?.text ?? '').split('\n',);
        expect(from,).toBe(`FROM ${CACHYOS_IMAGE_BY_LEVEL.plain}`,);
        /**
         What stands before the install in the one `RUN`: pacman is set to run
         a package's hooks in a container.
         */
        const setting = `RUN ${PACMAN_HOOKS_IN_A_CONTAINER_COMMAND} && `;
        expect((run ?? '').startsWith(setting,),).toBe(true,);
        const installing = (run ?? '').slice(setting.length,);
        const installed = installing.slice(
          0,
          installing.indexOf(' && ',),
        )
          .split(' ',);
        for (const needed of ['bash', 'coreutils', 'git', 'util-linux', 'curl', 'tar',])
          expect(installed,).toContain(needed,);
        const create = ran.calls
          .find(function isCreate(call,) {
            return (call[0] === 'container') && (call[1] === 'create');
          },);
        expect(create?.[(create.indexOf('--image-id',)) + 1],).toBe(`image-standin-${
          createHash('sha256',)
            .update(build?.text ?? '',)
            .digest('hex',)
            .slice(0, 12,)
        }`,);
        expect(ran.calls[0]?.slice(
          0,
          2,
        ),).toEqual(['image', 'build',],);
      },
    },),
    it({
      name: 'gives a second build the same handler and Containerfile, alone in its folder, at the same path and mode',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: ['dev-01', 'dev-02',].map(function create(name,) {
            return createWords({
              image: 'cachyos-plain',
              name,
            },);
          },),
        },);
        const [first, second,] = ran.world
          .imageBuilds
          ?? [];
        expect(second,).toEqual(first,);
        expect(first?.contextNames,).toEqual(['Containerfile',],);
        expect(first?.mode,).toBe(0o644,);
        expect(first?.handler,).not.toBe('',);
        expect(first?.handler,).not.toContain('dev-01',);
        expect(first?.handler,).not.toContain('mvm-cli-test-',);
      },
    },),
    it({
      name: 'ends the create with what Beam said when the build fails, and makes no container',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const words = 'error: failed to synchronize all databases';
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'cachyos-plain',
            name: 'dev-01',
          },),],
          scenario: { imageBuildFails: words, },
        },);
        expect(ran.results[0]?.exitCode,).not.toBe(0,);
        expect(ran.results[0]?.stderr,).toContain(words,);
        expect(ran.calls
          .map(function subcommand(call,) {
            return call[0];
          },),).toEqual(['image',],);
      },
    },),
    it({
      name: 'replaces a Containerfile left with other text before Beam reads it',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'cachyos-plain',
            name: 'dev-01',
          },),],
          standingContainerfile: 'FROM docker.io/library/ubuntu:24.04\n',
        },);
        expect(ran.world
          .imageBuilds?.[0]?.text,).toContain(`FROM ${CACHYOS_IMAGE_BY_LEVEL.plain}\n`,);
      },
    },),
    it({
      name: 'builds with Beam\'s Python step switched off, through a handler and never --dockerfile',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'cachyos-plain',
            name: 'dev-01',
          },),],
          standingHandler: 'image = None\n',
        },);
        expect(ran.results[0]?.exitCode,).toBe(0,);
        expect(ran.world
          .imageBuilds?.[0]?.handler
          .split('\n',),).toContain('image.ignore_python = True',);
        expect(ran.calls[0],).not.toContain('--dockerfile',);
      },
    },),
    it({
      name: 'makes no container when a build that ended well names no image',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'cachyos-plain',
            name: 'dev-01',
          },),],
          scenario: { imageBuildAnswers: '{"success":true,"image_id":""}\n', },
        },);
        expect(ran.results[0]?.exitCode,).not.toBe(0,);
        expect(ran.results[0]?.stderr,).toContain('no successful build with an image_id',);
        expect(ran.calls
          .map(function subcommand(call,) {
            return call[0];
          },),).toEqual(['image',],);
      },
    },),
    it({
      name: 'refuses another image naming what works, and asks Beam nothing',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'alpine',
            name: 'dev-01',
          },),],
        },);
        expect(ran.results[0]?.exitCode,).not.toBe(0,);
        expect(ran.results[0]?.stderr,).toContain('use --image cachyos-plain, omit the image',);
        expect(ran.calls,).toEqual([],);
      },
    },),
    it({
      name: 'refuses the dev-tools cachyos image naming what works, and asks Beam nothing',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [createWords({
            image: 'cachyos',
            name: 'dev-01',
          },),],
        },);
        expect(ran.results[0]?.exitCode,).not.toBe(0,);
        expect(ran.results[0]?.stderr,).toContain('use --image cachyos-plain here',);
        expect(ran.calls,).toEqual([],);
      },
    },),
    it({
      name: 'builds nothing for a request refused for its location',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [[
            ...createWords({
              image: 'cachyos-plain',
              name: 'dev-01',
            },),
            '--location',
            'us-central1',
          ],],
        },);
        expect(ran.results[0]?.exitCode,).not.toBe(0,);
        expect(ran.calls,).toEqual([],);
      },
    },),
    it({
      name: 'builds no image and names none when no image is asked for',
      timeout: CASE_TIMEOUT_MS,
      fn: async () => {
        const ran = await runAtBeam({
          commands: [['--backend', 'beam-container', 'create', 'dev-01',],],
        },);
        expect(ran.results[0]?.exitCode,).toBe(0,);
        expect(ran.world
          .imageBuilds,).toBeUndefined();
        expect(ran.calls
          .some(function namesAnImage(call,) {
            return call.includes('--image-id',);
          },),).toBe(false,);
      },
    },),
    ...([
      { command: ['create', 'dev-01',], made: 'create', seconds: '900', },
      { command: ['run', '--', 'true',], made: 'run', seconds: '4500', },
    ] as const).map(function lifetimeOf({
      command,
      made,
      seconds,
    },) {
      return it({
        name: `gives a container made by ${made} a lifetime of ${seconds} seconds`,
        timeout: CASE_TIMEOUT_MS,
        fn: async () => {
          const ran = await runAtBeam({
            commands: [['--backend', 'beam-container', ...command,],],
          },);
          expect(ran.results[0]?.exitCode,).toBe(0,);
          /**
           The call that made the container.
           */
          const create = ran.calls
            .find(function isCreate(call,) {
              return (call[0] === 'container') && (call[1] === 'create');
            },);
          expect(create?.[(create.indexOf('--ttl',)) + 1],).toBe(seconds,);
        },
      },);
    },),
    ...['cachyos', 'cachyos-plain',].map(function refusedOnAVirtualMachine(image,) {
      return it({
        name: `refuses --image ${image} on a Beam virtual machine before asking Beam anything`,
        timeout: CASE_TIMEOUT_MS,
        fn: async () => {
          const ran = await runAtBeam({
            commands: [['--backend', 'beam', 'create', '--image', image, 'dev-01',],],
          },);
          expect(ran.results[0]?.exitCode,).not.toBe(0,);
          expect(ran.results[0]?.stderr,).toContain('need Debian or Ubuntu',);
          expect(ran.calls,).toEqual([],);
        },
      },);
    },),
  ],
},);
