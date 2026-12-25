/**
 What a person meets when a clone names a ReactOS guest as its source: one
 sentence saying why mvm does not clone one and what to run instead, and no
 folder left for the clone. A ReactOS guest crashes as it shuts down, so mvm has
 no clean way to stop it, and a copy of one stopped by force started without its
 guest agent answering in the live run of 2026-12-19
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).

 The control clones a Linux source in the same sandbox, which gets past the
 refusal and stops later at the missing `qemu-img`, so a green proves the
 refusal is the ReactOS source's alone. No domain, guest or real disk exists.

 @module
 */

import {
  access,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Writes a source machine of one family under the sandbox's vms directory.

 @param osFamily - the family its record names

 @param sandbox - sandbox whose vms directory receives the source
 */
async function writeSource({
  osFamily,
  sandbox,
}: {
  readonly osFamily: 'linux' | 'reactos';
  readonly sandbox: Sandbox;
},): Promise<void> {
  /**
   Folder of the source machine.
   */
  const folder = join(sandbox.vms, 'source',);
  await mkdir(folder, { recursive: true, },);
  await writeFile(join(folder, 'disk.qcow2',), 'the source disk\n',);
  await writeFile(
    join(folder, 'meta.json',),
    JSON.stringify((osFamily === 'reactos')
      ? { createdAt: '2026-12-19T00:00:00.000Z', defaultUser: 'Administrator', fileTransfer: 'guest-agent', image: 'reactos', osFamily, screen: 'on', shell: 'cmd.exe', }
      : { createdAt: '2026-12-19T00:00:00.000Z', defaultUser: 'ubuntu', image: 'ubuntu', osFamily, shell: '/bin/bash', },),
  );
}

/**
 Whether a path exists.
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

await describe({
  name: 'a clone of a ReactOS guest',
  concurrency: 1,
  children: [
    it({
      name: 'is refused with the reason and the create to run instead, and leaves no folder',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeSource({ osFamily: 'reactos', sandbox, },);
        const made = await runCli({ args: ['create', 'copy', '--from', 'source',], env: fakeVirshEnv(sandbox,), sandbox, },);
        expect(made.exitCode,).toBe(1,);
        expect(made.stderr,).toContain('VM source is a ReactOS guest, which mvm does not clone',);
        expect(made.stderr,).toContain('mvm --backend libvirt create --image reactos copy',);
        expect(
          await exists(join(sandbox.vms, 'copy',),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'is not the only ReactOS refusal: a create without a screen is refused before anything is made',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const made = await runCli({ args: ['create', '--image', 'reactos', '--screen', 'off', 'headless',], env: fakeVirshEnv(sandbox,), sandbox, },);
        expect(made.exitCode,).toBe(1,);
        expect(made.stderr,).toContain('a ReactOS guest needs its screen',);
        expect(
          await exists(join(sandbox.vms, 'headless',),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'is the only source refused: a Linux source gets past to the disk copy',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeSource({ osFamily: 'linux', sandbox, },);
        const made = await runCli({ args: ['create', 'copy', '--from', 'source',], env: fakeVirshEnv(sandbox,), sandbox, },);
        expect(made.stderr,).not.toContain('which mvm does not clone',);
        expect(made.stderr,).toContain('qemu-img',);
      },
    },),
  ],
},);
