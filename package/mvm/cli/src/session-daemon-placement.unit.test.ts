/**
 Proving the libvirt session listener's owner when `ss` names the process and when
 it names none: the peer the kernel returns for a connection to the pinned socket.

 Every case runs the built `mvm` against a private listener in the test process,
 stand-in `ss`, `systemctl`, `virsh` and `qemu-img`; no test talks to the real
 daemon. The peer cases use the host's `python3` against that private listener.
 The no-answer and different-answer cases replace `python3` with a stand-in whose
 empty exit and changing PIDs exercise the caller's answer handling; those are
 made-up stand-ins, not captures of Python's output.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  mkdir,
  readdir,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
  writeExecutable,
} from './fixture.cli-harness.ts';

//region Fixtures

/**
 Bytes the stand-in `qemu-img` writes into a disk; a marker made up for this
 test, not image content.
 */
const NEW_DISK = 'a freshly written disk\n';

/**
 Writes the cached Ubuntu template a local create boots from.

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
 Writes a stand-in `qemu-img` that writes {@link NEW_DISK} into the disk path
 it is given, so a create that passed the placement check can finish.

 @param sandbox - sandbox receiving the stand-in
 */
async function writeQemuImg(sandbox: Sandbox,): Promise<void> {
  await writeExecutable({
    body: [
      'const { writeFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      `if (args[0] === 'create') writeFileSync(args.at(-2), ${JSON.stringify(NEW_DISK,)});`,
      `else if (args[0] === 'convert') writeFileSync(args.at(-1), ${JSON.stringify(NEW_DISK,)});`,
    ].join('\n',),
    name: 'qemu-img',
    sandbox,
  },);
}

/**
 Finds the host's `python3` on this test process's PATH.

 @returns absolute or relative path of the first `python3` entry found
 */
function findPython3(): string {
  for (const folder of (process.env.PATH ?? '').split(delimiter,)) {
    if (folder === '')
      continue;
    /**
     Candidate executable in one PATH directory.
     */
    const candidate = join(
      folder,
      'python3',
    );
    if (existsSync(candidate,))
      return candidate;
  }
  throw new Error('the placement tests need python3 on PATH to query a private listener',);
}

/**
 Puts the host's real `python3` on the sandbox's PATH, beside the stand-in host
 tools the CLI is given.

 @param sandbox - sandbox whose bin directory receives the link
 */
async function installRealPython3(sandbox: Sandbox,): Promise<void> {
  await symlink(
    findPython3(),
    join(
      sandbox.bin,
      'python3',
    ),
  );
}

/**
 Writes a stand-in `python3` whose two answers are the PIDs named in the given
 comma-separated variable. This is a stand-in for the peer helper, not a capture
 of Python's output.

 @param sandbox - sandbox receiving the stand-in
 */
async function writeChangingPython3(sandbox: Sandbox,): Promise<void> {
  await writeExecutable({
    body: [
      'const { existsSync, readFileSync, writeFileSync } = require(\'node:fs\');',
      'const counter = process.env.MVM_FAKE_PYTHON_COUNTER;',
      'const calls = existsSync(counter) ? Number(readFileSync(counter, \'utf8\')) : 0;',
      'writeFileSync(counter, String(calls + 1));',
      'const pids = (process.env.MVM_FAKE_PYTHON_PIDS || \'\').split(\',\');',
      String.raw`process.stdout.write(pids[calls % pids.length] + '\n');`,
    ].join('\n',),
    name: 'python3',
    sandbox,
  },);
}

/**
 Operations the fake virsh recorded, oldest first.

 @param sandbox - sandbox whose fake virsh answered

 @returns subcommand of each recorded call
 */
async function virshOperations(sandbox: Sandbox,): Promise<readonly string[]> {
  return (await sandbox.calls()).map(function operation(call,) {
    return call[2] ?? '';
  },);
}

//endregion Fixtures

await describe({
  name: 'session-daemon-placement',
  children: [
    it({
      name: 'accepts the owner ss names without asking the peer helper',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        /**
         No python3 is placed in the sandbox's PATH, so reaching the peer query would fail.
         */
        const result = await runCli({
          args: [
            'create',
            'owned',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await virshOperations(sandbox,),).toContain('start',);
      },
    },),

    it({
      name: 'accepts the peer the kernel names when ss names none and it is the unit main process',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        await installRealPython3(sandbox,);
        /**
         The private listener belongs to this test process, so SO_PEERCRED names
         this process and the stand-in unit reports it as MainPID.
         */
        const result = await runCli({
          args: [
            'create',
            'peer-unit',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-owner',
            MVM_FIXTURE_UNIT_PID: String(process.pid,),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(await virshOperations(sandbox,),).toContain('start',);
      },
    },),

    it({
      name: 'refuses when ss names none and the peer is another process than the unit main process',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        await installRealPython3(sandbox,);
        /**
         The stand-in unit keeps reporting the CLI process, not the test process
         whose private listener owns the socket.
         */
        const result = await runCli({
          args: [
            'create',
            'peer-other',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-owner',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain(`PID ${String(process.pid,)}`,);
        expect(result.stderr,).toContain('SO_PEERCRED',);
        expect(result.stderr,).toContain('MainPID=',);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
        expect(await virshOperations(sandbox,),).not.toContain('start',);
      },
    },),

    it({
      name: 'refuses when ss names none and the peer cgroup differs from the unit ControlGroup',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        await installRealPython3(sandbox,);
        const result = await runCli({
          args: [
            'create',
            'peer-scope',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_NO_OWNER: '1',
            MVM_FIXTURE_PLACEMENT: 'another-scope',
            MVM_FIXTURE_UNIT_PID: String(process.pid,),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('/other.service',);
        expect(result.stderr,).toContain('MainPID=',);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
      },
    },),

    it({
      name: 'refuses when ss names none and the listener inode does not match the pinned socket',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        await installRealPython3(sandbox,);
        const result = await runCli({
          args: [
            'create',
            'peer-inode',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-owner-wrong-inode',
            MVM_FIXTURE_UNIT_PID: String(process.pid,),
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('No unique listening process and inode',);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
      },
    },),

    it({
      name: 'refuses when the peer helper gives no answer',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeExecutable({
          body: 'process.exit(1);',
          name: 'python3',
          sandbox,
        },);
        const result = await runCli({
          args: [
            'create',
            'no-answer',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-owner',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('SO_PEERCRED',);
        expect(result.stderr,).toContain('got no answer',);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
      },
    },),

    it({
      name: 'refuses when the peer helper answers without a process ID',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeExecutable({
          body: 'process.exit(0);',
          name: 'python3',
          sandbox,
        },);
        const result = await runCli({
          args: [
            'create',
            'empty-answer',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-owner',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('SO_PEERCRED',);
        expect(result.stderr,).toContain('got no process ID',);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
      },
    },),

    it({
      name: 'refuses when the two peer questions name different processes',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        await writeChangingPython3(sandbox,);
        /**
         Two named PIDs the stand-in helper answers with in order.
         */
        const first = String(process.pid,);
        /**
         Second answer differs by one from the first.
         */
        const second = String(process.pid + 1,);
        const result = await runCli({
          args: [
            'create',
            'changed-peer',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FAKE_PYTHON_COUNTER: join(
              sandbox.state,
              'python-calls',
            ),
            MVM_FAKE_PYTHON_PIDS: `${first},${second}`,
            MVM_FIXTURE_PLACEMENT: 'no-owner',
            MVM_FIXTURE_UNIT_PID: first,
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('different PIDs',);
        expect(result.stderr,).toContain(first,);
        expect(result.stderr,).toContain(second,);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
      },
    },),

    it({
      name: 'refuses when the peer helper is missing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        await writeTemplate(sandbox,);
        const result = await runCli({
          args: [
            'create',
            'missing-helper',
          ],
          env: {
            ...fakeVirshEnv(sandbox,),
            MVM_FIXTURE_PLACEMENT: 'no-owner',
          },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('python3',);
        expect(result.stderr,).toContain('PATH',);
        expect(result.stderr,).toContain('Install python3',);
        expect(result.stderr,).toContain('SO_PEERCRED',);
        expect(result.stderr,).toContain('virtqemud-sock',);
        expect(result.stderr,).toContain('mvm-libvirt-session.service',);
        expect(await readdir(sandbox.vms,),).toStrictEqual([],);
        expect(await virshOperations(sandbox,),).not.toContain('define',);
      },
    },),
  ],
},);
