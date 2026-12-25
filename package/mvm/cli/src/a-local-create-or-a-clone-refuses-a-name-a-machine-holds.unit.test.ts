/**
 What a person meets when a local create or a local clone names a machine the
 host already has: one sentence, no disk written, no machine defined.

 A taken name is a machine folder under the account's `vms` directory. The
 stand-in `qemu-img` writes a marker into the disk path it is given and logs
 every invocation, so a case can see whether the existing disk was replaced.
 The stand-in `virsh` in `fixture.fake-virsh.ts` answers the rest. No domain, no
 guest and no real disk exists in any case.

 The control case runs the same preparation under a free name and is let through
 to `qemu-img`, so a green proves the marker and the log can show a disk being
 written.

 @module
 */

import {
  mkdir,
  readFile,
  readdir,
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
  writeExecutable,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

//region Fixtures

/**
 Bytes standing in the existing machine's disk.
 */
const EXISTING_DISK = 'the data of the machine that was there before\n';

/**
 Bytes the stand-in `qemu-img` writes into a disk it is given; a marker made up
 for this test, not image content.
 */
const NEW_DISK = 'a freshly written disk\n';

/**
 Bytes standing in a clone source's disk.
 */
const SOURCE_DISK = 'the data of the clone source\n';

/**
 Writes the cached Ubuntu template a create on the stand-in libvirt boots from.

 @param sandbox - sandbox whose home receives the template
 */
async function writeTemplate(sandbox: Sandbox,): Promise<void> {
  /**
   Folder the package reads cached images from under this disposable home.
   */
  const images = join(
    sandbox.home,
    '.cache',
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
}

/**
 Writes a stand-in `qemu-img` that logs every invocation and writes {@link NEW_DISK}
 into the path a `create` or a `convert` targets.

 @param sandbox - sandbox whose bin and state receive the stand-in and its log

 @returns path of the log the stand-in appends its invocations to
 */
async function writeQemuImg(sandbox: Sandbox,): Promise<string> {
  /**
   Path the stand-in logs its arguments into.
   */
  const log = join(
    sandbox.state,
    'qemu-img-calls.jsonl',
  );
  await writeExecutable({
    body: [
      'const { appendFileSync, writeFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      `appendFileSync(${JSON.stringify(log,)}, JSON.stringify(args) + '\\n');`,
      `if (args[0] === 'create') writeFileSync(args.at(-2), ${JSON.stringify(NEW_DISK,)});`,
      `else if (args[0] === 'convert') writeFileSync(args.at(-1), ${JSON.stringify(NEW_DISK,)});`,
    ].join('\n',),
    name: 'qemu-img',
    sandbox,
  },);
  return log;
}

/**
 Every `qemu-img` invocation the stand-in logged, oldest first.

 @param log - path of the log

 @returns one argument list per invocation; empty when the stand-in never ran
 */
async function qemuCalls(log: string,): Promise<readonly (readonly string[])[]> {
  try {
    return (await readFile(log, 'utf8',))
      .split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },)
      .map(function parse(line,): readonly string[] {
        /**
         One logged argument list, typed as unknown until checked.
         */
        const parsed: unknown = JSON.parse(line,);
        return Array.isArray(parsed,)
          ? parsed.filter(function isText(element: unknown,): element is string {
            return (typeof element) === 'string';
          },)
          : [];
      },);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Writes one machine folder under the account's `vms` directory with a disk of
 the given bytes.

 @param sandbox - sandbox whose vms directory receives the folder

 @param name - machine name without the mvm- prefix

 @param disk - bytes in its `disk.qcow2`

 @returns path of the disk file it wrote
 */
async function writeMachineFolder({
  disk,
  name,
  sandbox,
}: {
  readonly disk: string;
  readonly name: string;
  readonly sandbox: Sandbox;
},): Promise<string> {
  /**
   Folder of this machine.
   */
  const folder = join(
    sandbox.vms,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Path of the machine's disk.
   */
  const diskPath = join(
    folder,
    'disk.qcow2',
  );
  await writeFile(
    diskPath,
    disk,
  );
  return diskPath;
}

/**
 Writes the source machine a clone copies, including the metadata `clone` reads.

 @param sandbox - sandbox whose vms directory receives the source

 @returns path of the source disk
 */
async function writeSourceMachine(sandbox: Sandbox,): Promise<string> {
  /**
   Path of the source machine's disk.
   */
  const diskPath = await writeMachineFolder({
    disk: SOURCE_DISK,
    name: 'source',
    sandbox,
  },);
  await writeFile(
    join(
      sandbox.vms,
      'source',
      'meta.json',
    ),
    JSON.stringify({
      createdAt: '2026-10-31T00:00:00.000Z',
      defaultUser: 'ubuntu',
      image: 'ubuntu',
      osFamily: 'linux',
      shell: '/bin/bash',
    },),
  );
  return diskPath;
}

/**
 The lines a child wrote to standard error, without the empty one a closing
 newline leaves.

 @param stderr - what the child wrote

 @returns the lines, in order
 */
function linesOf({ stderr, }: { readonly stderr: string; },): readonly string[] {
  return stderr.split('\n',)
    .filter(function notEmpty(line,) {
      return line !== '';
    },);
}

//endregion Fixtures

await describe({
  name: 'a local create or a clone refuses a name a machine holds',
  concurrency: 1,
  children: [
    //region Refusing a taken name

    it({
      name: 'a create under a name whose folder is on disk refuses and leaves the existing disk untouched',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        /**
         Path the stand-in records its invocations in.
         */
        const log = await writeQemuImg(sandbox,);
        /**
         Path of the disk the existing machine keeps.
         */
        const diskPath = await writeMachineFolder({
          disk: EXISTING_DISK,
          name: 'dev',
          sandbox,
        },);

        const made = await runCli({
          args: [
            'create',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(made.exitCode,).toBe(1,);
        /**
         The one sentence the refusal prints.
         */
        const said = linesOf({ stderr: made.stderr, },);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('VM dev already exists',);
        expect(said[0],).toContain('mvm --backend libvirt destroy dev',);
        expect(await readFile(diskPath, 'utf8',),).toBe(EXISTING_DISK,);
        expect(await qemuCalls(log,),).toStrictEqual([],);
      },
    },),

    it({
      name: 'a clone into a name whose folder is on disk refuses and leaves the existing disk untouched',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Path the stand-in records its invocations in.
         */
        const log = await writeQemuImg(sandbox,);
        /**
         Source machine the clone would copy from.
         */
        const sourceDisk = await writeSourceMachine(sandbox,);
        /**
         Destination machine's existing disk.
         */
        const destinationDisk = await writeMachineFolder({
          disk: EXISTING_DISK,
          name: 'taken',
          sandbox,
        },);

        const made = await runCli({
          args: [
            'create',
            'taken',
            '--from',
            'source',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(made.exitCode,).toBe(1,);
        /**
         The one sentence the refusal prints.
         */
        const said = linesOf({ stderr: made.stderr, },);
        expect(said,).toHaveLength(1,);
        expect(said[0],).toContain('VM taken already exists',);
        expect(said[0],).toContain('mvm --backend libvirt destroy taken',);
        expect(await readFile(destinationDisk, 'utf8',),).toBe(EXISTING_DISK,);
        expect(await readFile(sourceDisk, 'utf8',),).toBe(SOURCE_DISK,);
        expect(await qemuCalls(log,),).toStrictEqual([],);
      },
    },),

    //endregion Refusing a taken name

    //region An answering daemon may belong to another job

    ...[
      'another-scope',
      'no-main-pid',
      'another-listener',
      'no-owner',
      'ambiguous',
    ].map(function unsafeListener(placement,) {
      return it({
        name: `refuses a new guest before writing its disk when placement is ${placement}`,
        fn: async () => {
          await using sandbox = await createSandbox({},);
          await writeTemplate(sandbox,);
          const log = await writeQemuImg(sandbox,);
          const env = {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: placement,
          };
          const result = await runCli({
            args: [
              'create',
              'unplaced',
            ],
            env,
            sandbox,
          },);
          expect(result.exitCode,).toBe(1,);
          expect(result.stderr,).toContain('virtqemud-sock',);
          expect(result.stderr,).toContain('mvm-libvirt-session.service',);
          expect(await qemuCalls(log,),).toStrictEqual([],);
          expect(await readdir(sandbox.vms,),).toStrictEqual([],);
          const commands = (await sandbox.calls()).map(function operation(call,) {
            return call[2];
          },);
          expect(commands,).not.toContain('define',);
          expect(commands,).not.toContain('start',);
        },
      },);
    },),

    it({
      name: 'refuses a clone before creating its destination and keeps the source intact',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const source = await writeSourceMachine(sandbox,);
        const log = await writeQemuImg(sandbox,);
        const result = await runCli({
          args: [
            'create',
            'copy',
            '--from',
            'source',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-main-pid',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('MainPID=0',);
        expect(await readFile(source, 'utf8',),).toBe(SOURCE_DISK,);
        expect(await readdir(sandbox.vms,),).toStrictEqual(['source',],);
        expect(await qemuCalls(log,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'rechecks the listener after define and reports the retained disk and domain',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        const env = {
          ...fakeVirshEnv(sandbox,),
          MVM_FIXTURE_PLACEMENT: 'changed',
        };
        const result = await runCli({
          args: [
            'create',
            'changed',
          ],
          env,
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('MainPID=0',);
        expect(result.stderr,).toContain('mvm --backend libvirt destroy changed',);
        const operations = (await sandbox.calls()).map(function operation(call,) {
          return call[2];
        },);
        expect(operations,).toContain('define',);
        expect(operations,).not.toContain('start',);
        expect(await readdir(sandbox.vms,),).toStrictEqual(['changed',],);
        const listed = await runCli({
          args: ['list',],
          env,
          sandbox,
        },);
        expect(listed.exitCode,).toBe(0,);
        const destroyed = await runCli({
          args: [
            'destroy',
            'changed',
          ],
          env,
          sandbox,
        },);
        expect(destroyed.exitCode,).toBe(0,);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
      },
    },),

    //endregion An answering daemon may belong to another job

    //region The control the refusals rest on

    it({
      name: 'a create under a free name is let past the check and writes its disk',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        /**
         Path the stand-in records its invocations in.
         */
        const log = await writeQemuImg(sandbox,);

        const made = await runCli({
          args: [
            'create',
            'free',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(made.exitCode,).toBe(0,);
        const start = (await sandbox.calls()).find(function started(call,) {
          return call[2] === 'start';
        },);
        expect(start?.[1],).toContain('qemu+unix:///session?socket=',);
        expect(await readFile(
          join(
            sandbox.vms,
            'free',
            'disk.qcow2',
          ),
          'utf8',
        ),).toBe(NEW_DISK,);
        /**
         Every `qemu-img` call the create made, whose first is the disk creation.
         */
        const calls = await qemuCalls(log,);
        expect(calls.some(function createsADisk(args,) {
          return args[0] === 'create';
        },),).toBe(true,);
      },
    },),

    //endregion The control the refusals rest on
  ],
},);
