/**
 What this run's guard does with one `systemctl` or `systemd-run` call: hands the real tool the words, with `--no-ask-password` in
 front when the call only reads the system manager, or refuses it with a sentence that says what it would have done and what to
 write instead.

 The refusal's subject is the password dialog. A request an account's process makes to the system manager does not fail: polkit
 asks the person at the screen, the dialog waits, and the request ends only when that dialog is cancelled or expires
 (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`).
 So a refused call reads as refused, never as a manager that was busy, and the sentence says so.

 @module
 */

import { VERBS_OF_SYSTEMCTL_THAT_ONLY_READ, } from './options-the-system-manager-tools-accept.data.ts';
import {
  readTheWordsOfACall,
  type SystemManagerProgram,
} from './reading-the-words-of-a-call-to-the-system-manager.ts';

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
 Where a reader of a refusal finds the verbs this guard lets through and the reasons the list holds what it holds.
 */
const WHERE_THE_VERBS_ARE_LISTED = 'package/pi-shared/subagent-driver/README.md';

/**
 The sentence that says where a refusal comes from, which is what keeps it from reading as a manager that was busy.
 */
const THE_REFUSAL_COMES_FROM_THE_GUARD =
  'This refusal comes from this run\'s own guard, not from the service manager, so it answers the same way every time: write the call the other way rather than trying it again.';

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
  }
    | {
    /**
     The sentence the run is answered with, which says what was refused and what to write instead.
     */
      readonly refused: string;
    };

//endregion Types

//region Deciding

/**
 Decides one call, from its words alone.

 A call that says `--user` runs untouched, so a run's own `systemd-run --user --scope` keeps its exit status, its output and its
 signals, which is what most commands of a run are. A call that only reads a system unit runs with `--no-ask-password` in front. Every
 other call is refused before it leaves this process.

 @param program - the tool the words were given to

 @param words - the words after the program's own name

 @returns the words to run, or the sentence that refuses them

 @example
 ```ts
 const decision = decisionOfACallToTheSystemManager({ program: 'systemd-run', words: ['--user', '--scope', '--', 'true'], });
 ```
 */
export function decisionOfACallToTheSystemManager({
  program,
  words,
}: {
  readonly program: SystemManagerProgram;
  readonly words: readonly string[];
},): DecisionOfACallToTheSystemManager {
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
  if ((reading.scope === 'user') || reading.printsAndExits) {
    return { runs: [
      program,
      ...words,
    ], };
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
    return { runs: [
      program,
      NO_ASK_PASSWORD,
      ...words,
    ], };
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
 Writes one call the way it was given, so a refusal names what the run wrote rather than a paraphrase of it.

 @param program - the tool the words were given to

 @param words - the words after the program's own name

 @returns the call as one line

 @example
 ```ts
 const written = callAsWritten({ program: 'systemctl', words: ['kill', 'the unit.service'], });
 ```
 */
function callAsWritten({
  program,
  words,
}: {
  readonly program: SystemManagerProgram;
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
