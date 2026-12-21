/**
 What this run's guard does with one call to a program it stands in front of: hands the real tool the words, with one word in front
 where the call needs one, or refuses it with a sentence that says what it would have done and what to write instead.

 The one word is `--no-ask-password` for a call that only reads the system manager, and `--slice=agent.slice` for a `systemd-run
 --user` call that names no slice of its own: `systemd-run --user` starts its unit in `app.slice` unless the call says otherwise, and
 a unit there stands outside the polkit rule beside this package, so a request that needs authorization inside it puts a password
 dialog on the owner's desktop. That second word is the only place this guard edits a call's words.

 Two subjects are refused here. A call that would ask the system service manager for something the run did not start is refused
 because of the password dialog it opens. A call that would power this machine off, reboot it, halt it or put it to sleep is refused
 because polkit answers those with no dialog at all for a local active session, so the machine would go down with every run on it.

 @module
 */

import { isDeepStrictEqual, } from 'node:util';
import {
  DAEMON_NAME,
  startArguments,
} from '@monochromatic-dev/mvm-cli/ts/session-daemon-unit.ts';
import {
  callAsWritten,
  isAProgramThatEndsTheMachine,
  isAProgramTheGuardStandsInFor,
  LINK_NAMES_OF_THE_GUARD,
  PROGRAMS_THAT_END_THE_MACHINE,
  THE_REFUSAL_COMES_FROM_THE_GUARD,
  type AProgramTheGuardStandsInFor,
  type MachineEndingProgram,
} from './names-of-the-stand-ins.ts';
import { VERBS_OF_SYSTEMCTL_THAT_ONLY_READ, } from './options-the-system-manager-tools-accept.data.ts';
import {
  readTheWordsOfACall,
  type SystemManagerProgram,
} from './reading-the-words-of-a-call-to-the-system-manager.ts';
import {
  missingRequiredPropertiesIn,
  refusedForAUnitWithoutProperties,
  unitNameWithItsType,
} from './required-properties-of-a-unit-the-guard-starts.ts';

//region Constants

/**
 The status this guard ends a refused call with: sysexits' `EX_NOPERM`, which no verb of either tool returns, so a caller tells a
 refusal by this guard from the tool's own LSB code and from a signal.

 `systemctl` and `systemd-run` return LSB codes for their own failures (`systemctl(1)`, "EXIT STATUS").
 */
export const SYSTEM_MANAGER_REFUSAL_EXIT_STATUS = 77;

/**
 The option this guard puts in front of a call it lets through to the system manager, so that even a verb this table is wrong about
 cannot open a dialog: without it systemd allows polkit's interactive authorization, and with it the same request is refused with
 `InteractiveAuthorizationRequired` (`src/shared/bus-polkit.c` at v262, `async_polkit_read_reply`).
 */
const NO_ASK_PASSWORD = '--no-ask-password';

/**
 The slice a unit a run starts has to land in for the polkit rule beside this package to match it: that rule's helper answers `run`
 only for a control group under `agent.slice`, under `app.slice/pi-*`, or under one of the two `claude-code-bash` patterns
 (`polkit/an-agent-run-asked-polkit.sh`).

 `systemd-run --user` starts a unit in `app.slice` unless the call names a slice, so a unit from a slice-less call stands beside the
 owner's desktop units, where the helper answers `leave` and a request that needs authorization puts a password dialog on the owner's
 desktop. This is the slice the owner's answer of 2026-11-30 names for that
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "A polkit rule beside
 the driver's guard, and four points of it").
 */
const SLICE_A_RUNS_UNIT_LANDS_IN = 'agent.slice';

/**
 The one word this guard puts in front of a call's own words: `systemd-run`'s slice option, naming the slice above, so that the unit
 a slice-less `--user` call starts lands inside the polkit rule's match rather than beside the desktop's own units.

 It is written the way the tool reads it, as one word with its value attached, so it is an option of the call wherever the call's own
 words begin, and it is the only word the shell of this run's guard can carry in front of them.
 */
export const SLICE_WORD_OF_A_RUNS_UNIT: string = `--slice=${SLICE_A_RUNS_UNIT_LANDS_IN}`;

/**
 Where a reader of a refusal finds the verbs this guard lets through and the reasons the list holds what it holds.
 */
const WHERE_THE_VERBS_ARE_LISTED = 'package/pi-shared/subagent-driver/README.md';

//endregion Constants

//region Types

/**
 What one call is answered with.
 */
export type DecisionOfACallToTheSystemManager =
  | {
    /**
     The words to hand the real tool, the program's own name first.
     */
    readonly runs: readonly string[];

    /**
     The manager client those words are for, which is never a name that only ends the machine: no such name ever runs.
     */
    readonly program: SystemManagerProgram;

    /**
     The unit a `systemd-run --user` call starts, with its `.scope` or `.service` suffix, so the run's driver can end it when the run
     ends. Absent for a call that starts no unit the guard can name.
     */
    readonly startedUnit?: string;
  }
    | {
    /**
     The sentence the run is answered with, which says what was refused and what to write instead.
     */
      readonly refused: string;
    };

/**
 How the guard names a `systemd-run --user` unit the caller named none for, when the run it guards keeps a manifest of the units its
 agent starts.
 */
export type UnitNamingOfACall = {
  /**
   Makes a fresh unit name, without its suffix, that no other call of the run holds.
   */
  readonly newUnitName: () => string;
};

//endregion Types

//region Deciding

/**
 Decides one call, from its words alone.

 A call of a name that only ends the machine is refused whatever words it carries, before anything is read: there is no word that
 makes `reboot` safe for a run. A call that says `--user` runs with the words its caller wrote, which is what most commands of a run
 are, and keeps its exit status, its output and its signals; the one exception is a `systemd-run` whose words name no slice, which
 gains the slice word in front of its own words so that the unit it starts lands inside the polkit rule's match. A call that only
 reads a system unit runs with `--no-ask-password` in front. Every other call is refused before it leaves this process.

 @param program - the program the words were given to

 @param words - the words after the program's own name

 @param sessionMemoryMax - shared libvirt ceiling the guard read for this host

 @returns the words to run and the manager client they are for, or the sentence that refuses them

 @example
 ```ts
 const decision = decisionOfACallToTheSystemManager({ program: 'systemd-run', words: ['--user', '--scope', '--', 'true'], });
 ```
 */
export function decisionOfACallToTheSystemManager({
  program,
  words,
  unitNaming,
  sessionMemoryMax,
}: {
  readonly sessionMemoryMax?: string;
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
  readonly unitNaming?: UnitNamingOfACall;
},): DecisionOfACallToTheSystemManager {
  if (isAProgramThatEndsTheMachine(program,)) {
    return { refused: refusedForEndingTheMachine({
      program,
      words,
    },), };
  }
  /**
   What the words say about the manager they name.
   */
  const reading = readTheWordsOfACall({
    program,
    words,
  },);
  if (reading.elsewhere !== undefined) {
    return { refused: refusedForAnotherMachine({
      program,
      words,
      option: reading.elsewhere,
    },), };
  }
  if (reading.printsAndExits) {
    return {
      runs: [
        program,
        ...words,
      ],
      program,
    };
  }
  if (program === 'systemd-run') {
    /**
     The name the manager would start, when it is one this run's `PATH` alone covers.
     */
    const commandOutsideThisRunsPath = commandWordThisRunsPathCannotCover((reading.command === undefined ? {} : { command: reading.command }),);
    if ('name' in commandOutsideThisRunsPath) {
      return {
        refused: refusedForACommandWordThisRunsPathCannotCover({
          program,
          words,
          command: commandOutsideThisRunsPath.name,
          ...(namesAnotherManagerClient((reading.command === undefined ? {} : { command: reading.command }))
            ? {
              alsoNote:
                `The program name is written once: this call's command word \`${reading.command}\` names a second service-manager client, whose own \`--user\` is not this call's. Report a refusal from the manager and return it; never try it again.`,
            }
            : {}),
        },),
      };
    }
  }
  if (reading.scope === 'user') {
    if (program === 'systemd-run') {
      /**
       The required properties this call does not set.
       */
      const missing = missingRequiredPropertiesIn({ properties: reading.properties, },);
      /**
       A shared daemon can serve several clients after the first run exits.
       Compare every argument with mvm's own command before omitting per-run
       limits. The user manager and slice checks apply to this call too.
       */
      const standardDaemon = (sessionMemoryMax !== undefined)
        && isDeepStrictEqual(
          words,
          startArguments({
            daemon: [DAEMON_NAME,],
            memoryMax: sessionMemoryMax,
          },),
        );
      if ((missing.length > 0) && (!standardDaemon)) {
        return {
          refused: refusedForAUnitWithoutProperties({
            program,
            words,
            missing,
          },),
        };
      }
    }
    /**
     Whether the call says where the manager puts its unit's own slice, which a `systemctl` call never does and a `systemd-run` does by
     naming one: a call whose unit would land outside the polkit rule's match gains the slice word, and every other call keeps exactly
     the words its caller wrote.
     */
    const saysWhereItsUnitSits = (program === 'systemctl') || reading.saysWhereTheUnitSits;
    /**
     The words the guard puts in front of the call's own words: the slice word when the call names no slice, and a unit name when a
     `systemd-run --user` call names none and the run's guard was given a prefix to name one with.
     */
    const inFront: string[] = [];
    if (!saysWhereItsUnitSits) {
      inFront.push(SLICE_WORD_OF_A_RUNS_UNIT,);
    }
    /**
     The unit name the call's own words name, when they name one.
     */
    const { unit: announcedUnit, } = reading;
    /**
     The unit name the guard generated for a call that named none, when it generated one.
     */
    const generatedUnit = (
      (program === 'systemd-run')
        && (announcedUnit === undefined)
        && (unitNaming !== undefined)
    )
      ? unitNaming.newUnitName()
      : undefined;
    if (generatedUnit !== undefined) {
      inFront.push(`--unit=${generatedUnit}`,);
    }
    /**
     The unit name the call's own words name, or the one the guard generated for it.
     */
    const unit = generatedUnit ?? announcedUnit;
    /**
     The unit this call starts, with the suffix its own unit type carries, when the guard can name it.
     */
    const startedUnit = ((program === 'systemd-run') && (unit !== undefined))
      ? unitNameWithItsType({
        unit,
        runsAsScope: reading.runsAsScope,
      },)
      : undefined;
    return {
      runs: [
        program,
        ...inFront,
        ...words,
      ],
      program,
      ...((startedUnit === undefined) ? {} : { startedUnit, }),
    };
  }
  if (reading.unknown !== undefined) {
    return { refused: refusedForAnOptionThisGuardDoesNotKnow({
      program,
      words,
      option: reading.unknown,
    },), };
  }
  if (program === 'systemd-run') {
    return {
      refused: refusedForTheSystemManager({
        program,
        words,
        why: 'without `--user` it asks the system service manager to start a unit of its own',
        instead: '`systemd-run --user --scope -- <command>`',
        ...(namesAnotherManagerClient((reading.command === undefined ? {} : { command: reading.command }))
          ? {
            alsoNote:
              `The program name is written once: this call's command word \`${reading.command}\` names a second service-manager client, and the words in front of it carry no \`--user\`, so the outer call asked the system manager. Report a refusal from the manager and return it; never try it again.`,
          }
          : {}),
      },),
    };
  }
  if ((reading.verb === undefined) || VERBS_OF_SYSTEMCTL_THAT_ONLY_READ.includes(reading.verb,)) {
    return {
      runs: [
        program,
        NO_ASK_PASSWORD,
        ...words,
      ],
      program,
    };
  }
  return {
    refused: refusedForTheSystemManager({
      program,
      words,
      why: `without \`--user\` its verb \`${reading.verb}\` asks the system service manager to start, stop or signal something`,
      instead: `\`systemctl --user ${reading.verb} <unit this run started>\``,
      alsoNote: `The verbs this guard lets through to the system manager are the ones that only read, and they are listed with their reasons in ${WHERE_THE_VERBS_ARE_LISTED}.`,
    },),
  };
}

//endregion Deciding

//region A word this run's PATH cannot cover

/**
 What a `systemd-run` command word came to: the name the manager would start, when that name is one the guard's folder covers on this
 run's `PATH` and cannot cover on a unit's, or that it names nothing of the guard's.

 A shape of two kinds rather than a union with an absent side, because this repository models absence without nullish unions.
 */
type ACommandWordTheRunCannotCover =
  | { readonly name: AProgramTheGuardStandsInFor }
    | { readonly namesNothingOfTheGuards: true };

/**
 Reads the name a `systemd-run` command word would start, without the folder it stands in, when that name is one of the guard's own.

 The guard's links are on this run's `PATH`. A unit the manager starts is handed the manager's `PATH` instead, so a command word of
 `systemctl` there reaches the real tool whatever this run's `PATH` says, and `--user` is no help: it selects which manager starts the
 unit, not which `PATH` the unit gets.

 @param command - the command `systemd-run` was asked to run, when the words name one

 @returns the name, when it is one the guard's folder stands in front of for this run and cannot for a unit

 @example
 ```ts
 const uncovered = commandWordThisRunsPathCannotCover({ command: '/usr/bin/systemctl' });
 ```
 */
function commandWordThisRunsPathCannotCover({ command, }: { readonly command?: string },): ACommandWordTheRunCannotCover {
  if (command === undefined) {
    return { namesNothingOfTheGuards: true, };
  }
  /**
   The command word's own name, without the folder it stands in, because a folder skips the guard's link just as well here.
   */
  const name = command.slice(command.lastIndexOf('/',) + 1,);
  return isAProgramTheGuardStandsInFor(name,) ? { name, } : { namesNothingOfTheGuards: true, };
}

//endregion A word this run's PATH cannot cover

//region The sentences

/**
 Says whether a `systemd-run` command word is another client of a service manager, which is the shape a round's own script built on
 2026-11-29 when it ran `systemd-run systemd-run --user --scope ...`.

 @param command - the command `systemd-run` was asked to run

 @returns whether that command is `systemctl` or `systemd-run` itself

 @example
 ```ts
 const doubled = namesAnotherManagerClient({ command: 'systemd-run', });
 ```
 */
function namesAnotherManagerClient({ command, }: { readonly command?: string },): boolean {
  if (command === undefined) {
    return false;
  }
  /**
   The command word's own name, without the folder it stands in.
   */
  const name = command.slice(command.lastIndexOf('/',) + 1,);
  return (name === 'systemd-run') || (name === 'systemctl');
}

/**
 Says what the run is answered with when a call would have asked the system service manager.

 @param program - the tool the words were given to

 @param words - the words after the program's own name

 @param why - what the call would have asked the system manager for

 @param instead - the call to write in its place

 @param alsoNote - one more sentence, when this call has a second thing to say

 @returns the refusal

 @example
 ```ts
 const refusal = refusedForTheSystemManager({ program: 'systemctl', words: ['kill', 'x.service'], why, instead });
 ```
 */
function refusedForTheSystemManager({
  program,
  words,
  why,
  instead,
  alsoNote,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
  readonly why: string;
  readonly instead: string;
  readonly alsoNote?: string;
},): string {
  return [
    `\`${callAsWritten({
      program,
      words,
    },)}\` is refused, and nothing was sent: ${why}, and a request like that puts a password dialog on the owner's desktop and waits there for an answer nobody gives.`,
    `Write ${instead} instead.`,
    ...((alsoNote === undefined) ? [] : [alsoNote,]),
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

/**
 Says what the run is answered with when it names a program whose whole purpose is to end this machine.

 The sentence gives the policy its weight: polkit answers a power-off, a reboot, a suspend and a hibernate `yes` for a local active
 session (`/usr/share/polkit-1/actions/org.freedesktop.login1.policy`, `allow_active`), and a run's process is mapped to the owner's
 display session, so no dialog stands between the word and the machine.

 @param program - the name that only ends the machine

 @param words - the words the call was given

 @returns the refusal

 @example
 ```ts
 const refusal = refusedForEndingTheMachine({ program: 'reboot', words: ['now'], });
 ```
 */
function refusedForEndingTheMachine({
  program,
  words,
}: {
  readonly program: MachineEndingProgram;
  readonly words: readonly string[];
},): string {
  return [
    `\`${callAsWritten({
      program,
      words,
    },)}\` is refused, and nothing was sent: no run may power this machine off, reboot it, halt it or put it to sleep.`,
    'The login manager answers a power-off, a reboot, a suspend and a hibernate `yes` for a local active session with no dialog, so one word would end this machine and every run on it, and a reboot can make data on this machine\'s solid-state drive permanently unreadable (rule `RBT` in `AGENTS.md`).',
    'Nothing stands in its place: report that the machine needs restarting or powering off, and the owner decides.',
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

/**
 Says what the run is answered with when a `systemd-run` would start a program the guard's folder covers only on this run's
 `PATH`.

 The unit is handed the manager's `PATH`, so a command word naming `systemctl` reaches the real tool even though a typed `systemctl`
 in the run does not, and `systemctl suspend` there asks the login manager for the machine.

 @param program - the manager client the words were given to

 @param words - the words the call was given

 @param command - the command word the guard's folder covers for this run and cannot for a unit

 @param alsoNote - one more sentence, when this call has a second thing to say

 @returns the refusal

 @example
 ```ts
 const refusal = refusedForACommandWordThisRunsPathCannotCover({ program: 'systemd-run', words: ['--user', '--scope', 'reboot'], command: 'reboot' });
 ```
 */
function refusedForACommandWordThisRunsPathCannotCover({
  program,
  words,
  command,
  alsoNote,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
  readonly command: AProgramTheGuardStandsInFor;
  readonly alsoNote?: string;
},): string {
  return [
    `\`${callAsWritten({
      program,
      words,
    },)}\` is refused, and nothing was sent: its command word \`${command}\` is a name this run's guard stands in front of, and the unit the manager starts is handed the manager's own \`PATH\` rather than this run's, so the guard's link is not in front of it.`,
    ...(isAProgramThatEndsTheMachine(command,)
      ? [
        'No run may power this machine off, reboot it, halt it or put it to sleep: the login manager answers those `yes` for a local active session with no dialog, so one word would end this machine and every run on it.',
      ]
      : [
        'A service-manager call made from inside that unit is the one this guard exists to refuse, and a `--user` in front of it selects which manager starts the unit, not which `PATH` the unit gets.',
      ]),
    'Write `systemd-run --user --scope -- <command>` with the command that does the work instead: that unit keeps this run\'s `PATH`, so the guard\'s link is in front of it. If the machine should be restarted or powered off, report that and the owner decides.',
    ...((alsoNote === undefined) ? [] : [alsoNote,]),
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

/**
 Says what the run is answered with when a call names another machine's or container's service manager.

 @param program - the tool the words were given to

 @param words - the words after the program's own name

 @param option - the option that reaches that manager

 @returns the refusal

 @example
 ```ts
 const refusal = refusedForAnotherMachine({ program: 'systemctl', words: ['--machine=x', 'status', 'y'], option: '--machine' });
 ```
 */
function refusedForAnotherMachine({
  program,
  words,
  option,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
  readonly option: string;
},): string {
  return [
    `\`${callAsWritten({
      program,
      words,
    },)}\` is refused, and nothing was sent: \`${option}\` asks the service manager of another machine or container, and a request like that puts a password dialog on the owner's desktop and waits there.`,
    'This run may ask only the service manager of its own account: write `--user` and name a unit this run started, on this machine.',
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

/**
 Says what the run is answered with when a call names an option this guard cannot place.

 @param program - the tool the words were given to

 @param words - the words after the program's own name

 @param option - the option this guard does not know

 @returns the refusal

 @example
 ```ts
 const refusal = refusedForAnOptionThisGuardDoesNotKnow({ program: 'systemd-run', words: ['--realm=x', 'true'], option: '--realm' });
 ```
 */
function refusedForAnOptionThisGuardDoesNotKnow({
  program,
  words,
  option,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
  readonly option: string;
},): string {
  return [
    `\`${callAsWritten({
      program,
      words,
    },)}\` is refused, and nothing was sent: \`${option}\` is an option this run's guard does not know, and its list is the one systemd 262 reads, so which service manager this call would ask cannot be told.`,
    'Write the call with options that list holds (`systemd-run --user --scope -- <command>` asks this account\'s own manager), and report the option so the list gains it.',
    THE_REFUSAL_COMES_FROM_THE_GUARD,
  ].join(' ',);
}

//endregion The sentences
