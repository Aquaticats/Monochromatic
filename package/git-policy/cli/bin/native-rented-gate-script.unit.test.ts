/**
 The words a rented gate runs, held to the two local tasks they repeat, and the clock every line of its log carries.

 The claim is the same one `native-rented-machine-command.unit.test.ts` makes for the four everyday actions: a gate run on
 a rented machine runs what the workstation's own task runs. The gate's words are read out of this package's `mise.toml`
 here and compared with the record the script builds its shell line from, so a task that moves makes this file fail
 instead of letting the machine check something the workstation does not.

 Two more things this file holds, each for a rule of the repository's:

 - every deletion the script runs names its path literally, because an empty variable widens what gets deleted
   (`AGENTS.md`, rule `RLW`);
 - the script reads the gate's status through `pipefail`, never through `${PIPESTATUS[0]}`.

 The clock the reader needs is held here too: every line of the gate's own stream is stamped with the machine's epoch
 second and flushed, because a filter that buffered would leave the follower's pages behind the run it follows.

 Unapproved and non-final: the owner declares completion.
 */
import {
  readFile,
} from 'node:fs/promises';
import {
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
 Every double-quoted word of one line, read in one pass over the line's own characters.

 The scan is the reader here rather than a pattern: a `run` line holds a handful of quoted words, and each word's end is
 the next quote that is not escaped, which a walk can say without a pattern's backtracking to answer for.

 @param line - one line of the manifest, as the file wrote it

 @returns each quoted word, in order, with its escapes left as the file spelled them

 @example
 ```ts
 quotedWordsOf({ line: 'run = "node bin/a.ts"' }); // ['node bin/a.ts']
 ```
 */
function quotedWordsOf({ line, }: { readonly line: string; },): readonly string[] {
  /**
   Every word the scan closed.
   */
  const words: string[] = [];
  /**
   Where the word being read began, which is `-1` outside a word: no character of a line has a negative place.
   */
  let opened = -1;
  /**
   Whether the character before this one escaped it.
   */
  let escaped = false;
  for (let at = 0; at < line.length; at += 1) {
    /**
     The character at this place.
     */
    const character = line[at];
    if (opened < 0) {
      if (character === '"')
        opened = at + 1;
      continue;
    }
    if (escaped) {
      escaped = false;
      continue;
    }
    if (character === '\\') {
      escaped = true;
      continue;
    }
    if (character === '"') {
      words.push(line.slice(opened, at,),);
      opened = -1;
    }
  }
  return words;
}

/**
 The `run` value of one task of this package's `mise.toml`, read out of the file's own text.

 The manifest is TOML, and a task's `run` is either one string or an array of strings; both shapes are read here, and a
 `run` that is an array is taken as its last element's own words, which is where a task's program stands.

 @param task - the task's own name, as the file spells it inside `[tasks."<name>"]`

 @returns every word the task's `run` holds, in order

 @example
 ```ts
 await taskRunWordsOf({ task: 'native:ts-checks' }); // ['node', 'bin/native-ts-checks.ts']
 ```
 */
async function taskRunWordsOf({ task, }: { readonly task: string; },): Promise<readonly string[]> {
  /**
   The manifest's own text.
   */
  const manifest = await readFile(
    resolve(
      packageDirectory,
      'mise.toml',
    ),
    'utf8',
  );
  /**
   Every line of the manifest, so a task's header and its `run` are found by their own lines.
   */
  const lines = manifest.split('\n',);
  /**
   The line the task's header stands on.
   */
  const header = lines.findIndex(function names(line: string,): boolean {
    return line.trim() === `[tasks."${task}"]`;
  },);
  if (header === (-1))
    throw new Error(`mise.toml holds no task named ${task}`);
  /**
   The task's own lines, which end at the next line that begins a table.
   */
  const afterHeader = lines.slice(header + 1,);
  const nextTable = afterHeader.findIndex(function begins(line: string,): boolean {
    return line.startsWith('[',);
  },);
  /**
   The task's `run` line, which is the first of its lines that begins with it.
   */
  const runLine = afterHeader.slice(
    0,
    nextTable === (-1) ? afterHeader.length : nextTable,
  )
    .find(function runs(line: string,): boolean {
      return line.startsWith('run =',);
    },);
  if (runLine === undefined)
    throw new Error(`the task ${task} has no run line`);
  /**
   Every quoted word of that line, in order.
   */
  const words = quotedWordsOf({ line: runLine, },);
  if (runLine.startsWith('run = [',)) {
    // An array of steps: the last element is the task's program and its own arguments.
    const last = words.at(-1,) ?? '';
    return last.split(' ',);
  }
  // A `run` written as one string is a shell line, which mise hands to `sh -c`; both tasks this file reads hold one
  // program and its own words, so the line's own spaces are the words' boundaries.
  return (words[0] ?? '').split(' ',);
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
             The gate's own program, which this script runs from the crate's folder.
             */
            const taskWords = await taskRunWordsOf({ task: 'native:test:container', },);
            expect(taskWords,).toEqual(['node', 'bin/test-native-container.ts',],);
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
