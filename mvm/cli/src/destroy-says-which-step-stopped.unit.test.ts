/**
 The sentence a person reads when a `mvm destroy` on the libvirt backend stops
 part-way: which step failed, what that leaves standing, and what to type next,
 with libvirt's own answer under it rather than as the message.

 Every case here drives the built `mvm` against the stand-in `virsh`, in a
 sandbox with a disposable home. No libvirt domain and no guest exists in any
 arm, and no call reaches this host's libvirt.

 The failure texts the stand-in answers with are its own words, not captures:
 this host runs no `virsh` outside `mvm`. What a case proves is that mvm puts its
 own sentence first and quotes whatever the backend answered after it, not what
 libvirt says on a real host.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 What the stand-in answers when libvirt will not undefine a machine it still
 defines, made up here and named as such in the module doc.
 */
const UNDEFINE_REFUSED = [
  'error: Failed to undefine domain \'mvm-dev\'',
  'error: Requested operation is not valid: cannot undefine a domain that is running',
].join('\n',);

/**
 What the stand-in answers when libvirt drops the definition and then cannot
 delete a volume of the machine, which is the second failure mode a destroy can
 meet inside one step.
 */
/**
 The fixture home this test builds under the harness scratch root.
 */
await using homeDirectory = await mkdtempDisposable(join(scratchRoot(), 'mvm-destroy-home-',),);

const STORAGE_REFUSED = [
  'error: Failed to undefine domain \'mvm-clone-one\'',
  `error: Failed to remove volume '${join(homeDirectory.path, '.local/share/mvm/vms/clone-one/disk.qcow2',)}': Device or resource busy`,
].join('\n',);

/**
 What the stand-in answers when libvirt will not force-stop a machine that is
 still up.
 */
const STOP_REFUSED = [
  'error: Failed to destroy domain \'mvm-busy\'',
  'error: internal error: Failed to terminate process 4242 with SIGKILL',
].join('\n',);

/**
 What the stand-in answers when a listing is refused rather than answered.
 */
const LIST_REFUSED = 'error: Failed to get connection to the hypervisor';

/**
 The modes a folder is given before and after a case makes its removal fail.
 */
const READ_ONLY_MODE = 0o500;
const USABLE_MODE = 0o700;

/**
 Writes one machine's folder with a disk in it, so a case can tell a folder that
 is still there from one that is gone.

 @param name - folder name, which is the machine's name without the mvm- prefix

 @param sandbox - sandbox whose vms directory receives it

 @returns the folder's path

 @example
 ```ts
 const folder = await machineFolderWithDisk({ name: 'dev', sandbox });
 ```
 */
async function machineFolderWithDisk({
  name,
  sandbox,
}: {
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Folder this host keeps for the machine.
   */
  const folder = join(
    sandbox.vms,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(
      folder,
      'disk.qcow2',
    ),
    'a disk the stand-in never opens\n',
  );
  await writeFile(
    join(
      folder,
      'meta.json',
    ),
    '{"fileTransfer":"agent"}\n',
  );
  return folder;
}

/**
 The files under a folder, at any depth, or none when it is not there.

 @param path - folder to read

 @returns the relative paths of everything inside, sorted

 @example
 ```ts
 await filesUnder({ path: join(sandbox.vms, 'dev') });
 ```
 */
async function filesUnder({ path, }: { readonly path: string; },): Promise<readonly string[]> {
  try {
    return (await readdir(
      path,
      { recursive: true, },
    )).toSorted();
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    // A folder a destroy removed is the answer a case asks for, not a failure of
    // the case: nothing stands there.
    return [];
  }
}

/**
 The first line of what the command printed to standard error.

 @param stderr - everything the command wrote there

 @returns the first line, or empty text when it wrote nothing

 @example
 ```ts
 const first = firstLine({ stderr: result.stderr });
 ```
 */
function firstLine({ stderr, }: { readonly stderr: string; },): string {
  return stderr
    .split('\n',)
    .at(0,)
    ?? '';
}

//endregion Fixtures

await describe({
  name: 'a destroy that stops part-way says which step stopped',
  children: [
    //region The undefine

    it({
      name: 'names the definition, the disk and the folder when libvirt still defines the machine',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-dev',
              state: 'running',
            },
          ],
          undefineFailure: UNDEFINE_REFUSED,
        },);
        /**
         Folder this host kept for the machine.
         */
        const folder = await machineFolderWithDisk({
          name: 'dev',
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(firstLine({ stderr: destroyed.stderr, },),).toContain(
          'mvm: removing VM dev did not finish',
        );
        expect(destroyed.stderr,).toContain('the undefine',);
        expect(destroyed.stderr,).toContain('libvirt still defines mvm-dev',);
        expect(destroyed.stderr,).toContain(join(
          folder,
          'disk.qcow2',
        ),);
        expect(destroyed.stderr,).toContain(folder,);
        expect(destroyed.stderr,).toContain('mvm --backend libvirt destroy dev',);
        // The step's own sentence is the diagnostic, and the words the command
        // answered with are kept under it, labelled as that command's answer.
        expect(destroyed.stderr,).toContain('the command\'s answer (',);
        expect(destroyed.stderr,).toContain('error: Failed to undefine domain',);
        expect(firstLine({ stderr: destroyed.stderr, },),).not.toContain('Command exited with status',);
        // Nothing of the machine was removed, so the folder and its disk stand.
        expect(await filesUnder({ path: folder, },),).toContain('disk.qcow2',);
        expect(destroyed.stdout,).not.toContain('VM dev destroyed',);
      },
    },),

    it({
      name: 'names the volume that may be left when the definition went and the storage removal failed',
      fn: async () => {
        // The machine is a clone's name, so the folder could be removed without
        // deciding anything about a source machine this case never makes.
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-clone-one',
              state: 'running',
            },
          ],
          undefineDropsDefinition: true,
          undefineFailure: STORAGE_REFUSED,
        },);
        /**
         Folder this host kept for the machine.
         */
        const folder = await machineFolderWithDisk({
          name: 'clone-one',
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            'clone-one',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(firstLine({ stderr: destroyed.stderr, },),).toContain(
          'mvm: VM clone-one\'s definition is gone',
        );
        expect(destroyed.stderr,).toContain('could not remove the machine\'s storage',);
        expect(destroyed.stderr,).toContain('Failed to remove volume',);
        expect(destroyed.stderr,).not.toContain('libvirt still defines',);
        // The folder still goes, because nothing of the machine points at it any
        // more, and the sentence says so.
        expect(destroyed.stderr,).toContain(folder,);
        expect(await filesUnder({ path: folder, },),).toStrictEqual([],);
        expect(destroyed.stdout,).not.toContain('VM clone-one destroyed',);
      },
    },),

    it({
      name: 'names both commands when the undefine failed and the listing after it failed too',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-dev',
              state: 'running',
            },
          ],
          listFailure: LIST_REFUSED,
          undefineFailure: UNDEFINE_REFUSED,
        },);
        /**
         Folder this host kept for the machine.
         */
        const folder = await machineFolderWithDisk({
          name: 'dev',
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(firstLine({ stderr: destroyed.stderr, },),).toContain(
          'mvm: VM dev is in an unknown state',
        );
        expect(destroyed.stderr,).toContain('the listing',);
        expect(destroyed.stderr,).toContain(LIST_REFUSED,);
        expect(destroyed.stderr,).toContain('error: Failed to undefine domain',);
        expect(destroyed.stderr,).toContain('mvm --backend libvirt list',);
        expect(await filesUnder({ path: folder, },),).toContain('disk.qcow2',);
      },
    },),

    //endregion The undefine

    //region The force-stop

    it({
      name: 'names the domain as still up when the force-stop failed and libvirt reports it running',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-busy',
              state: 'running',
            },
          ],
          stopFailure: STOP_REFUSED,
        },);
        /**
         Folder this host kept for the machine.
         */
        const folder = await machineFolderWithDisk({
          name: 'busy',
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            'busy',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(firstLine({ stderr: destroyed.stderr, },),).toContain(
          'mvm: stopping VM busy did not finish',
        );
        expect(destroyed.stderr,).toContain('the force-stop',);
        expect(destroyed.stderr,).toContain('still reports mvm-busy as running',);
        expect(destroyed.stderr,).toContain(join(
          folder,
          'disk.qcow2',
        ),);
        expect(destroyed.stderr,).toContain('mvm --backend libvirt destroy busy',);
        expect(destroyed.stderr,).toContain('error: Failed to destroy domain',);
        // A domain that is still up must not have its disk removed from under it,
        // so the undefine was never sent.
        expect(
          (await sandbox.calls()).some(function isUndefine(call,) {
            return call.includes('undefine',);
          },),
        ).toBe(false,);
        expect(await filesUnder({ path: folder, },),).toContain('disk.qcow2',);
      },
    },),

    it({
      name: 'carries on to the undefine when the force-stop failed and libvirt reports the domain stopped',
      fn: async () => {
        // The control the case above rests on: the same failed force-stop, with a
        // domain libvirt reports shut off, is the machine a create made and left
        // off, and destroying it is not a failure.
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-off',
              state: 'shut off',
            },
          ],
          stopFailure: STOP_REFUSED,
        },);
        /**
         Folder this host kept for the machine.
         */
        const folder = await machineFolderWithDisk({
          name: 'off',
          sandbox,
        },);

        const destroyed = await runCli({
          args: [
            'destroy',
            'off',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(destroyed.stdout,).toContain('VM off destroyed',);
        expect(await filesUnder({ path: folder, },),).toStrictEqual([],);
      },
    },),

    //endregion The force-stop

    //region The folder

    it({
      name: 'names the folder when removing it failed after libvirt let the machine go',
      fn: async () => {
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-held',
              state: 'running',
            },
          ],
        },);
        /**
         Folder this host kept for the machine.
         */
        const folder = await machineFolderWithDisk({
          name: 'held',
          sandbox,
        },);
        /**
         Folder with no write bit, which keeps a file inside it from being removed.
         */
        const locked = join(
          folder,
          'shared',
          'locked',
        );
        await mkdir(
          locked,
          { recursive: true, },
        );
        await writeFile(
          join(
            locked,
            'kept.txt',
          ),
          'a file the removal cannot unlink\n',
        );
        await chmod(
          locked,
          READ_ONLY_MODE,
        );

        const destroyed = await runCli({
          args: [
            'destroy',
            'held',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        // The folder is made removable again so the sandbox can be removed with it.
        await chmod(
          locked,
          USABLE_MODE,
        );
        expect(destroyed.exitCode,).toBe(1,);
        expect(firstLine({ stderr: destroyed.stderr, },),).toContain(
          'mvm: removing the folder of VM held did not finish',
        );
        expect(destroyed.stderr,).toContain(folder,);
        expect(destroyed.stderr,).toContain('rm --recursive --force',);
        expect(destroyed.stderr,).toContain('the operating system\'s answer',);
        expect(destroyed.stderr,).toContain('permission denied',);
        expect(destroyed.stdout,).not.toContain('VM held destroyed',);
        expect(await filesUnder({ path: folder, },),).toContain(join(
          'shared',
          'locked',
          'kept.txt',
        ),);
      },
    },),

    //endregion The folder

    //region What is not a step failure

    it({
      name: 'a destroy of a folder libvirt never defined exits 0 and says so, without a step sentence',
      fn: async () => {
        await using sandbox = await createSandbox({ domains: [], },);
        /**
         Folder a create that died before it defined the machine left.
         */
        const folder = join(
          sandbox.vms,
          'left-by-a-create',
        );
        await mkdir(
          join(
            folder,
            'shared',
          ),
          { recursive: true, },
        );

        const destroyed = await runCli({
          args: [
            'destroy',
            'left-by-a-create',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(destroyed.stdout,).toContain('libvirt defines no machine named left-by-a-create',);
        expect(destroyed.stdout,).toContain('VM left-by-a-create destroyed',);
        expect(destroyed.stderr,).not.toContain('did not finish',);
        expect(await filesUnder({ path: folder, },),).toStrictEqual([],);
      },
    },),

    it({
      name: 'a destroy of a name neither libvirt nor the disk has is still refused, without a step sentence',
      fn: async () => {
        await using sandbox = await createSandbox({ domains: [], },);
        const destroyed = await runCli({
          args: [
            'destroy',
            'nothing-of-this-name',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(1,);
        expect(destroyed.stderr,).toContain('no VM named nothing-of-this-name',);
        expect(destroyed.stderr,).not.toContain('did not finish',);
      },
    },),

    //endregion What is not a step failure
  ],
},);
