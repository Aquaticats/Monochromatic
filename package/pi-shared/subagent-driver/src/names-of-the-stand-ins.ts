/**
 The links this run's guard puts first on its `PATH`, the variables that name the real tools for them, and the file a refused call is
 noted in: the pieces the driver arms a run with and the stand-in reads.

 One entry answers every link: it reads the program's name out of the link's own path, so all six programs share one body and one
 folder.

 @module
 */

import { SESSION_DAEMON_UNIT, } from '@monochromatic-dev/mvm-cli/ts/libvirt-session-policy/index.ts';
import type { SystemManagerProgram } from './reading-the-words-of-a-call-to-the-system-manager.ts';

//region Types

/**
 The programs a run may not name at all, because the whole of what each one does is end this machine: on this machine
 `/usr/bin/reboot`, `/usr/bin/poweroff`, `/usr/bin/halt` and `/usr/bin/shutdown` are symbolic links to `systemctl`
 (`ls -l /usr/bin/reboot`), so one typed word reaches the real tool under a name nothing here stood in front of.

 None of them has a use that outlives the run that typed it, and polkit answers a power-off, a reboot, a suspend and a hibernate
 `yes` for a local active session with no dialog, so one word would end this machine with every run on it.
 */
export type MachineEndingProgram = 'halt' | 'poweroff' | 'reboot' | 'shutdown';

/**
 Every program the guard's folder stands in front of: the two service-manager clients, and the four names that only end the machine.
 */
export type AProgramTheGuardStandsInFor = SystemManagerProgram | MachineEndingProgram;

//endregion Types

//region Constants

/**
 The folder this run's guard makes inside the run folder, named here so the links and the driver's line agree.
 */
export const STAND_IN_FOLDER_NAME = 'stand-ins-for-the-system-manager';

/**
 The stand-in's entry, which sits beside the driver's own entry and answers whichever link named it.
 */
export const STAND_IN_ENTRY_NAME = 'system-manager-guard-stand-in';

/**
 The programs a run reaches through that entry, which are also the links' own names.
 */
export const STAND_IN_PROGRAMS: readonly SystemManagerProgram[] = [
  'systemctl',
  'systemd-run',
];

/**
 The four names this machine links to `systemctl`, in the order the links are made.
 */
export const PROGRAMS_THAT_END_THE_MACHINE: readonly MachineEndingProgram[] = [
  'halt',
  'poweroff',
  'reboot',
  'shutdown',
];

/**
 Every link the guard's folder holds, in the order it makes them: the manager clients first, so the folder reads as the guard it is.
 */
export const LINK_NAMES_OF_THE_GUARD: readonly AProgramTheGuardStandsInFor[] = [
  ...STAND_IN_PROGRAMS,
  ...PROGRAMS_THAT_END_THE_MACHINE,
];

/**
 The variable that hands the stand-in the real `systemctl`'s path, so it never has to look for the tool on a `PATH` it is first on.
 */
export const REAL_SYSTEMCTL_VARIABLE = 'MONOCHROMATIC_REAL_SYSTEMCTL';

/**
 The variable that hands the stand-in the real `systemd-run`'s path.
 */
export const REAL_SYSTEMD_RUN_VARIABLE = 'MONOCHROMATIC_REAL_SYSTEMD_RUN';

/**
 The variable that names the file a refused call is noted in, which is inside the run's own folder.
 */
export const CALLS_REFUSED_VARIABLE = 'MONOCHROMATIC_SYSTEM_MANAGER_REFUSALS';

/**
 The name of that file inside the run folder.
 */
export const CALLS_REFUSED_FILE_NAME = 'system-manager-refusals.jsonl';

/**
 The variable that names the file a run's guard records every unit its `systemd-run --user` calls start in, so the driver can end
 them when the run ends.
 */
export const UNITS_STARTED_VARIABLE = 'MONOCHROMATIC_SYSTEM_MANAGER_UNITS';

/**
 The name of that file inside the run folder.
 */
export const UNITS_STARTED_FILE_NAME = 'system-manager-units.jsonl';

/**
 The user session owns the libvirt daemon even when this run starts it.
 Killing its cgroup also ends every guest other clients started there.
 Accept the short name as well as the full service name in old manifests.

 @param unit - name a manager call or cleanup record supplied

 @returns whether the service must outlive individual runs

 @example
 ```ts
 const shared = isSharedLibvirtService('mvm-libvirt-session.service',); // true
 ```
 */
export function isSharedLibvirtService(unit: string,): boolean {
  return (unit === SESSION_DAEMON_UNIT) || (unit === `${SESSION_DAEMON_UNIT}.service`);
}

/**
 The variable that names the prefix the guard gives a `systemd-run --user` unit whose caller named none, so the driver's manifest
 and the manager's names carry the run's own mark.
 */
export const UNIT_PREFIX_VARIABLE = 'MONOCHROMATIC_SYSTEM_MANAGER_UNIT_PREFIX';

/**
 Each program's real-tool variable, which the driver fills in and the stand-in reads.
 */
export const REAL_TOOL_VARIABLE_OF: Readonly<Record<SystemManagerProgram, string>> = {
  'systemctl': REAL_SYSTEMCTL_VARIABLE,
  'systemd-run': REAL_SYSTEMD_RUN_VARIABLE,
};

/**
 The sentence that says where a refusal comes from, which is what keeps it from reading as a manager that was busy.
 */
export const THE_REFUSAL_COMES_FROM_THE_GUARD =
  'This refusal comes from this run\'s own guard, not from the service manager, so it answers the same way every time: write the call the other way rather than trying it again.';

//endregion Constants

//region Reading a name

/**
 Says whether a program is one of the names that only end this machine.

 The program is taken as the value itself rather than as one field of an object, because a type predicate narrows the word it is
 given and nothing else: a guard given `{ program }` would leave the caller's own binding as wide as it was.

 @param program - the program to read

 @returns whether this name is one the guard refuses whatever its words say

 @example
 ```ts
 const ends = isAProgramThatEndsTheMachine('reboot');
 ```
 */
export function isAProgramThatEndsTheMachine(program: AProgramTheGuardStandsInFor,): program is MachineEndingProgram {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = PROGRAMS_THAT_END_THE_MACHINE;
  return known.includes(program,);
}

/**
 Says whether a name is one the guard's folder stands in for at all.

 @param name - the name to read, which a `systemd-run` command word may carry

 @returns whether the guard's folder holds a link of that name

 @example
 ```ts
 const ours = isAProgramTheGuardStandsInFor('systemctl');
 ```
 */
export function isAProgramTheGuardStandsInFor(name: string,): name is AProgramTheGuardStandsInFor {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = LINK_NAMES_OF_THE_GUARD;
  return known.includes(name,);
}

/**
 Writes one call the way it was given, so a refusal names what the run wrote rather than a paraphrase of it.

 @param program - the program the words were given to, which is any name this guard stands in front of

 @param words - the words after the program's own name

 @returns the call as one line

 @example
 ```ts
 const written = callAsWritten({ program: 'systemctl', words: ['kill', 'the unit.service'], });
 ```
 */
export function callAsWritten({
  program,
  words,
}: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
},): string {
  /**
   Each word, quoted only where a reader could not tell where it ends.
   */
  const written = words.map(function quotedWhereNeeded(word,) {
    return ((word === '') || word.includes(' ',)) ? `'${word}'` : word;
  },);
  return [
    program,
    ...written,
  ].join(' ',);
}

//endregion Reading a name
