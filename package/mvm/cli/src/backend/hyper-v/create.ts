/**
 Making one Linux machine on a Hyper-V host: a differencing child disk on the
 read-only base, a cloud-init seed ISO carrying a key of this machine's own, a
 generation 2 machine with the processors and memory asked, its identifier
 written into the host note at once, and a deadline task when the create names
 `--delete-after`.

 @module
 */

import {
  access,
  chmod,
  mkdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { createIso, } from '../../iso9660.ts';
import { DATA_DIR, validateName, } from '../../config.ts';
import { spawn, } from '../../spawn.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  writeHostText,
} from '../hosts/host-files.ts';
import {
  beginHostMachine,
  type HostMadeMachine,
  type HostMachinePlace,
} from '../hosts/host-machine.ts';
import {
  refuseNetworkNoneOnRentedMachine,
} from '../../network-mode.ts';
import { durationSeconds, } from '../aws/machine-end.ts';
import {
  DEFAULT_FLOOR_MEMORY_GIB,
  DEFAULT_FLOOR_VCPUS,
} from '../size-request.ts';
import {
  deadlineTaskName,
  parseDeadlineTaskSettings,
  readDeadlineTaskSettingsScript,
  registerDeadlineTaskScript,
  removeDeadlineTaskScript,
} from './scheduled-task.ts';
import {
  makerIdentityFirstActScript,
  powerShellSingleQuoted,
} from './maker-identity.ts';
import {
  endHyperVMachine,
  HYPER_V_DATA_DIR_ENV,
  hyperVBaseDiskPath,
  hyperVMachineFolder,
  hyperVHostAlias,
  readHyperVNotes,
  runHostPowerShell,
} from './operations.ts';
import { waitForHyperVSshReady, } from './run-command.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Cloud-init account of the Ubuntu cloud image used as the base.
 */
export const HYPER_V_GUEST_USER = 'ubuntu';

/**
 Name of the differencing child disk inside a machine's folder.
 */
export const HYPER_V_DISK_FILE = 'disk.vhdx';

/**
 Name of the cloud-init seed ISO inside a machine's folder.
 */
export const HYPER_V_SEED_FILE = 'seed.iso';

/**
 Name of the deadline destroy script inside a machine's folder.
 */
export const HYPER_V_DESTROY_SCRIPT_FILE = 'destroy.ps1';

//endregion Constants

//region Local key and seed

/**
 Local folder holding the keys of Hyper-V machines.

 @returns directory path
 */
export function hyperVDataDir(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HYPER_V_DATA_DIR_ENV] ?? '').trim();
  return (override === '') ? join(
    DATA_DIR,
    'hyper-v',
  ) : override;
}

/**
 Local folder holding one machine's key.

 @param name - machine name

 @returns directory path
 */
export function hyperVMachineKeyDir(name: string,): string {
  return join(
    hyperVDataDir(),
    name,
  );
}

/**
 Ensures one machine's ed25519 keypair exists locally, generating it when it is
 absent, and answers its public key line.

 @param name - machine name

 @returns public key line
 */
export async function ensureMachineKeypair(name: string,): Promise<string> {
  /**
   Folder holding this machine's key.
   */
  const dir = hyperVMachineKeyDir(name,);
  /**
   Private key path.
   */
  const privatePath = join(
    dir,
    'id_ed25519',
  );
  /**
   Public key path.
   */
  const publicPath = `${privatePath}.pub`;
  await mkdir(
    dir,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  await chmod(
    dir,
    0o700,
  );
  /**
   Whether the private key already stands.
   */
  const exists = await access(privatePath,)
    .then(function present() {
      return true;
    },)
    .catch(function absent() {
      return false;
    },);
  if (!exists) {
    await spawn({
      args: [
        '-t',
        'ed25519',
        '-f',
        privatePath,
        '-N',
        '',
        '-C',
        'mvm',
        '-q',
      ],
      command: 'ssh-keygen',
      notFoundRemedy: 'the hyper-v backend needs an OpenSSH client with ssh-keygen on PATH',
    },);
  }
  return (await readFile(
    publicPath,
    'utf8',
  )).trim();
}

/**
 Builds the cloud-init NoCloud seed ISO for one machine with the key of its own.

 @param args - guest hostname and public key line

 @returns ISO bytes
 */
/**
 The host's Default Switch IPv4 gateway and prefix length, asked of the host.

 @param alias - SSH alias of the host

 @returns gateway address and prefix length
 */
export async function defaultSwitchNetwork({
  alias,
}: {
  readonly alias: string;
},): Promise<{
  readonly gateway: string;
  readonly prefixLength: number;
}> {
  /**
   What the network question answered.
   */
  const answer = await runHostPowerShell({
    alias,
    script: '$mvmNet = Get-NetIPAddress -InterfaceAlias \'vEthernet (Default Switch)\' -AddressFamily IPv4 | Select-Object -First 1; Write-Output ("NET " + $mvmNet.IPAddress + " " + $mvmNet.PrefixLength)',
  },);
  if (answer.status !== 0) {
    throw new Error(`asking host ${alias} for its Default Switch network failed: ${answer.stderr.trim()}`,);
  }
  for (const line of answer.stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('NET ',)) {
      /**
       Address and prefix after the marker.
       */
      const parts = trimmed.slice('NET '.length,)
        .trim()
        .split(' ',);
      return {
        gateway: parts[0] ?? '',
        prefixLength: Number(parts[1] ?? '',),
      };
    }
  }
  throw new Error(`host ${alias} named no Default Switch IPv4 address: ${answer.stdout.trim()}`,);
}

/**
 Picks one static guest address in the host's Default Switch subnet, derived
 from the machine name so two machines get different addresses.

 @param args - gateway, prefix length and machine name

 @returns address with prefix length
 */
export function pickGuestAddress({
  gateway,
  name,
}: {
  readonly gateway: string;
  readonly name: string;
},): string {
  /**
   Octets of the gateway address.
   */
  const octets = gateway.split('.',);
  /**
   Sum of the name's characters.
   */
  let sum = 0;
  for (const character of name) {
    sum += character.codePointAt(0,) ?? 0;
  }
  return `${octets[0] ?? '172'}.${octets[1] ?? '25'}.${octets[2] ?? '208'}.${String(240 + (sum % 10),)}`;
}

/**
 Cloud-init seed ISO bytes carrying the machine's key, its static address in
 the Default Switch subnet and the early boot command that brings the address
 up before cloud-init reaches its network stage.

 @param args - guest hostname, public key line, guest address, gateway, prefix length

 @returns ISO bytes
 */
export function seedIsoBytes({
  gateway,
  guestAddress,
  hostname,
  prefixLength,
  publicKey,
}: {
  readonly gateway: string;
  readonly guestAddress: string;
  readonly hostname: string;
  readonly prefixLength: number;
  readonly publicKey: string;
},): Uint8Array {
  /**
   Text encoder for the seed files.
   */
  const encoder = new TextEncoder();
  /**
   Shell command bringing the static address up early on the first Ethernet device.
   */
  const bringUp = `for i in /sys/class/net/e*; do d=$(basename $i); ip link set $d up; ip addr add ${guestAddress}/${String(prefixLength,)} dev $d 2>/dev/null || true; ip route replace default via ${gateway} dev $d || true; done`;
  /**
   Cloud-init user data creating the guest account with this machine's key.
   */
  const userData = [
    '#cloud-config',
    `hostname: ${hostname}`,
    'users:',
    `  - name: ${HYPER_V_GUEST_USER}`,
    '    sudo: ALL=(ALL) NOPASSWD:ALL',
    '    shell: /bin/bash',
    '    ssh_authorized_keys:',
    `      - ${publicKey}`,
    'ssh_pwauth: false',
    'bootcmd:',
    `  - [ sh, -c, '${bringUp.replaceAll(
      "'",
      `'\\''`,
    )}' ]`,
    '',
  ]
    .join('\n',);
  /**
   Cloud-init meta data naming the instance.
   */
  const metaData = `instance-id: ${hostname}\nlocal-hostname: ${hostname}\n`;
  /**
   Cloud-init network configuration keeping the same static address.
   */
  const networkConfig = [
    'version: 2',
    'ethernets:',
    '  primary:',
    '    match:',
    '      name: "e*"',
    '    dhcp4: false',
    `    addresses: ["${guestAddress}/${String(prefixLength,)}"]`,
    '    routes:',
    '      - to: default',
    `        via: ${gateway}`,
    '',
  ]
    .join('\n',);
  return createIso({
    files: [
      {
        data: encoder.encode(userData,),
        name: 'user-data',
      },
      {
        data: encoder.encode(metaData,),
        name: 'meta-data',
      },
      {
        data: encoder.encode(networkConfig,),
        name: 'network-config',
      },
    ],
    volumeId: 'cidata',
  },);
}

/**
 Uploads bytes to one file on the Windows host through its standard input, so
 no argument carries the binary.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @param bytes - file content
 */
async function writeHostBinary({
  alias,
  bytes,
  path,
}: {
  readonly alias: string;
  readonly path: string;
  readonly bytes: Uint8Array;
},): Promise<void> {
  /**
   Base64 text of the file.
   */
  const base64 = Buffer.from(bytes,)
    .toString('base64',);
  /**
   Temporary base64 file beside the target.
   */
  const temp = `${path}.b64`;
  /**
   Chunk size keeping each standard input write small.
   */
  const chunkSize = 12_000;
  for (let offset = 0; offset < base64.length; offset += chunkSize) {
    /**
     Chunk sent this turn.
     */
    const chunk = base64.slice(
      offset,
      offset + chunkSize,
    );
    /**
     Whether this chunk starts the temporary file.
     */
    const first = offset === 0;
    /**
     PowerShell appending this chunk.
     */
    const script = [
      `$mvmPath = ${powerShellSingleQuoted(path,)}`,
      '$mvmDir = Split-Path -Parent $mvmPath',
      'New-Item -ItemType Directory -Force -Path $mvmDir | Out-Null',
      `$mvmChunk = [Console]::In.ReadToEnd()`,
      `$mvmTemp = ${powerShellSingleQuoted(temp,)}`,
      first
        ? '[System.IO.File]::WriteAllText($mvmTemp, $mvmChunk, [System.Text.Encoding]::ASCII)'
        : '[System.IO.File]::AppendAllText($mvmTemp, $mvmChunk, [System.Text.Encoding]::ASCII)',
    ]
      .join('\n',);
    // oxlint-disable-next-line no-await-in-loop -- chunks go in order
    const part = await runHostPowerShell({
      alias,
      input: chunk,
      script,
    },);
    if (part.status !== 0) {
      throw new Error(`uploading ${path} on host ${alias} failed with status ${String(part.status,)}: ${part.stderr.trim()}`,);
    }
  }
  /**
   PowerShell decoding the temporary file into the target.
   */
  const finish = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: [
      `$mvmTemp = ${powerShellSingleQuoted(temp,)}`,
      `$mvmPath = ${powerShellSingleQuoted(path,)}`,
      '$mvmB64 = [System.IO.File]::ReadAllText($mvmTemp, [System.Text.Encoding]::ASCII)',
      '[System.IO.File]::WriteAllBytes($mvmPath, [Convert]::FromBase64String($mvmB64))',
      'Remove-Item -LiteralPath $mvmTemp -Force -ErrorAction SilentlyContinue',
    ]
      .join('\n',),
  },);
  if (finish.status !== 0) {
    throw new Error(`decoding ${path} on host ${alias} failed with status ${String(finish.status,)}: ${finish.stderr.trim()}`,);
  }
}

//endregion Local key and seed

//region PowerShell scripts

/**
 PowerShell that makes one Linux machine from the read-only base and prints its
 Hyper-V identifier. It writes the maker's own process number and start time
 into the attempt folder as its first act, then makes the child disk, the
 generation 2 machine, attaches the seed, turns checkpoints and Secure Boot off,
 starts the machine and prints `MACHINE_ID <identifier>`.

 @param args - names and paths of the machine

 @returns PowerShell statements
 */
export function createMachineScript({
  baseDiskPath,
  diskPath,
  folder,
  machineName,
  memoryGiB,
  pipeName,
  seedPath,
  vcpus,
}: {
  readonly baseDiskPath: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly pipeName: string;
  readonly seedPath: string;
  readonly vcpus: number;
},): string {
  /**
   Quoted machine name Hyper-V shows, never used to find or end it.
   */
  const quotedName = powerShellSingleQuoted(machineName,);
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(memoryGiB,)}GB`;
  return [
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `New-VHD -Path ${powerShellSingleQuoted(diskPath,)} -Differencing -ParentPath ${powerShellSingleQuoted(baseDiskPath,)} | Out-Null`,
    `$mvmVm = New-VM -Name ${quotedName} -MemoryStartupBytes ${memory} -Generation 2 -Path ${powerShellSingleQuoted(folder,)} -VHDPath ${powerShellSingleQuoted(diskPath,)} -SwitchName 'Default Switch'`,
    'Set-VMProcessor -VMName $mvmVm.Name -Count ' + String(vcpus,),
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    `Add-VMDvdDrive -VMName $mvmVm.Name -Path ${powerShellSingleQuoted(seedPath,)}`,
    'Set-VMFirmware -VMName $mvmVm.Name -BootOrder (Get-VMHardDiskDrive -VMName $mvmVm.Name)',
    'Set-VM -VMName $mvmVm.Name -AutomaticCheckpointsEnabled $false',
    `Set-VMMemory -VMName $mvmVm.Name -DynamicMemoryEnabled $false -StartupBytes ${memory}`,
    `Set-VMComPort -VMName $mvmVm.Name -Number 1 -Path ${powerShellSingleQuoted(`\\\\.\\pipe\\${pipeName}`,)}`,
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
  ]
    .join('\n',);
}

/**
 PowerShell that opens the serial pipe server, starts the machine, reads the
 line cloud-init writes with the guest's IPv4 address, writes that address into
 the attempt folder and prints `GUEST_IP <address>`.

 @param args - machine identifier, pipe name and attempt folder

 @returns PowerShell statements
 */
export function startAndFindAddressScript({
  folder,
  machineId,
  pipeName,
}: {
  readonly folder: string;
  readonly machineId: string;
  readonly pipeName: string;
},): string {
  return [
    `$mvmPipe = New-Object System.IO.Pipes.NamedPipeServerStream(${powerShellSingleQuoted(pipeName,)}, [System.IO.Pipes.PipeDirection]::In)`,
    '$mvmWait = $mvmPipe.BeginWaitForConnection($null, $null)',
    `Start-VM -VM (Get-VM -Id ${powerShellSingleQuoted(machineId,)})`,
    'if (-not $mvmWait.AsyncWaitHandle.WaitOne(60000)) { Write-Output \'NO_SERIAL\'; exit 1 }',
    '$mvmPipe.EndWaitForConnection($mvmWait)',
    '$mvmReader = New-Object System.IO.StreamReader($mvmPipe)',
    '$mvmDeadline = (Get-Date).AddSeconds(150)',
    '$mvmIp = \'\'',
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmTask = $mvmReader.ReadLineAsync()',
    '  while (-not $mvmTask.Wait(1000)) { if ((Get-Date) -ge $mvmDeadline) { break } }',
    '  if (-not $mvmTask.IsCompleted) { break }',
    '  $mvmLine = $mvmTask.Result',
    '  if ($null -eq $mvmLine) { break }',
    '  if ($mvmLine -match \'^MVM_IP (\\S+)\') { $mvmIp = $Matches[1]; break }',
    '}',
    'if ($mvmIp -eq \'\') { Write-Output \'NO_IP\'; exit 1 }',
    `$mvmDir = ${powerShellSingleQuoted(folder,)}`,
    '[System.IO.File]::WriteAllText(("$mvmDir\\guest-ip.txt"), $mvmIp)',
    'Write-Output ("GUEST_IP " + $mvmIp)',
  ]
    .join('\n',);
}

/**
 Reads the guest address a start script printed.

 @param stdout - script output

 @returns guest IPv4 address

 @throws Error when the output names no address
 */
export function parseGuestAddress(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('GUEST_IP ',)) {
      return trimmed.slice('GUEST_IP '.length,)
        .trim();
    }
  }
  throw new Error(`starting the machine printed no guest address: ${stdout.trim()}`,);
}

/**
 Reads the Hyper-V identifier a create script printed.

 @param stdout - script output

 @returns identifier

 @throws Error when the output names no identifier
 */
export function parseCreatedMachineId(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('MACHINE_ID ',)) {
      /**
       Identifier after the marker.
       */
      const id = trimmed.slice('MACHINE_ID '.length,)
        .trim();
      if (id !== '')
        return id;
    }
  }
  throw new Error(`the create script printed no machine identifier: ${stdout.trim()}`,);
}

/**
 PowerShell a deadline task runs to end one machine by its identifier, remove
 the attempt folder and unregister itself.

 @param args - machine identifier and attempt folder

 @returns script text
 */
export function deadlineDestroyScript({
  folder,
  machineId,
}: {
  readonly folder: string;
  readonly machineId: string;
},): string {
  return [
    `param([string]$MachineId = ${powerShellSingleQuoted(machineId,)})`,
    `$mvmFolder = ${powerShellSingleQuoted(folder,)}`,
    '$ErrorActionPreference = \'SilentlyContinue\'',
    '$mvmTaskVm = Get-VM -Id $MachineId -ErrorAction SilentlyContinue',
    'if ($null -ne $mvmTaskVm) { Stop-VM -VM $mvmTaskVm -Force -ErrorAction SilentlyContinue; Remove-VM -VM $mvmTaskVm -Force -ErrorAction SilentlyContinue }',
    removeDeadlineTaskScript({ machineId, },),
    'if (Test-Path -LiteralPath $mvmFolder) { Remove-Item -LiteralPath $mvmFolder -Recurse -Force -ErrorAction SilentlyContinue }',
    '',
  ]
    .join('\n',);
}

//endregion PowerShell scripts

//region Create

/**
 Makes one Linux machine on a Hyper-V host.

 @param args - what the create command asked for

 @returns what the create made
 */
export async function createHyperVMachine({
  deleteAfter,
  host,
  image,
  memoryGiB = DEFAULT_FLOOR_MEMORY_GIB,
  name,
  network,
  vcpus = DEFAULT_FLOOR_VCPUS,
}: {
  readonly deleteAfter?: string;
  readonly host?: string;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: 'none' | 'user';
  readonly screen?: 'off' | 'on';
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  refuseNetworkNoneOnRentedMachine({
    backend: 'hyper-v',
    ...(network === undefined ? {} : { network, }),
  },);
  if ((image !== undefined) && (image !== '') && (image !== 'ubuntu') && (image !== 'default')) {
    throw new Error(`the hyper-v backend boots Ubuntu 24.04 only so far: leave out --image, which named "${image}"`,);
  }
  /**
   Deadline duration in seconds, when the create named one.
   */
  const deleteAfterSeconds = (deleteAfter === undefined)
    ? undefined
    : durationSeconds(deleteAfter,);
  /**
   Logger scoped to this create.
   */
  const rl = tagged({
    tag: createHyperVMachine.name,
    l,
  },);
  /**
   Host alias, resolved for logging and the maker.
   */
  const alias = await hyperVHostAlias({
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   Folder on the host for this machine, which its note carries.
   */
  const folder = hyperVMachineFolder({ name, },);
  /**
   Read-only base disk path on the host, from the one place.
   */
  const baseDiskPath = await hyperVBaseDiskPath({ alias, },);
  /**
   Disk path inside the folder.
   */
  const diskPath = `${folder}\\${HYPER_V_DISK_FILE}`;
  /**
   Seed ISO path inside the folder.
   */
  const seedPath = `${folder}\\${HYPER_V_SEED_FILE}`;
  /**
   Machine name Hyper-V shows.
   */
  const machineName = `mvm-${name}`;
  /**
   Serial pipe name on the host.
   */
  const pipeName = `${machineName}-serial`;
  /**
   Host's Default Switch gateway and prefix.
   */
  const hostNetwork = await defaultSwitchNetwork({ alias, },);
  /**
   Static guest address inside that subnet, kept in the attempt folder.
   */
  const guestAddress = pickGuestAddress({
    gateway: hostNetwork.gateway,
    name,
  },);
  /**
   What began the machine.
   */
  const made: HostMadeMachine = await beginHostMachine({
    backend: 'hyper-v',
    endMachine: endHyperVMachine,
    folder,
    ...(host === undefined ? {} : { host, }),
    memoryGiB,
    name,
    maker: async function maker({ alias: makerAlias, }: HostMachinePlace,): Promise<HostMadeMachine> {
      rl.info(`making Hyper-V machine ${name} on host ${makerAlias}`,);
      /**
       Public key line of this machine's own key.
       */
      const publicKey = await ensureMachineKeypair(name,);
      /**
       Seed ISO bytes carrying that key.
       */
      const seed = seedIsoBytes({
        gateway: hostNetwork.gateway,
        guestAddress,
        hostname: machineName,
        prefixLength: hostNetwork.prefixLength,
        publicKey,
      },);
      await writeHostBinary({
        alias: makerAlias,
        bytes: seed,
        path: seedPath,
      },);
      /**
       What the create script printed.
       */
      const answer = await runHostPowerShell({
        alias: makerAlias,
        deadlineMs: 180_000,
        script: createMachineScript({
          baseDiskPath,
          diskPath,
          folder,
          machineName,
          memoryGiB,
          pipeName,
          seedPath,
          vcpus,
        },),
      },);
      if (answer.status !== 0) {
        throw new Error(`making Hyper-V machine ${name} on host ${makerAlias} failed with status ${String(answer.status,)}: ${answer.stderr.trim()}`,);
      }
      /**
       Hyper-V identifier of the new machine.
       */
      const machineId = parseCreatedMachineId(answer.stdout,);
      return {
        created: {
          machineKind: 'virtual-machine',
          osFamily: 'linux',
          provider: 'hyper-v',
          sizeLine: `Hyper-V machine on host ${makerAlias}: ${String(vcpus,)} vCPUs, ${String(memoryGiB,)} GiB memory`,
        },
        machineId,
      };
    },
  },);
  if (deleteAfterSeconds !== undefined) {
    /**
     Deadline instant in UTC.
     */
    const deadlineIso = new Date(Date.now() + (deleteAfterSeconds * 1_000))
      .toISOString();
    /**
     Path of the destroy script on the host.
     */
    const destroyScriptPath = `${folder}\\${HYPER_V_DESTROY_SCRIPT_FILE}`;
    await writeHostText({
      alias,
      os: 'windows',
      path: destroyScriptPath,
      text: deadlineDestroyScript({
        folder,
        machineId: made.machineId,
      },),
    },);
    /**
     What task registration answered.
     */
    const registered = await runHostPowerShell({
      alias,
      script: registerDeadlineTaskScript({
        deadlineIso,
        destroyScriptPath,
        machineId: made.machineId,
        workingFolder: folder,
      },),
    },);
    if ((registered.status !== 0) || (!registered.stdout.includes('REGISTERED',))) {
      throw new Error(`registering the deadline task ${deadlineTaskName(made.machineId,)} on host ${alias} failed: ${registered.stderr.trim()}${registered.stdout.trim()}`,);
    }
    /**
     Settings as the scheduled task read back.
     */
    const settingsAnswer = await runHostPowerShell({
      alias,
      script: readDeadlineTaskSettingsScript({ machineId: made.machineId, },),
    },);
    if (settingsAnswer.status !== 0) {
      throw new Error(`reading the deadline task settings on host ${alias} failed: ${settingsAnswer.stderr.trim()}`,);
    }
    /**
     Parsed settings, requiring the task to run on battery and catch up.
     */
    const settings = parseDeadlineTaskSettings(settingsAnswer.stdout,);
    if ((!settings.allowStartIfOnBatteries) || (!settings.dontStopIfGoingOnBatteries) || (!settings.startWhenAvailable)) {
      throw new Error(`the deadline task ${deadlineTaskName(made.machineId,)} on host ${alias} did not keep its battery and catch-up settings: ${settingsAnswer.stdout.trim()}`,);
    }
    rl.info(`deadline task ${deadlineTaskName(made.machineId,)} on host ${alias} fires at ${deadlineIso}`,);
  }
  await writeHostText({
    alias,
    os: 'windows',
    path: `${folder}\\guest-ip.txt`,
    text: guestAddress,
  },);
  /**
   What starting the machine answered.
   */
  const started = await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
    script: `Start-VM -VM (Get-VM -Id ${powerShellSingleQuoted(made.machineId,)}); Write-Output STARTED`,
  },);
  if (started.status !== 0) {
    throw new Error(`starting Hyper-V machine ${name} on host ${alias} failed with status ${String(started.status,)}: ${started.stdout.trim()} ${started.stderr.trim()}`,);
  }
  /**
   Whether the machine answered SSH before the readiness bound.
   */
  await waitForHyperVSshReady({
    alias,
    folder,
    machineId: made.machineId,
    name,
  },);
  rl.info(`Hyper-V machine ${name} on host ${alias} answers SSH`,);
  return made.created;
}

//endregion Create

/**
 Notes on a host for tests and callers outside this module.
 */
export async function hyperVNotesOnHost(alias: string,): Promise<Awaited<ReturnType<typeof readHyperVNotes>>> {
  return await readHyperVNotes(alias,);
}
