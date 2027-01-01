/**
 Tests of the built `mvm` executable against stand-in host tools: which
 command it runs `virsh` through, and what it says when libvirt is out of reach.

 Each test has its own sandbox, so the tests run side by side.

 @module
 */

import {
  mkdir,
  readdir,
  readFile,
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
  installFakeFlatpak,
  runCli,
} from './fixture.cli-harness.ts';
import { it, } from './fixture.test-limits.ts';

/**
 Domains the fake virsh lists: one managed by mvm and one that is not.
 */
const DOMAINS = [
  {
    name: 'mvm-dev',
    state: 'running',
  },
  {
    name: 'someone-elses-vm',
    state: 'shut off',
  },
];

/**
 Machines two rounds rented at once, of the shape each round names its own: `yd-`
 is this round's prefix and `yz-` is another round's.
 */
const TWO_ROUNDS = [
  {
    name: 'mvm-yd-01',
    state: 'running',
  },
  {
    name: 'mvm-yz-02',
    state: 'running',
  },
];

/**
 Path of the troubleshooting document the fallback warning must name.
 */
const TROUBLESHOOTING_DOC =
  'doc/troubleshooting/libvirt-session-daemon-runs-in-the-capped-scope-of-whichever-command-starts-it.md';

/**
 What the stand-in answers when libvirt will not undefine a machine it still
 defines. These are the stand-in's own words, not a capture: this host runs no
 `virsh` outside `mvm`.
 */
const UNDEFINE_REFUSED = [
  'error: Failed to undefine domain \'mvm-dev\'',
  'error: Requested operation is not valid: cannot undefine a domain that is running',
].join('\n',);

await describe({
  name: 'mvm with configured or detected libvirt tools',
  children: [
    //region The backend every case here names

    it({
      name: 'refuses the same command when the harness names no backend for it',
      fn: async () => {
        // The control for every case in this file: the harness names the local backend on each
        // run, and a run it names none for is refused before libvirt is asked anything.
        await using sandbox = await createSandbox({ domains: DOMAINS, },);
        const result = await runCli({
          args: ['list',],
          backendWords: [],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('no backend named',);
        expect((await readdir(sandbox.state,)).includes('calls.jsonl',),).toBe(false,);
      },
    },),

    //endregion The backend every case here names

    //region Configured command

    it({
      name: 'runs virsh through the command in MVM_VIRSH_COMMAND',
      fn: async () => {
        await using sandbox = await createSandbox({ domains: DOMAINS, },);
        const result = await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        expect(result.stdout,).toContain('running',);
        expect(result.stdout,).not.toContain('someone-elses-vm',);
        // The first call asks whether a session daemon answers; the second is the listing. Both ask libvirt for the same table.
        expect(await sandbox.calls(),).toEqual([
          [
            '--connect',
            'qemu:///session',
            'list',
            '--all',
          ],
          [
            '--connect',
            'qemu:///session',
            'list',
            '--all',
          ],
        ],);
      },
    },),

    it({
      name: 'explains the expected form when MVM_VIRSH_COMMAND is not a JSON array',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['list',],
          env: { MVM_VIRSH_COMMAND: 'flatpak run --command=virsh org.virt_manager.virt-manager', },
          sandbox,
        },);
        expect(result.exitCode,).not.toBe(0,);
        expect(result.stderr,).toContain('MVM_VIRSH_COMMAND must be a JSON array',);
        expect(result.stderr,).toContain('Example: MVM_VIRSH_COMMAND=',);
        expect(result.stderr,).toContain(`$env:MVM_VIRSH_COMMAND = '["flatpak","run","--command=virsh","org.virt_manager.virt-manager"]'`,);
      },
    },),

    //endregion Configured command

    //region Detected Flatpak

    it({
      name: 'runs virsh inside the virt-manager Flatpak when PATH has no virsh and the Flatpak is installed',
      fn: async () => {
        await using sandbox = await createSandbox({ domains: DOMAINS, },);
        await installFakeFlatpak(sandbox,);
        const result = await runCli({
          args: ['list',],
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('dev',);
        const flatpakCalls = await readFile(
          join(
            sandbox.state,
            'flatpak-calls.jsonl',
          ),
          'utf8',
        );
        expect(flatpakCalls,).toContain(
          JSON.stringify([
            'run',
            '--command=virsh',
            'org.virt_manager.virt-manager',
            '--connect',
            'qemu:///session',
            'list',
            '--all',
          ],),
        );
      },
    },),

    it({
      name: 'lets the Flatpak\'s virsh start the daemon and warns when there is no systemd-run',
      fn: async () => {
        await using sandbox = await createSandbox({ sessionDaemon: 'on-demand', },);
        await installFakeFlatpak(sandbox,);
        const result = await runCli({
          args: ['list',],
          sandbox,
        },);
        // The daemon may start on demand only after mvm gave up on its own unit, so a clean run proves the fallback.
        expect(result.exitCode,).toBe(0,);
        expect(result.stderr,).toContain('mvm found no systemd-run on PATH',);
        expect(result.stderr,).toContain(TROUBLESHOOTING_DOC,);
      },
    },),

    //endregion Detected Flatpak

    //region Missing tools

    it({
      name: 'names virsh and how to configure it when neither virsh nor the Flatpak exists, without a stack',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['list',],
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('The executable `virsh` was not found in any directory of PATH',);
        expect(result.stderr,).toContain('mvm runs virsh as ["virsh"]',);
        expect(result.stderr,).toContain('set MVM_VIRSH_COMMAND to a JSON array',);
        expect(result.stderr,).toContain(`$env:MVM_VIRSH_COMMAND = '["flatpak","run","--command=virsh","org.virt_manager.virt-manager"]' in pwsh`,);
        expect(result.stderr,).toContain('org.virt_manager.virt-manager Flatpak',);
        expect(result.stderr,).toContain('The MCP server reads MVM_VIRSH_COMMAND from its own environment',);
        expect(result.stderr,).not.toContain('dist/final/node',);
        expect(result.stderr,).not.toContain('\n    at ',);
      },
    },),

    it({
      name: 'keeps the stack and the cause when --verbose is given',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: [
            '--verbose',
            'list',
          ],
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('ExecutableNotFoundError',);
        expect(result.stderr,).toContain('\n    at ',);
        expect(result.stderr,).toContain('ENOENT',);
      },
    },),

    it({
      name: 'says that the configured virsh executable does not exist',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: ['list',],
          env: { MVM_VIRSH_COMMAND: '["/no/such/dir/virsh","--quiet"]', },
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('The executable /no/such/dir/virsh does not exist',);
        expect(result.stderr,).toContain('because MVM_VIRSH_COMMAND names it',);
      },
    },),

    it({
      name: 'names qemu-img and its variable when only qemu-img is missing',
      fn: async () => {
        await using sandbox = await createSandbox({},);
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
        const result = await runCli({
          args: [
            'create',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('The executable `qemu-img` was not found in any directory of PATH',);
        expect(result.stderr,).toContain('set MVM_QEMU_IMG_COMMAND to a JSON array',);
      },
    },),

    it({
      name: 'reports a missing virsh from the interactive shell command instead of exiting quietly',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        const result = await runCli({
          args: [
            'shell',
            'dev',
          ],
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        expect(result.stderr,).toContain('The executable `virsh` was not found in any directory of PATH',);
      },
    },),

    //endregion Missing tools

    //region One round's own listing

    it({
      name: 'shows only the machines whose name begins the prefix the caller names, out of a listing holding two rounds',
      fn: async () => {
        // Two rounds rent machines at once, and a listing printed whole names the other
        // round's machine: a round reads its own, and this listing may be committed.
        await using sandbox = await createSandbox({ domains: TWO_ROUNDS, },);
        const result = await runCli({
          args: [
            'list',
            '--prefix',
            'yd-',
          ],
          // The stand-in virsh this sandbox lists its two rounds' machines through.
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('yd-01',);
        // The other round's machine is counted and never named.
        expect(result.stdout,).not.toContain('yz-02',);
        expect(result.stderr,).toContain('1 left out',);
      },
    },),

    it({
      name: 'shows every machine when the caller names no prefix, which is the control the case above rests on',
      fn: async () => {
        await using sandbox = await createSandbox({ domains: TWO_ROUNDS, },);
        const result = await runCli({
          args: ['list',],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(0,);
        expect(result.stdout,).toContain('yd-01',);
        expect(result.stdout,).toContain('yz-02',);
      },
    },),

    //endregion One round's own listing

    //region What a destroy that stops part-way says

    it({
      name: 'puts its own sentence first and the command\'s answer under it, not the other way round',
      fn: async () => {
        // The failure this case was filed on printed libvirt's refusal as the whole
        // message, so a person read a command line and libvirt's words and could not
        // tell what still stood.
        await using sandbox = await createSandbox({
          domains: [
            {
              name: 'mvm-dev',
              state: 'running',
            },
          ],
          undefineFailure: UNDEFINE_REFUSED,
        },);
        const result = await runCli({
          args: [
            'destroy',
            'dev',
          ],
          env: fakeVirshEnv(sandbox,),
          sandbox,
        },);
        expect(result.exitCode,).toBe(1,);
        /**
         The line a person reads first.
         */
        const first = result.stderr
          .split('\n',)
          .at(0,)
          ?? '';
        expect(first,).toContain('mvm: removing VM dev did not finish',);
        expect(first,).not.toContain('Command exited with status',);
        expect(first,).not.toContain('error: Failed to undefine',);
        /**
         Position of the label that introduces what the command answered.
         */
        const label = result.stderr
          .indexOf('the command\'s answer (',);
        expect(label,).toBeGreaterThan(-1,);
        // The label names the call mvm ran, so a reader knows what was asked.
        expect(result.stderr,).toContain('qemu:///session',);
        expect(result.stderr,).toContain('--remove-all-storage',);
        // Libvirt's own words are kept, after the sentence that says what is left.
        expect(result.stderr,).toContain('error: Failed to undefine domain',);
        expect(result.stderr,).toContain('cannot undefine a domain that is running',);
        expect(result.stderr
          .indexOf('error: Failed to undefine domain',),).toBeGreaterThan(label,);
      },
    },),

    //endregion What a destroy that stops part-way says
  ],
},);
