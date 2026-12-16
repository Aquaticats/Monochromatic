/**
 The steps that put the built qcow2 into libvirt, checked against a runner that records the commands instead of running
 them: this host has no hypervisor, and the tests must not create or change a libvirt domain or a Flatpak override.
 */

import {
  mkdtempDisposable,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type { CommandRunner, } from '../dist/final/node/exec.mjs';
import {
  copyDiskImageIntoLibvirt,
  grantedFileSystemPaths,
  grantFlatpakAccess,
  installDomainIntoLibvirt,
} from '../dist/final/node/libvirt-import.mjs';

//region Fixtures

/**
 One command a step ran, as the recording runner saw it.
 */
type RecordedCommand = {
  readonly cmd: string;
  readonly args: readonly string[];
};

/**
 Builds a runner that records every command, answers one with named output, and can refuse one, so a step's failure
 path is exercised without the command existing on the host.

 @param options - the command that must fail, and the output named commands answer with

 @returns The recorded calls, filled as the step runs, and the runner to pass it
 */
function recordCommands(
  {
    failOn,
    stdout,
  }: {
    readonly failOn?: (command: RecordedCommand,) => boolean;
    readonly stdout?: (command: RecordedCommand,) => string;
  } = {},
): {
  readonly commands: RecordedCommand[];
  readonly runner: CommandRunner;
} {
  const commands: RecordedCommand[] = [];
  const runner: CommandRunner = async ({ cmd, args = [], },) => {
    const command = {
      cmd,
      args: [...args,],
    };
    commands.push(command,);
    if (failOn?.(command,) === true) {
      throw new Error(`${cmd} refused by the recording runner`,);
    }
    return stdout === undefined
      ? ''
      : stdout(command,);
  };
  return {
    commands,
    runner,
  };
}

/**
 Captures the rejection reason of an operation, so a case reads the error the step let through.

 @param operation - Call expected to reject

 @returns The rejection reason

 @throws Error when the operation fulfilled instead, because the case expected a failure
 */
async function rejectionOf(operation: Promise<unknown>,): Promise<Error> {
  try {
    await operation;
  }
  catch (error) {
    return error as Error;
  }
  throw new Error('expected the step to reject, and it did not',);
}

/**
 Login name the fixture environment gives the copy.
 */
const FIXTURE_OWNER = 'fixture-user';

/**
 Disk image the copy cases hand the step, spelled as the entry scripts resolve it.
 */
const FIXTURE_DISK = {
  sourcePath: '/fixture/home/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2',
  destinationPath: '/var/lib/libvirt/images/monochromatic-dev.qcow2',
  env: { USER: FIXTURE_OWNER, },
};

/**
 Domain inputs of the install cases.
 */
const FIXTURE_DOMAIN = {
  name: 'fixture-domain',
  memoryMib: '4096',
  vcpus: '4',
  uri: 'qemu:///fixture',
  qcow2Path: '/var/lib/libvirt/images/fixture-domain.qcow2',
};

/**
 Flatpak inputs of the grant cases: the folder in the account's cache folder, and the checkout folder an older version
 of this package granted.
 */
const FIXTURE_GRANT = {
  outputDirectory: '/fixture/home/.cache/monochromatic-dev/vm-builder/output',
  retiredOutputDirectory: '/repo/package/vm-builder/cli/output',
};

/**
 Shapes the output of `flatpak override --user --show` the way Flatpak prints it.

 The shape is a capture from `flatpak override --user --show org.example.Probe` with Flatpak 1.18.6 on this machine
 (2026-12-01, a disposable `HOME`): the header line `[Context]`, then one `filesystems=` line holding the entries
 separated by `;` and closed with one, where a negated entry carries a leading `!`. Only the paths here are fixture
 values.

 @param entries - filesystem entries the override file holds

 @returns The text the command prints for an application with those entries
 */
function overridesShowing({ entries, }: { readonly entries: readonly string[]; },): string {
  return entries.length === 0
    ? ''
    : `[Context]\nfilesystems=${entries.join(';',)};\n`;
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: copyDiskImageIntoLibvirt.name,
      children: [
        it({
          name: 'copies the built disk as root and hands the copy to its owner',
          fn: async () => {
            const { commands, runner, } = recordCommands();
            await copyDiskImageIntoLibvirt({
              ...FIXTURE_DISK,
              runner,
            },);
            expect(commands,).toStrictEqual([
              {
                cmd: 'sudo',
                args: [
                  'cp',
                  FIXTURE_DISK.sourcePath,
                  FIXTURE_DISK.destinationPath,
                ],
              },
              {
                cmd: 'sudo',
                args: [
                  'chown',
                  `${FIXTURE_OWNER}:${FIXTURE_OWNER}`,
                  FIXTURE_DISK.destinationPath,
                ],
              },
            ],);
          },
        },),
        it({
          name: 'falls back to the user default when the environment names no account',
          fn: async () => {
            const { commands, runner, } = recordCommands();
            await copyDiskImageIntoLibvirt({
              ...FIXTURE_DISK,
              env: {},
              runner,
            },);
            expect(commands.at(-1,),).toStrictEqual({
              cmd: 'sudo',
              args: [
                'chown',
                'user:user',
                FIXTURE_DISK.destinationPath,
              ],
            },);
          },
        },),
        it({
          name: 'changes ownership of the copy and never of the build output',
          fn: async () => {
            const { commands, runner, } = recordCommands();
            await copyDiskImageIntoLibvirt({
              ...FIXTURE_DISK,
              runner,
            },);
            /**
             Every path the ownership change names.
             */
            const chownedPaths = commands
              .filter((command,) => command.args.includes('chown',),)
              .flatMap((command,) => command.args.slice(2,),);
            expect(chownedPaths,).toStrictEqual([FIXTURE_DISK.destinationPath,],);
          },
        },),
        it({
          name: 'lets a failed copy stop the step and keep its error',
          fn: async () => {
            const { commands, runner, } = recordCommands({
              failOn: (command,) => command.args.includes('cp',),
            },);
            const error = await rejectionOf(copyDiskImageIntoLibvirt({
              ...FIXTURE_DISK,
              runner,
            },),);
            expect(error.message,).toBe('sudo refused by the recording runner',);
            expect(commands,).toHaveLength(1,);
          },
        },),
        it({
          name: 'lets a failed ownership change keep its error',
          fn: async () => {
            const { commands, runner, } = recordCommands({
              failOn: (command,) => command.args.includes('chown',),
            },);
            const error = await rejectionOf(copyDiskImageIntoLibvirt({
              ...FIXTURE_DISK,
              runner,
            },),);
            expect(error.message,).toBe('sudo refused by the recording runner',);
            expect(commands,).toHaveLength(2,);
          },
        },),
      ],
    },),
    describe({
      name: installDomainIntoLibvirt.name,
      children: [
        it({
          name: 'writes the rendered document into the output directory',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-install-',
            ),);
            const { runner, } = recordCommands();
            await installDomainIntoLibvirt({
              ...FIXTURE_DOMAIN,
              outputDirectory: fixture.path,
              runner,
            },);
            /**
             Document the step left on disk for the next run to inspect.
             */
            const xml = await readFile(
              join(
                fixture.path,
                'domain.xml',
              ),
              'utf8',
            );
            expect(xml,).toContain(`<name>${FIXTURE_DOMAIN.name}</name>`,);
            expect(xml,).toContain(`<memory unit="MiB">${FIXTURE_DOMAIN.memoryMib}</memory>`,);
            expect(xml,).toContain(`<vcpu>${FIXTURE_DOMAIN.vcpus}</vcpu>`,);
            expect(xml,).toContain(`<source file="${FIXTURE_DOMAIN.qcow2Path}" />`,);
          },
        },),
        it({
          name: 'defines the written document on the given connection',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-define-',
            ),);
            const { commands, runner, } = recordCommands();
            await installDomainIntoLibvirt({
              ...FIXTURE_DOMAIN,
              outputDirectory: fixture.path,
              runner,
            },);
            expect(commands,).toStrictEqual([
              {
                cmd: 'virsh',
                args: [
                  '--connect',
                  FIXTURE_DOMAIN.uri,
                  'define',
                  join(
                    fixture.path,
                    'domain.xml',
                  ),
                ],
              },
            ],);
          },
        },),
        it({
          name: 'lets a refused definition keep its error',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(
              scratchRoot(),
              'vm-builder-define-refused-',
            ),);
            const { runner, } = recordCommands({
              failOn: (command,) => command.cmd === 'virsh',
            },);
            const error = await rejectionOf(installDomainIntoLibvirt({
              ...FIXTURE_DOMAIN,
              outputDirectory: fixture.path,
              runner,
            },),);
            expect(error.message,).toBe('virsh refused by the recording runner',);
          },
        },),
      ],
    },),
    describe({
      name: grantFlatpakAccess.name,
      children: [
        it({
          name: 'grants the output directory in the cache folder to virt-manager',
          fn: async () => {
            const { commands, runner, } = recordCommands();
            await grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },);
            expect(commands,).toStrictEqual([
              {
                cmd: 'flatpak',
                args: [
                  'info',
                  'org.virt_manager.virt-manager',
                ],
              },
              {
                cmd: 'flatpak',
                args: [
                  'override',
                  '--user',
                  '--show',
                  'org.virt_manager.virt-manager',
                ],
              },
              {
                cmd: 'flatpak',
                args: [
                  'override',
                  '--user',
                  `--filesystem=${FIXTURE_GRANT.outputDirectory}`,
                  'org.virt_manager.virt-manager',
                ],
              },
            ],);
          },
        },),
        it({
          name: 'removes the grant older versions made for a checkout output directory',
          fn: async () => {
            const { commands, runner, } = recordCommands({
              stdout: (command,) => command.args.includes('--show',)
                ? overridesShowing({ entries: [FIXTURE_GRANT.retiredOutputDirectory,], },)
                : '',
            },);
            await grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },);
            /**
             The override commands, in the order the step ran them.
             */
            const overrideCommands = commands.filter((command,) => command.args.includes('override',),)
              .map((command,) => command.args.at(-2,),);
            expect(overrideCommands,).toStrictEqual([
              '--show',
              `--nofilesystem=${FIXTURE_GRANT.retiredOutputDirectory}`,
              `--filesystem=${FIXTURE_GRANT.outputDirectory}`,
            ],);
          },
        },),
        it({
          name: 'writes no negation for a checkout folder the override file never granted',
          fn: async () => {
            const { commands, runner, } = recordCommands({
              stdout: (command,) => command.args.includes('--show',)
                ? overridesShowing({ entries: ['/somewhere/else',], },)
                : '',
            },);
            await grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },);
            expect(commands.some((command,) => command.args.some((argument,) => argument.startsWith('--nofilesystem=',),),),).toBe(false,);
          },
        },),
        it({
          name: 'does not repeat a removal the override file already records',
          fn: async () => {
            const { commands, runner, } = recordCommands({
              stdout: (command,) => command.args.includes('--show',)
                ? overridesShowing({ entries: [`!${FIXTURE_GRANT.retiredOutputDirectory}`,], },)
                : '',
            },);
            await grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },);
            expect(commands.some((command,) => command.args.some((argument,) => argument.startsWith('--nofilesystem=',),),),).toBe(false,);
          },
        },),
        it({
          name: 'leaves a stale grant alone and names both commands when the override file cannot be read',
          fn: async (context,) => {
            const warn = context.sinon.spy(
              console,
              'warn',
            );
            const { commands, runner, } = recordCommands({
              failOn: (command,) => command.args.includes('--show',),
            },);
            await grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },);
            expect(warn.calledOnce,).toBe(true,);
            /**
             What the warning told the person to run.
             */
            const warning = String(warn.firstCall.args[0],);
            expect(warning,).toContain('flatpak override --user --show org.virt_manager.virt-manager',);
            expect(warning,).toContain(`flatpak override --user --nofilesystem=${FIXTURE_GRANT.retiredOutputDirectory} org.virt_manager.virt-manager`,);
            expect(commands,).toHaveLength(3,);
            expect(commands.at(-1,)?.args,).toContain(`--filesystem=${FIXTURE_GRANT.outputDirectory}`,);
          },
        },),
        it({
          name: 'skips the override and reports the probe when virt-manager is not a flatpak',
          fn: async (context,) => {
            const warn = context.sinon.spy(
              console,
              'warn',
            );
            const { commands, runner, } = recordCommands({
              failOn: (command,) => command.cmd === 'flatpak',
            },);
            await grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },);
            expect(commands,).toHaveLength(1,);
            expect(warn.calledOnce,).toBe(true,);
            /**
             What the warning told the person.
             */
            const warning = String(warn.firstCall.args[0],);
            expect(warning,).toContain('skipping the filesystem grant',);
            expect(warning,).toContain(FIXTURE_GRANT.outputDirectory,);
          },
        },),
        it({
          name: 'lets a failed grant keep its error instead of reporting one it did not make',
          fn: async (context,) => {
            const warn = context.sinon.spy(
              console,
              'warn',
            );
            const { commands, runner, } = recordCommands({
              failOn: (command,) => command.args.some((argument,) => argument.startsWith('--filesystem=',),),
            },);
            const error = await rejectionOf(grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },),);
            expect(error.message,).toBe('flatpak refused by the recording runner',);
            expect(commands,).toHaveLength(3,);
            expect(warn.called,).toBe(false,);
          },
        },),
        it({
          name: 'lets a failed removal of the stale grant keep its error',
          fn: async () => {
            const { runner, } = recordCommands({
              stdout: (command,) => command.args.includes('--show',)
                ? overridesShowing({ entries: [FIXTURE_GRANT.retiredOutputDirectory,], },)
                : '',
              failOn: (command,) => command.args.some((argument,) => argument.startsWith('--nofilesystem=',),),
            },);
            const error = await rejectionOf(grantFlatpakAccess({
              ...FIXTURE_GRANT,
              runner,
            },),);
            expect(error.message,).toBe('flatpak refused by the recording runner',);
          },
        },),
      ],
    },),
    describe({
      name: grantedFileSystemPaths.name,
      children: [
        it({
          name: 'reads every path a filesystems line grants',
          fn: async () => {
            expect(grantedFileSystemPaths({ overrides: overridesShowing({ entries: ['/one', '/two',], },), },),)
              .toStrictEqual(['/one', '/two',],);
          },
        },),
        it({
          name: 'drops the read-only and create suffixes flatpak accepts on a path',
          fn: async () => {
            expect(grantedFileSystemPaths({ overrides: overridesShowing({ entries: ['/one:ro', '/two:create', '/three:rw',], },), },),)
              .toStrictEqual(['/one', '/two', '/three',],);
          },
        },),
        it({
          name: 'leaves out negated entries, which grant nothing',
          fn: async () => {
            expect(grantedFileSystemPaths({ overrides: overridesShowing({ entries: ['!/one', '/two',], },), },),)
              .toStrictEqual(['/two',],);
          },
        },),
        it({
          name: 'reads nothing from an override file that holds no filesystems line',
          fn: async () => {
            const NO_FILESYSTEMS_ENTRIES = '[Context]\nshared=network;\n';
            expect(grantedFileSystemPaths({ overrides: NO_FILESYSTEMS_ENTRIES, },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'reads nothing from an override file that is empty',
          fn: async () => {
            expect(grantedFileSystemPaths({ overrides: '', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
