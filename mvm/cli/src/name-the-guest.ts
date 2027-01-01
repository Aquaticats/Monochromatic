/**
 Gives a guest made from a template its own name inside it, for the families
 whose name is not set by cloud-init.

 Windows renames itself with `Rename-Computer`, which takes effect at the next
 start. ReactOS has no PowerShell, so its computer name is written into the
 registry: the active name, which `hostname` reads at once, the name kept for
 the next start, and the network's host name. ReactOS takes a computer name of at
 most fifteen characters, upper case, so a longer machine name is cut there; the
 network's host name keeps the whole name.

 A failure is logged and the create goes on: the guest works under the template's
 name.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { exec, } from './exec.ts';
import type { OsFamily, } from './registry.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest computer name ReactOS takes (`MAX_COMPUTERNAME_LENGTH`).
 */
const REACTOS_COMPUTER_NAME_LENGTH = 15;

/**
 The command that names a ReactOS guest. A machine name holds only letters,
 digits, hyphens and underscores (`validateName` in `config.ts`), so it needs no
 quoting in `cmd.exe`.

 @param name - the machine's name

 @returns the command lines

 @example
 ```ts
 reactosNamingCommand('dev-01');
 ```
 */
export function reactosNamingCommand(name: string,): string {
  /**
   The computer name ReactOS takes.
   */
  const computerName = name.toUpperCase()
    .slice(
    0,
    REACTOS_COMPUTER_NAME_LENGTH,
    );
  /**
   The registry key of the network's settings.
   */
  const tcpip = String.raw`HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters`;
  /**
   The registry key of the computer names.
   */
  const names = String.raw`HKLM\SYSTEM\CurrentControlSet\Control\ComputerName`;
  return [
    `reg add ${names}\\ComputerName /v ComputerName /t REG_SZ /d ${computerName} /f`,
    `reg add ${names}\\ActiveComputerName /v ComputerName /t REG_SZ /d ${computerName} /f`,
    `reg add ${tcpip} /v Hostname /t REG_SZ /d ${name} /f`,
    `reg add "${tcpip}" /v "NV Hostname" /t REG_SZ /d ${name} /f`,
  ].join('\n',);
}

/**
 The command that names a guest of each family cloud-init does not name.
 */
const NAMING_COMMAND_OF_FAMILY: Readonly<Record<Exclude<OsFamily, 'linux'>, (name: string,) => string>> = {
  reactos: reactosNamingCommand,
  windows: function windowsNamingCommand(name: string,): string {
    return `Rename-Computer -NewName '${name}' -Force`;
  },
};

/**
 Names a freshly made guest after its machine, when its family needs mvm to.

 @param name - the machine's name, without the mvm- prefix

 @param osFamily - the guest's family

 @example
 ```ts
 await nameTheGuest({ name: 'win-01', osFamily: 'windows' });
 ```
 */
export async function nameTheGuest({
  name,
  osFamily,
}: {
  readonly name: string;
  readonly osFamily: OsFamily;
},): Promise<void> {
  /**
   Logger scoped to this naming.
   */
  const rl = tagged({
    tag: nameTheGuest.name,
    l,
  },);
  // cloud-init names a Linux guest
  if (osFamily === 'linux')
    return;
  /**
   The command that names this family's guest.
   */
  const command = NAMING_COMMAND_OF_FAMILY[osFamily](name,);
  rl.info(`naming the ${osFamily} guest ${name}`,);
  /**
   The naming command's result; a failure is logged, not thrown.
   */
  const result = await exec({
    name,
    words: [command,],
  },);
  if (result.exitCode !== 0) {
    rl.info(`naming the guest returned exit code ${String(result.exitCode,)}: ${result.stderr}`,);
  }
}
