/**
 One whole rented gate call driven against the package's stand-in `mvm`, and the machine's own files that call reads.

 A rented gate's call is `main` in `bin/native-rented-gate.ts`: it makes a machine, prepares it, pushes this worktree's
 snapshot, runs the script there and reads the files the script left. Against `bin/stand-in-mvm-for-tests.ts` the
 provider, the machine and the network are all a fixture, and the four files the call reads are the text a case hands over:
 the gate's own log, the checks' log, the samples and the timeline. The log the script streams is not one of them, because
 its name carries the call's own token, which a case cannot know; the stand-in answers a page of a log its folder holds
 none of with the status line a script that ended zero writes, so the machine's own script ends zero in every case here and
 what a case decides is what the checks' log says.

 One call costs this host the worktree's snapshot, about twenty seconds, so a file of cases drives one call and every other
 rule is measured through the functions the call reads it with (`checksAnswerLinesOf`, `gateVerdictOf`,
 `gateStatusLineOf`). The module's name carries `stand-in-mvm` because that is what
 `e2e/a-check-that-reaches-a-stand-in-mvm-writes-under-no-watched-home.unit.test.ts` reads a check's text for: a case file
 that imports this one is started by that control with a home of its own and a minute's bound, which is the guarantee every
 check reaching a stand-in `mvm` has.

 The lines a case's files hold are written the way the machine's own producers write them
 (`bin/native-rented-gate-script.ts`): `<the machine's epoch second> <the line>` for a log, one such line per check mark,
 `GATE-END=<status>` for the line the script stamps after the gate's program answered, and `DONE=<status>` for the status
 line the detached launcher appends to the log it streams. The epoch seconds here are made up, because they stand for no
 program's output: they are a clock, and a reader only orders lines by them.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  checkSourceNameOf,
  RENTED_GATE_CHECK_TASKS,
} from './native-rented-gate-script.ts';
import {
  createMvmStandIn,
  runAStandInDriver,
  type StandInAnswer,
} from './stand-in-mvm-for-tests.ts';
import { writeStandInNodePrograms } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

//region The fixture's own words

/**
 The round's own prefix a case's call gives its machine, which is no constant of any source file.
 */
const CALL_PREFIX = 'zc-';

/**
 The machine a case's call names, which begins with {@link CALL_PREFIX}.
 */
const CALL_NAME = 'zc-r1';

/**
 The word the machine's own step line begins with, written by the producer that runs the four controls outside the
 containers (`bin/native-rented-gate-pid-namespace-controls.ts`, `CONTROLS_RAN_MARK`).
 */
const CONTROLS_RAN_LINE = 'PID NAMESPACE CONTROLS RAN: 4 of 4';

/**
 The mark the machine's script stamps after the gate's program answered, followed by the status it exited with
 (`GATE_END_MARK`, `bin/native-rented-gate-script.ts`).
 */
const GATE_END_MARK = 'GATE-END=';

/**
 The first epoch second a case's fixture log is stamped with, which stands for the machine's own clock and no program's
 output.
 */
const FIRST_STAMP_SECONDS = 1_796_091_000;

/**
 The kernel release the stand-in machine answers `uname --kernel-release` with, which the gate's own line prints.

 It is the release the catalogue's `Ubuntu 26.04` booted on 2026-12-02
 (`doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md`), and no claim about a real machine rests on a
 case that reads it.
 */
const STAND_IN_KERNEL_RELEASE = '7.0.0-28-generic';

/**
 The memory in use one sample of the fixture's samples file reports, in MiB, which is the figure the report prints.

 The number stands for no machine's reading: it is a value the sampler could have written, and a case reads the report's
 line only to see that the file was read at all.
 */
const SAMPLED_MEMORY_IN_USE_MIB = 8_166;

/**
 How many seconds after the first stamp the gate's own step is marked as ended, which the timeline's last mark is.
 */
const SECONDS_THE_GATE_TAKES = 4;

/**
 How many seconds after the first stamp the sample of the machine's memory is taken.
 */
const SECONDS_BEFORE_THE_SAMPLE = 1;

/**
 How many seconds after the first stamp each check's own mark is written.
 */
const SECONDS_BEFORE_A_CHECK_ANSWERS = 5;

/**
 The program a case runs to make one whole gate call, as `pants --no-pantsd run //package/git-policy/cli:native.rented.gate` makes it.

 The call names the archive commit source that the package's other rented-gate fixtures name: this fixture's stand-in
 Git answers only the tracked-path question the archive makes and refuses every other question, so the call's own remote
 query would stop it before the gate's verdict is read.
 */
const gateCallDriverProgram = `
const { main } = await import(process.env.RENTED_GATE_URL)
try {
  process.exitCode = await main({
    argv: process.env.CALL_WORDS.split(' '),
    commitSource: { kind: 'push', reason: 'this fixture names its own commit source' },
  })
} catch (error) {
  process.stderr.write('refusal ' + String(error.name) + ': ' + String(error.message) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

//endregion The fixture's own words

//region The stand-in `git`

/**
 The paths the stand-in `git` answers `ls-files --cached` with, which both trees a case's call runs in hold.

 A call reads the worktree's tracked paths to make the archive it pushes, and the real `git ls-files --cached` answers
 with thousands of them here. The archive reaches no machine in these cases, because the stand-in `mvm`'s `push` answers
 and copies nothing, so the list needs only to name a path both trees hold: this worktree, and a rented machine's tree,
 which a gate call unpacks from the worktree's tracked files and which is no checkout at all. There the real Git refuses
 (`fatal: not a git repository`), which is the state these cases met on the gate after `0.6.1-alpha.64`
 (`doc/the-stand-in-programs-the-tests-write-2026-12-07.md`, "The five cases that needed a checkout").
 */
const STAND_IN_GIT_TRACKED_NAMES: readonly string[] = [
  'package/git-policy/cli/package.json',
];

/**
 The program written as `<programs>/git`: it answers the one question a rented gate call asks the real Git, and refuses
 every other question by name, so a call that asked something new is read as refused rather than answered.
 */
const standInGitProgram = `
const names = ${JSON.stringify(STAND_IN_GIT_TRACKED_NAMES)}
const args = process.argv.slice(2)

if (args.includes('ls-files')) {
  process.stdout.write(names.join(String.fromCharCode(10)) + String.fromCharCode(10))
} else {
  process.stderr.write('the stand-in git answers ls-files and was asked ' + JSON.stringify(args) + String.fromCharCode(10))
  process.exitCode = 1
}
`;

//endregion The stand-in `git`

//region The machine's own files

/**
 What a case writes for a check that never answered, which is no status a producer could answer with.
 */
export const NO_ANSWER = 'no-answer';

/**
 What one check answered in a case: its status, or {@link NO_ANSWER}.
 */
export type CheckStatus = number | typeof NO_ANSWER;

/**
 One file the machine holds, which the call reads by its base name.

 @param name - the file's base name inside the machine's log folder

 @param text - the whole text the machine holds of it
 */
type MachineFile = {
  /**
   The file's base name, which is what the call's read of it asks for.
   */
  readonly name: string;
  /**
   The file's whole text.
   */
  readonly text: string;
};

/**
 One line of a fixture's log, stamped the way the machine's filter stamps it.

 @param line - the line the producer wrote

 @param secondsAfterTheFirst - how many seconds after {@link FIRST_STAMP_SECONDS} the machine wrote it

 @returns the line as the log holds it

 @example
 ```ts
 stamped({ line: 'stage suite: 946 s, status 0', secondsAfterTheFirst: 3 });
 ```
 */
export function stamped({
  line,
  secondsAfterTheFirst,
}: {
  readonly line: string;
  readonly secondsAfterTheFirst: number;
},): string {
  return `${String(FIRST_STAMP_SECONDS + secondsAfterTheFirst,)} ${line}`;
}

/**
 The checks' log of a run whose three checks answered the statuses a case gives, in the script's own order.

 @param statuses - what `test.unit`, `lint.types` and `lint.oxlint` answered, in that order; {@link NO_ANSWER} leaves that
   check's mark out, which is a check that left no answer

 @returns the log's whole text

 @example
 ```ts
 checksLogOf({ statuses: [0, 0, 0] });
 ```
 */
export function checksLogOf({ statuses }: { readonly statuses: readonly CheckStatus[]; },): string {
  return [
    ...RENTED_GATE_CHECK_TASKS.flatMap(function answered(
      task: string,
      at: number,
    ): readonly string[] {
      /**
       What this check answered, absent for a check the case leaves without an answer.
       */
      const status = statuses[at];
      if ((status === undefined) || (status === NO_ANSWER))
        return [];
      return [
        stamped({
          line: `CHECKS-END: ${checkSourceNameOf({ task, },)} ${String(status,)}`,
          secondsAfterTheFirst: SECONDS_BEFORE_A_CHECK_ANSWERS,
        }),
      ];
    },),
    '',
  ].join('\n',);
}

/**
 A gate's own log for a run that finished, whose own program answered the status the case gives.

 @param gateStatus - the status the gate's program ended with, which its end mark carries

 @param controlsRan - whether the log carries the four controls' count line

 @returns the log's whole text

 @example
 ```ts
 const log = gateLogOf({ gateStatus: 1, controlsRan: true });
 ```
 */
export function gateLogOf({
  gateStatus,
  controlsRan,
}: {
  readonly gateStatus: number;
  readonly controlsRan: boolean;
},): string {
  return [
    ...(controlsRan
      ? [
        stamped({
          line: CONTROLS_RAN_LINE,
          secondsAfterTheFirst: 1,
        }),
      ]
      : []),
    stamped({
      line: 'stage clippy: 62 s, status 0',
      secondsAfterTheFirst: 3,
    }),
    stamped({
      line: `${GATE_END_MARK}${String(gateStatus,)}`,
      secondsAfterTheFirst: SECONDS_THE_GATE_TAKES,
    }),
    '',
  ].join('\n',);
}

//endregion The machine's own files

//region One whole call

/**
 The answers the stand-in gives for the calls a gate makes, in the order the call makes them.

 The three `mvm exec` answers are the two preparations' launchers and the machine's own `uname --kernel-release`; the
 queue's last answer repeats for any call after them, which is the gate script's own launcher. Every other read a call
 makes is answered from the fixture's own folder (`standInMachineFilesVariable`, `bin/stand-in-mvm-for-tests.ts`), so no
 case depends on the order those reads take.

 @returns the fixture's answers

 @example
 ```ts
 const answers = machineAnswersOf();
 ```
 */
function machineAnswersOf(): Readonly<Record<string, readonly StandInAnswer[]>> {
  return {
    list: [
      {
        status: 0,
        stdout: '',
      },
    ],
    push: [
      {
        status: 0,
      },
    ],
    exec: [
      {
        status: 0,
      },
      {
        status: 0,
      },
      {
        status: 0,
        stdout: `${STAND_IN_KERNEL_RELEASE}\n`,
      },
    ],
  };
}

/**
 One whole rented gate call, against a machine whose own files a case hands over.

 @param step - the step the call names, which is `gate` for a whole gate and `checks` for the checks alone

 @param gateLog - the gate's own log, as the machine wrote it; empty for a call that ran no gate

 @param checksLog - the checks' own log, as the machine wrote it

 @returns what the child wrote, its exit status among it

 @example
 ```ts
 const call = await runARentedGateCall({ step: 'gate', gateLog, checksLog });
 ```
 */
export async function runARentedGateCall({
  step,
  gateLog,
  checksLog,
}: {
  readonly step: 'gate' | 'checks';
  readonly gateLog: string;
  readonly checksLog: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The stand-in machine of this case, whose folder answers every file the call reads.
   */
  await using machine = await createMvmStandIn({ answers: machineAnswersOf(), },);
  /**
   The stand-in `git` beside the stand-in `mvm`: the call reads the worktree's tracked paths to make the archive it
   pushes, and a machine's tree is no checkout to read them from.
   */
  await writeStandInNodePrograms({
    folder: machine.programsDirectory,
    programs: { git: standInGitProgram, },
  },);
  /**
   The four files the machine holds, each with the name the call reads it by.
   */
  const files: readonly MachineFile[] = [
    {
      name: 'rented-gate.log',
      text: gateLog,
    },
    {
      name: 'rented-checks.log',
      text: checksLog,
    },
    {
      name: 'rented-samples.txt',
      text: `${String(FIRST_STAMP_SECONDS + SECONDS_BEFORE_THE_SAMPLE,)} ${String(SAMPLED_MEMORY_IN_USE_MIB,)} \n`,
    },
    {
      name: 'rented-timeline.log',
      text: `${stamped({
        line: 'gate-start',
        secondsAfterTheFirst: 0,
      },)}\n${stamped({
        line: 'gate-status',
        secondsAfterTheFirst: SECONDS_THE_GATE_TAKES,
      },)}\n`,
    },
  ];
  await Promise.all(files.map(async function writeOne(file: MachineFile,): Promise<void> {
    await writeFile(
      join(
        machine.machineFiles,
        file.name,
      ),
      file.text,
    );
  },),);
  return await runAStandInDriver({
    program: gateCallDriverProgram,
    standIn: machine,
    variables: {
      RENTED_GATE_URL: `file://${join(
        import.meta.dirname,
        'native-rented-gate.ts',
      )}`,
      CALL_WORDS: `--prefix ${CALL_PREFIX} ${step} ${CALL_NAME}`,
    },
  },);
}

//endregion One whole call
