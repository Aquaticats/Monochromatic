/**
 The commands a Linux bake's user-data runs in its guest: a failed step still
 starts the guest agent and writes no marker, a confined guest's agent is
 restarted, and the guest powers off only when no agent is left to ask.

 The commands are taken from the generated user-data and run by this host's
 `sh`, with the guest's programs replaced by stand-ins that record their
 arguments and the guest's paths moved into a disposable directory.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  chmod,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  GUEST_AGENT_BAKE_GATE_DROP_IN_PATH,
  GUEST_BAKE_READY_MARKER_PATH,
  IMAGES,
  type LinuxImageSpec,
  templateUserData,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';
import { endAtTheLastResort, } from './fixture.wait-with-an-end.ts';

/**
 One disposable guest: stand-in programs, the files they record into, and where
 the guest's paths went.
 */
async function guest({
  agentRuns = false,
  failing = '',
}: {
  readonly agentRuns?: boolean;
  readonly failing?: string;
},) {
  /**
   Folder of this guest.
   */
  const folder = await mkdtemp(join(
    scratchRoot(),
    'mvm-bake-guest-',
  ),);
  /**
   Calls the stand-ins received, one line each.
   */
  const calls = join(
    folder,
    'calls',
  );
  await writeFile(
    calls,
    '',
  );
  await Promise.all([
    'systemctl',
    'fstrim',
    'sync',
    'rc-update',
    'service',
  ].map(async function writeStandIn(name,) {
    /**
     Path of the stand-in.
     */
    const path = join(
      folder,
      name,
    );
    await writeFile(
      path,
      `#!/bin/sh\necho "${name} $*" >> '${calls}'\ntest "${name} $*" != '${failing}'\n`,
    );
    await chmod(
      path,
      0o700,
    );
  },),);
  await writeFile(
    join(
      folder,
      'pidof',
    ),
    `#!/bin/sh\nexit ${agentRuns ? '0' : '1'}\n`,
  );
  await chmod(
    join(
      folder,
      'pidof',
    ),
    0o700,
  );
  /**
   Where the guest's agent gate stands.
   */
  const gate = join(
    folder,
    'gate',
  );
  /**
   Where the guest's marker stands.
   */
  const marker = join(
    folder,
    'marker',
  );
  return {
    calls,
    marker,
    /**
     Runs one command text of the user-data as the guest would.

     @returns the command's exit status
     */
    async runs(command: string,): Promise<unknown> {
      /**
       The command with the guest's paths moved into this folder.
       */
      const moved = command
        .replaceAll(
        GUEST_BAKE_READY_MARKER_PATH,
        marker,
        )
        .replaceAll(
        GUEST_AGENT_BAKE_GATE_DROP_IN_PATH,
        gate,
        );
      /**
       Search path with the stand-ins first.
       */
      const path = [
        folder,
        String(process.env.PATH,),
      ].join(delimiter,);
      /**
       The guest's shell running the command.
       */
      const shell = spawn(
        '/bin/sh',
        [
          '-c',
          moved,
        ],
        { env: { PATH: path, }, },
      );
      /**
       Ends the child should it never close.
       */
      const bound = endAtTheLastResort({ child: shell, },);
      /**
       What the close event carries; the exit status first.
       */
      const closed: readonly unknown[] = await once(
        shell,
        'close',
      );
      bound.throwIfEnded();
      return closed[0];
    },
  };
}

/**
 The text between `/bin/sh -c '` and the closing quote of the user-data's one bake command.
 */
function bakeCommand(userData: string,): string {
  /**
   How the line starts.
   */
  const start = "  - /bin/sh -c '";
  /**
   The bake's line.
   */
  const line = userData.split('\n',)
    .find(function isBakeLine(candidate,) {
      return candidate.startsWith(start,);
    },) ?? '';
  return line.slice(
    start.length,
    -1,
  );
}

/**
 The bake command of one built-in image's user-data.
 */
function bakeOf(image: 'alpine' | 'fedora' | 'ubuntu',): string {
  /**
   User-data a plain bake of the image writes.
   */
  const userData = templateUserData({
    guest: IMAGES[image] as LinuxImageSpec,
    name: 'bake',
  },);
  return bakeCommand(userData,);
}

/**
 The condition of the power state, as the command cloud-init runs, or empty text.
 */
function powerStateCondition(userData: string,): string {
  /**
   What stands before the command.
   */
  const start = "condition: [ sh, -c, '";
  if (!userData.includes(start,))
    return '';
  /**
   Where the command begins.
   */
  const from = userData.indexOf(start,);
  return userData.slice(
    (from + start.length),
    userData.indexOf("' ]", from,),
  );
}

/**
 Whether the guest's marker was written.
 */
async function written(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

await describe({
  name: templateUserData.name,
  children: [
    ...[
      {
        failing: 'systemctl enable --now qemu-guest-agent',
        image: 'ubuntu' as const,
        label: 'a systemd guest whose agent will not start',
      },
      {
        failing: 'service qemu-guest-agent start',
        image: 'alpine' as const,
        label: 'an OpenRC guest whose agent will not start',
      },
    ].map(function marksNothing({
      failing,
      image,
      label,
    },) {
      return it({
        name: `writes no marker in ${label}`,
        fn: async () => {
          /**
           The guest the command runs in.
           */
          const machine = await guest({ failing, },);
          /**
           The bake command of this image.
           */
          const command = bakeOf(image,);
          expect(await machine.runs(command,),).not.toBe(0,);
          expect(await written(machine.marker,),).toBe(false,);
        },
      },);
    },),
    it({
      name: 'starts the guest agent after a failed step, so the host can ask it, and writes no marker',
      fn: async () => {
        /**
         The guest the command runs in.
         */
        const machine = await guest({},);
        /**
         User-data whose removal script is not there, so that step fails.
         */
        const userData = templateUserData({
          guest: IMAGES.ubuntu as LinuxImageSpec,
          machineTraces: {
            script: 'exit 1',
            scriptPath: '/nonexistent/removal.sh',
          },
          name: 'bake',
        },);
        /**
         Its bake command.
         */
        const command = bakeCommand(userData,);
        expect(await machine.runs(command,),).not.toBe(0,);
        expect(await readFile(machine.calls, 'utf8',),).toContain('systemctl restart qemu-guest-agent',);
        expect(await written(machine.marker,),).toBe(false,);
      },
    },),
    it({
      name: "restarts a confined guest's agent before the marker, and no other guest's",
      fn: async () => {
        /**
         The calls a good bake of one image makes, and whether it marked.
         */
        async function bake(image: 'fedora' | 'ubuntu',) {
          /**
           The guest the command runs in.
           */
          const machine = await guest({},);
          /**
           The bake command of this image.
           */
          const command = bakeOf(image,);
          expect(await machine.runs(command,),).toBe(0,);
          expect(await written(machine.marker,),).toBe(true,);
          return await readFile(machine.calls, 'utf8',);
        }
        expect(await bake('fedora',),).toContain('systemctl restart qemu-guest-agent',);
        expect(await bake('ubuntu',),).not.toContain('systemctl restart',);
      },
    },),
    it({
      name: 'powers the guest off only when the bake is unfinished and no agent runs',
      fn: async () => {
        /**
         User-data of a plain bake.
         */
        const userData = templateUserData({
          guest: IMAGES.alpine as LinuxImageSpec,
          name: 'bake',
        },);
        /**
         Command cloud-init asks before it powers off.
         */
        const condition = powerStateCondition(userData,);
        expect(condition,).not.toBe('',);
        /**
         A guest with no agent and no marker.
         */
        const stranded = await guest({},);
        expect(await stranded.runs(condition,),).toBe(0,);
        await writeFile(stranded.marker, '',);
        expect(await stranded.runs(condition,),).not.toBe(0,);
        /**
         A guest whose agent answers.
         */
        const answering = await guest({ agentRuns: true, },);
        expect(await answering.runs(condition,),).not.toBe(0,);
      },
    },),
  ],
},);
