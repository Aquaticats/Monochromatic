/**
 Tests for checking a scenario's container requirements and for the
 missing-requirement report the container writes.
 */

import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  checkContainerRequirements,
  isMissingContainerRequirementError,
  MISSING_CONTAINER_REQUIREMENT_FILE,
  NO_MISSING_CONTAINER_REQUIREMENT,
  readMissingContainerRequirementReport,
  writeMissingContainerRequirementReport,
  type ProbeCommandResult,
  type RequirementProbeEnvironment,
} from '../dist/final/node/index.mjs';

/**
 Result text for one successful probe command.

 @returns started successful command result
 */
function succeeded(): ProbeCommandResult {
  return {
    started: true,
    exitCode: 0,
    stdout: '',
    stderr: '',
    detail: '',
  };
}

/**
 Result text for one failed probe command.

 @param detail - diagnostic shown in the requirement error

 @returns started failed command result
 */
function failed(detail: string,): ProbeCommandResult {
  return {
    started: true,
    exitCode: 2,
    stdout: '',
    stderr: detail,
    detail: '',
  };
}

/**
 Captures the missing-requirement error of one check.

 @param requirements - requirements to check
 @param environment - fake file and command environment

 @returns the caught error
 */
async function errorOf(
  requirements: Parameters<typeof checkContainerRequirements>[0]['requirements'],
  environment: RequirementProbeEnvironment,
): Promise<unknown> {
  if (requirements === undefined)
    throw new Error('a test errorOf call needs requirements',);
  try {
    await checkContainerRequirements({
      requirements,
      environment,
    },);
  }
  catch (error) {
    return error;
  }
  throw new Error('the requirement check unexpectedly passed',);
}

/**
 Builds a fake probe environment with valid defaults for every check.

 @param overrides - command outcomes and status text to replace

 @returns fake probe environment
 */
function probeEnvironment({
  capEff = '0000000000001000',
  sysctlValue = '1',
  commandResults = new Map<string, ProbeCommandResult>(),
}: {
  readonly capEff?: string;
  readonly sysctlValue?: string;
  readonly commandResults?: ReadonlyMap<string, ProbeCommandResult>;
} = {},): RequirementProbeEnvironment {
  return {
    async readText(path,): Promise<string> {
      if (path === '/proc/self/status')
        return `Name:\tnode\nCapEff:\t${capEff}\n`;
      return `${sysctlValue}\n`;
    },
    async runCommand({ program, args, },) {
      return commandResults.get(`${program} ${args.join(' ',)}`,)
        ?? succeeded();
    },
  };
}

async function readFailureText(directory: string,): Promise<string> {
  try {
    await readMissingContainerRequirementReport(directory,);
    return '';
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: checkContainerRequirements.name,
      children: [
        it({
          name: 'passes when every requested capability, sysctl, package and module is present',
          fn: async () => {
            await checkContainerRequirements({
              requirements: {
                capabilities: ['NET_ADMIN',],
                sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
                packages: [
                  'wireguard-tools',
                  'sops',
                  'age',
                  'ripgrep',
                  'mesa',
                  'wayland',
                  'libxkbcommon',
                  'wayland-protocols',
                  'openbsd-netcat',
                ],
                kernelModules: ['wireguard',],
              },
              environment: probeEnvironment(),
            },);
          },
        },),
        it({
          name: 'names an age package whose version probe fails',
          fn: async () => {
            const error = await errorOf(
              { packages: ['age',], },
              probeEnvironment({
                commandResults: new Map([[
                  'age --version',
                  failed('age: not found',),
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('age',);
            expect(error.requirementDetail,).toContain('age --version failed',);
            expect(error.requirementDetail,).toContain('age: not found',);
          },
        },),
        it({
          name: 'names a ripgrep package whose version probe fails',
          fn: async () => {
            const error = await errorOf(
              { packages: ['ripgrep',], },
              probeEnvironment({
                commandResults: new Map([[
                  'rg --version',
                  failed('rg: not found',),
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('ripgrep',);
            expect(error.requirementDetail,).toContain('rg --version failed',);
            expect(error.requirementDetail,).toContain('rg: not found',);
          },
        },),
        it({
          name: 'names a mesa package whose EGL probe fails',
          fn: async () => {
            const error = await errorOf(
              { packages: ['mesa',], },
              probeEnvironment({
                commandResults: new Map([[
                  'sh -c test -e /usr/lib/libEGL.so.1 && test -e /usr/lib/libGLESv2.so.2 && test -f /usr/share/glvnd/egl_vendor.d/50_mesa.json',
                  failed('the EGL library is missing',),
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('mesa',);
            expect(error.requirementDetail,).toContain('test -e /usr/lib/libEGL.so.1',);
            expect(error.requirementDetail,).toContain('the EGL library is missing',);
          },
        },),
        it({
          name: 'names an openbsd-netcat package whose usage probe fails',
          fn: async () => {
            const error = await errorOf(
              { packages: ['openbsd-netcat',], },
              probeEnvironment({
                commandResults: new Map([[
                  'nc -h',
                  failed('nc: not found',),
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('openbsd-netcat',);
            expect(error.requirementDetail,).toContain('nc -h failed',);
            expect(error.requirementDetail,).toContain('nc: not found',);
          },
        },),
        it({
          name: 'names a sops package whose version probe fails',
          fn: async () => {
            const error = await errorOf(
              { packages: ['sops',], },
              probeEnvironment({
                commandResults: new Map([[
                  'sops --version',
                  failed('sops: not found',),
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('sops',);
            expect(error.requirementDetail,).toContain('sops --version failed',);
            expect(error.requirementDetail,).toContain('sops: not found',);
          },
        },),
        it({
          name: 'refuses a missing capability before checking the kernel module',
          fn: async () => {
            const error = await errorOf(
              {
                capabilities: ['NET_ADMIN',],
                kernelModules: ['wireguard',],
              },
              probeEnvironment({ capEff: '0000000000000000', },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('capability',);
            expect(error.requirementName,).toBe('NET_ADMIN',);
            expect(caughtValueText(error,),).toContain('/proc/self/status CapEff',);
          },
        },),
        it({
          name: 'names a sysctl whose value differs',
          fn: async () => {
            const error = await errorOf(
              {
                sysctls: ['net.ipv4.conf.all.src_valid_mark=1',],
              },
              probeEnvironment({ sysctlValue: '0', },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('sysctl',);
            expect(error.requirementName,).toBe(
              'net.ipv4.conf.all.src_valid_mark=1',
            );
            expect(error.requirementDetail,).toContain('expected "1"',);
          },
        },),
        it({
          name: 'names a package whose program does not start',
          fn: async () => {
            const error = await errorOf(
              { packages: ['wireguard-tools',], },
              probeEnvironment({
                commandResults: new Map([[
                  'wg --version',
                  {
                    started: false,
                    exitCode: -1,
                    stdout: '',
                    stderr: '',
                    detail: 'spawn wg ENOENT',
                  },
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('wireguard-tools',);
            expect(error.requirementDetail,).toContain('spawn wg ENOENT',);
          },
        },),
        it({
          name: 'accepts rust-nightly when cargo reports a nightly version',
          fn: async () => {
            await checkContainerRequirements({
              requirements: {
                packages: ['rust-nightly',],
              },
              environment: probeEnvironment({
                commandResults: new Map([[
                  'cargo --version',
                  {
                    started: true,
                    exitCode: 0,
                    stdout: 'cargo 1.103.0-nightly (27b02cce6 2026-12-18)\n',
                    stderr: '',
                    detail: '',
                  },
                ],],),
              },),
            },);
          },
        },),
        it({
          name: 'names rust-nightly when cargo reports a stable version',
          fn: async () => {
            const error = await errorOf(
              { packages: ['rust-nightly',], },
              probeEnvironment({
                commandResults: new Map([[
                  'cargo --version',
                  {
                    started: true,
                    exitCode: 0,
                    stdout: 'cargo 1.100.1 (796a0b7a8 2026-10-01)\n',
                    stderr: '',
                    detail: '',
                  },
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('package',);
            expect(error.requirementName,).toBe('rust-nightly',);
            expect(error.requirementDetail,).toContain('lacks "nightly"',);
          },
        },),
        it({
          name: 'names a kernel module that ip link add refuses',
          fn: async () => {
            const error = await errorOf(
              { kernelModules: ['wireguard',], },
              probeEnvironment({
                commandResults: new Map([[
                  'ip link add dev wgqprobe0 type wireguard',
                  failed('RTNETLINK answers: Operation not supported',),
                ],],),
              },),
            );
            expect(isMissingContainerRequirementError(error,),).toBe(true,);
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            expect(error.requirementKind,).toBe('kernel-module',);
            expect(error.requirementName,).toBe('wireguard',);
            expect(error.requirementDetail,).toContain('Operation not supported',);
          },
        },),
      ],
    },),
    describe({
      name: writeMissingContainerRequirementReport.name,
      children: [
        it({
          name: 'writes and reads the report, treats a missing report as absent and refuses a malformed report',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(scratchRoot(), 'missing-requirement-report-',),
            );
            expect(
              await readMissingContainerRequirementReport(directory.path,),
            ).toBe(NO_MISSING_CONTAINER_REQUIREMENT,);
            const error = await errorOf(
              { kernelModules: ['wireguard',], },
              probeEnvironment({
                commandResults: new Map([[
                  'ip link add dev wgqprobe0 type wireguard',
                  failed('Unknown device type',),
                ],],),
              },),
            );
            if (!isMissingContainerRequirementError(error,))
              throw new Error('expected a missing container requirement error',);
            await writeMissingContainerRequirementReport({
              directory: directory.path,
              kind: error.requirementKind,
              name: error.requirementName,
              detail: error.requirementDetail,
            },);
            expect(
              await readMissingContainerRequirementReport(directory.path,),
            ).toEqual({
              kind: 'kernel-module',
              name: 'wireguard',
              detail: 'ip link add dev wgqprobe0 type wireguard failed: Unknown device type',
            },);
            await writeFile(
              join(directory.path, MISSING_CONTAINER_REQUIREMENT_FILE,),
              '{ broken',
              'utf8',
            );
            expect(
              await readFailureText(directory.path,),
            ).toContain('not valid JSON',);
          },
        },),
      ],
    },),
  ],
},);
