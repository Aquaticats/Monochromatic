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
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { createIso, } from '../../iso9660.ts';
import { DATA_DIR, validateName, } from '../../config.ts';
import { spawn, } from '../../spawn.ts';
import type { CreatedMachine, } from '../types.ts';
import {
  hostNotesPath,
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
import { uploadBaseFile, } from './base-image-host.ts';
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
 Picks one static address from the whole subnet for a name, skipping the
 network, broadcast, gateway and every address somebody holds. The starting
 point is a hash of the name, so two names whose characters sum the same still
 start apart, and the walk goes on to the next free address.

 @param args - gateway, optional prefix length, machine name and occupied addresses

 @returns free IPv4 address

 @example
 ```ts
 pickGuestAddress({ gateway: '172.25.208.1', name: 'ad' });
 ```
 */
export function pickGuestAddress({
  gateway,
  name,
  prefixLength = 24,
  used = [],
}: {
  readonly gateway: string;
  readonly name: string;
  readonly prefixLength?: number;
  readonly used?: readonly string[];
},): string {
  /**
   Octets of the gateway address.
   */
  const octets = gateway.split('.',)
    .map(function octet(part,) {
      return Number(part,);
    },);
  if ((octets.length !== 4) || octets.some(function bad(value,) {
    return (!Number.isInteger(value,)) || (value < 0) || (value > 255);
  },))
    throw new Error(`gateway ${gateway} is not an IPv4 address`,);
  /**
   Gateway as an unsigned 32-bit number.
   */
  const gatewayNumber = (((octets[0] ?? 0) << 24) | ((octets[1] ?? 0) << 16) | ((octets[2] ?? 0) << 8) | (octets[3] ?? 0)) >>> 0;
  if ((prefixLength < 1) || (prefixLength > 30))
    throw new Error(`prefix length ${String(prefixLength,)} leaves no host addresses in the subnet`,);
  /**
   Subnet mask.
   */
  const mask = (0xFFFF_FFFF << (32 - prefixLength)) >>> 0;
  /**
   Network address.
   */
  const network = (gatewayNumber & mask) >>> 0;
  /**
   Broadcast address.
   */
  const broadcast = (network | ((~mask) >>> 0)) >>> 0;
  /**
   First and last usable host addresses.
   */
  const first = (network + 1) >>> 0;
  const last = (broadcast - 1) >>> 0;
  /**
   Number of usable host addresses.
   */
  const count = last - first + 1;
  /**
   FNV-1a hash of the name.
   */
  let hash = 2_166_136_261;
  for (const character of name) {
    hash ^= character.codePointAt(0,) ?? 0;
    hash = Math.imul(
      hash,
      16_777_619,
    ) >>> 0;
  }
  /**
   Occupied addresses, as numbers.
   */
  const occupied = new Set(used,);
  /**
   Start position inside the subnet.
   */
  const start = hash % count;
  for (let offset = 0; offset < count; offset += 1) {
    /**
     Candidate host address.
     */
    const candidate = (first + ((start + offset) % count)) >>> 0;
    if (candidate === gatewayNumber)
      continue;
    /**
     Candidate text.
     */
    const address = [
      (candidate >>> 24) & 0xFF,
      (candidate >>> 16) & 0xFF,
      (candidate >>> 8) & 0xFF,
      candidate & 0xFF,
    ]
      .join('.',);
    if (!occupied.has(address,))
      return address;
  }
  throw new Error(`no free address is left in the subnet of gateway ${gateway}`,);
}

/**
 Cloud-init NoCloud seed ISO bytes carrying the machine's key and DHCP network settings,
 so the switch's own server gives each machine its own address by its hardware
 address.

 @param args - guest hostname and public key line

 @returns ISO bytes
 */
export function seedIsoBytes({
  hostname,
  publicKey,
}: {
  readonly hostname: string;
  readonly publicKey: string;
},): Uint8Array {
  /**
   Text encoder for the seed files.
   */
  const encoder = new TextEncoder();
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
    '',
  ]
    .join('\n',);
  /**
   Cloud-init meta data naming the instance.
   */
  const metaData = `instance-id: ${hostname}\nlocal-hostname: ${hostname}\n`;
  /**
   Cloud-init network configuration asking the Default Switch for DHCP on the
   first Ethernet device.
   */
  const networkConfig = [
    'version: 2',
    'ethernets:',
    '  primary:',
    '    match:',
    '      name: "e*"',
    '    dhcp4: true',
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
   Folder on the host receiving the file.
   */
  const folder = path.slice(
    0,
    Math.max(
      path.lastIndexOf('\\',),
      path.lastIndexOf('/',),
    ),
  );
  /**
   Local scratch folder holding the bytes for one scp copy.
   */
  await mkdir(
    hyperVDataDir(),
    {
      mode: 0o700,
      recursive: true,
    },
  );
  const localFolder = await mkdtemp(join(
    hyperVDataDir(),
    'upload-',
  ),);
  try {
    const localPath = join(
      localFolder,
      'file.bin',
    );
    await writeFile(
      localPath,
      bytes,
    );
    /**
     What making the remote folder answered.
     */
    const made = await runHostPowerShell({
      alias,
      deadlineMs: 60_000,
      script: `New-Item -ItemType Directory -Force -Path ${powerShellSingleQuoted(folder,)} | Out-Null`,
    },);
    if (made.status !== 0) {
      throw new Error(`making ${folder} on host ${alias} failed with status ${String(made.status,)}: ${made.stderr.trim()}`,);
    }
    await uploadBaseFile({
      alias,
      localPath,
      remotePath: path.replaceAll('\\', '/',),
    },);
  }
  finally {
    await rm(
      localFolder,
      {
        force: true,
        recursive: true,
      },
    );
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
  seedPath,
  vcpus,
}: {
  readonly baseDiskPath: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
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
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
  ]
    .join('\n',);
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
 PowerShell that starts one machine and prints `STARTED <hardware address>`
 once the network adapter has its own address.

 @param args - machine identifier

 @returns PowerShell statements
 */
export function startMachineScript({ machineId, }: { readonly machineId: string; },): string {
  return [
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)}`,
    'Start-VM -VM $mvmVm',
    '$mvmMac = \'\'',
    'for ($mvmTry = 0; $mvmTry -lt 50; $mvmTry += 1) {',
    '  $mvmMac = [string](Get-VMNetworkAdapter -VM $mvmVm).MacAddress',
    '  if (($mvmMac -ne \'\') -and ($mvmMac -ne \'000000000000\')) { break }',
    '  Start-Sleep -Milliseconds 200',
    '}',
    'Write-Output ("STARTED " + $mvmMac)',
  ]
    .join('\n',);
}

/**
 Reads the hardware address the start script printed.

 @param stdout - script output

 @returns hardware address

 @throws Error when the output names no hardware address
 */
export function parseStartedMachineMac(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('STARTED ',)) {
      /**
       Hardware address after the marker.
       */
      const mac = trimmed.slice('STARTED '.length,)
        .trim();
      if ((mac !== '') && (mac !== '000000000000'))
        return mac;
    }
  }
  throw new Error(`starting the machine printed no hardware address: ${stdout.trim()}`,);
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
  notesPath,
}: {
  readonly folder: string;
  readonly machineId: string;
  readonly notesPath: string;
},): string {
  return [
    `param([string]$MachineId = ${powerShellSingleQuoted(machineId,)})`,
    `$mvmFolder = ${powerShellSingleQuoted(folder,)}`,
    `$mvmNotesPath = ${powerShellSingleQuoted(notesPath,)}`,
    'Set-Location -LiteralPath (Split-Path -Parent $mvmFolder)',
    '$ErrorActionPreference = \'SilentlyContinue\'',
    'for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '  $mvmTaskVm = Get-VM -Id $MachineId -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmTaskVm) { break }',
    '  Stop-VM -VM $mvmTaskVm -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmTaskVm -Force -ErrorAction SilentlyContinue',
    '  Start-Sleep -Milliseconds 500',
    '}',
    removeDeadlineTaskScript({ machineId, },),
    'for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '  if (-not (Test-Path -LiteralPath $mvmFolder)) { break }',
    '  Remove-Item -LiteralPath $mvmFolder -Recurse -Force -ErrorAction SilentlyContinue',
    '  if (Test-Path -LiteralPath $mvmFolder) { Start-Sleep -Milliseconds 500 }',
    '}',
    'if (Test-Path -LiteralPath $mvmNotesPath) {',
    '  try {',
    '    $mvmRaw = [System.IO.File]::ReadAllText($mvmNotesPath)',
    '    $mvmNotes = @()',
    '    if ($mvmRaw.Trim() -ne \'\') {',
    '      $mvmParsed = $mvmRaw | ConvertFrom-Json',
    '      if ($mvmParsed -is [System.Array]) { foreach ($mvmOne in $mvmParsed) { $mvmNotes += $mvmOne } } else { $mvmNotes += $mvmParsed }',
    '    }',
    '    $mvmKeep = @()',
    '    foreach ($mvmOne in $mvmNotes) { if (($mvmOne.folder -ne $mvmFolder) -and ($mvmOne.machineId -ne $MachineId)) { $mvmKeep += $mvmOne } }',
    '    $mvmParts = @()',
    '    foreach ($mvmOne in $mvmKeep) { $mvmParts += ($mvmOne | ConvertTo-Json -Compress -Depth 8) }',
    '    $mvmText = \'[\' + ($mvmParts -join \',\') + \']\'',
    '    [System.IO.File]::WriteAllText($mvmNotesPath, ($mvmText + "`n"), (New-Object System.Text.UTF8Encoding($false)))',
    '  } catch { }',
    '}',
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
   Moment the create began, so a deadline message can say how long the start
   had taken.
   */
  const createStartedAt = Date.now();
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
   Read-only base disk path on the host, from the base image maker.
   */
  const baseDiskPath = await hyperVBaseDiskPath({
    alias,
    onLine: function say(line,) {
      rl.info(line,);
    },
  },);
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
        hostname: machineName,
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
  /**
   Deadline instant in milliseconds since the epoch, when the create named one.
   */
  let deadlineMs: number | undefined;
  if (deleteAfterSeconds !== undefined) {
    deadlineMs = createStartedAt + (deleteAfterSeconds * 1_000);
    /**
     Deadline instant in UTC.
     */
    const deadlineIso = new Date(deadlineMs,)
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
        notesPath: hostNotesPath('windows',),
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
        workingFolder: folder.slice(0, folder.lastIndexOf('\\',)),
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
  /**
   What starting the machine answered, including its hardware address.
   */
  const started = await runHostPowerShell({
    alias,
    deadlineMs: 60_000,
    script: startMachineScript({ machineId: made.machineId, },),
  },);
  if (started.status !== 0) {
    throw new Error(`starting Hyper-V machine ${name} on host ${alias} failed with status ${String(started.status,)}: ${started.stdout.trim()} ${started.stderr.trim()}`,);
  }
  /**
   Hardware address of the machine's network adapter.
   */
  const machineMac = parseStartedMachineMac(started.stdout,);
  /**
   Whether the machine answered SSH before the readiness bound.
   */
  await waitForHyperVSshReady({
    alias,
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    folder,
    machineId: made.machineId,
    machineMac,
    name,
    startedAt: createStartedAt,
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
