/**
 The words a rented gate runs, held to the two local tasks they repeat, and the clock every line of its log carries.

 The claim is the same one `native-rented-machine-command.unit.test.ts` makes for the four everyday actions: a gate run on
 a rented machine runs what the workstation's own target runs. The gate's words are read out of this package's committed
 `BUILD` targets here and compared with the record the script builds its shell line from, so a target that moves makes
 this file fail instead of letting the machine check something the workstation does not.

 Two more things this file holds, each for a rule of the repository's:

 - every deletion the script runs names its path literally, because an empty variable widens what gets deleted
   (`AGENTS.md`, rule `RLW`);
 - the script reads the gate's status through `pipefail`, never through `${PIPESTATUS[0]}`.

 The clock the reader needs is held here too: every line of the gate's own stream is stamped with the machine's epoch
 second and flushed, because a filter that buffered would leave the follower's pages behind the run it follows.

 One control here runs what the helper builds rather than reading it: the checks script's own check lines, in a folder of
 the control's own, with each check's command replaced by a stand-in this control writes, so the mark a red check writes
 is measured and not only asserted in the script's text. Three checks run in it, two failing and one passing, which is
 the shape a rented machine's call had on 2026-12-04: the passing check's mark was written and each failing check's was
 lost, and the call's own summary then named two checks of three.

 Unapproved and non-final: the owner declares completion.
 */
import {
  spawnSync,
} from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  join,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ACCOUNT_WORDS,
  CHECK_END_MARK,
  CHECK_PROGRAM_WORDS,
  checkSourceNameOf,
  checksScriptOf,
  lineAsTheAccount,
  RENTED_GATE_CHECK_TASKS,
  GATE_END_MARK,
  GATE_PROGRAM_WORDS,
  gateScriptOf,
  RENTED_GATE_CHECKS_LOG,
  RENTED_GATE_LOG,
  RENTED_GATE_SAMPLES_FILE,
  RENTED_GATE_TIMELINE,
} from './native-rented-gate-script.ts';
import {
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';
import {
  RENTED_MACHINE_ACCOUNT,
} from './native-rented-machine-prepare.ts';
import {
  checksAnswerLinesOf,
} from './native-rented-gate-verdict.ts';

/**
 This package's folder, found from this file so the test reads the manifest beside it wherever it is started.
 */
const packageDirectory = resolve(
  import.meta.dirname,
  '..',
);

/**
 The deadline the scripts are built with here, which every refusal-free case shares.
 */
const deadlineSeconds = 900;

/**
 The archive one call pushes into the machine's shared folder, which the scripts lay the tree down from.
 */
const checksArchivePath = '/mnt/shared/gate-subject.tar.gz';

/**
 The gate's script, as the checks a document holds it to read it.
 */
const gateScript = gateScriptOf({
  archivePath: '/mnt/shared/subject.tar.gz',
  checksDeadlineSeconds: deadlineSeconds,
},);

/**
 The checks' script, as the checks a document holds it to read it.
 */
const checksScript = checksScriptOf({
  archivePath: checksArchivePath,
  checksDeadlineSeconds: deadlineSeconds,
},);

/**
 Where the fixture of the control below writes its folder: never the system temporary directory, whose backing device is
 unknowable (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 How long the fixture's three stand-in checks may take, in milliseconds.

 Each one is a shell printing one line and exiting, which answers in milliseconds, so this is a deadline and not a
 measurement (`AGENTS.md`'s rule that nothing waits forever).
 */
const standInDeadlineMilliseconds = 60_000;

/**
 The status a call of the checks ends with when one check wrote no mark saying it passed, which is the script's own
 read-back answering red.
 */
const statusOfACallWithARedCheck = 1;

/**
 The status one failing stand-in check ends with, which is no status another stand-in or a pass could be mistaken for: a
 mark that printed the subshell's own last status rather than the check's would not print this one.
 */
const ownStatusOfAFailingCheck = 7;

/**
 The status the other failing stand-in check ends with, which is the status `lint.oxlint` answered the rented machine of
 2026-12-04 with: one warning, and the task's own line red.
 */
const statusOfAWarning = 1;

/**
 What one check is stood in for by: the words the fixture runs where the check's own command stands, and the status
 those words end with.
 */
type StandInCheck = {
  readonly words: string;
  readonly status: number;
};

/**
 The stand-ins, one per check task, keyed by the task's own full name, which is the word the script's line holds.

 Two fail and one passes: a control in which every check passed could not show that a failing check writes its mark.
 */
const standInByTask: ReadonlyMap<string, StandInCheck> = new Map([
  [
    '//package/git-policy/cli:test.unit',
    {
      words: `sh -c 'printf "%s\\n" "a stand-in test that fails"; exit ${String(ownStatusOfAFailingCheck,)}'`,
      status: ownStatusOfAFailingCheck,
    },
  ],
  [
    '//package/git-policy/cli:lint.types',
    {
      words: `sh -c 'printf "%s\\n" "a stand-in type check that passes"'`,
      status: 0,
    },
  ],
  [
    '//package/git-policy/cli:lint.oxlint',
    {
      words: `sh -c 'printf "%s\\n" "a stand-in lint that warns"; exit ${String(statusOfAWarning,)}'`,
      status: statusOfAWarning,
    },
  ],
],);

/**
 One line of the checks script, found by the words it begins with.

 @param begins - the words the line begins with

 @returns the line itself

 @throws Error when the script holds no such line, which is a control that would otherwise measure nothing
 */
function lineBeginningWith({ begins, }: { readonly begins: string; },): string {
  /**
   The script's own line that begins with those words.
   */
  const found = checksScript.split('\n',)
    .find(function beginsWith(line: string,): boolean {
      return line.startsWith(begins,);
    },);
  if (found === undefined)
    throw new Error(`the checks script holds no line beginning ${begins}`,);
  return found;
}

/**
 The script the control runs: the checks script's own lines for its three checks, with the machine's own places pointed
 at a folder of the control's and each check's command replaced by that check's stand-in.

 Two things the lines carry are taken out with their reason: `runuser --user <account> --` is a privilege a workstation
 has not, and `timeout <the deadline>` wraps a stand-in that ends at once. What the control measures is the shape around
 them, which is the shell the machine runs: the subshell, the `pipefail` it sets, the pipeline, and the mark after it.
 The account's own words are asserted in the script's text by the cases above.

 @param folder - the control's own folder, where the fixture's log and script stand

 @returns the script, one line per step

 @example
 ```ts
 const text = fixtureScriptOf({ folder: '~/temp/agent/gate-script-check-marks-1' });
 ```
 */
function fixtureScriptOf({ folder, }: { readonly folder: string; },): string {
  /**
   The log the fixture's checks write, which is where the script's own constant points on the machine.
   */
  const logPath = join(folder, 'checks.log',);
  /**
   Every line of the checks script that starts one check, which is the helper's own line.
   */
  const checkLines = checksScript.split('\n',)
    .filter(function startsOneCheck(line: string,): boolean {
      return line.startsWith('( set -o pipefail',);
    },);
  if (checkLines.length !== standInByTask.size)
    throw new Error(`the checks script starts ${String(checkLines.length,)} checks, and this control stands in for ${String(standInByTask.size,)}`,);
  /**
   The steps that run before the checks: the log's truncation and the list the check numbers are appended to.
   */
  const beforeTheChecks = [
    lineBeginningWith({ begins: `: > ${RENTED_GATE_CHECKS_LOG}`, },),
    lineBeginningWith({ begins: "checks_process=''", },),
  ];
  /**
   The steps that run after them: the wait, the read-back of each check's mark, and the status the call ends with.
   */
  const afterTheChecks = [
    lineBeginningWith({ begins: 'for checks_pid in $checks_process', },),
    lineBeginningWith({ begins: 'checks_failed=', },),
    ...checksScript.split('\n',)
      .filter(function isAReadBack(line: string,): boolean {
        return line.startsWith('if ! grep --quiet',);
      },),
    lineBeginningWith({ begins: 'exit "$checks_failed"', },),
  ];
  /**
   Each check's own line, with the folder and the stand-in named above.
   */
  const checkedLines = checkLines.map(function standsInForOneCheck(line: string,): string {
    /**
     The task this line runs, which is the task's full name the line holds.
     */
    const task = [...standInByTask.keys(),]
      .find(function namedInTheLine(name: string,): boolean {
        return line.includes(`'${name}'`,);
      },);
    if (task === undefined)
      throw new Error('a check line names no task this control stands in for',);
    /**
     The stand-in for that check.
     */
    const standIn = standInByTask.get(task,);
    if (standIn === undefined)
      throw new Error(`this control stands in for no check named ${task}`,);
    /**
     The words one check is started by on the machine: the account's own words, the deadline, and the task's command.
     */
    const machineWords = `${ACCOUNT_WORDS.join(' ',)} timeout ${String(deadlineSeconds,)} ${[...CHECK_PROGRAM_WORDS, task,].map(function quoted(word: string,): string {
      return `'${word}'`;
    },)
      .join(' ',)}`;
    /**
     The line with the control's folder in the place of the machine's tree and the stand-in in the place of the check.
     */
    const rewritten = line
      .replace(`cd '${RENTED_REPOSITORY_DIR}'`, `cd '${folder}'`,)
      .replace(machineWords, standIn.words,);
    if (!rewritten.includes(standIn.words,))
      throw new Error(`this control could not put its stand-in into the check line it reads: ${line}`,);
    return rewritten;
  },);
  return [
    '#!/usr/bin/env bash',
    "# Built out of checksScriptOf by the control beside it, so the shape measured is the helper's own.",
    'set -eu',
    ...beforeTheChecks,
    ...checkedLines,
    ...afterTheChecks,
    '',
  ].map(function pointsAtTheFixturesFolder(line: string,): string {
    return line.replaceAll(RENTED_GATE_CHECKS_LOG, logPath,);
  },)
    .join('\n',);
}

/**
 The `args` a committed Pants target in this package's `BUILD` runs with, read out of the file's own text.

 @param target - the target's own name, as the `name=` field spells it

 @returns every argument word the target's `args` list holds, in order

 @example
 ```ts
 await targetArgsOf({ target: '_native.test.container_step_1' }); // ['bin/test-native-container.ts']
 ```
 */
async function targetArgsOf({ target, }: { readonly target: string; },): Promise<readonly string[]> {
  /**
   The committed target file's own text.
   */
  const manifest = await readFile(
    resolve(
      packageDirectory,
      'BUILD',
    ),
    'utf8',
  );
  /**
   Every line of the target file, so a target's block is found by its own name line.
   */
  const lines = manifest.split('\n',);
  /**
   The line the target's name stands on.
   */
  const nameLine = lines.findIndex(function names(line: string,): boolean {
    return line.trim() === `name="${target}",`;
  },);
  if (nameLine === (-1))
    throw new Error(`BUILD holds no target named ${target}`);
  /**
   The target's own lines, which end at the closing parenthesis.
   */
  const afterName = lines.slice(nameLine + 1,);
  const close = afterName.indexOf(')',);
  /**
   The target's `args` line, which is the first of its lines that begins with it.
   */
  const argsLine = afterName.slice(
    0,
    (close === (-1)) ? afterName.length : close,
  )
    .find(function hasArgs(line: string,): boolean {
      return line.startsWith('    args=',);
    },);
  if (argsLine === undefined)
    throw new Error(`the target ${target} has no args line`);
  /**
   The args list's own text, which is valid JSON after the trailing comma.
   */
  const rawArgs = argsLine.slice(argsLine.indexOf('args=') + 'args='.length).trim();
  const argsText = rawArgs.endsWith(',') ? rawArgs.slice(0, -1) : rawArgs;
  return JSON.parse(argsText,) as readonly string[];
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the words a rented gate runs',
      children: [
        it({
          name: 'runs the steps the workstation\'s gate program runs, module for module',
          fn: async () => {
            /**
             The workstation's own gate program, whose four steps this run repeats on a machine with no unit around it.
             */
            const workstation = await readFile(
              resolve(
                packageDirectory,
                'bin',
                'test-native-container.ts',
              ),
              'utf8',
            );
            /**
             The rented program, which is the second step of `native:test:container` for a machine that has no unit, with
             the module that holds its two image builds and its container bounds.
             */
            const rented = (await Promise.all(['native-rented-gate-program.ts', 'native-rented-gate-images.ts',].map(
              async function textOf(name: string,): Promise<string> {
                return await readFile(
                  resolve(
                    packageDirectory,
                    'bin',
                    name,
                  ),
                  'utf8',
                );
              },
            ),)).join('\n',);
            /**
             Every module one of the two reads its steps from, which both must name: a step the workstation's gate takes
             and the rented one does not is a gate that checks something else.
             */
            const stepModules = [
              'native-test-base.ts',
              'native-test-containerfile.ts',
              'native-gate-clippy-toolchain.ts',
              'native-gate-container-limits.ts',
              'native-gate-fixture-root.ts',
              'native-gate-syscall-profile.ts',
            ];
            for (const module of stepModules) {
              expect(workstation,).toContain(module,);
              expect(rented,).toContain(module,);
            }
            /**
             The gate's own program on the workstation, which is the Rust port of the script read here.
             */
            const taskWords = await targetArgsOf({ target: '_native.test.container_step_1', },);
            expect(taskWords,).toContain('run_test_container',);
          },
        },),
        it({
          name: 'runs the three check tasks the package\'s own checks runner starts, one process each',
          fn: async () => {
            /**
             The three tasks `native:ts-checks` starts by default, read from the module that records them.
             */
            const recorded = await readFile(
              resolve(
                packageDirectory,
                'bin',
                'native-check-answers.ts',
              ),
              'utf8',
            );
            for (const task of RENTED_GATE_CHECK_TASKS) {
              expect(recorded,).toContain(task,);
              expect(checksScript,).toContain(task,);
            }
            expect(checksScript,).toContain(`'${CHECK_PROGRAM_WORDS.join("' '",)}'`,);
          },
        },),
        it({
          name: 'runs the gate from the crate\'s own folder, as the task does',
          fn: async () => {
            expect(gateScript,).toContain(`cd '${RENTED_REPOSITORY_DIR}/package/git-policy/cli'`,);
            expect(gateScript,).toContain(`'node' 'bin/native-rented-gate-program.ts'`,);
          },
        },),
        it({
          name: 'lays its own tree down before moving into it, so no gate call is needed first',
          fn: async () => {
            /**
             The four lines the gate's script replaces the tree with, which the checks' script runs too: root removes the
             folder and makes it, the folder is handed to the account, and the account unpacks the archive into it.
             */
            const unpackLines = [
              `rm --recursive --force ${RENTED_REPOSITORY_DIR}`,
              `mkdir --parents ${RENTED_REPOSITORY_DIR}`,
              `chown ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_REPOSITORY_DIR}`,
              lineAsTheAccount({
                line: `tar --extract --gzip --file '${checksArchivePath}' --directory ${RENTED_REPOSITORY_DIR}`,
              },),
            ];
            for (const line of unpackLines)
              expect(checksScript,).toContain(line,);
            /**
             Where the tree is laid down, where the install runs and where the checks start.
             */
            const unpackedAt = checksScript.indexOf(`rm --recursive --force ${RENTED_REPOSITORY_DIR}`,);
            const installAt = checksScript.indexOf('pnpm install --frozen-lockfile',);
            const startedAt = checksScript.indexOf(CHECK_END_MARK,);
            expect(installAt,).toBeGreaterThan(unpackedAt,);
            expect(startedAt,).toBeGreaterThan(installAt,);
          },
        },),
        it({
          name: 'starts every check in the repository\'s own folder, under the deadline it was given',
          fn: async () => {
            expect(checksScript,).toContain(`cd '${RENTED_REPOSITORY_DIR}'`,);
            expect(checksScript,).toContain(`timeout ${String(deadlineSeconds,)}`,);
            expect(checksScript,).toContain(CHECK_END_MARK,);
          },
        },),
        it({
          name: 'hands the account its own tree, its dependencies and its registry, and keeps only the engine for root',
          fn: async () => {
            /**
             Every piece of work the account's own builds and checks do on this machine, named by the words that begin it.
             */
            const theAccountsWork = [
              'tar --extract --gzip --file',
              'pnpm install --frozen-lockfile',
              'cargo fetch --locked',
              'cargo fetch --locked --manifest-path ../cli.fuzz/Cargo.toml',
              `'${CHECK_PROGRAM_WORDS.join("' '",)}'`,
            ];
            for (const work of theAccountsWork) {
              /**
               The script's own lines that hold this work.
               */
              const written = gateScript.split('\n',)
                .filter(function holds(line: string,): boolean {
                  return line.includes(work,);
                },);
              expect(written.length,).toBeGreaterThan(0,);
              for (const line of written) {
                /**
                 Where the account's own words stand, and where the work stands, in that line.
                 */
                const accountAt = line.indexOf('runuser --user ubuntu -- ',);
                expect(accountAt,).not.toBe(-1,);
                expect(accountAt,).toBeLessThan(line.indexOf(work,),);
              }
            }
            /**
             The line that runs the gate's own program, which starts the container engine and stays root.
             */
            const theProgram = gateScript.split('\n',)
              .filter(function runsTheProgram(line: string,): boolean {
                return line.includes('bin/native-rented-gate-program.ts',);
              },);
            expect(theProgram,).toHaveLength(1,);
            expect(theProgram[0],).not.toContain('runuser',);
            /**
             The tree's own folder is the account's before anything is unpacked into it, or the account cannot write there.
             */
            const ownership = gateScript.split('\n',)
              .find(function namesTheFoldersOwner(line: string,): boolean {
                return line.startsWith('chown ',) && line.includes(RENTED_REPOSITORY_DIR,);
              },);
            expect(ownership,).toBeDefined();
            expect(ownership,).toContain('ubuntu:ubuntu',);
          },
        }),
        it({
          name: 'hands the account its own tree, its dependencies and the three checks, as the gate\'s own script does',
          fn: async () => {
            /**
             Every piece of work the account's own checks do on this machine, named by the words that begin it: the
             unpack that fills the tree, the install that gives it the workspace's dependencies, and each of the three
             checks. Root preparing any of them leaves files under the account's home that its own tools cannot write,
             which is the refusal a fresh machine met (`~/.local/state/mise/trusted-configs`, `Permission denied`).
             */
            const theAccountsWork = [
              'tar --extract --gzip --file',
              'pnpm install --frozen-lockfile',
              `'${CHECK_PROGRAM_WORDS.join("' '",)}'`,
            ];
            /**
             The words every account-started line of the checks' script begins with.
             */
            const accountWords = `${ACCOUNT_WORDS.join(' ',)} `;
            for (const work of theAccountsWork) {
              /**
               The checks script's own lines that hold this work.
               */
              const written = checksScript.split('\n',)
                .filter(function holds(line: string,): boolean {
                  return line.includes(work,);
                },);
              expect(written.length,).toBeGreaterThan(0,);
              for (const line of written) {
                /**
                 Where the account's own words stand, and where the work stands, in that line.
                 */
                const accountAt = line.indexOf(accountWords,);
                expect(accountAt,).not.toBe(-1,);
                expect(accountAt,).toBeLessThan(line.indexOf(work,),);
              }
            }
            /**
             The tree's own folder is the account's before anything is unpacked into it, or the account's checks cannot
             write there either: the gate's script leaves it the same way.
             */
            const ownership = checksScript.split('\n',)
              .find(function namesTheFoldersOwner(line: string,): boolean {
                return line.startsWith('chown ',) && line.includes(RENTED_REPOSITORY_DIR,);
              },);
            expect(ownership,).toBeDefined();
            expect(ownership,).toContain(`${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT}`,);
          },
        },),
        it({
          name: 'stamps every line of the gate\'s log and flushes it',
          fn: async () => {
            expect(gateScript,).toContain(`awk '{ print systime(), $0; fflush() }'`,);
            expect(gateScript,).toContain(RENTED_GATE_LOG,);
          },
        },),
        it({
          name: 'reads the gate\'s status through pipefail and never through PIPESTATUS',
          fn: async () => {
            expect(gateScript,).toContain('set -o pipefail',);
            expect(gateScript,).not.toContain('PIPESTATUS',);
          },
        },),
        it({
          name: 'names the gate\'s own end, so the checks\' lines after it are no part of the gate',
          fn: async () => {
            expect(gateScript,).toContain(GATE_END_MARK,);
          },
        },),
        it({
          name: 'writes every check\'s own end mark with the status it ended with, a red check\'s included',
          fn: async () => {
            await mkdir(
              scratchParent,
              {
                recursive: true,
                mode: 0o700,
              },
            );
            /**
             The folder this case's fixture stands in, removed however the case ends.
             */
            await using folder = await mkdtempDisposable(join(
              scratchParent,
              'gate-script-check-marks-',
            ),);
            /**
             The script the fixture runs.
             */
            const scriptPath = join(
              folder.path,
              'check-lines.sh',
            );
            await writeFile(
              scriptPath,
              fixtureScriptOf({ folder: folder.path, },),
            );
            /**
             What the fixture's own shell answered.
             */
            const run = spawnSync(
              // The machine's `/bin/sh` is bash (`native-rented-machine-prepare.ts` makes it so), and the subshell's
              // `set -o pipefail` is bash's own, so the fixture runs under the same shell the machine runs.
              'bash',
              [scriptPath,],
              {
                encoding: 'utf8',
                timeout: standInDeadlineMilliseconds,
              },
            );
            if (run.error !== undefined)
              throw new Error(`the fixture did not end inside its deadline: ${run.error.message}`,);
            /**
             Every check's answer, read the way the call itself reads the three (`bin/native-rented-gate-verdict.ts`,
             `checksAnswerLinesOf`), which is what a reader of the call's output sees of this log.
             */
            const answered = checksAnswerLinesOf({
              checksText: await readFile(
                join(
                  folder.path,
                  'checks.log',
                ),
                'utf8',
              ),
              checksDeadlineSeconds: deadlineSeconds,
            },);
            /**
             The line a reader expects the check to be named on, derived from the status its stand-in ends with.
             */
            const expected = [...standInByTask,]
              .map(function lineOf([task, standIn,]: readonly [string, StandInCheck,],): string {
                return `check ${checkSourceNameOf({ task, },)}: exit ${String(standIn.status,)}`;
              },)
              .toSorted();
            /**
             Each answered line up to the sentence that follows the check's own name and status, which is the part of a
             line the answer's own words carry.
             */
            const namedTheCheck = answered.lines.map(function upToTheStatus(line: string,): string {
              const [named,] = line.split(', ',);
              return named ?? line;
            },);
            // The three run beside each other, so the order their marks reach the log is the machine's to choose.
            expect(namedTheCheck.toSorted(),).toEqual(expected,);
            // One of the three stand-ins failed, so the whole answer is red: a mark that printed the subshell's own last
            // status, or one a red check never wrote, could not answer this.
            expect(answered.everyCheckPassed,).toBe(false,);
            expect(run.status,).toBe(statusOfACallWithARedCheck,);
          },
        },),
        it({
          name: 'names every path it deletes literally',
          fn: async () => {
            for (const script of [gateScript, checksScript,])
              for (const line of script.split('\n',))
                if (line.includes('rm ',))
                  expect(line.includes('$',),).toBe(false,);
          },
        },),
        it({
          name: 'writes the samples and the timeline where the reader reads them',
          fn: async () => {
            expect(gateScript,).toContain(RENTED_GATE_SAMPLES_FILE,);
            expect(gateScript,).toContain(RENTED_GATE_TIMELINE,);
            expect(gateScript,).toContain(RENTED_GATE_CHECKS_LOG,);
          },
        },),
      ],
    },),
  ],
},);
