/**
 Checking requested container packages and kernel modules inside the
 recording container.
 */

import type {
  ContainerPackage,
  ContainerRequirements,
} from './container-requirements.ts';
import {
  commandDetailOf,
  type RequirementProbeEnvironment,
} from './container-requirement-command.ts';
import { MissingContainerRequirementError, } from './errors.ts';

/**
 Program and arguments probing one container package.
 */
type PackageProbe = {
  readonly program: string;
  readonly args: readonly string[];
  readonly stdoutIncludes?: string;
};

/**
 Probe programs for the packages a scenario can request.

 `rust-nightly` requires the probe output to name a nightly Cargo, because a
 stable Cargo answers `--version` successfully while refusing `-Zscript`.
 */
const PACKAGE_PROBES: Readonly<Record<ContainerPackage, PackageProbe>> = {
  'wireguard-tools': {
    program: 'wg',
    args: ['--version',],
  },
  sops: {
    program: 'sops',
    args: ['--version',],
  },
  age: {
    program: 'age',
    args: ['--version',],
  },
  ripgrep: {
    program: 'rg',
    args: ['--version',],
  },
  mesa: {
    program: 'sh',
    args: [
      '-c',
      'test -e /usr/lib/libEGL.so.1 && test -e /usr/lib/libGLESv2.so.2 && test -f /usr/share/glvnd/egl_vendor.d/50_mesa.json',
    ],
  },
  wayland: {
    program: 'wayland-scanner',
    args: ['--version',],
  },
  libxkbcommon: {
    program: 'sh',
    args: [
      '-c',
      'test -e /usr/lib/libxkbcommon.so.0 && test -f /usr/share/X11/xkb/symbols/us',
    ],
  },
  'wayland-protocols': {
    program: 'sh',
    args: [
      '-c',
      'test -f /usr/share/wayland-protocols/stable/xdg-shell/xdg-shell.xml',
    ],
  },
  'openbsd-netcat': {
    program: 'nc',
    args: ['-h',],
  },
  'rust-nightly': {
    program: 'cargo',
    args: ['--version',],
    stdoutIncludes: 'nightly',
  },
};

/**
 Name of the temporary interface the kernel module probe creates.
 */
const MODULE_PROBE_INTERFACE = 'wgqprobe';

/**
 Checks that every requested package's program runs in the container.

 @param requirements - requested container requirements

 @param environment - command runner used for the package probe

 @throws MissingContainerRequirementError when a package probe fails

 @example
 ```ts
 await checkPackages({ requirements: { packages: ['wireguard-tools'] }, environment });
 ```
 */
export async function checkPackages({
  requirements,
  environment,
}: {
  readonly requirements: ContainerRequirements;
  readonly environment: RequirementProbeEnvironment;
},): Promise<void> {
  await Promise.all((requirements.packages ?? [])
    .map(async function checkPackage(packageName,): Promise<void> {
      /**
       Probe command for this package.
       */
      const probe = PACKAGE_PROBES[packageName];
      /**
       Result of starting the package's program.
       */
      const result = await environment.runCommand({
        program: probe.program,
        args: probe.args,
      },);
      /**
       Probe arguments joined for the diagnostic.
       */
      const argumentText = probe.args
        .join(' ',);
      if ((!result.started) || (result.exitCode !== 0)) {
        /**
         Diagnostic text of the failed package probe.
         */
        const detail = commandDetailOf(result,);
        throw new MissingContainerRequirementError({
          kind: 'package',
          name: packageName,
          detail: `${probe.program} ${argumentText} failed: ${detail}`,
        },);
      }
      if (probe.stdoutIncludes !== undefined) {
        /**
         Output text reported in the failed package probe.
         */
        const printed = result.stdout
          .trim();
        /**
         Required output text reported in the failed package probe.
         */
        const expected = probe.stdoutIncludes;
        if (!printed.includes(expected,)) {
          throw new MissingContainerRequirementError({
            kind: 'package',
            name: packageName,
            detail: `${probe.program} ${argumentText} printed ${JSON.stringify(printed)}, which lacks ${JSON.stringify(expected)}`,
          },);
        }
      }
    },),);
}

/**
 Checks that the kernel provides every requested module by creating and
 removing a probe interface of that type.

 @param requirements - requested container requirements

 @param environment - command runner used for `ip link add`

 @throws MissingContainerRequirementError when the module is absent or the
   capability to create the probe interface is missing

 @example
 ```ts
 await checkKernelModules({ requirements: { kernelModules: ['wireguard'] }, environment });
 ```
 */
export async function checkKernelModules({
  requirements,
  environment,
}: {
  readonly requirements: ContainerRequirements;
  readonly environment: RequirementProbeEnvironment;
},): Promise<void> {
  await Promise.all((requirements.kernelModules ?? [])
    .map(async function checkKernelModule(
      kernelModule,
      index,
    ): Promise<void> {
      /**
       Interface name unique to this kernel module probe.
       */
      const probeInterface = `${MODULE_PROBE_INTERFACE}${String(index,)}`;
      /**
       Result of asking the kernel for an interface of this module's type.
       */
      const added = await environment.runCommand({
        program: 'ip',
        args: [
          'link',
          'add',
          'dev',
          probeInterface,
          'type',
          kernelModule,
        ],
      },);
      if ((!added.started) || (added.exitCode !== 0)) {
        /**
         Diagnostic text from the failed probe interface creation.
         */
        const detail = commandDetailOf(added,);
        if (detail.includes('Operation not permitted',)
          || detail.includes('Permission denied',)) {
          throw new MissingContainerRequirementError({
            kind: 'capability',
            name: 'NET_ADMIN',
            detail: `creating a ${kernelModule} interface failed: ${detail}`,
          },);
        }
        throw new MissingContainerRequirementError({
          kind: 'kernel-module',
          name: kernelModule,
          detail: `ip link add dev ${probeInterface} type ${kernelModule} failed: ${detail}`,
        },);
      }
      await environment.runCommand({
        program: 'ip',
        args: [
          'link',
          'delete',
          'dev',
          probeInterface,
        ],
      },);
    },),);
}
