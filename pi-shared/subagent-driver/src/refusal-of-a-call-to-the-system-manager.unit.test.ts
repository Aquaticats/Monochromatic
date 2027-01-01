/**
 What the system-manager guard refuses and what it lets through: every spelling that reaches the system manager, the doubled
 program name a round's own script built on 2026-11-29, the `--user` calls that must run untouched with their own status and
 signals, the read-only verbs of a system unit, and the verbs it cannot place.

 Each argument list here is a call this package's guard must answer without asking any manager: no test in this file starts a
 service manager, and the words are handed to `decisionOfACallToTheSystemManager` alone.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type AProgramTheGuardStandsInFor,
  type DecisionOfACallToTheSystemManager,
  decisionOfACallToTheSystemManager,
  OPTIONS_OF_SYSTEMCTL,
  OPTIONS_OF_SYSTEMD_RUN,
  PROGRAMS_THAT_END_THE_MACHINE,
  REQUIRED_PROPERTIES_OF_A_UNIT,
  SLICE_WORD_OF_A_RUNS_UNIT,
  SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
  VERBS_OF_SYSTEMCTL_THAT_ONLY_READ,
} from '../dist/final/node/index.mjs';

/**
 What one call was answered with, as a word a test can compare: the refusal, or the words that would be run.
 */
type Answer = { readonly refused: string } | { readonly runs: readonly string[] };

/**
 Decides one call and reads nothing else out of it.

 @param program - the tool the words are given to

 @param words - the words after the program's own name

 @returns the refusal, or the words that would be run

 @example
 ```ts
 const answer = answerOf({ program: 'systemctl', words: ['--user', 'is-active', 'a.service'], });
 ```
 */
function answerOf({ program, words, }: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
},): Answer {
  /**
   What the guard decided.
   */
  const decision: DecisionOfACallToTheSystemManager = decisionOfACallToTheSystemManager({ program, words, },);
  return ('refused' in decision) ? { refused: decision.refused, } : { runs: decision.runs, };
}

/**
 Says whether a word is written the way `systemctl` writes a verb: lowercase letters, and a dash between them.

 A scan of the characters rather than a pattern, because this repository reads regular expressions only where a scoped disable says
 why one is needed.

 @param verb - the word to read

 @returns whether the word is lowercase letters with dashes between them

 @example
 ```ts
 const aVerb = isALowercaseVerb({ verb: 'list-unit-files' });
 ```
 */
function isALowercaseVerb({ verb, }: { readonly verb: string },): boolean {
  if ((verb.length === 0) || verb.startsWith('-',) || verb.endsWith('-',)) {
    return false;
  }
  for (let offset = 0; offset < verb.length; offset += 1) {
    /**
     The character being read.
     */
    const character = verb.charAt(offset,);
    const isLowercaseLetter = (character >= 'a') && (character <= 'z');
    if (!(isLowercaseLetter || (character === '-'))) {
      return false;
    }
  }
  return true;
}

/**
 Says whether one call was refused.

 @param answer - what one call was answered with

 @returns whether the run was answered with a refusal

 @example
 ```ts
 const refused = isRefused({ refused: 'x' });
 ```
 */
function isRefused(answer: Answer,): answer is { readonly refused: string } {
  return 'refused' in answer;
}

/**
 Every call that reaches the system manager without saying `--user`, in every spelling the two tools accept.

 The doubled program name is the call a round's own script ran on 2026-11-29
 (`doc/troubleshooting/a-system-manager-request-that-needs-authorization-opens-a-password-dialog-on-the-owners-desktop.md`).
 */
const CALLS_THAT_REACH_THE_SYSTEM_MANAGER: readonly {
  readonly what: string;
  readonly program: 'systemctl' | 'systemd-run';
  readonly words: readonly string[];
}[] = [
  {
    what: 'a systemd-run that names no manager at all',
    program: 'systemd-run',
    words: ['--scope', '--slice=agent-work.slice', '--', 'podman', 'run', '--rm', 'the-image',],
  },
  {
    what: 'the doubled program name with its own --user, which is the outer call that asked the system manager',
    program: 'systemd-run',
    words: ['systemd-run', '--user', '--scope', '--expand-environment=no', '--', 'true',],
  },
  {
    what: 'the doubled program name of a systemctl call',
    program: 'systemd-run',
    words: ['/usr/bin/systemctl', '--user', 'start', 'a.service',],
  },
  {
    what: 'the last manager word winning, as it does in the tool',
    program: 'systemd-run',
    words: ['--user', '--system', '--scope', '--', 'true',],
  },
  {
    what: 'a machine named instead of this account, with --user after it',
    program: 'systemd-run',
    words: ['--machine=the-container', '--user', '--scope', '--', 'true',],
  },
  {
    what: 'a machine named by the short form, with its value attached',
    program: 'systemd-run',
    words: ['-Mthe-container', '--scope', '--', 'true',],
  },
  {
    what: 'a machine named by the short form, with its value in the next word',
    program: 'systemctl',
    words: ['-M', 'the-container', 'status', 'a.service',],
  },
  {
    what: 'a host named by its long form',
    program: 'systemctl',
    words: ['--host=somewhere', 'status', 'a.service',],
  },
  {
    what: 'a host named by its short form, inside a bundle of letters',
    program: 'systemctl',
    words: ['-qHsomewhere', 'status', 'a.service',],
  },
  {
    what: 'a capsule named instead of this machine',
    program: 'systemctl',
    words: ['--capsule=the-capsule', 'status', 'a.service',],
  },
  {
    what: 'a verb that signals a system unit, which is the 2026-11-22 request',
    program: 'systemctl',
    words: ['kill', '--signal=KILL', 'systemd-random-seed.service',],
  },
  {
    what: 'a verb after another option, which systemctl reads wherever it stands',
    program: 'systemctl',
    words: ['--no-pager', 'restart', 'a.service',],
  },
  {
    what: 'a verb before the option, which systemctl reads the same way',
    program: 'systemctl',
    words: ['start', '--quiet', 'a.service',],
  },
  {
    what: 'a system unit file changed, which reads no unit and asks the manager',
    program: 'systemctl',
    words: ['mask', 'a.service',],
  },
  {
    what: 'a transient unit of the system manager',
    program: 'systemd-run',
    words: ['--unit=pi-x', '--scope', '--', 'true',],
  },
  {
    what: 'the manager environment written',
    program: 'systemctl',
    words: ['set-environment', 'A=1',],
  },
  {
    what: 'an option this table cannot place, which may be one that picks a manager',
    program: 'systemd-run',
    words: ['--realm=somewhere', '--scope', '--', 'true',],
  },
  {
    what: 'a letter this table cannot place',
    program: 'systemctl',
    words: ['-Z', 'status', 'a.service',],
  },
];

/**
 Every call whose whole purpose is to end this machine.

 The four names are the links this machine has to `systemctl` (`ls -l /usr/bin/reboot`), so a typed word reaches the real tool under a
 name no other guard of this package stood in for. A `systemd-run` whose command word is one of them asks the manager to start that
 program, and the manager hands its own `PATH` to the unit rather than this run's.
 */
const CALLS_THAT_END_THE_MACHINE: readonly {
  readonly what: string;
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
}[] = [
  ...PROGRAMS_THAT_END_THE_MACHINE.map(function oneBareName(program,) {
    return {
      what: `\`${program}\` typed on its own`,
      program,
      words: [],
    };
  },),
  {
    what: '`reboot` with the argument a person types',
    program: 'reboot',
    words: ['now',],
  },
  {
    what: '`halt` with --force, which skips the manager only as root',
    program: 'halt',
    words: ['--force',],
  },
  {
    what: '`shutdown` in the shape its own page documents',
    program: 'shutdown',
    words: ['--reboot', 'now',],
  },
  {
    what: 'a systemd-run of reboot that says --user, whose unit gets the manager\'s PATH',
    program: 'systemd-run',
    words: ['--user', '--scope', 'reboot',],
  },
  {
    what: 'a systemd-run service of poweroff that says --user',
    program: 'systemd-run',
    words: ['--user', 'poweroff',],
  },
  {
    what: 'a systemd-run whose command word is an absolute path to reboot',
    program: 'systemd-run',
    words: ['--user', '--scope', '--', '/usr/bin/reboot',],
  },
];

/**
 Every `systemd-run` whose command word is a manager client of this guard: the unit is handed the manager's `PATH`, so the call
 inside it reaches the real tool, and a `--user` in front selects which manager starts the unit rather than which `PATH` the unit gets.

 Found by the control for `systemd-run --user -- systemctl suspend`, which a guard reading only the four names that end the machine let
 through.
 */
const CALL_COMMAND_WORDS_A_UNIT_GETS_A_PATH_FOR: readonly {
  readonly what: string;
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
}[] = [
  {
    what: 'a systemd-run of `systemctl suspend` through the -- separator',
    program: 'systemd-run',
    words: ['--user', '--', 'systemctl', 'suspend',],
  },
  {
    what: 'a systemd-run of an absolute path to `systemctl reboot`',
    program: 'systemd-run',
    words: ['--user', '--slice=agent-work.slice', '--', '/usr/bin/systemctl', 'reboot',],
  },
  {
    what: 'a systemd-run service of a `systemctl` call that says --user for itself',
    program: 'systemd-run',
    words: ['--user', 'systemctl', '--user', 'status', 'a.service',],
  },
];

/**
 The option words every `systemd-run --user` scope or unit carries in these lists, so a call whose own subject is another question
 still reaches the guard's decision about it.
 */
const REQUIRED_PROPERTY_WORDS: readonly string[] = [
  '--property=RuntimeMaxSec=60',
  '--property=MemoryMax=64M',
  '--property=CPUQuota=10%',
  '--property=TasksMax=16',
];

/**
 Every call that says `--user` and must run untouched, with the words exactly as they were given.
 */
const CALLS_THAT_RUN_UNTOUCHED: readonly {
  readonly what: string;
  readonly program: 'systemctl' | 'systemd-run';
  readonly words: readonly string[];
}[] = [
  {
    what: 'the call every command of a run is started with',
    program: 'systemd-run',
    words: [
      '--user',
      '--scope',
      '--slice=agent-work.slice',
      '--expand-environment=no',
      '-p',
      'MemoryMax=8G',
      '--property=CPUQuota=100%',
      '--property=TasksMax=256',
      '--property=RuntimeMaxSec=600',
      '--',
      'pants',
      '--no-pantsd',
      'export-codegen',
      '//:build',
    ],
  },
  {
    what: 'a user unit asked about',
    program: 'systemctl',
    words: ['--user', 'is-active', 'a.service',],
  },
  {
    what: 'a user unit frozen by the session that watches for runs',
    program: 'systemctl',
    words: ['--user', '--no-ask-password', 'freeze', 'run-p1-i2.scope',],
  },
  {
    what: 'the user manager asked about a system unit, which is a read either way',
    program: 'systemctl',
    words: ['--system', '--user', 'status', 'a.service',],
  },
  {
    what: 'a version printed, which opens no connection at all',
    program: 'systemctl',
    words: ['--version',],
  },
  {
    what: 'the help of a tool printed, which opens no connection at all',
    program: 'systemd-run',
    words: ['--help',],
  },
];

/**
 Every `systemd-run --user` call whose own words name no slice of their own, and which the guard therefore puts in the slice the
 polkit rule beside this package matches.

 The slice is `agent.slice` (`SLICE_WORD_OF_A_RUNS_UNIT`), and the word stands in front of the call's own words, so `systemd-run`
 reads it as an option of the call wherever the call's command word falls: a word after the command word belongs to that command,
 which is why the third row's own `--slice` is not the call's.
 */
const CALLS_THAT_GAIN_THE_SLICE_WORD: readonly {
  readonly what: string;
  readonly words: readonly string[];
}[] = [
  {
    what: 'a scope of a command, in the shape every command of a run is started with',
    words: ['--user', '--scope', '--expand-environment=no', ...REQUIRED_PROPERTY_WORDS, '--', 'pants', '--no-pantsd', 'export-codegen', '//package/x:build',],
  },
  {
    what: 'a service of a command word, with no -- separator in front of it',
    words: ['--user', ...REQUIRED_PROPERTY_WORDS, 'a-command',],
  },
  {
    what: 'a call whose command word is followed by a --slice of that command\'s own',
    words: ['--user', '--scope', ...REQUIRED_PROPERTY_WORDS, '--', 'a-command', '--slice=agent-work.slice',],
  },
];

/**
 Every `--user` call the guard hands the tool with its own words exactly, so that nothing of this change reaches a call that already
 says where its unit sits.

 `--slice-inherit` is the case no record decides: it names no slice, and the unit it starts is part of the slice the call itself runs
 in (`man systemd-run`), which is the slice of the run's own unit, under `agent.slice` already. The guard adds nothing there, and the
 control below holds that choice.
 */
const CALLS_THE_SLICE_WORD_LEAVES_ALONE: readonly {
  readonly what: string;
  readonly program: 'systemctl' | 'systemd-run';
  readonly words: readonly string[];
}[] = [
  {
    what: 'a call that names --slice=agent-work.slice, the slice every command of a run is started in',
    program: 'systemd-run',
    words: ['--user', '--scope', '--slice=agent-work.slice', ...REQUIRED_PROPERTY_WORDS, '--', 'pants', '--no-pantsd', 'export-codegen', '//package/x:build',],
  },
  {
    what: 'a call that names the slice in the word after --slice',
    program: 'systemd-run',
    words: ['--user', '--slice', 'agent-work.slice', '--scope', ...REQUIRED_PROPERTY_WORDS, '--', 'true',],
  },
  {
    what: 'a call that names --slice-inherit, which keeps the slice the call itself runs in',
    program: 'systemd-run',
    words: ['--user', '--slice-inherit', '--scope', ...REQUIRED_PROPERTY_WORDS, '--', 'true',],
  },
  {
    what: 'a systemctl that names --user, whose words are handed on because --slice is no option of that tool',
    program: 'systemctl',
    words: ['--user', 'is-active', 'a.service',],
  },
  {
    what: 'a version printed, which opens no connection and asks no manager for a unit',
    program: 'systemd-run',
    words: ['--version',],
  },
];

/**
 Every verb whose manager methods consult no polkit, each called without `--user` on a system unit.
 */
const CALLS_THAT_ONLY_READ_A_SYSTEM_UNIT: readonly {
  readonly verb: string;
  readonly words: readonly string[];
}[] = VERBS_OF_SYSTEMCTL_THAT_ONLY_READ.map(function oneCallPerVerb(verb,) {
  return {
    verb,
    words: [verb, 'a.service',],
  };
},);

await describe({
  name: '',
  children: [
    describe({
      name: decisionOfACallToTheSystemManager.name,
      children: [
        //region The calls that reach the system manager

        ...CALLS_THAT_REACH_THE_SYSTEM_MANAGER.map(function oneRefusedCall(one,) {
          return it({
            name: `refuses ${one.what}`,
            fn: async () => {
              /**
               What the guard answered this call with.
               */
              const answer = answerOf({ program: one.program, words: one.words, },);
              expect(isRefused(answer,),).toBe(true,);
              if (isRefused(answer,)) {
                expect(answer.refused,).toContain('is refused',);
                expect(answer.refused,).toContain('nothing was sent',);
                expect(answer.refused,).toContain('not from the service manager',);
                expect(answer.refused,).toContain('--user',);
              }
            },
          },);
        },),

        //endregion The calls that reach the system manager

        //region What the run is told

        it({
          name: 'names the call it refused, word for word',
          fn: async () => {
            /**
             What the guard answered the 2026-11-22 request with.
             */
            const answer = answerOf({
              program: 'systemctl',
              words: ['kill', '--signal=KILL', 'systemd-random-seed.service',],
            },);
            expect(isRefused(answer,),).toBe(true,);
            if (isRefused(answer,)) {
              expect(answer.refused,).toContain('`systemctl kill --signal=KILL systemd-random-seed.service`',);
            }
          },
        },),
        it({
          name: 'says the doubled program name is written once, and that a refusal is returned rather than repeated',
          fn: async () => {
            /**
             What the guard answered the 2026-11-29 call with.
             */
            const answer = answerOf({
              program: 'systemd-run',
              words: ['systemd-run', '--user', '--scope', '--expand-environment=no', '--', 'true',],
            },);
            expect(isRefused(answer,),).toBe(true,);
            if (isRefused(answer,)) {
              expect(answer.refused,).toContain('The program name is written once',);
              expect(answer.refused,).toContain('never try it again',);
              expect(answer.refused,).toContain('`systemd-run --user --scope -- <command>`',);
            }
          },
        },),
        it({
          name: 'says what to write instead of a verb that changes a system unit',
          fn: async () => {
            /**
             What the guard answered a restart of a system unit with.
             */
            const answer = answerOf({ program: 'systemctl', words: ['restart', 'a.service',], },);
            expect(isRefused(answer,),).toBe(true,);
            if (isRefused(answer,)) {
              expect(answer.refused,).toContain('`systemctl --user restart <unit this run started>`',);
              expect(answer.refused,).toContain('package/pi-shared/subagent-driver/README.md',);
            }
          },
        },),
        it({
          name: 'tells a refusal by this guard from a manager that was busy',
          fn: async () => {
            /**
             What the guard answered a call to another machine's manager with.
             */
            const answer = answerOf({ program: 'systemctl', words: ['--machine=x', 'status', 'a.service',], },);
            expect(isRefused(answer,),).toBe(true,);
            if (isRefused(answer,)) {
              expect(answer.refused,).toContain('not from the service manager',);
              expect(answer.refused,).toContain('rather than trying it again',);
              expect(answer.refused,).not.toContain('busy',);
            }
          },
        },),
        it({
          name: 'refuses with a status no verb of either tool returns',
          fn: async () => {
            expect(SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,).toBe(77,);
          },
        },),

        //endregion What the run is told

        //region The calls that end the machine

        ...CALLS_THAT_END_THE_MACHINE.map(function oneCallThatEndsIt(one,) {
          return it({
            name: `refuses ${one.what}`,
            fn: async () => {
              /**
               What the guard answered this call with.
               */
              const answer = answerOf({ program: one.program, words: one.words, },);
              expect(isRefused(answer,),).toBe(true,);
              if (isRefused(answer,)) {
                expect(answer.refused,).toContain('is refused',);
                expect(answer.refused,).toContain('nothing was sent',);
                expect(answer.refused,).toContain('power this machine off, reboot it, halt it or put it to sleep',);
                expect(answer.refused,).toContain('not from the service manager',);
              }
            },
          },);
        },),
        it({
          name: 'says which program was named, and that a restart is the owner\'s to decide',
          fn: async () => {
            /**
             What the guard answered a typed `reboot` with.
             */
            const answer = answerOf({ program: 'reboot', words: ['now',], },);
            expect(isRefused(answer,),).toBe(true,);
            if (isRefused(answer,)) {
              expect(answer.refused,).toContain('`reboot now`',);
              expect(answer.refused,).toContain('no run may power this machine off, reboot it, halt it or put it to sleep',);
              expect(answer.refused,).toContain('the owner decides',);
              // The reason a run may not do it is this machine's own record, so the sentence carries it rather than a rule number.
              expect(answer.refused,).toContain('permanently unreadable',);
            }
          },
        },),
        it({
          name: 'says the manager hands its own PATH to a unit, so a command word of reboot is not this run\'s link',
          fn: async () => {
            /**
             What the guard answered a doubled call of reboot with.
             */
            const answer = answerOf({ program: 'systemd-run', words: ['--user', '--scope', 'reboot',], },);
            expect(isRefused(answer,),).toBe(true,);
            if (isRefused(answer,)) {
              expect(answer.refused,).toContain('its command word `reboot`',);
              expect(answer.refused,).toContain('rather than this run\'s',);
            }
          },
        },),
        it({
          name: 'still runs a --user call of a power verb, which the tool refuses itself in user mode',
          fn: async () => {
            // `systemctl` answers every power verb in user mode with `Bad action for user mode.` before it opens a connection
            // (`src/systemctl/systemctl-start-special.c` at v262, `verb_start_system_special`), so refusing the call here would
            // only take a verb from a run that the tool never sends.
            expect(answerOf({ program: 'systemctl', words: ['--user', 'reboot',], },),).toStrictEqual({
              runs: ['systemctl', '--user', 'reboot',],
            },);
          },
        },),

        //endregion The calls that end the machine

        //region A command word a unit gets the manager's PATH for

        ...CALL_COMMAND_WORDS_A_UNIT_GETS_A_PATH_FOR.map(function oneUncoveredCommandWord(one,) {
          return it({
            name: `refuses ${one.what}`,
            fn: async () => {
              /**
               What the guard answered this call with.
               */
              const answer = answerOf({ program: one.program, words: one.words, },);
              expect(isRefused(answer,),).toBe(true,);
              if (isRefused(answer,)) {
                expect(answer.refused,).toContain('is refused',);
                expect(answer.refused,).toContain('nothing was sent',);
                expect(answer.refused,).toContain('rather than this run\'s',);
                expect(answer.refused,).toContain('not which `PATH` the unit gets',);
              }
            },
          },);
        },),

        //endregion A command word a unit gets the manager's PATH for

        //region The calls that run

        ...CALLS_THAT_RUN_UNTOUCHED.map(function oneUntouchedCall(one,) {
          return it({
            name: `runs ${one.what} untouched`,
            fn: async () => {
              expect(answerOf({ program: one.program, words: one.words, },),).toStrictEqual({
                runs: [one.program, ...one.words,],
              },);
            },
          },);
        },),

        //endregion The calls that run

        //region The slice a slice-less call's unit lands in

        ...CALLS_THAT_GAIN_THE_SLICE_WORD.map(function oneSliceLessCall(one,) {
          return it({
            name: `puts ${one.what} in agent.slice, with the call's own words after the slice word in their own order`,
            fn: async () => {
              expect(answerOf({ program: 'systemd-run', words: one.words, },),).toStrictEqual({
                runs: ['systemd-run', SLICE_WORD_OF_A_RUNS_UNIT, ...one.words,],
              },);
            },
          },);
        },),
        ...CALLS_THE_SLICE_WORD_LEAVES_ALONE.map(function oneCallThatSaysWhereItSits(one,) {
          return it({
            name: `hands ${one.what} its own words exactly`,
            fn: async () => {
              expect(answerOf({ program: one.program, words: one.words, },),).toStrictEqual({
                runs: [one.program, ...one.words,],
              },);
            },
          },);
        },),
        it({
          name: 'puts the slice word where systemd-run reads it as an option of the call, before its first standing word',
          fn: async () => {
            /**
             What the guard answered a scope of a command with.
             */
            const answer = answerOf({
              program: 'systemd-run',
              words: ['--user', '--scope', ...REQUIRED_PROPERTY_WORDS, '--', 'true',],
            },);
            expect(answer,).toStrictEqual({
              runs: ['systemd-run', SLICE_WORD_OF_A_RUNS_UNIT, '--user', '--scope', ...REQUIRED_PROPERTY_WORDS, '--', 'true',],
            },);
            if (!('runs' in answer)) {
              return;
            }
            // `systemd-run` stops at the first word that is not an option, so a word written as one is read as one wherever it stands
            // in front of the command word (`src/shared/options.c` at v262, `OPTION_PARSER_STOP_AT_FIRST_NONOPTION`).
            expect(answer.runs[1],).toBe(SLICE_WORD_OF_A_RUNS_UNIT,);
            expect(SLICE_WORD_OF_A_RUNS_UNIT.startsWith('--slice=',),).toBe(true,);
          },
        },),

        //endregion The slice a slice-less call's unit lands in

        //region The caps and deadline a scope or unit must carry

        ...REQUIRED_PROPERTIES_OF_A_UNIT.flatMap(function onePropertyEachWay(property,) {
          /**
           The value this test writes for one property, which only has to be non-empty and not `infinity`.
           */
          const value = (property.name === 'MemoryMax') ? '64M' : ((property.name === 'CPUQuota') ? '10%' : '16');
          /**
           Every spelling a caller can use to set this one property, each beside the other three properties set with the long form.
           */
          const spellings: readonly { readonly what: string; readonly words: readonly string[] }[] = [
            {
              what: `--property=${property.name}=`,
              words: [`--property=${property.name}=${value}`,],
            },
            {
              what: `--property ${property.name}=`,
              words: ['--property', `${property.name}=${value}`,],
            },
            {
              what: `-p ${property.name}=`,
              words: ['-p', `${property.name}=${value}`,],
            },
            {
              what: `-p${property.name}=`,
              words: [`-p${property.name}=${value}`,],
            },
            {
              what: `-qp${property.name}= in a bundle`,
              words: [`-qp${property.name}=${value}`,],
            },
            {
              what: `--prop=${property.name}= by its unique prefix`,
              words: [`--prop=${property.name}=${value}`,],
            },
            {
              what: `${property.name} given twice`,
              words: [`--property=${property.name}=1`, `-p${property.name}=${value}`,],
            },
          ];
          /**
           The other three required properties, each with its own valid value.
           */
          const theOthers = REQUIRED_PROPERTIES_OF_A_UNIT
            .filter(function notThisOne(one,) {
              return one.name !== property.name;
            },)
            .map(function wordOfAnother(other,) {
              const otherValue = (other.name === 'MemoryMax') ? '64M' : ((other.name === 'CPUQuota') ? '10%' : '16');
              return `--property=${other.name}=${otherValue}`;
            },);
          return [
            ...spellings.map(function oneSpelling(spelling,) {
              return it({
                name: `lets a call through when it sets ${property.name} as ${spelling.what}`,
                fn: async () => {
                  const answer = answerOf({
                    program: 'systemd-run',
                    words: ['--user', '--scope', '--slice=agent-work.slice', ...theOthers, ...spelling.words, '--', 'true',],
                  },);
                  expect(isRefused(answer,),).toBe(false,);
                  if (!isRefused(answer,)) {
                    expect(answer.runs,).toContain(`--slice=agent-work.slice`,);
                    expect(answer.runs.at(-1,),).toBe('true',);
                  }
                },
              },);
            },),
            it({
              name: `refuses a call with no ${property.name}, naming it on a line of its own and how to add it`,
              fn: async () => {
                const answer = answerOf({
                  program: 'systemd-run',
                  words: ['--user', '--scope', '--slice=agent-work.slice', ...theOthers, '--', 'true',],
                },);
                expect(isRefused(answer,),).toBe(true,);
                if (isRefused(answer,)) {
                  const lines = answer.refused.split('\n',);
                  const line = lines.find(function namesIt(one,) {
                    return one.includes(`\`${property.name}\` is missing`,);
                  },);
                  expect(line,).toBeDefined();
                  expect(line,).toContain(`--property=${property.name}=`,);
                }
              },
            }),
            it({
              name: `refuses a call that sets ${property.name} only after its command word, where it belongs to the command`,
              fn: async () => {
                const answer = answerOf({
                  program: 'systemd-run',
                  words: ['--user', '--scope', '--slice=agent-work.slice', ...theOthers, '--', 'true', `--property=${property.name}=${value}`,],
                },);
                expect(isRefused(answer,),).toBe(true,);
                if (isRefused(answer,)) {
                  expect(answer.refused,).toContain(`\`${property.name}\` is missing`,);
                }
              },
            }),
            it({
              name: `refuses a call whose last assignment of ${property.name} sets no limit`,
              fn: async () => {
                const answer = answerOf({
                  program: 'systemd-run',
                  words: ['--user', '--scope', '--slice=agent-work.slice', ...theOthers, `--property=${property.name}=${value}`, `--property=${property.name}=infinity`, '--', 'true',],
                },);
                expect(isRefused(answer,),).toBe(true,);
                if (isRefused(answer,)) {
                  expect(answer.refused,).toContain(`\`${property.name}\` is missing`,);
                }
              },
            }),
          ];
        },),

        //endregion The caps and deadline a scope or unit must carry

        //region Reads of a system unit

        ...CALLS_THAT_ONLY_READ_A_SYSTEM_UNIT.map(function oneReadCall(one,) {
          return it({
            name: `lets \`${one.verb}\` read a system unit, with --no-ask-password in force`,
            fn: async () => {
              expect(answerOf({ program: 'systemctl', words: one.words, },),).toStrictEqual({
                runs: ['systemctl', '--no-ask-password', ...one.words,],
              },);
            },
          },);
        },),

        //endregion Reads of a system unit

        //region The table itself

        it({
          name: 'holds --user, --system and --no-ask-password for both tools',
          fn: async () => {
            for (const options of [OPTIONS_OF_SYSTEMCTL, OPTIONS_OF_SYSTEMD_RUN,]) {
              /**
               The long names this table holds for one tool.
               */
              const longs = options.map(function longOf(row,) {
                return row.long ?? '';
              },);
              expect(longs,).toContain('user',);
              expect(longs,).toContain('system',);
              expect(longs,).toContain('no-ask-password',);
            }
          },
        },),
        it({
          name: 'holds no verb twice, and no verb that is not a word systemctl accepts',
          fn: async () => {
            expect(new Set(VERBS_OF_SYSTEMCTL_THAT_ONLY_READ,).size,).toBe(VERBS_OF_SYSTEMCTL_THAT_ONLY_READ.length,);
            /**
             The verbs written with something a verb is never written with: a capital, a digit, a space or a leading dash.
             */
            const notAVerb = VERBS_OF_SYSTEMCTL_THAT_ONLY_READ.filter(function writtenOtherwise(verb,) {
              return !isALowercaseVerb({ verb, },);
            },);
            expect(notAVerb,).toStrictEqual([],);
          },
        },),
        it({
          name: 'reads the word after --output as that option\'s value, not as a scope',
          fn: async () => {
            expect(answerOf({ program: 'systemctl', words: ['--output', '--user', 'status', 'a.service',], },),).toStrictEqual({
              runs: ['systemctl', '--no-ask-password', '--output', '--user', 'status', 'a.service',],
            },);
          },
        },),
        it({
          name: 'refuses a verb this table does not know as a read',
          fn: async () => {
            /**
             What the guard answered a verb no systemctl of this machine has with.
             */
            const answer = answerOf({ program: 'systemctl', words: ['frobnicate', 'a.service',], },);
            expect(isRefused(answer,),).toBe(true,);
          },
        },),

        //endregion The table itself
      ],
    },),
  ],
},);
