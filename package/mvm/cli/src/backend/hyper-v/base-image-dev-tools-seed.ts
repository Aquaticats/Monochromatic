/**
 The NoCloud seed ISO of one Hyper-V dev-tools base bake: cloud-init writes the
 shared recipe and trace removal, runs the recipe from the seed archives,
 clears machine traces and powers the guest off.
 */

import { createIso, } from '../../iso9660.ts';
import type { DevToolsCompiledFile, } from '../../dev-tools-compiled-programs.ts';
import {
  DEV_TOOLS_GUEST_SCRIPT_PATH,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import type { DevToolsRecipe, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import {
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
  machineTracesRemovalScript,
} from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';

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
 Cloud-init user-data for the temporary base bake machine.

 @param recipe - recipe script to install

 @param compiledFiles - finished archives the seed carries

 @param hostname - guest hostname

 @returns cloud-config user-data text

 @example
 ```ts
 baseBakeUserData({ compiledFiles: [], hostname: 'mvm-hv-bake', recipe });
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
    : `mkdir --parents /mnt/mvm-seed /root/mvm-dev-tools-compiled && mount --read-only "$(blkid --label cidata --output device | head --lines=1)" /mnt/mvm-seed && ${
      compiledFiles
        .map(function copyOne(file,) {
          return `cp /mnt/mvm-seed/${file.isoName} /root/mvm-dev-tools-compiled/${file.guestName}`;
        },)
        .join(' && ',)
    } && umount /mnt/mvm-seed && `;
  /**
   Shell script the guest runs: installs the recipe, reports success or the
   recipe log's last lines on the EFI partition, clears traces and powers off.
   */
  const runScript = [
    '#!/bin/sh',
    'status=0',
    `${copySteps}/bin/sh ${DEV_TOOLS_GUEST_SCRIPT_PATH} > /root/mvm-dev-tools-bake.log 2>&1 || status=$?`,
    'if [ "$status" -eq 0 ]; then',
    `  /bin/sh ${DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH} || status=$?`,
    'fi',
    'if [ ! -d /boot/efi ]; then mkdir -p /boot/efi; fi',
    'if ! mountpoint -q /boot/efi 2>/dev/null; then mount /boot/efi 2>/dev/null || true; fi',
    'if [ "$status" -ne 0 ]; then',
    '  { echo MVM_BAKE_RESULT FAILED; tail -n 20 /root/mvm-dev-tools-bake.log 2>/dev/null | while IFS= read -r line; do echo "MVM_BAKE_LOG $line"; done; } > /boot/efi/mvm-bake-status 2>/dev/null || true',
    'else',
    '  (fstrim --all 2>/dev/null || true)',
    '  echo MVM_BAKE_RESULT OK > /boot/efi/mvm-bake-status 2>/dev/null || true',
    'fi',
    'sync',
    'poweroff || systemctl poweroff',
    '',
  ].join('\n',);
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
  - path: /root/mvm-bake-run.sh
    owner: root:root
    permissions: '0755'
    content: |
${yamlIndent(runScript,)}
runcmd:
  - /bin/sh /root/mvm-bake-run.sh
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
