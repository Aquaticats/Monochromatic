/**
 Controls for the shared create and clone ready line: each backend's facts stay
 in the line, the command names its backend explicitly, a backend without an
 interactive shell gets an exec hint, and the Beam hint runs as the next command
 against the stand-in `beam` command.

 No provider is asked anything and no real machine exists: the Beam case uses
 the package's stand-in command inside a disposable home.
 
 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readyLine, } from '../dist/final/node/index.mjs';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import {
  createSandbox,
  fakeVirshEnv,
  runCli,
  type Sandbox,
  writeExecutable,
} from './fixture.cli-harness.ts';

//region Fixtures

/**
 Backend words the Beam case passes before its own arguments.
 */
const BEAM_WORDS: readonly string[] = [
  '--backend',
  'beam',
];

/**
 One expected ready line, named by the case it belongs to.
 */
type ReadyLineCase = {
  readonly expected: string;
  readonly label: string;
  readonly input: Parameters<typeof readyLine>[0];
};

/**
 Every backend's create and clone facts, with the exact line each must print.
 */
const READY_LINE_CASES: readonly ReadyLineCase[] = [
  {
    expected: 'VM dev-01 is ready. Connect with: mvm --backend libvirt shell dev-01',
    input: { backend: 'libvirt', name: 'dev-01', osFamily: 'linux', },
    label: 'a Linux libvirt create names the libvirt shell',
  },
  {
    expected: 'VM win-01 is ready. Run a command with: mvm --backend libvirt exec win-01 -- Get-Date',
    input: { backend: 'libvirt', name: 'win-01', osFamily: 'windows', },
    label: 'a Windows guest accepts PowerShell commands through its agent without a serial login',
  },
  {
    expected: 'VM ros-01 is ready. Run a command with: mvm --backend libvirt exec ros-01 -- ver',
    input: { backend: 'libvirt', name: 'ros-01', osFamily: 'reactos', },
    label: 'a ReactOS libvirt create keeps its working exec hint',
  },
  {
    expected: 'VM copy-01 is ready (cloned from source). Connect with: mvm --backend libvirt shell copy-01',
    input: { backend: 'libvirt', clonedFrom: 'source', name: 'copy-01', osFamily: 'linux', },
    label: 'a libvirt clone keeps its source and names the libvirt shell',
  },
  {
    expected: 'VM dev-01 is ready on Beam\'s spot tier. Run a command with: mvm --backend beam exec dev-01 -- uname -a',
    input: { backend: 'beam', cloud: 'Beam', name: 'dev-01', tier: 'spot', },
    label: 'a Beam create keeps its tier and runs exec because Beam has no shell',
  },
  {
    expected: 'VM copy-01 is ready (cloned from source). Run a command with: mvm --backend beam exec copy-01 -- uname -a',
    input: { backend: 'beam', clonedFrom: 'source', name: 'copy-01', },
    label: 'a Beam clone keeps its source and runs exec because Beam has no shell',
  },
  {
    expected: 'VM dev-01 is ready on Google Cloud as n4-highcpu-4 in northamerica-northeast1-a (SPOT, RUNNING). Connect with: mvm --backend gcloud shell dev-01',
    input: {
      backend: 'gcloud',
      cloud: 'Google Cloud',
      machineType: 'n4-highcpu-4',
      name: 'dev-01',
      notes: ['SPOT', 'RUNNING',],
      zone: 'northamerica-northeast1-a',
    },
    label: 'a Google Cloud create keeps its cloud, type, zone and model and status notes',
  },
  {
    expected: 'VM copy-01 is ready on Google Cloud as n4-highcpu-4 in northamerica-northeast1-a (cloned from source). Connect with: mvm --backend gcloud shell copy-01',
    input: {
      backend: 'gcloud',
      clonedFrom: 'source',
      cloud: 'Google Cloud',
      machineType: 'n4-highcpu-4',
      name: 'copy-01',
      zone: 'northamerica-northeast1-a',
    },
    label: 'a Google Cloud clone keeps its cloud, type, zone and source and names the gcloud shell',
  },
  {
    expected: 'VM dev-01 is ready at 203.0.113.7. Connect with: mvm --backend hetzner shell dev-01',
    input: { backend: 'hetzner', ip: '203.0.113.7', name: 'dev-01', },
    label: 'a Hetzner create keeps its address and names the hetzner shell',
  },
  {
    expected: 'VM copy-01 is ready at 203.0.113.7 (cloned from source). Connect with: mvm --backend hetzner shell copy-01',
    input: { backend: 'hetzner', clonedFrom: 'source', ip: '203.0.113.7', name: 'copy-01', },
    label: 'a Hetzner clone keeps its address and source and names the hetzner shell',
  },
  {
    expected: 'VM dev-01 is ready at 192.0.2.10 as ubuntu. Connect with: mvm --backend ovh shell dev-01',
    input: { backend: 'ovh', ip: '192.0.2.10', name: 'dev-01', user: 'ubuntu', },
    label: 'an OVHcloud create keeps its address and login account and names the ovh shell',
  },
  {
    expected: 'VM copy-01 is ready at 192.0.2.10 as ubuntu (cloned from source). Connect with: mvm --backend ovh shell copy-01',
    input: { backend: 'ovh', clonedFrom: 'source', ip: '192.0.2.10', name: 'copy-01', user: 'ubuntu', },
    label: 'an OVHcloud clone keeps its address, login account and source and names the ovh shell',
  },
  {
    expected: 'VM dev-01 is ready. Connect with: mvm --backend podman shell dev-01',
    input: { backend: 'podman', name: 'dev-01', },
    label: 'a Podman container uses its working shell',
  },
  {
    expected: 'VM dev-01 is ready. Run a command with: mvm --backend beam-container exec dev-01 -- uname -a',
    input: { backend: 'beam-container', name: 'dev-01', },
    label: 'a Beam container uses exec because it has no interactive shell',
  },
  {
    expected: 'VM dev-01 is ready. Run a command with: mvm --backend gcloud-run exec dev-01 -- uname -a',
    input: { backend: 'gcloud-run', name: 'dev-01', },
    label: 'a Cloud Run job uses exec because it has no interactive shell',
  },
];

/**
 Writes the cached Ubuntu template a stand-in libvirt create boots from.

 @param sandbox - sandbox whose home receives the template
 */
async function writeLibvirtTemplate(sandbox: Sandbox,): Promise<void> {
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
 Writes a stand-in `qemu-img` that creates or converts a disk without QEMU.

 @param sandbox - sandbox receiving the stand-in
 */
async function writeQemuImg(sandbox: Sandbox,): Promise<void> {
  await writeExecutable({
    body: [
      'const { writeFileSync } = require(\'node:fs\');',
      'const args = process.argv.slice(2);',
      'if (args[0] === \'create\') writeFileSync(args.at(-2), \'\');',
      'else if (args[0] === \'convert\') writeFileSync(args.at(-1), \'\');',
    ].join('\n',),
    name: 'qemu-img',
    sandbox,
  },);
}

/**
 Writes a Linux source machine folder a stand-in libvirt clone copies.

 @param sandbox - sandbox whose vms directory receives the source
 */
async function writeLibvirtSource(sandbox: Sandbox,): Promise<void> {
  /**
   Folder of the source machine.
   */
  const folder = join(
    sandbox.vms,
    'source',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(folder, 'disk.qcow2',),
    'the source disk\n',
  );
  await writeFile(
    join(folder, 'meta.json',),
    JSON.stringify({
      createdAt: '2026-12-21T00:00:00.000Z',
      defaultUser: 'ubuntu',
      image: 'ubuntu',
      osFamily: 'linux',
      shell: '/bin/bash',
    },),
  );
}

//endregion Fixtures

await describe({
  name: readyLine.name,
  concurrency: 1,
  children: [
    //region Backend data and connection commands

    describe({
      name: 'backend data and connection commands',
      children: READY_LINE_CASES.map(function caseFor(expectedCase,) {
        return it({
          name: expectedCase.label,
          fn: async () => {
            /**
             The ready line this backend data produces.
             */
            const line = readyLine(expectedCase.input,);
            expect(line,).toBe(expectedCase.expected,);
            expect(line,).toContain('mvm --backend ',);
            expect(line,).not.toContain('mvm shell ',);
            expect(line,).not.toContain('mvm exec ',);
          },
        },);
      },),
    },),

    //endregion Backend data and connection commands

    //region Usable next command

    it({
      name: 'the Beam create hint runs as the printed command against the stand-in Beam command',
      timeout: 120_000,
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Disposable stand-in state holding the machine this create makes.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         Environment naming the stand-in Beam command and its state.
         */
        const env = beamEnv({ state, },);
        /**
         What the create printed.
         */
        const created = await runCli({
          args: ['create', 'dev-01',],
          backendWords: BEAM_WORDS,
          env,
          sandbox,
        },);
        expect(created.exitCode,).toBe(0,);
        /**
         The ready line the create printed.
         */
        const ready = created.stdout
          .split('\n',)
          .find(function namesReady(line,) {
            return line.includes('VM dev-01 is ready',);
          },);
        expect(ready,).toBeDefined();
        expect(ready,).toContain(
          'Run a command with: mvm --backend beam exec dev-01 -- uname -a',
        );
        /**
         Label the ready line puts before the next command.
         */
        const label = 'Run a command with: ';
        /**
         Where the label stands in the ready line.
         */
        const labelAt = (ready ?? '').indexOf(label,);
        /**
         The exact next command the ready line printed after its label.
         */
        const command = (labelAt === (-1))
          ? ''
          : (ready ?? '').slice(labelAt + label.length,)
            .trim();
        expect(command,).not.toBe('',);
        /**
         Command words after `mvm`, run through the built CLI.
         */
        const words = command.split(' ',);
        expect(words[0],).toBe('mvm',);
        /**
         What running the printed next command answered.
         */
        const ran = await runCli({
          args: words.slice(1,),
          backendWords: [],
          env,
          sandbox,
        },);
        expect(ran.exitCode,).toBe(0,);
        expect(
          (await beamCalls({ state, },)).some(function ranUname(call,) {
            /**
             Index of the `vm` word in this recorded invocation.
             */
            const vmAt = call.indexOf('vm',);
            return (vmAt !== (-1))
              && (call[vmAt + 1] === 'exec')
              && call.includes('mvm-dev-01',)
              && call.some(function runsUname(word,) {
                return word.includes('uname',);
              },);
          },),
        ).toBe(true,);
      },
    },),

    //endregion Usable next command

    //region Libvirt create and clone under stand-ins

    it({
      name: 'a libvirt create prints the explicit libvirt shell hint',
      timeout: 120_000,
      fn: async () => {
        await using sandbox = await createSandbox({ virtiofsd: true, },);
        await writeLibvirtTemplate(sandbox,);
        await writeQemuImg(sandbox,);
        /**
         What the create printed.
         */
        const made = await runCli({
          args: ['create', 'dev-01',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(made.exitCode,).toBe(0,);
        expect(made.stdout,).toContain(
          'VM dev-01 is ready. Connect with: mvm --backend libvirt shell dev-01',
        );
      },
    },),

    it({
      name: 'a libvirt clone prints its source and the explicit libvirt shell hint',
      timeout: 120_000,
      fn: async () => {
        await using sandbox = await createSandbox({ virtiofsd: true, },);
        await writeQemuImg(sandbox,);
        await writeLibvirtSource(sandbox,);
        /**
         What the clone printed.
         */
        const cloned = await runCli({
          args: ['create', '--from', 'source', 'copy-01',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(cloned.exitCode,).toBe(0,);
        expect(cloned.stdout,).toContain(
          'VM copy-01 is ready (cloned from source). Connect with: mvm --backend libvirt shell copy-01',
        );
      },
    },),

    //endregion Libvirt create and clone under stand-ins
  ],
},);
