/**
 A one-shot run whose destroy could not confirm that its machine is gone says so
 on standard error, in words a person can act on, and does not end with the
 success of the command the guest ran.

 Both cases here drive the built `mvm run` against the stand-in `virsh`, in a
 sandbox with a disposable home and a stand-in `qemu-img`: one creates a machine,
 runs one command in it, and destroys it, and no libvirt domain and no guest
 exists in any arm.

 The stand-in answers for a destroy that cannot confirm, and for one that does.
 The refusal texts are the stand-in's own words, not captures: this host runs no
 `virsh` outside `mvm`. What a case proves is which line mvm prints, which
 commands that line names, and which status the run ends with.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { basename, dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  LOCAL_BACKEND_WORDS,
  runCli,
  writeExecutable,
  type Sandbox,
} from './fixture.cli-harness.ts';

//region Fixtures

/**
 What the command run in the throwaway machine prints, which a case reads back
 from standard output: the machine it ran in is gone or it is not, and its own
 work is untouched either way.
 */
const GUEST_COMMAND = 'echo the-guest-command-ran';

/**
 What {@link GUEST_COMMAND} prints, on standard output beside the lines mvm logs.
 */
const GUEST_OUTPUT = 'the-guest-command-ran';

/**
 What the stand-in answers when libvirt will not undefine the machine.

 The text is the stand-in's own, not a capture: this host runs no `virsh` outside
 `mvm`, so no real answer for a domain libvirt will not remove could be recorded.
 */
const UNDEFINE_REFUSED = [
  'error: Failed to undefine domain',
  'error: Requested operation is not valid: cannot undefine a domain that is running',
].join('\n',);

/**
 What the stand-in answers when the listing a failed undefine is followed by is
 refused too, which is the state where mvm cannot tell what is left of the
 machine at all.
 */
const LIST_REFUSED = 'error: Failed to get connection to the hypervisor';

/**
 The fragment every line of a run whose destroy could not confirm carries, and
 which the guest's own output never holds.
 */
const COULD_NOT_CONFIRM = 'did not confirm';

/**
 Prepares what a one-shot run needs besides the stand-in `virsh`: a cached
 template image to make the machine's disk from, and a stand-in `qemu-img` that
 writes the disk file and touches no host image.

 @param sandbox - sandbox whose home and stand-in directory are used

 @example
 ```ts
 await prepareRun({ sandbox });
 ```
 */
async function prepareRun({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<void> {
  /**
   Folder mvm reads the baked template images from, inside the disposable home.
   */
  const images = join(
    sandbox.home,
    '.local',
    'share',
    'mvm',
    'images',
  );
  await mkdir(
    images,
    { recursive: true, },
  );
  await writeFile(
    join(
      images,
      'template-ubuntu.qcow2',
    ),
    '',
  );
  await writeExecutable({
    body: [
      'const { writeFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      'if (args[0] === \'create\') writeFileSync(args.at(-2), \'\');',
    ].join('\n',),
    name: 'qemu-img',
    sandbox,
  },);
}

/**
 The machine the run made, as the stand-in's own calls record it.

 The run names its machine after a random suffix, so no case can write the name
 it will use; the stand-in's calls carry it instead, both as the label the domain
 is defined and started under, and as the folder the disk was made in.

 @param sandbox - sandbox whose stand-in recorded the calls

 @returns the label the domain carries and the name a destroy takes, which is
 that label without the prefix in front of it

 @example
 ```ts
 const { label, name } = await machineOfTheRun({ sandbox });
 ```
 */
async function machineOfTheRun({ sandbox, }: { readonly sandbox: Sandbox; },): Promise<{
  readonly label: string;
  readonly name: string;
}> {
  /**
   Every invocation the stand-in answered, oldest first.
   */
  const calls = await sandbox.calls();
  /**
   The call that started the machine, which is the one that names its label.
   */
  const started = calls.find(function isStart(call,) {
    return call[2] === 'start';
  },);
  /**
   The label the machine's domain is started under.
   */
  const label = started?.[3];
  if (label === undefined)
    throw new Error('the stand-in recorded no start of a machine, so this run made none',);
  /**
   The call that defined the machine, whose XML path is inside the machine's folder.
   */
  const defined = calls.find(function isDefine(call,) {
    return call[2] === 'define';
  },);
  /**
   The machine's folder, named after the machine as a destroy names it.
   */
  const folder = dirname(defined?.[3] ?? '',);
  return {
    label,
    name: basename(folder,),
  };
}

/**
 The command that lists the machines of the backend a case runs on, as the
 sentence has to name it.

 @returns the command line, as a person would type it

 @example
 ```ts
 listCommand(); // 'mvm --backend libvirt list'
 ```
 */
function listCommand(): string {
  return [
    'mvm',
    ...LOCAL_BACKEND_WORDS,
    'list',
  ].join(' ',);
}

/**
 The command that ends the machine a case's run made, as the sentence has to name
 it.

 @param name - the machine's name, without the prefix its label carries

 @returns the command line, as a person would type it

 @example
 ```ts
 destroyCommand({ name: 'ephemeral-a8b127a6' });
 ```
 */
function destroyCommand({ name, }: { readonly name: string; },): string {
  return [
    'mvm',
    ...LOCAL_BACKEND_WORDS,
    'destroy',
    name,
  ].join(' ',);
}

//endregion Fixtures

await describe({
  name: 'a one-shot run whose destroy could not confirm the machine gone',
  children: [
    //region The destroy that cannot confirm

    it({
      name: 'names the machine and the two commands on standard error, and ends nonzero',
      fn: async () => {
        await using sandbox = await createSandbox({
          listFailure: LIST_REFUSED,
          undefineFailure: UNDEFINE_REFUSED,
          virtiofsd: true,
        },);
        await prepareRun({ sandbox, },);
        /**
         What the run printed and the status it ended with.
         */
        const result = await runCli({
          args: [
            'run',
            '--',
            GUEST_COMMAND,
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        /**
         The machine the run made, as the stand-in recorded it.
         */
        const { label, name, } = await machineOfTheRun({ sandbox, },);
        // The command's own work is the caller's, and it still reached standard
        // output: what this case is about is the sentence beside it.
        expect(result.stdout,).toContain(GUEST_OUTPUT,);
        // The sentence is on standard error, where the guest's output cannot
        // drown it, and it names the machine as the provider knows it.
        expect(result.stderr,).toContain(COULD_NOT_CONFIRM,);
        expect(result.stderr,).toContain(label,);
        // It names the two commands a person acts with: the one that lists the
        // backend's machines and the one that ends this machine.
        expect(result.stderr,).toContain(listCommand(),);
        expect(result.stderr,).toContain(destroyCommand({ name, },),);
        // The sentence is not on standard output, which a caller may be piping.
        expect(result.stdout,).not.toContain(COULD_NOT_CONFIRM,);
        // The run does not end with the success of the command it ran, and not
        // with the status mvm reports a failure of its own with either.
        expect(result.exitCode,).toBeGreaterThan(1,);
      },
    },),

    //endregion The destroy that cannot confirm

    //region The destroy that confirms, which must not move

    it({
      name: 'ends 0 with no such sentence when the destroy confirms the machine gone',
      fn: async () => {
        await using sandbox = await createSandbox({ virtiofsd: true, },);
        await prepareRun({ sandbox, },);
        /**
         What the run printed and the status it ended with.
         */
        const result = await runCli({
          args: [
            'run',
            '--',
            GUEST_COMMAND,
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        /**
         The machine the run made, as the stand-in recorded it.
         */
        const { label, } = await machineOfTheRun({ sandbox, },);
        expect(result.stdout,).toContain(GUEST_OUTPUT,);
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).not.toContain(COULD_NOT_CONFIRM,);
        expect(result.stderr,).not.toContain(label,);
      },
    },),

    //endregion The destroy that confirms, which must not move
  ],
},);
