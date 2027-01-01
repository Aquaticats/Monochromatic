/**
 Windows template baking pipeline.
 Creates a template by booting from an evaluation ISO with an
 Autounattend.xml answer file and virtio-win drivers for fully
 unattended Windows Server installation.
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { createAutounattendIso, } from './autounattend.ts';
import {
  VM_PREFIX,
  WINDOWS_DISK_SIZE,
  WINDOWS_TEMPLATE_AGENT_TIMEOUT_MS,
} from './config.ts';
import { newDatedTemplatePath, } from './fixed-image-templates.ts';
import {
  DEFAULT_GUEST_EXEC_LIMITS,
  runGuestCommand,
} from './guest-exec.ts';
import { pushThroughAgent, } from './guest-file-transfer.ts';
import {
  ensureImage,
  ensureVirtioWin,
  ensureWinFsp,
} from './image.ts';
import type { WindowsImageSpec, } from './registry.ts';
import { plainTemplateBakeRecipeDigest, } from './plain-template-recipe.ts';
import { qemuImg, } from './qemu-img.ts';
import {
  TEMPLATE_BAKE_RECORD_VERSION,
  writeTemplateBakeRecord,
} from './template-bake-record.ts';
import { windowsInstallTemplateDefinition, } from './template-definition.ts';
import {
  TEMPLATE_GUEST_HOSTNAME,
  templateBakeImageOf,
  templateBakeMachine,
} from './template-bake-machine.ts';
import { verifyVirtioBoot, } from './template-windows-virtio.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  defineVm,
  startVm,
} from './virsh.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Creates a Windows template by booting from an evaluation ISO with an
 Autounattend.xml answer file and virtio-win drivers. The unattended
 install partitions the disk, installs Windows Server, loads VirtIO
 drivers, installs the QEMU guest agent, and completes OOBE automatically.
 
 Template creation takes 15-30 minutes on first run due to the full
 Windows installation process.
 
 @param spec - Windows image specification from the registry
 
 @returns Absolute path to the baked template qcow2
 
 @throws Error when template creation fails
 
 @example
 ```ts
 const path = await ensureWindowsTemplate(IMAGES['windows'] as WindowsImageSpec);
 ```
 */
export async function ensureWindowsTemplate(spec: WindowsImageSpec,): Promise<string> {
  /**
   Logger scoped to this template-bake call so log lines carry the function name.
   */
  const rl = tagged({
    tag: ensureWindowsTemplate.name,
    l,
  },);
  /**
   Final on-disk path for the new dated baked template qcow2; written after disk conversion.
   */
  const templatePath = await newDatedTemplatePath({ spec, },);

  rl.info(`creating Windows template ${templatePath} from evaluation ISO...`,);
  rl.info('this will take 15-30 minutes for unattended Windows installation',);

  /**
   Concurrent downloads of the three prerequisites; resolved together to overlap network IO.
   */
  const [windowsIsoPath, virtioWinPath, winfspMsiPath,] = await Promise.all([
    ensureImage(spec,),
    ensureVirtioWin(),
    ensureWinFsp(),
  ],);

  /**
   This bake's own machine, stopped and removed on scope exit, even on early throws.
   */
  await using machine = await templateBakeMachine({
    image: templateBakeImageOf(spec.templateFileName,),
    rl,
  },);
  /**
   The bake machine's name, and the folder holding its install disk and autounattend ISO.
   */
  const {
    folder: vmDir,
    name,
  } = machine;

  /**
   Path of the empty qcow2 created below; Windows installs onto it then it is converted to the final template.
   */
  const diskPath = join(
    vmDir,
    'disk.qcow2',
  );
  /**
   Disk size this Windows edition is installed on: its own when the image names
   one, otherwise the Server Core default.
   */
  const diskSize = spec.diskSize ?? WINDOWS_DISK_SIZE;

  rl.info('creating empty disk for Windows installation...',);
  await qemuImg({
    args: [
      'create',
      '-f',
      'qcow2',
      diskPath,
      diskSize,
    ],
  },);

  /**
   ISO 9660 image carrying Autounattend.xml; consumed by Windows Setup at first boot.
   */
  const autounattendIso = createAutounattendIso({
    desktopExperience: spec.desktopExperience === true,
    hostname: TEMPLATE_GUEST_HOSTNAME,
    imageIndex: spec.imageIndex,
  },);
  /**
   On-disk location of the autounattend ISO; attached as a CDROM to the install VM.
   */
  const autounattendIsoPath = join(
    vmDir,
    'autounattend.iso',
  );
  await writeFile(
    autounattendIsoPath,
    autounattendIso,
  );

  /**
   Libvirt domain XML for the install VM; boots from CDROM with SATA disk during Windows install.
   */
  const xml = windowsInstallTemplateDefinition({
    autounattendIsoPath,
    diskPath,
    name,
    virtioWinIsoPath: virtioWinPath,
    windowsIsoPath,
  },);

  await defineVm({
    vmDir,
    xml,
  },);
  await startVm({ name, },);

  rl.info('Windows installation in progress (waiting for guest agent)...',);
  await waitForGuestAgent({
    name,
    timeoutMs: WINDOWS_TEMPLATE_AGENT_TIMEOUT_MS,
  },);

  // Install VirtioFsSvc dependencies via guest agent.
  // Cannot be done in autounattend FirstLogonCommands because the guest agent
  // starts at Order 2 and the template code shuts down the VM before later Orders complete.
  await installVirtioFs({
    name,
    rl,
    winfspMsiPath,
  },);

  // Phase 1 complete: Windows installed with SATA disk, VirtIO drivers installed.
  // Switch to VirtIO disk bus and verify Windows boots with VirtIO storage.
  await verifyVirtioBoot({
    vmDir,
    diskPath,
    name,
    rl,
  },);

  rl.info('converting disk to standalone template image...',);
  await writeCacheFileIntoPlace({
    destPath: templatePath,
    replace: false,
    write: async function convertWindowsDisk(temporaryPath,) {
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

  rl.info(`Windows template image saved to ${templatePath}`,);
  /**
   Digest of the Windows base image bytes this bake started from.
   */
  const { hex: baseImageDigest, } = spec.integrity;
  await writeTemplateBakeRecord({
    record: {
      bakeRecipeDigest: plainTemplateBakeRecipeDigest(spec,),
      bakedAt: new Date().toISOString(),
      baseImageDigest,
      version: TEMPLATE_BAKE_RECORD_VERSION,
    },
    templatePath,
  },);

  return templatePath;
}

//region VirtioFS installation helpers

/**
 Milliseconds to wait between polling for guest-exec completion.
 */
const GUEST_EXEC_POLL_MS = 500;

/**
 Windows Installer's ERROR_SUCCESS_REBOOT_REQUIRED code, a successful install
 that needs a restart before its changes are complete.
 */
const MSI_SUCCESS_REBOOT_REQUIRED = 3_010;

/**
 Windows Installer's ERROR_SUCCESS_REBOOT_INITIATED code, a successful install
 that already started a restart.
 */
const MSI_SUCCESS_REBOOT_INITIATED = 1_641;

/**
 Exit statuses that mean an install command succeeded: 0 is ERROR_SUCCESS, and
 3010 and 1641 are Windows Installer's success statuses that ask for a restart or
 began one. A service command that succeeded reports 0 too.
 */
const INSTALLER_SUCCESS_CODES: ReadonlySet<number> = new Set([
  0,
  MSI_SUCCESS_REBOOT_REQUIRED,
  MSI_SUCCESS_REBOOT_INITIATED,
],);

/**
 PowerShell command that installs WinFsp and exits with msiexec's own status, so
 an install that failed reaches mvm instead of reporting success.
 */
const WINFSP_INSTALL_COMMAND: string = String
  .raw`$p = Start-Process msiexec -ArgumentList /i,C:\winfsp.msi,/qn,/norestart,INSTALLLEVEL=1000,/log,C:\winfsp-install.log -PassThru; $null = $p.Handle; $p.WaitForExit(); if ($null -eq $p.ExitCode) { exit 1 }; exit $p.ExitCode`;

/**
 PowerShell command that installs the VirtIO guest tools MSI from the attached
 virtio-win CDROM and exits with msiexec's own status, or exits 1 when the CDROM's
 viostor folder is not on any drive it checks.
 */
const VIRTIO_GUEST_TOOLS_INSTALL_COMMAND: string = [
  String
    .raw`$vd = Get-ChildItem -Path D:\,E:\,F:\,G:\ -Directory -Filter viostor -ErrorAction SilentlyContinue | Select-Object -First 1`,
  'if ($vd) { $gt = Join-Path $vd.Parent.FullName virtio-win-gt-x64.msi',
  String
    .raw`$p = Start-Process msiexec -ArgumentList /i,$gt,/qn,/norestart,/log,C:\gt-install.log -PassThru; $null = $p.Handle; $p.WaitForExit(); if ($null -eq $p.ExitCode) { exit 1 }; exit $p.ExitCode } else { exit 1 }`,
]
  .join('; ',);

/**
 PowerShell command that sets VirtioFsSvc to start automatically and exits 1
 when the service is missing or refused the change.
 */
const VIRTIO_FS_SERVICE_AUTOSTART_COMMAND: string =
  'try { Set-Service -Name VirtioFsSvc -StartupType Automatic -ErrorAction Stop } catch { exit 1 }';

/**
 Runs a PowerShell command inside the template VM via guest agent and waits for completion.
 Uses {@link runGuestCommand} rather than {@link exec}, which reads VM metadata that doesn't
 exist yet during template creation.
 
 @param command - PowerShell command string

 @param name - bake machine to run it in, without the mvm- prefix
 
 @returns Exit code from the guest process
 
 @example
 ```ts
 await guestExecWait({ command: 'Get-Service QEMU-GA', name });
 ```
 */
async function guestExecWait({
  command,
  name,
}: {
  readonly command: string;
  readonly name: string;
},): Promise<number> {
  /**
   Result that belongs to this command; only its exit status is used.
   */
  const result = await runGuestCommand({
    command,
    domain: `${VM_PREFIX}${name}`,
    limits: {
      ...DEFAULT_GUEST_EXEC_LIMITS,
      pollIntervalMs: GUEST_EXEC_POLL_MS,
    },
    osFamily: 'windows',
    shell: 'powershell.exe',
  },);
  return result.exitCode;
}

/**
 Runs a guest command that must succeed and throws when it reports a status
 outside {@link INSTALLER_SUCCESS_CODES}.

 @param guestLog - path of the command's log inside the guest, named when it failed, or omitted

 @param command - PowerShell command sent to the guest

 @param name - bake machine to run it in, without the mvm- prefix

 @param what - step named in the refusal

 @throws Error naming the step, the exit status and the guest log when the command failed

 @example
 ```ts
 await guestExecMustSucceed({ command: WINFSP_INSTALL_COMMAND, guestLog: 'C:\\winfsp-install.log', name, what: 'installing WinFsp' });
 ```
 */
async function guestExecMustSucceed({
  command,
  guestLog,
  name,
  what,
}: {
  readonly command: string;
  readonly guestLog?: string;
  readonly name: string;
  readonly what: string;
},): Promise<void> {
  /**
   Exit status the guest reported for this command.
   */
  const exitCode = await guestExecWait({
    command,
    name,
  },);
  if (INSTALLER_SUCCESS_CODES.has(exitCode,))
    return;
  throw new Error(
    `${what} failed inside the template guest: powershell.exe exited with status ${String(exitCode,)}.${
      (guestLog === undefined) ? '' : ` Its log is ${guestLog} inside the guest.`
    } The template was not saved, so fix the cause and run the command again.`,
  );
}

/**
 Pushes a host file into the template VM through the guest agent,
 the same way push works for a VM without a shared directory.

 @param guestPath - Destination path inside the guest

 @param hostPath - Source file path on the host

 @param name - bake machine to push into, without the mvm- prefix

 @example
 ```ts
 await guestFilePush({ hostPath: '/tmp/winfsp.msi', guestPath: 'C:\\winfsp.msi', name });
 ```
 */
async function guestFilePush({
  guestPath,
  hostPath,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<void> {
  await pushThroughAgent({
    domain: `${VM_PREFIX}${name}`,
    guestPath,
    hostPath,
  },);
}

/**
 Installs VirtioFsSvc and its WinFsp dependency inside the template VM.
 Pushes the WinFsp MSI via guest agent, installs it, then installs the
 all-in-one VirtIO guest tools MSI from the attached virtio-win CDROM,
 and configures VirtioFsSvc for automatic startup.
 
 @param rl - Tagged logger
 
 @param name - bake machine to install into, without the mvm- prefix

 @param winfspMsiPath - Host path to the cached WinFsp MSI
 
 @example
 ```ts
 await installVirtioFs({ name, rl, winfspMsiPath: '/path/to/winfsp.msi' });
 ```
 */
export async function installVirtioFs({
  name,
  rl,
  winfspMsiPath,
}: {
  readonly name: string;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly winfspMsiPath: string;
},): Promise<void> {
  // Push WinFsp MSI to guest via file transfer (not on virtio-win ISO)
  rl.info('pushing WinFsp MSI to guest...',);
  await guestFilePush({
    guestPath: String.raw`C:\winfsp.msi`,
    hostPath: winfspMsiPath,
    name,
  },);

  // Install WinFsp (required by VirtioFsSvc for drive letter mapping)
  rl.info('installing WinFsp...',);
  await guestExecMustSucceed({
    command: WINFSP_INSTALL_COMMAND,
    guestLog: String
      .raw`C:\winfsp-install.log`,
    name,
    what: 'installing WinFsp',
  },);

  // Install all-in-one guest tools MSI from virtio-win CDROM (provides VirtioFsSvc)
  rl.info('installing VirtIO guest tools MSI for VirtioFsSvc...',);
  await guestExecMustSucceed({
    command: VIRTIO_GUEST_TOOLS_INSTALL_COMMAND,
    guestLog: String
      .raw`C:\gt-install.log`,
    name,
    what: 'installing the VirtIO guest tools MSI for VirtioFsSvc',
  },);

  // Configure VirtioFsSvc for automatic startup
  rl.info('configuring VirtioFsSvc for automatic startup...',);
  await guestExecMustSucceed({
    command: VIRTIO_FS_SERVICE_AUTOSTART_COMMAND,
    name,
    what: 'configuring VirtioFsSvc for automatic startup',
  },);
}

//endregion VirtioFS installation helpers
