/**
 Baking the repository's dev tools into the Linux Hyper-V base disk from the
 same recipe and package lists every other Linux image uses, in a temporary
 Hyper-V machine beside a run, and keeping the new base once it is whole.
 */

import { readFile, } from 'node:fs/promises';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { MS_PER_MINUTE, MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import {
  COMPILED_PROGRAM_DELIVERY_FILES,
  compiledProgramRecipeEntriesOf,
  devToolsCompiledProgramInputsOf,
  ensureDevToolsCompiledPrograms,
  type DevToolsCompiledFile,
} from '../../dev-tools-compiled-programs.ts';
import {
  devToolsLockRoot,
} from '../../dev-tools-image.ts';
import {
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
} from '../../dev-tools-recipe-paths.ts';
import { devToolsPinsOf, } from '../../dev-tools-recipe-pins.ts';
import {
  devToolsRecipeOf,
  machineTracesRemovalScript,
  type DevToolsRecipe,
} from '../../dev-tools-recipe.ts';
import { withVirtualizationTools, } from '../../dev-tools-virtualization.ts';
import { createIso, } from '../../iso9660.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import { hostsForBackend, } from '../hosts/config.ts';
import {
  hostRootFolder,
  writeHostText,
} from '../hosts/host-files.ts';
import { startImageBakeInItsOwnUnit, } from '../../start-an-image-bake-in-its-own-unit.ts';
import {
  baseFileNameAt,
  baseFolderOf,
  hostPath,
  makingPathOf,
  recordPathOf,
} from './base-image-facts.ts';
import {
  childParentPaths,
  hashBaseOnHost,
  isWholeBase,
  listBaseCandidates,
  markReadOnlyOnHost,
  removeBase,
  runPowerShell,
} from './base-image-host.ts';
import {
  registerDeadlineTaskScript,
} from './scheduled-task.ts';
import {
  makerIdentityFirstActScript,
  powerShellSingleQuoted,
} from './maker-identity.ts';
import {
  deadlineDestroyScript,
  parseCreatedMachineId,
  startMachineScript,
} from './create-scripts.ts';
import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';
import { writeHostBinary, } from './create-local-files.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming the host whose base the background bake makes.
 */
export const HYPER_V_BASE_BAKE_HOST_ENV = 'MVM_HYPER_V_BASE_BAKE_HOST';

/**
 Environment variable set to `0` to start no Hyper-V base bake, for tests.
 */
export const HYPER_V_BASE_BAKE_START_ENV = 'MVM_HYPER_V_BASE_BAKE_START';

/**
 Unit one Hyper-V base bake runs in, without `.service`.
 */
export const HYPER_V_BASE_BAKE_UNIT: string = `${VM_PREFIX}hyper-v-dev-tools-base-bake`;

/**
 How long a temporary base bake machine lives before its deadline task ends it.
 */
const BASE_BAKE_TIMEOUT_MINUTES = 45;

/**
 Milliseconds between two looks at a bake machine's state.
 */
const STATE_POLL_MILLISECONDS = 5_000;

/**
 Memory a base bake machine gets, in gibibytes.
 */
const BASE_BAKE_MEMORY_GIB = 4;

/**
 Processors a base bake machine gets.
 */
const BASE_BAKE_VCPUS = 4;

/**
 Environment keys the background bake unit receives.
 */
const PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_CONFIG_HOME',
  'XDG_RUNTIME_DIR',
  'MVM_HOSTS_FILE',
  'MVM_HOST_ROOT_FOLDER',
  'MVM_HOST_SSH_COMMAND',
  'MVM_HOST_SCP_COMMAND',
  'MVM_HOST_COMMAND_TIMEOUT_MS',
  'MVM_HOST_HOLD_WAIT_MS',
  'MVM_HYPER_V_DATA_DIR',
  'MVM_HYPER_V_BASE_DISK',
  'MVM_HYPER_V_GUEST_SSH_COMMAND',
  'MVM_HYPERV_BASE_IMAGE_URL',
  'MVM_QEMU_IMG_COMMAND',
  'MVM_DEV_TOOLS_LOCK_ROOT',
  'MVM_DEV_TOOLS_COMPILED_PROGRAMS_DIR',
  'MVM_DEV_TOOLS_COMPILED_BUILDER',
];

//endregion Constants

//region Recipe and digest

/**
 Recipe the Linux Hyper-V base bakes, or nothing when no lock file stands.

 @returns recipe digest and compiled script, or undefined without a lock

 @example
 ```ts
 const recipe = await hyperVBaseRecipeOf();
 ```
 */
export async function hyperVBaseRecipeOf(): Promise<
  | {
    readonly digest: string;
    readonly recipe: DevToolsRecipe;
    readonly compiledFiles: readonly DevToolsCompiledFile[];
  }
    | undefined
> {
  /**
   Folder holding the lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT)
    return undefined;
  /**
   Recipe the lock names, before the virtualization tools are added.
   */
  const baseRecipe = await devToolsRecipeOf({
    root,
    system: 'ubuntu',
  },);
  /**
   Pins of the recipe.
   */
  const pins = await devToolsPinsOf({ root, },);
  /**
   Finished archives of Git and OpenSSH, built when absent.
   */
  const compiled = await ensureDevToolsCompiledPrograms({
    programs: devToolsCompiledProgramInputsOf({
      pins,
      system: 'ubuntu',
    },),
  },);
  /**
   Recipe installing the finished archives.
   */
  const compiledRecipe = await devToolsRecipeOf({
    compiledPrograms: compiledProgramRecipeEntriesOf(compiled,),
    root,
    system: 'ubuntu',
  },);
  /**
   Recipe with the virtualization tools in front, as every Linux image has.
   */
  const virtualized = withVirtualizationTools({
    recipe: compiledRecipe,
    system: 'ubuntu',
  },);
  /**
   Files the seed ISO carries to the guest.
   */
  const compiledFiles: DevToolsCompiledFile[] = [];
  for (const file of COMPILED_PROGRAM_DELIVERY_FILES) {
    /**
     Cached archive of one program.
     */
    const program = compiled.get(file.program,);
    if (program === undefined)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one archive at a time read into the seed ISO
    const archiveBytes = await readFile(program.archivePath,);
    compiledFiles.push(
      {
        bytes: archiveBytes,
        guestName: file.archiveName,
        isoName: file.isoArchiveName,
      },
      {
        bytes: new TextEncoder()
          .encode(`${program.sha256}\n`,),
        guestName: file.checksumName,
        isoName: file.isoChecksumName,
      },
    );
  }
  return {
    compiledFiles,
    digest: virtualized.digest,
    recipe: {
      digest: baseRecipe.digest,
      script: virtualized.script,
    },
  };
}

/**
 Recipe digest the Linux Hyper-V base should carry, or undefined without a lock.

 @returns digest of the dev-tools recipe, or undefined

 @example
 ```ts
 const digest = await hyperVBaseDigestOf();
 ```
 */
export async function hyperVBaseDigestOf(): Promise<string | undefined> {
  /**
   Folder holding the lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT)
    return undefined;
  return withVirtualizationTools({
    recipe: await devToolsRecipeOf({
      root,
      system: 'ubuntu',
    },),
    system: 'ubuntu',
  },)
    .digest;
}

//endregion Recipe and digest

//region Seed

/**
 Indents one script under a YAML block scalar.

 @param script - shell script text

 @returns indented text

 @example
 ```ts
 yamlIndent('echo hi');
 ```
 */
function yamlIndent(script: string,): string {
  return script
    .trimEnd()
    .split('\n',)
    .map(function indent(line,) {
      return (line === '') ? '' : `      ${line}`;
    },)
    .join('\n',);
}

/**
 Cloud-init user-data for the temporary base bake machine: writes the recipe
 and trace-removal scripts, runs the recipe from the seed's finished archives,
 clears the machine's traces and powers the guest off.

 @param recipe - recipe script to install

 @param compiledFiles - finished archives the seed carries

 @param hostname - guest hostname

 @returns cloud-config user-data text

 @example
 ```ts
 baseBakeUserData({ compiledFiles: [], hostname: 'mvm-hv-bake', recipe: { digest: 'a'.repeat(32), script: '#!/bin/sh\nexit 0' } });
 ```
 */
export function baseBakeUserData({
  compiledFiles,
  hostname,
  recipe,
}: {
  readonly compiledFiles: readonly DevToolsCompiledFile[];
  readonly hostname: string;
  readonly recipe: DevToolsRecipe;
},): string {
  /**
   Commands that copy the seed's finished archives into the guest.
   */
  const copySteps = (compiledFiles.length === 0)
    ? ''
    : 'mkdir --parents /mnt/mvm-seed /root/mvm-dev-tools-compiled && mount --read-only "$(blkid --label cidata --output device | head --lines=1)" /mnt/mvm-seed && '
      + compiledFiles
        .map(function copyOne(file,) {
          return `cp /mnt/mvm-seed/${file.isoName} /root/mvm-dev-tools-compiled/${file.guestName}`;
        },)
        .join(' && ',)
      + ' && umount /mnt/mvm-seed && ';
  return `#cloud-config
hostname: ${hostname}
users:
  - name: ubuntu
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
write_files:
  - path: ${DEV_TOOLS_GUEST_SCRIPT_PATH}
    owner: root:root
    permissions: '0755'
    content: |
${yamlIndent(recipe.script,)}
  - path: ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH}
    owner: root:root
    permissions: '0755'
    content: |
${yamlIndent(machineTracesRemovalScript(),)}
runcmd:
  - /bin/sh -c '${copySteps}/bin/sh ${DEV_TOOLS_GUEST_SCRIPT_PATH} > /root/mvm-dev-tools-bake.log 2>&1 && /bin/sh ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} && (fstrim --all 2>/dev/null || true) && sync && (poweroff || systemctl poweroff)'
`;
}

/**
 Builds the seed ISO bytes for one base bake.

 @param recipe - recipe script to install

 @param compiledFiles - finished archives the seed carries

 @param hostname - guest hostname

 @returns seed ISO bytes

 @example
 ```ts
 baseBakeSeedBytes({ compiledFiles: [], hostname: 'mvm-hv-bake', recipe });
 ```
 */
export function baseBakeSeedBytes({
  compiledFiles,
  hostname,
  recipe,
}: {
  readonly compiledFiles: readonly DevToolsCompiledFile[];
  readonly hostname: string;
  readonly recipe: DevToolsRecipe;
},): Uint8Array {
  /**
   Text encoder for the seed files.
   */
  const encoder = new TextEncoder();
  return createIso({
    files: [
      {
        data: encoder.encode(baseBakeUserData({
          compiledFiles,
          hostname,
          recipe,
        },),),
        name: 'user-data',
      },
      {
        data: encoder.encode(`instance-id: ${hostname}\nlocal-hostname: ${hostname}\n`,),
        name: 'meta-data',
      },
      ...compiledFiles.map(function compiledFile(file,) {
        return {
          data: file.bytes,
          name: file.isoName,
        };
      },),
    ],
    volumeId: 'cidata',
  },);
}

//endregion Seed

//region Host scripts

/**
 PowerShell that makes the temporary bake machine directly on the new base disk
 copied from an existing base.

 @param sourceBase - existing base disk to copy

 @param basePath - final new base disk path

 @param folder - temporary bake folder

 @param machineName - name Hyper-V shows

 @param seedPath - cloud-init seed ISO path

 @returns PowerShell statements

 @example
 ```ts
 bakeMachineCreateScript({ basePath: 'C:\\b\\new.vhdx', folder: 'C:\\b\\bake', machineName: 'mvm-hv-bake', seedPath: 'C:\\b\\seed.iso', sourceBase: 'C:\\b\\old.vhdx' });
 ```
 */
export function bakeMachineCreateScript({
  basePath,
  folder,
  machineName,
  seedPath,
  sourceBase,
}: {
  readonly basePath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly seedPath: string;
  readonly sourceBase: string;
},): string {
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(BASE_BAKE_MEMORY_GIB,)}GB`;
  /**
   Disk size word the bake base gets.
   */
  const diskSize = `${String(DEFAULT_LINUX_DISK_GIB,)}GB`;
  return [
    '# mvm-hyper-v-bake-create',
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `Copy-Item -LiteralPath ${powerShellSingleQuoted(sourceBase,)} -Destination ${powerShellSingleQuoted(basePath,)} -Force`,
    `$mvmDisk = Get-Item -LiteralPath ${powerShellSingleQuoted(basePath,)}`,
    '$mvmDisk.IsReadOnly = $false',
    `Resize-VHD -Path ${powerShellSingleQuoted(basePath,)} -SizeBytes ${diskSize}`,
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -MemoryStartupBytes ${memory} -Generation 2 -Path ${powerShellSingleQuoted(folder,)} -VHDPath ${powerShellSingleQuoted(basePath,)} -SwitchName 'Default Switch'`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${String(BASE_BAKE_VCPUS,)}`,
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
 PowerShell that prints one bake machine's state, `OFF` once the guest powered
 off and `GONE` when no such machine stands.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements

 @example
 ```ts
 bakeMachineStateScript({ machineId: 'id' });
 ```
 */
export function bakeMachineStateScript({ machineId, }: { readonly machineId: string; },): string {
  return [
    '# mvm-hyper-v-bake-state',
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)} -ErrorAction SilentlyContinue`,
    'if ($null -eq $mvmVm) { Write-Output \'GONE\' } elseif ($mvmVm.State -eq \'Off\') { Write-Output \'OFF\' } else { Write-Output ("STATE " + $mvmVm.State) }',
  ]
    .join('\n',);
}

/**
 PowerShell that prints the length of one base disk on the host.

 @param file - base disk path

 @returns PowerShell statements

 @example
 ```ts
 baseLengthScript({ file: 'C:\\b\\a.vhdx' });
 ```
 */
export function baseLengthScript({ file, }: { readonly file: string; },): string {
  return [
    '# mvm-base-length',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    'Write-Output ((Get-Item -LiteralPath $mvmBaseFile).Length)',
  ]
    .join('\n',);
}

//endregion Host scripts

//region Bake

/**
 Waits until a bake machine powered off.

 @param alias - SSH alias of the host

 @param machineId - machine identifier

 @returns whether it powered off; false when it vanished

 @throws Error when the wait passes its deadline
 */
async function waitBakeMachineOff({
  alias,
  machineId,
}: {
  readonly alias: string;
  readonly machineId: string;
},): Promise<boolean> {
  /**
   Moment the wait began.
   */
  const began = Date.now();
  /**
   Last state read, for the failure sentence.
   */
  let last = 'not asked yet';
  while ((Date.now() - began) < (BASE_BAKE_TIMEOUT_MINUTES * MS_PER_MINUTE)) {
    /**
     What the state script answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- serial poll of the bake machine state
    const answer = await runPowerShell({
      alias,
      script: bakeMachineStateScript({ machineId, },),
    },);
    last = answer.stdout
      .trim();
    if (last === 'OFF')
      return true;
    if (last === 'GONE')
      return false;
    // oxlint-disable-next-line no-await-in-loop -- bounded wait between state polls
    await wait(STATE_POLL_MILLISECONDS,);
  }
  throw new Error(`the Hyper-V base bake machine on host ${alias} did not power off within ${String(BASE_BAKE_TIMEOUT_MINUTES,)} minutes; its last state was ${last}`,);
}

/**
 Bakes one dev-tools base disk on a Hyper-V host from an existing whole base.

 @param alias - SSH alias of the host, or omitted for the one hyper-v host

 @param onLine - one-line progress sink

 @param now - moment the new base is named for, defaulting to the clock

 @returns final base path on the host

 @throws Error when no base to copy stands, the bake fails, or the host answers badly
 */
export async function bakeHyperVDevToolsBase({
  alias: givenAlias,
  now = Date.now(),
  onLine,
}: {
  readonly alias?: string;
  readonly now?: number;
  readonly onLine?: (line: string,) => void;
} = {},): Promise<string> {
  /**
   Progress sink.
   */
  const say = onLine ?? function ignore() {};
  /**
   Host alias to use.
   */
  const alias = givenAlias ?? await (async function aliasOf(): Promise<string> {
    /**
     Hosts offering hyper-v.
     */
    const entries = await hostsForBackend({ backend: 'hyper-v', },);
    /**
     First host.
     */
    const [entry,] = entries;
    if (entry === undefined)
      throw new Error('no host offers the hyper-v backend',);
    return entry.alias;
  })();
  /**
   Root folder mvm keeps its files in.
   */
  const root = hostRootFolder('windows',);
  /**
   Base folder on the host.
   */
  const folder = baseFolderOf(root,);
  /**
   Current recipe with compiled archives, or nothing without a lock.
   */
  const chosen = await hyperVBaseRecipeOf();
  if (chosen === undefined)
    throw new Error('no chromapm.lock.json was found, so no Hyper-V dev-tools base can be baked',);
  /**
   Whole bases standing before this bake.
   */
  const bases = await listBaseCandidates({
    alias,
    filePrefix: 'ubuntu-24.04-amd64',
    folder,
  },);
  /**
   Whole bases standing.
   */
  const whole = bases.filter(function wholeOnly(candidate,) {
    return isWholeBase(candidate,);
  },);
  /**
   Newest whole base to copy, when one stands.
   */
  const source = whole.toSorted(function newestFirst(
    left,
    right,
  ) {
    return Date.parse(right.record
      ?.madeAt
      ?? '',) - Date.parse(left.record
      ?.madeAt
      ?? '',);
  },)
    .at(0,);
  if (source === undefined)
    throw new Error(`no whole Hyper-V base stands on host ${alias} to bake dev tools into`,);
  /**
   File name of the new base with its recipe digest.
   */
  const fileName = baseFileNameAt(new Date(now,), chosen.digest,);
  /**
   Final path of the new base on the host.
   */
  const basePath = hostPath({
    parts: [fileName,],
    root: folder,
  },);
  /**
   Record path of the new base.
   */
  const recordPath = recordPathOf(basePath,);
  /**
   Folder of the temporary bake machine.
   */
  const stamp = String(now,);
  /**
   Bake folder path.
   */
  const bakeFolder = hostPath({
    parts: [`hyper-v-bake-${stamp}`,],
    root,
  },);
  /**
   Machine name Hyper-V shows for the bake.
   */
  const machineName = `mvm-hv-bake-${stamp}`;
  /**
   Seed ISO path in the bake folder.
   */
  const seedPath = hostPath({
    parts: ['seed.iso',],
    root: bakeFolder,
  },);
  /**
   Destroy script path in the bake folder.
   */
  const destroyPath = hostPath({
    parts: ['destroy.ps1',],
    root: bakeFolder,
  },);
  say(`baking the Hyper-V dev-tools base ${fileName} on host ${alias}`,);
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPathOf(folder,),
    text: JSON.stringify({
      fileName,
      startedAt: new Date(now,)
        .toISOString(),
    },),
  },);
  /**
   Seed ISO bytes for the recipe.
   */
  const seedBytes = baseBakeSeedBytes({
    compiledFiles: chosen.compiledFiles,
    hostname: machineName,
    recipe: chosen.recipe,
  },);
  /**
   Whether the temporary machine's bake finished and the base is kept.
   */
  let kept = false;
  try {
    await writeHostBinary({
      alias,
      bytes: seedBytes,
      path: seedPath,
    },);
    /**
     What the bake create script printed.
     */
    const created = await runPowerShell({
      alias,
      // Long bound covers the host-side copy and resize of the base disk.
      deadlineMs: 10 * MS_PER_MINUTE,
      script: bakeMachineCreateScript({
        basePath,
        folder: bakeFolder,
        machineName,
        seedPath,
        sourceBase: source.path,
      },),
    },);
    if (created.status !== 0) {
      throw new Error(`making the Hyper-V base bake machine on host ${alias} failed with status ${String(created.status,)}: ${created.stdout.trim()} ${created.stderr.trim()}`,);
    }
    /**
     Identifier of the temporary bake machine.
     */
    const machineId = parseCreatedMachineId(created.stdout,);
    /**
     Destroy script that ends the temporary machine and its folder at its deadline.
     */
    const destroyScript = deadlineDestroyScript({
      folder: bakeFolder,
      machineId,
    },);
    await writeHostText({
      alias,
      os: 'windows',
      path: destroyPath,
      text: destroyScript,
    },);
    /**
     Deadline instant of the temporary machine.
     */
    const deadlineIso = new Date(now + (BASE_BAKE_TIMEOUT_MINUTES * MS_PER_MINUTE),)
      .toISOString();
    /**
     What registering the deadline task answered.
     */
    const registered = await runPowerShell({
      alias,
      script: registerDeadlineTaskScript({
        deadlineIso,
        destroyScriptPath: destroyPath,
        machineId,
        workingFolder: root,
      },),
    },);
    if ((registered.status !== 0) || (!registered.stdout
      .includes('REGISTERED',))) {
      throw new Error(`registering the base bake deadline task on host ${alias} failed: ${registered.stderr.trim()}${registered.stdout.trim()}`,);
    }
    /**
     What starting the temporary machine answered.
     */
    const started = await runPowerShell({
      alias,
      deadlineMs: 60 * MS_PER_SECOND,
      script: startMachineScript({ machineId, },),
    },);
    if (started.status !== 0) {
      throw new Error(`starting the Hyper-V base bake machine on host ${alias} failed with status ${String(started.status,)}: ${started.stdout.trim()} ${started.stderr.trim()}`,);
    }
    /**
     Whether the guest powered off after its bake script ran.
     */
    const poweredOff = await waitBakeMachineOff({
      alias,
      machineId,
    },);
    if (!poweredOff)
      throw new Error(`the Hyper-V base bake machine on host ${alias} vanished before it powered off`,);
    // The destroy script removes the machine, its deadline task and its seed folder.
    await runPowerShell({
      alias,
      script: destroyScript,
    },);
    /**
     SHA-256 of the finished base disk on the host.
     */
    const sha256 = await hashBaseOnHost({
      alias,
      file: basePath,
    },);
    /**
     What the length script answered.
     */
    const lengthAnswer = await runPowerShell({
      alias,
      script: baseLengthScript({ file: basePath, },),
    },);
    /**
     Whole length of the finished base.
     */
    const size = Number(lengthAnswer.stdout.trim(),);
    if ((lengthAnswer.status !== 0) || (!Number.isInteger(size,)) || (size <= 0)) {
      throw new Error(`reading the length of the Hyper-V base ${fileName} on host ${alias} failed: ${lengthAnswer.stdout.trim()} ${lengthAnswer.stderr.trim()}`,);
    }
    await markReadOnlyOnHost({
      alias,
      file: basePath,
    },);
    await writeHostText({
      alias,
      os: 'windows',
      path: recordPath,
      text: JSON.stringify({
        digest: chosen.digest,
        fileName,
        madeAt: new Date(now,)
          .toISOString(),
        sha256,
        size,
      },),
    },);
    kept = true;
    await removeHostText({
      alias,
      path: makingPathOf(folder,),
    },);
    await removeOldBasesForBake({
      alias,
      fresh: fileName,
      older: whole,
      onLine: say,
      root,
    },);
    say(`made the Hyper-V dev-tools base ${fileName} on host ${alias}`,);
    return basePath;
  }
  catch (error: unknown) {
    if (!kept) {
      try {
        await removeBase({
          alias,
          found: {
            fileName,
            path: basePath,
            recordPath,
          },
        },);
        await removeHostText({
          alias,
          path: makingPathOf(folder,),
        },);
      }
      catch (cleanupError: unknown) {
        l.warn(`clearing the failed Hyper-V base bake on host ${alias} left something: ${caughtValueText(cleanupError,)}`,);
      }
    }
    throw error;
  }
}

/**
 Removes textual host files when they stand.

 @param alias - SSH alias of the host

 @param path - file path
 */
async function removeHostText({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<void> {
  await runPowerShell({
    alias,
    script: `if (Test-Path -LiteralPath ${powerShellSingleQuoted(path,)}) { Remove-Item -LiteralPath ${powerShellSingleQuoted(path,)} -Force }`,
  },);
}

/**
 Removes older bases once no child disk names them.

 @param alias - SSH alias of the host

 @param fresh - file name of the new base

 @param older - older bases that stood

 @param onLine - progress sink

 @param root - mvm's folder on the host
 */
async function removeOldBasesForBake({
  alias,
  fresh,
  older,
  onLine,
  root,
}: {
  readonly alias: string;
  readonly fresh: string;
  readonly older: readonly {
    readonly fileName: string;
    readonly path: string;
    readonly recordPath: string;
  }[];
  readonly onLine: (line: string,) => void;
  readonly root: string;
},): Promise<void> {
  if (older.length === 0)
    return;
  /**
   Parent paths child disks name.
   */
  const parents = await childParentPaths({
    alias,
    root,
  },);
  for (const old of older) {
    if (old.fileName === fresh)
      continue;
    if (parents.includes(old.path,)) {
      onLine(`kept the old Hyper-V base ${old.fileName} on host ${alias}: a child disk still stands on it`,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- one old base removed at a time
    await removeBase({
      alias,
      found: old,
    },);
    onLine(`removed the old Hyper-V base ${old.fileName} on host ${alias}`,);
  }
}

/**
 Starts one dev-tools base bake in a transient user unit of its own beside a
 run, answering whether the unit started.

 @param alias - SSH alias of the host whose base is baked

 @param rl - logger the start reports failures through

 @returns whether the unit started
 */
export async function startHyperVDevToolsBaseBake({
  alias,
  rl,
}: {
  readonly alias: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<boolean> {
  if ((process.env[HYPER_V_BASE_BAKE_START_ENV] ?? '') === '0') {
    rl.debug('MVM_HYPER_V_BASE_BAKE_START is 0, so no Hyper-V base bake was started',);
    return false;
  }
  /**
   Environment settings the unit receives.
   */
  const environment: Record<string, string> = {};
  for (const key of PASSED_ENVIRONMENT_KEYS) {
    /**
     Value this process holds for the key, when any.
     */
    const value = process.env[key];
    if ((value === undefined) || (value === ''))
      continue;
    environment[key] = value;
  }
  environment[HYPER_V_BASE_BAKE_HOST_ENV] = alias;
  /**
   What starting the unit answered.
   */
  const outcome = await startImageBakeInItsOwnUnit({
    entryArgs: [
      '--backend',
      'hyper-v',
      'bake-dev-tools-template',
    ],
    environment,
    rl,
    subject: 'the Hyper-V dev-tools base bake',
    unitName: HYPER_V_BASE_BAKE_UNIT,
  },);
  if (!outcome.started) {
    rl.debug(`the Hyper-V dev-tools base bake could not start: ${outcome.refusal}`,);
    return false;
  }
  return true;
}

//endregion Bake
