/**
 The local toolchain check: Linux, usable `/dev/kvm`, and both `virsh` and
 `qemu-img` found by the libvirt backend's own host-tools resolution.

 @module
 */

import {
  access,
  constants as fsConstants,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import {
  libvirtTools,
  type ToolCommand,
} from '../libvirt-tools.ts';
import {
  KVM_DEVICE_PATH,
  type LocalToolchainCheck,
  type LocalToolchainSources,
} from './local-resources-types.ts';

//region Helpers

/**
 Whether `path` is an executable file this user may run.

 @param path - candidate path

 @returns whether it exists and is executable

 @example
 ```ts
 await isExecutableFile('/usr/bin/virsh');
 ```
 */
async function isExecutableFile(path: string,): Promise<boolean> {
  try {
    await access(
      path,
      fsConstants.X_OK,
    );
    return true;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

/**
 Whether a tool command resolves to an executable on this host.

 @param command - tool command chosen by libvirt tools resolution

 @returns whether its executable exists

 @example
 ```ts
 await toolCommandExists({ argv: ['virsh'], origin: 'path' });
 ```
 */
async function toolCommandExists(command: ToolCommand,): Promise<boolean> {
  /**
   Executable word of the command.
   */
  const [executable,] = command.argv;
  if (command.origin === 'flatpak')
    return true;
  if (executable.includes('/',))
    return await isExecutableFile(executable,);
  /**
   Directories of `PATH`.
   */
  const directories = (process.env
    .PATH
    ?? '')
    .split(delimiter,)
    .filter(function isNamed(directory,) {
      return directory !== '';
    },);
  /**
   One lookup per directory.
   */
  const found = await Promise.all(directories.map(function hasTool(directory,) {
    return isExecutableFile(join(
      directory,
      executable,
    ),);
  },),);
  return found.includes(true,);
}

/**
 Whether `/dev/kvm` exists and this user may use it.

 @returns whether the device is usable

 @example
 ```ts
 await defaultKvmUsable();
 ```
 */
async function defaultKvmUsable(): Promise<boolean> {
  try {
    await access(
      KVM_DEVICE_PATH,
      fsConstants.R_OK | fsConstants.W_OK,
    );
    return true;
  }
  catch (error: unknown) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

//endregion Helpers

//region The check

/**
 The default toolchain sources: this platform, `/dev/kvm` and the libvirt host
 tools resolution.

 @returns the sources

 @example
 ```ts
 const check = await checkLocalToolchain(defaultLocalToolchainSources());
 ```
 */
export function defaultLocalToolchainSources(): LocalToolchainSources {
  return {
    executableExists: toolCommandExists,
    kvmUsable: defaultKvmUsable,
    platform: process.platform,
    tools: libvirtTools,
  };
}

/**
 Checks whether the local backend can run a request at all: Linux, a usable
 `/dev/kvm`, and both `virsh` and `qemu-img` found by the libvirt backend's own
 host-tools resolution.

 @param sources - sources to read, defaulting to this host's own

 @returns the check, with a sentence naming what is missing

 @example
 ```ts
 const check = await checkLocalToolchain();
 if (!check.usable) console.error(check.reason);
 ```
 */
export async function checkLocalToolchain(
  sources: LocalToolchainSources = defaultLocalToolchainSources(),
): Promise<LocalToolchainCheck> {
  /**
   Platform the check runs for.
   */
  const platform = sources.platform ?? process.platform;
  /**
   Whether `/dev/kvm` is usable.
   */
  const kvm = await sources.kvmUsable();
  /**
   Commands for the two host tools.
   */
  const tools = await sources.tools();
  /**
   Whether both tools resolve to executables.
   */
  const [virsh, qemuImg] = await Promise.all([
    sources.executableExists(tools.virsh,),
    sources.executableExists(tools.qemuImg,),
  ],);
  /**
   Missing pieces, in words.
   */
  const missing: string[] = [];
  if (platform !== 'linux')
    missing.push(`the platform is ${platform} and libvirt runs only on Linux`);
  if (!kvm)
    missing.push(`${KVM_DEVICE_PATH} is missing or not usable`);
  if (!virsh)
    missing.push('virsh is not found');
  if (!qemuImg)
    missing.push('qemu-img is not found');
  return {
    kvm,
    platform,
    qemuImg,
    reason: (missing.length === 0) ? '' : missing.join('; ',),
    usable: missing.length === 0,
    virsh,
  };
}

//endregion The check
