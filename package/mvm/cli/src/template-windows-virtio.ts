/**
 VirtIO disk bus verification phase for Windows template creation.

 After the initial SATA-based Windows installation, boots Windows once more with
 its boot disk on SATA and a throwaway disk on VirtIO, so Plug and Play binds the
 viostor storage driver to a real device. Then moves the boot disk to the VirtIO
 bus and verifies Windows boots and answers the guest agent.

 @module
 */

import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  VIRTIO_VERIFY_AGENT_TIMEOUT_MS,
  VM_PREFIX,
  WINDOWS_VIRTIO_BIND_DISK_SIZE,
} from './config.ts';
import {
  DEFAULT_GUEST_EXEC_LIMITS,
  runGuestCommand,
} from './guest-exec.ts';
import { qemuImg, } from './qemu-img.ts';
import {
  shutDownOrSwitchOff,
  shutDownWithOneMoreBoot,
} from './shut-down-a-windows-bake-machine.ts';
import {
  windowsVirtioBindTemplateDefinition,
  windowsVirtioVerifyTemplateDefinition,
} from './template-definition.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  defineVm,
  startVm,
  undefineVm,
} from './virsh.ts';
import {
  DEFAULT_SHUTDOWN_WAIT_LIMITS,
  type ShutdownWaitLimits,
} from './wait-for-a-guest-to-shut-down.ts';

/**
 PowerShell command that exits 0 when Windows has the `viostor` storage service set
 to boot-start, and exits 1 otherwise.
 */
const VIOSTOR_BOOT_START_CHECK_COMMAND: string = String.raw`$s = Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Services\viostor' -ErrorAction SilentlyContinue; if ($s -and ($s.Start -eq 0)) { exit 0 }; exit 1`;

/**
 Switches the template VM from SATA to VirtIO disk and verifies it boots.

 Boots the guest once on SATA with a throwaway VirtIO disk attached, so Windows
 attaches the viostor storage driver to a real device before the boot disk moves
 (`doc/troubleshooting/windows-server-2025-virtio-storage-driver-binding.md`).
 Then redefines the machine with the boot disk alone on VirtIO and waits for the
 guest agent.

 @param vmDir - VM directory for the domain XML and the throwaway disk

 @param diskPath - Path to the disk image

 @param name - bake machine's name without the mvm- prefix

 @param rl - Logger for status messages

 @param shutdownLimits - limits of each wait for the guest to shut down

 @example
 ```ts
 await verifyVirtioBoot({ vmDir: '/vms/win11', diskPath: '/vms/win11/disk.qcow2', name: 'win11', rl: console });
 ```
 */
export async function verifyVirtioBoot({
  vmDir,
  diskPath,
  name,
  rl,
  shutdownLimits = DEFAULT_SHUTDOWN_WAIT_LIMITS,
}: {
  readonly vmDir: string;
  readonly diskPath: string;
  readonly name: string;
  readonly rl: { readonly info: (msg: string,) => void; };
  readonly shutdownLimits?: ShutdownWaitLimits;
},): Promise<void> {
  rl.info('guest agent ready on SATA, switching to VirtIO disk bus...',);
  await shutDownOrSwitchOff({
    limits: shutdownLimits,
    name,
  },);

  /**
   Throwaway disk on the VirtIO bus, created for the binding boot and removed once
   the guest shut down; Windows never writes to it.
   */
  const bindDiskPath = join(
    vmDir,
    'virtio-bind.qcow2',
  );

  // Bind boot: keep the installed disk on SATA and attach a throwaway VirtIO disk, so
  // Windows Plug and Play installs and binds viostor to a real device before the switch.
  await undefineVm({ name, },);
  await qemuImg({
    args: [
      'create',
      '-f',
      'qcow2',
      bindDiskPath,
      WINDOWS_VIRTIO_BIND_DISK_SIZE,
    ],
  },);
  /**
   Domain XML with the SATA boot disk and the throwaway VirtIO disk.
   */
  const bindXml = windowsVirtioBindTemplateDefinition({
    bindDiskPath,
    diskPath,
    name,
  },);
  await defineVm({
    vmDir,
    xml: bindXml,
  },);
  await startVm({ name, },);

  rl.info('binding the VirtIO storage driver with a throwaway VirtIO disk on the SATA boot...',);
  await waitForGuestAgent({
    name,
    timeoutMs: VIRTIO_VERIFY_AGENT_TIMEOUT_MS,
  },);
  /**
   Result of the guest check that the binding boot left a boot-start viostor service,
   the driver Windows loads before the VirtIO boot disk becomes readable.
   */
  const viostorCheck = await runGuestCommand({
    command: VIOSTOR_BOOT_START_CHECK_COMMAND,
    domain: `${VM_PREFIX}${name}`,
    limits: DEFAULT_GUEST_EXEC_LIMITS,
    osFamily: 'windows',
    shell: 'powershell.exe',
  },);
  if (viostorCheck.exitCode !== 0) {
    throw new Error(
      String.raw`the Windows template guest does not have the viostor storage service set to boot-start after the binding boot, so the VirtIO verification boot would not load its disk. Check that the virtio-win ISO in the image cache has viostor\w11\amd64\viostor.inf and read C:\Windows\INF\setupapi.dev.log inside the guest. The template was not saved.`,
    );
  }
  await shutDownOrSwitchOff({
    limits: shutdownLimits,
    name,
  },);

  // Verify boot: redefine VM with the VirtIO boot disk alone (no CDROMs needed).
  await undefineVm({ name, },);
  await rm(
    bindDiskPath,
    { force: true, },
  );
  /**
   Domain XML rebuilt with the boot disk on VirtIO for the post-install verify pass.
   */
  const virtioXml = windowsVirtioVerifyTemplateDefinition({
    diskPath,
    name,
  },);
  await defineVm({
    vmDir,
    xml: virtioXml,
  },);
  await startVm({ name, },);

  rl.info('verifying Windows boots with VirtIO disk (waiting for guest agent)...',);
  await waitForGuestAgent({
    name,
    timeoutMs: VIRTIO_VERIFY_AGENT_TIMEOUT_MS,
  },);

  rl.info('VirtIO boot verified, shutting down for template capture...',);
  await shutDownWithOneMoreBoot({
    limits: shutdownLimits,
    name,
  },);
}
