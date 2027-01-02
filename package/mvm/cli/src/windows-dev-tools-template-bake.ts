/**
 One bake of the Windows dev-tools layer: boot an overlay of the plain template,
 push and run the install script, shut down cleanly and publish the standalone
 dated template only once it is whole.

 @module
 */

import {
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { withTimeout, } from '@monochromatic-dev/async-time-core/ts';
import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';
import {
  VIRTIO_VERIFY_AGENT_TIMEOUT_MS,
  VM_PREFIX,
  WINDOWS_DISK_SIZE,
} from './config.ts';
import {
  newDatedTemplatePath,
} from './fixed-image-templates.ts';
import {
  DEFAULT_GUEST_EXEC_LIMITS,
  runGuestCommand,
} from './guest-exec.ts';
import { pushThroughAgent, } from './guest-file-transfer.ts';
import { qemuImg, } from './qemu-img.ts';
import type { WindowsImageSpec } from './registry.ts';
import { shutDownWithOneMoreBoot, } from './shut-down-a-windows-bake-machine.ts';
import {
  templateBakeImageOf,
  templateBakeMachine,
} from './template-bake-machine.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  defineVm,
  startVm,
} from './virsh.ts';
import {
  DEFAULT_SHUTDOWN_WAIT_LIMITS,
  type ShutdownWaitLimits,
} from './wait-for-a-guest-to-shut-down.ts';
import { WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-pins.ts';
import type { WindowsDevToolsRecipe } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-recipe.ts';
import {
  layerSpecOf,
  windowsDevToolsTemplateDefinition,
} from './windows-dev-tools-template-definition.ts';
import { writeWindowsDevToolsReleaseRecord, } from './windows-dev-tools-release-record.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

//region Constants

/**
 Minutes the install script may run inside the guest before the bake stops: the
 first real bake took minutes, and thirty minutes is more than the downloads and
 extractions need while still ending a stuck PowerShell.
 */
const WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MINUTES = 30;

/**
 Longest the install script may run inside the guest before the bake stops.
 */
export const WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MS: number = WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MINUTES * MS_PER_MINUTE;

/**
 Milliseconds between guest agent status polls while the install script runs.
 */
const GUEST_EXEC_POLL_MS = 500;

/**
 Characters of install output kept in the error message when the script fails.
 */
const GUEST_OUTPUT_TAIL_CHARS = 2_000;

//endregion Constants

//region Baking

/**
 Bakes the dev-tools layer onto an overlay of the plain template and publishes a
 standalone dated template with its release record beside it. The bake removes
 no older layer template; only `mvm update` removes an older one after the new
 one is whole.

 @param plainTemplatePath - plain Windows template the overlay starts from

 @param recipe - the prepared script and digest

 @param rl - tagged logger

 @param spec - the dev-tools layer image specification

 @returns path of the published template

 @throws Error when the guest install or conversion fails; no old template is removed

 @example
 ```ts
 const template = await bakeWindowsDevToolsTemplate({ plainTemplatePath, recipe, rl, spec });
 ```
 */
export async function bakeWindowsDevToolsTemplate({
  plainTemplatePath,
  recipe,
  rl,
  shutdownLimits = DEFAULT_SHUTDOWN_WAIT_LIMITS,
  spec,
}: {
  readonly plainTemplatePath: string;
  readonly recipe: WindowsDevToolsRecipe;
  readonly rl: {
    readonly info: (message: string,) => void;
    readonly debug: (message: string,) => void;
  };
  readonly shutdownLimits?: ShutdownWaitLimits;
  readonly spec: WindowsImageSpec;
},): Promise<string> {
  /**
   Template specification carrying this recipe's digest.
   */
  const layerSpec = layerSpecOf({
    digest: recipe.digest,
    spec,
  },);
  /**
   Final on-disk path for the new dated template; written after conversion.
   */
  const templatePath = await newDatedTemplatePath({ spec: layerSpec, },);
  rl.info(`baking the Windows dev tools layer ${templatePath} over ${plainTemplatePath}...`,);

  /**
   This bake's own machine, stopped and removed on scope exit, even on early throws.
   */
  await using machine = await templateBakeMachine({
    image: templateBakeImageOf(spec.templateFileName,),
    rl,
  },);
  /**
   The bake machine's name, and the folder holding its overlay disk and pushed install script.
   */
  const {
    folder: vmDir,
    name,
  } = machine;
  /**
   Overlay disk of the plain template; the bake's installs write to this layer.
   */
  const diskPath = join(
    vmDir,
    'disk.qcow2',
  );

  rl.info('creating overlay disk from the plain Windows template...',);
  await qemuImg({
    args: [
      'create',
      '-f',
      'qcow2',
      '-b',
      plainTemplatePath,
      '-F',
      'qcow2',
      diskPath,
      spec.diskSize ?? WINDOWS_DISK_SIZE,
    ],
  },);

  /**
   Libvirt domain XML for the layer bake's machine.
   */
  const xml = windowsDevToolsTemplateDefinition({
    diskPath,
    name,
  },);
  await defineVm({
    vmDir,
    xml,
  },);
  await startVm({ name, },);
  await waitForGuestAgent({
    name,
    timeoutMs: VIRTIO_VERIFY_AGENT_TIMEOUT_MS,
  },);

  rl.info('guest agent ready, installing the Windows dev tools...',);
  /**
   Host path of the install script pushed into the guest.
   */
  const scriptPath = join(
    vmDir,
    'install-dev-tools.ps1',
  );
  await writeFile(
    scriptPath,
    recipe.script,
  );
  await pushThroughAgent({
    domain: `${VM_PREFIX}${name}`,
    guestPath: WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
    hostPath: scriptPath,
  },);
  /**
   Result of the install script inside the guest; its status decides whether the template is saved.
   */
  const installResult = await withTimeout({
    label: `installing the Windows dev tools with ${WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH}`,
    ms: WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MS,
    promise: runGuestCommand({
      command: `& '${WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH}'`,
      domain: `${VM_PREFIX}${name}`,
      limits: {
        ...DEFAULT_GUEST_EXEC_LIMITS,
        pollIntervalMs: GUEST_EXEC_POLL_MS,
      },
      osFamily: 'windows',
      shell: 'powershell.exe',
    },),
  },);
  if (installResult.exitCode !== 0) {
    /**
     Tail of the install script's own output, kept short for the error message.
     */
    const output = `${installResult.stderr}\n${installResult.stdout}`.trim();
    /**
     Last part of that output, bounded for a readable error.
     */
    const tail = (output.length > GUEST_OUTPUT_TAIL_CHARS) ? output.slice(-GUEST_OUTPUT_TAIL_CHARS) : output;
    throw new Error(
      `installing the Windows dev tools failed inside the template guest: powershell.exe exited with status ${
        String(installResult.exitCode,)
      }. The template was not saved, so any cached template stays whole. Last output: ${tail}`,
    );
  }
  /**
   Install output, including the per-step timings the script printed.
   */
  const installOutput = installResult.stdout
    .trim();
  if (installOutput.length > 0)
    rl.info(installOutput,);

  rl.info('Windows dev tools installed, shutting down the template VM...',);
  await shutDownWithOneMoreBoot({
    limits: shutdownLimits,
    name,
  },);

  rl.info('converting the layer disk to a standalone template image...',);
  await writeCacheFileIntoPlace({
    destPath: templatePath,
    replace: false,
    write: async function convertWindowsDevToolsDisk(temporaryPath,) {
      await qemuImg({
        args: [
          'convert',
          '-O',
          'qcow2',
          diskPath,
          temporaryPath,
        ],
      },);
    },
  },);
  // The finished layer is standalone, so its overlay no longer exists as a
  // guest disk and never holds an older template.
  await rm(
    diskPath,
    {
      force: true,
      recursive: true,
    },
  );
  await writeWindowsDevToolsReleaseRecord({
    digest: recipe.digest,
    pins: recipe.pins,
    templatePath,
  },);
  rl.info(`Windows dev tools template image saved to ${templatePath}`,);
  return templatePath;
}

//endregion Baking
