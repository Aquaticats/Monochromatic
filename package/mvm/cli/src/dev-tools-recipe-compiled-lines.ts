/**
 The POSIX shell lines that install Git or OpenSSH from the finished archive a
 local bake carries, verifying its recorded sha256 before extracting it.

 @module
 */

import { COMPILED_PROGRAM_GUEST_DIR, } from './dev-tools-compiled-program-key.ts';
import {
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_OPENSSH_PREFIX,
} from './dev-tools-recipe-paths.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';

//region Lines

/**
 Lines that verify and extract the finished Git archive and its manual pages.

 @param pins - recipe pins

 @param sha256 - sha256 of the finished Git archive

 @returns shell lines

 @example
 ```ts
 gitCompiledLinesOf({ pins, sha256: 'aa' });
 ```
 */
export function gitCompiledLinesOf({
  pins,
  sha256,
}: {
  readonly pins: DevToolsRecipePins;
  readonly sha256: string;
},): readonly string[] {
  /**
   Folder the finished archive is delivered in.
   */
  const delivery = COMPILED_PROGRAM_GUEST_DIR;
  /**
   Git pin fields.
   */
  const git = pins.git;
  /**
   Git manual pages pin fields.
   */
  const gitManpages = pins.gitManpages;
  return [
    `echo 'mvm dev tools: installing git ${git.release} from its finished archive'`,
    `printf '%s  %s\\n' ${sha256} ${delivery}/git.tar.gz | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${delivery}/git.tar.gz --directory /opt/mvm-dev-tools`,
    `rm --force ${delivery}/git.tar.gz ${delivery}/git.tar.gz.sha256`,
    'mkdir --parents /usr/local/share/man',
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${gitManpages.url}`,
    `printf '%s  %s\\n' ${gitManpages.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --xz --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /usr/local/share/man`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
  ];
}

/**
 Lines that verify and extract the finished OpenSSH archive.

 @param pins - recipe pins

 @param sha256 - sha256 of the finished OpenSSH archive

 @returns shell lines

 @example
 ```ts
 opensshCompiledLinesOf({ pins, sha256: 'aa' });
 ```
 */
export function opensshCompiledLinesOf({
  pins,
  sha256,
}: {
  readonly pins: DevToolsRecipePins;
  readonly sha256: string;
},): readonly string[] {
  /**
   Folder the finished archive is delivered in.
   */
  const delivery = COMPILED_PROGRAM_GUEST_DIR;
  /**
   OpenSSH pin fields.
   */
  const openssh = pins.openssh;
  /**
   Privilege separation directory inside the prefix.
   */
  const privsep = `${DEV_TOOLS_OPENSSH_PREFIX}/var/empty`;
  return [
    `echo 'mvm dev tools: installing OpenSSH ${openssh.release} from its finished archive'`,
    `printf '%s  %s\\n' ${sha256} ${delivery}/openssh.tar.gz | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${delivery}/openssh.tar.gz --directory /opt/mvm-dev-tools`,
    `rm --force ${delivery}/openssh.tar.gz ${delivery}/openssh.tar.gz.sha256`,
    `install --directory --mode=0755 ${privsep}`,
  ];
}

//endregion Lines
