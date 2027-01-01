/**
 Cases for which crates the Windows crate-test checks test: from the repository's own manifests and workflow, what a
 changed file selects, what stays red, and what each job's own parts are.

 @module
 */

import {
  readdirSync,
  readFileSync,
} from 'node:fs';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  cargoClosureOf,
  CRATE_TEST_EXTRA_READS,
  decideWindowsCrateTestsCheck,
  isCrateTestInputPath,
  jobBlockOf,
  jobToolsOf,
  PUSH_CHECKS_WORKFLOW_PATH,
  selectWindowsCrateTests,
  WINDOWS_CRATE_TESTS_CHECK_ID,
  WINDOWS_CRATE_TESTS_JOB_INPUT_PATTERNS,
  WINDOWS_FIREWALL_CHECK_ID,
  WINDOWS_FIREWALL_FOLDER,
  windowsCrateTestGroupOf,
  type ChangedPaths,
  type CommitTextReader,
  type PackageDecision,
  type RecordState,
  type WindowsCrateTestGroup,
} from '../dist/final/node/ci-push-checks-windows-crate-tests-testing.mjs';
import {
  CHECK_CATALOGUE,
  planOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One tracked file's text, or an empty string when the checkout holds no such file.

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 textOf('BUILD');
 ```
 */
function textOf(path: string,): string {
  try {
    return readFileSync(
      join(
        REPOSITORY_ROOT,
        path,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return '';
    throw error;
  }
}

/**
 One configured crate-test check.

 @param id - the check's id

 @returns its group

 @throws Error when the table holds no such check

 @example
 ```ts
 groupOf('windows-firewall-tests');
 ```
 */
function groupOf(id: string,): WindowsCrateTestGroup {
  /**
   The group the table holds for this id.
   */
  const group = windowsCrateTestGroupOf({ id, },);
  if (!group.present) throw new Error(`the Windows crate tests name no ${id} check`,);
  return group.value;
}

/**
 The Windows firewall crate-test check.
 */
const FIREWALL_GROUP = groupOf(WINDOWS_FIREWALL_CHECK_ID,);
/**
 The Windows crate-test check outside the firewall.
 */
const CRATE_GROUP = groupOf(WINDOWS_CRATE_TESTS_CHECK_ID,);
/**
 Every crate folder of the Windows firewall in this checkout.
 */
const CRATES: readonly string[] = FIREWALL_GROUP.crates;
/**
 Every crate folder of the Windows crate tests outside the firewall.
 */
const OTHER_CRATES: readonly string[] = CRATE_GROUP.crates;
/**
 Both Windows crate-test checks.
 */
const GROUPS: readonly WindowsCrateTestGroup[] = [
  FIREWALL_GROUP,
  CRATE_GROUP,
];

/**
 One crate folder by its name.

 @param name - the folder's own name

 @returns the folder

 @example
 ```ts
 crate('pop-up-app'); // 'package/windows-firewall/pop-up-app'
 ```
 */
function crate(name: string,): string {
  return `${WINDOWS_FIREWALL_FOLDER}${name}`;
}

/**
 A commit the stand-in ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 A commit the stand-in ranges end at.
 */
const HEAD = 'b'.repeat(40,);

/**
 Reads this checkout's file at either commit, except for the files a case replaces at the range's start.

 @param atBase - the texts the range starts with, by path

 @returns the reader

 @example
 ```ts
 readerWith({ 'chromapm.lock.json': '{}' });
 ```
 */
function readerWith(atBase: Readonly<Record<string, string>> = {},): CommitTextReader {
  return async function read({
    commit,
    path,
  }: {
    readonly commit: string;
    readonly path: string;
  },): Promise<string> {
    return commit === BASE ? atBase[path] ?? textOf(path,) : textOf(path,);
  };
}

/**
 The crates one set of changed paths selects.

 @param paths - the changed paths

 @param redPackages - the red crates of the record

 @param textAt - reads a file at a commit

 @returns the selected folders, or every crate

 @example
 ```ts
 await selectedBy({ paths: ['README.md'] });
 ```
 */
async function selectedBy({
  paths,
  redPackages = [],
  textAt = readerWith(),
  crates = CRATES,
  checkId = WINDOWS_FIREWALL_CHECK_ID,
}: {
  readonly paths: readonly string[];
  readonly redPackages?: readonly string[];
  readonly textAt?: CommitTextReader;
  readonly crates?: readonly string[];
  readonly checkId?: string;
},): Promise<readonly string[] | 'every crate'> {
  /**
   What the range selects.
   */
  const selection = await selectWindowsCrateTests({
    checkId,
    changed: {
      start: BASE,
      paths: new Set(paths,),
    },
    redPackages,
    crates,
    headCommit: HEAD,
    textAt,
  },);
  return selection.all ? 'every crate' : selection.packages;
}

/**
 The decision for one run, from a record and the paths changed since it.

 @param kind - the kind of run

 @param record - what the record store answered

 @param paths - the changed paths

 @returns the decision

 @example
 ```ts
 await decisionFor({ kind: 'push-main', record: { kind: 'absent' } });
 ```
 */
async function decisionFor({
  kind,
  record,
  paths = [],
  group = FIREWALL_GROUP,
}: {
  readonly kind: 'push-main' | 'schedule' | 'dispatch';
  readonly record: RecordState;
  readonly paths?: readonly string[];
  readonly group?: WindowsCrateTestGroup;
},): Promise<PackageDecision> {
  return await decideWindowsCrateTestsCheck({
    group,
    record,
    kind,
    requestChanged: {
      start: 'whole-tree',
      paths: new Set(),
    },
    changedPathsFrom: async function changedSince(start: string,): Promise<ChangedPaths> {
      return {
        start,
        paths: new Set(paths,),
      };
    },
    headCommit: HEAD,
    textAt: readerWith(),
  },);
}

/**
 A tool lock naming the two tools the job reads and one it does not.

 @param rust - the Rust toolchain

 @param nextest - the cargo-nextest version

 @param other - another tool's version

 @returns the lock's text

 @example
 ```ts
 toolLock({ rust: 'nightly-2026-12-24', nextest: '0.9.154', other: '1' });
 ```
 */
function toolLock({
  rust,
  nextest,
  other,
}: {
  readonly rust: string;
  readonly nextest: string;
  readonly other: string;
},): string {
  return JSON.stringify({
    tools: {
      rust: { version: rust, },
      'cargo:cargo-nextest': { version: nextest, },
      hyperfine: { version: other, },
    },
  },);
}

/**
 The tool lock of this checkout with one tool's version replaced.

 @param tool - the tool's row

 @returns the lock's text

 @example
 ```ts
 lockWithOtherVersionOf('rust');
 ```
 */
function lockWithOtherVersionOf(tool: string,): string {
  /**
   The checkout's lock.
   */
  const lock = JSON.parse(textOf('chromapm.lock.json',),) as { tools: Record<string, { version: string; }>; };
  lock.tools[tool] = { version: 'another', };
  return JSON.stringify(lock,);
}

/**
 The repository programs a text runs with `node`.

 @param text - a job's lines or a composite action

 @returns each program's path

 @example
 ```ts
 programsOf('run: node package/a/core/src/x.ts'); // ['package/a/core/src/x.ts']
 ```
 */
function programsOf(text: string,): readonly string[] {
  return text.split('\n',)
    .flatMap(function programOf(line: string,): readonly string[] {
      /**
       The words after the key, when the line runs a program with node.
       */
      const [key, program, file,] = line.trim()
        .split(' ',);
      return (key === 'run:') && (program === 'node') && (file !== undefined) && file.endsWith('.ts',) ? [file,] : [];
    },);
}

/**
 A program and every module it imports through relative paths, followed to the end.

 @param program - repository-relative path of the program

 @returns the program first, then what it imports

 @example
 ```ts
 modulesOf('package/monorepo-task/core-exec/src/windows-nextest-setup.ts');
 ```
 */
function modulesOf(program: string,): readonly string[] {
  /**
   The modules reached so far.
   */
  const reached = new Set([program,],);
  /**
   The modules still to read.
   */
  const pending = [program,];
  while (pending.length > 0) {
    /**
     The module read now.
     */
    const current = pending.pop() ?? '';
    for (const part of textOf(current,)
      .split(" from '",)
      .slice(1,)) {
      /**
       The imported path, which ends at the closing quote.
       */
      const specifier = part.slice(
        0,
        part.indexOf("'",),
      );
      if (!specifier.startsWith('.',)) continue;
      /**
       The module that path names.
       */
      const imported = join(
        dirname(current,),
        specifier,
      );
      if (reached.has(imported,)) continue;
      reached.add(imported,);
      pending.push(imported,);
    }
  }
  return [...reached,];
}

/**
 The modules a program of the job imports whose changes cannot change what the job does: the plan's types, of which the
 job's programs use only the way to say that a value is there.
 */
const IMPORTS_THAT_CHANGE_NOTHING: ReadonlySet<string> = new Set([
  'package/monorepo-task/core-exec/src/ci-push-checks-types.ts',
],);

/**
 The programs of the job left out of the imports that are followed: the last step of every job with a check, which only
 reads what the test step ended as, so it cannot change what the job does with a crate. Following it would reach the
 whole catalogue, and every new check would then start the Windows job.
 */
const PROGRAMS_THAT_ONLY_REPORT: ReadonlySet<string> = new Set([
  'package/monorepo-task/core-exec/src/ci-push-checks-job-gate.ts',
],);

/**
 One check's job, as the runner reads it.

 @param group - the check

 @returns the job's lines

 @example
 ```ts
 jobOfGroup(FIREWALL_GROUP);
 ```
 */
function jobOfGroup(group: WindowsCrateTestGroup,): string {
  return jobBlockOf({
    text: textOf(PUSH_CHECKS_WORKFLOW_PATH,),
    job: group.id,
  },);
}

/**
 This checkout's firewall job, as the runner reads it.
 */
const JOB = jobOfGroup(FIREWALL_GROUP,);
/**
 This checkout's other Windows crate-test job, as the runner reads it.
 */
const CRATE_JOB = jobOfGroup(CRATE_GROUP,);

/**
 Whether one path is under one of some patterns: a folder pattern ends in a separator and every other names a file.

 @param path - repository-relative path

 @param patterns - the patterns

 @returns whether one holds the path

 @example
 ```ts
 isUnderOne({ path: '.cargo/config.toml', patterns: ['.cargo/'] }); // true
 ```
 */
function isUnderOne({
  path,
  patterns,
}: {
  readonly path: string;
  readonly patterns: readonly string[];
},): boolean {
  return patterns.some(function holds(pattern: string,): boolean {
    return pattern.endsWith('/',) ? path.startsWith(pattern,) : path === pattern;
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: selectWindowsCrateTests.name,
      children: [
        it({
          name: 'selects a changed crate alone when nothing depends on it',
          fn: async () => {
            expect(await selectedBy({ paths: [`${crate('pop-up-app',)}/src/main.rs`,], },),)
              .toStrictEqual([crate('pop-up-app',),],);
          },
        },),
        it({
          name: 'selects every crate that depends on a changed one through Cargo, and no other',
          fn: async () => {
            expect(await selectedBy({ paths: [`${crate('windows-access-rust',)}/src/lib.rs`,], },),).toStrictEqual([
              crate('command-app',),
              crate('service-app',),
              crate('windows-access-rust',),
            ],);
            expect(await selectedBy({ paths: [`${crate('rule-core-rust',)}/src/lib.rs`,], },),).toStrictEqual(CRATES,);
          },
        },),
        it({
          name: 'selects only the crate itself for its own integration tests and nextest settings, which no dependent reads',
          fn: async () => {
            expect(await selectedBy({
              paths: [
                `${crate('rule-core-rust',)}/tests/one.rs`,
                `${crate('windows-access-rust',)}/.config/nextest.toml`,
              ],
            },),).toStrictEqual([
              crate('rule-core-rust',),
              crate('windows-access-rust',),
            ],);
          },
        },),
        it({
          name: 'selects nothing for documents, pictures, videos, the task file and the video package a package.json names',
          fn: async () => {
            expect(await selectedBy({
              paths: [
                `${crate('command-app',)}/README.md`,
                `${crate('command-app',)}/doc/how-setting-up-changing-and-removing-work.md`,
                `${crate('command-app',)}/asset/readme/videos/first-start.scenario.ts`,
                `${crate('command-app',)}/BUILD`,
                `${crate('command-app',)}/package.json`,
                `${crate('pop-up-app',)}/screenshot/pop-up-dark.png`,
                'package/terminal-recording/windows-desktop-video/src/index.ts',
                'package/logger/core/src/index.ts',
                'pnpm-lock.yaml',
              ],
            },),).toStrictEqual([],);
            expect(await selectedBy({ paths: [`${crate('command-app',)}/assets/wfwc.ico`,], },),)
              .toStrictEqual([crate('command-app',),],);
          },
        },),
        it({
          name: 'leaves out no file a crate compiles in',
          fn: async () => {
            /**
             Each compiled-in file that the check would not take for an input, as the source that names it.
             */
            const missed = [...CRATES, ...OTHER_CRATES,].flatMap(function missedOf(folder: string,): readonly string[] {
              return readdirSync(
                join(
                  REPOSITORY_ROOT,
                  folder,
                  'src',
                ),
                {
                  recursive: true,
                  encoding: 'utf8',
                },
              )
                .filter(function isRust(name: string,): boolean {
                  return name.endsWith('.rs',);
                },)
                .flatMap(function missedIn(name: string,): readonly string[] {
                  /**
                   The source that may name files.
                   */
                  const source = join(
                    folder,
                    'src',
                    name,
                  );
                  return ['include_str!(', 'include_bytes!(',]
                    .flatMap(function namedBy(macro: string,) {
                      return textOf(source,)
                        .split(macro,)
                        .slice(1,);
                    },)
                    .map(function pathOf(after: string,): string {
                      return join(
                        dirname(source,),
                        after.split('"',)[1] ?? '',
                      );
                    },)
                    .filter(function isLeftOut(path: string,): boolean {
                      return !isCrateTestInputPath({
                        path,
                        folder,
                      },);
                    },);
                },);
            },);
            expect(missed,).toStrictEqual([],);
          },
        },),
        it({
          name: 'selects every crate when the workflow changed the job, and nothing when it changed another job',
          fn: async () => {
            /**
             The workflow at the start of a range that the job's own lines differ from.
             */
            const jobDiffers = readerWith({
              [PUSH_CHECKS_WORKFLOW_PATH]: textOf(PUSH_CHECKS_WORKFLOW_PATH,)
                .replace('    name: Windows firewall tests\n', '    name: Windows firewall tests changed\n',),
            },);
            /**
             The workflow at the start of a range that only another job and a comment differ from, with its keys in a
             different order.
             */
            const otherDiffers = readerWith({
              [PUSH_CHECKS_WORKFLOW_PATH]: textOf(PUSH_CHECKS_WORKFLOW_PATH,)
                .replace('    timeout-minutes: 5\n', '    timeout-minutes: 6\n',)
                .replace(
                `\n  ${WINDOWS_FIREWALL_CHECK_ID}:\n`,
                `\n  ${WINDOWS_FIREWALL_CHECK_ID}:\n# A comment changes nothing.\n`,
                ),
            },);
            expect(await selectedBy({
              paths: [PUSH_CHECKS_WORKFLOW_PATH,],
              textAt: jobDiffers,
            },),).toBe('every crate',);
            expect(await selectedBy({
              paths: [PUSH_CHECKS_WORKFLOW_PATH,],
              textAt: otherDiffers,
            },),).toStrictEqual([],);
            expect(await selectedBy({
              paths: [PUSH_CHECKS_WORKFLOW_PATH,],
              textAt: readerWith({ [PUSH_CHECKS_WORKFLOW_PATH]: '', },),
            },),).toBe('every crate',);
            expect(await selectedBy({
              paths: [PUSH_CHECKS_WORKFLOW_PATH,],
              textAt: readerWith({ [PUSH_CHECKS_WORKFLOW_PATH]: 'jobs:\n  windows-firewall-tests: [oops\n', },),
            },),).toBe('every crate',);
          },
        },),
        it({
          name: 'selects every crate for top-level settings that reach the job, and nothing for the workflow name, trigger or concurrency',
          fn: async () => {
            const text = textOf(PUSH_CHECKS_WORKFLOW_PATH,);
            expect(
              await Promise.all([
                text.replace('\nconcurrency:\n', '\nenv:\n  TEST: one\nconcurrency:\n',),
                text.replace('\nconcurrency:\n', '\ndefaults:\n  run:\n    shell: bash\nconcurrency:\n',),
                text.replace('  attestations: read\n  contents: read\n', '  attestations: read\n  contents: write\n',),
              ].map(async function selectedWithSetting(changed: string,): Promise<readonly string[] | 'every crate'> {
                return await selectedBy({
                  paths: [PUSH_CHECKS_WORKFLOW_PATH,],
                  textAt: readerWith({ [PUSH_CHECKS_WORKFLOW_PATH]: changed, },),
                },);
              },)),
            ).toStrictEqual(['every crate', 'every crate', 'every crate',],);
            expect(
              await Promise.all([
                text.replace('name: push-checks\n', 'name: changed\n',),
                text.replace("- cron: '17 4 * * *'", "- cron: '18 4 * * *'",),
                text.replace(`  group: \${{ github.workflow }}-\${{ github.event_name }}-`, '  group: other-',),
              ].map(async function selectedWithoutChange(changed: string,): Promise<readonly string[] | 'every crate'> {
                return await selectedBy({
                  paths: [PUSH_CHECKS_WORKFLOW_PATH,],
                  textAt: readerWith({ [PUSH_CHECKS_WORKFLOW_PATH]: changed, },),
                },);
              },)),
            ).toStrictEqual([
              [],
              [],
              [],
            ],);
          },
        },),
        it({
          name: 'selects every crate when the tool lock moved the toolchain or nextest, and nothing for another tool',
          fn: async () => {
            await Promise.all([
              'rust',
              'cargo:cargo-nextest',
            ].map(async function movesEverything(tool: string,): Promise<void> {
              expect(await selectedBy({
                paths: ['chromapm.lock.json',],
                textAt: readerWith({ 'chromapm.lock.json': lockWithOtherVersionOf(tool,), },),
              },),).toBe('every crate',);
            },),);
            expect(await selectedBy({
              paths: ['chromapm.lock.json',],
              textAt: readerWith({ 'chromapm.lock.json': lockWithOtherVersionOf('hyperfine',), },),
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'selects every crate for a change of a program the job runs or of Cargo\'s configuration, and nothing for the plan',
          fn: async () => {
            expect(await selectedBy({ paths: ['package/monorepo-task/core-exec/src/windows-nextest-install.ts',], },),)
              .toBe('every crate',);
            expect(await selectedBy({ paths: ['.cargo/config.toml',], },),).toBe('every crate',);
            expect(await selectedBy({
              paths: [
                'package/monorepo-task/core-exec/src/ci-push-checks-chooser.ts',
                'package/monorepo-task/core-exec/src/ci-push-checks-windows-crate-tests-selection.ts',
              ],
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'selects each changed new crate and every crate that depends on it through Cargo',
          fn: async () => {
            expect(await selectedBy({
              paths: ['package/async-prompt/cli/src/lib.rs',],
              crates: OTHER_CRATES,
              checkId: WINDOWS_CRATE_TESTS_CHECK_ID,
            },),).toStrictEqual(['package/async-prompt/cli',],);
            expect(await selectedBy({
              paths: ['package/putting-a-hook-into-every-shell/core-rust/src/lib.rs',],
              crates: OTHER_CRATES,
              checkId: WINDOWS_CRATE_TESTS_CHECK_ID,
            },),).toStrictEqual([
              'package/async-prompt/cli',
              'package/putting-a-hook-into-every-shell/core-rust',
            ],);
            expect(await selectedBy({
              paths: ['package/jsonc-edit/core-rust/src/lib.rs',],
              crates: OTHER_CRATES,
              checkId: WINDOWS_CRATE_TESTS_CHECK_ID,
            },),).toStrictEqual(['package/async-prompt/cli',],);
            expect(await selectedBy({
              paths: ['forbidden-strings.append.txt',],
              crates: OTHER_CRATES,
              checkId: WINDOWS_CRATE_TESTS_CHECK_ID,
            },),).toStrictEqual(['package/forbidden-strings/cli',],);
          },
        },),
        it({
          name: 'selects every new crate when the workflow changed its own job, and nothing when it changed the firewall job',
          fn: async () => {
            /**
             The workflow at the start of a range that the new job's own lines differ from.
             */
            const jobDiffers = readerWith({
              [PUSH_CHECKS_WORKFLOW_PATH]: textOf(PUSH_CHECKS_WORKFLOW_PATH,)
                .replace('    name: Windows crate tests\n', '    name: Windows crate tests changed\n',),
            },);
            /**
             The workflow at the start of a range that only the firewall job differs from.
             */
            const firewallDiffers = readerWith({
              [PUSH_CHECKS_WORKFLOW_PATH]: textOf(PUSH_CHECKS_WORKFLOW_PATH,)
                .replace('    name: Windows firewall tests\n', '    name: Windows firewall tests changed\n',),
            },);
            expect(await selectedBy({
              paths: [PUSH_CHECKS_WORKFLOW_PATH,],
              textAt: jobDiffers,
              crates: OTHER_CRATES,
              checkId: WINDOWS_CRATE_TESTS_CHECK_ID,
            },),).toBe('every crate',);
            expect(await selectedBy({
              paths: [PUSH_CHECKS_WORKFLOW_PATH,],
              textAt: firewallDiffers,
              crates: OTHER_CRATES,
              checkId: WINDOWS_CRATE_TESTS_CHECK_ID,
            },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'keeps a red crate selected and lets go of one the tree no longer holds',
          fn: async () => {
            expect(await selectedBy({
              paths: [],
              redPackages: [
                crate('service-app',),
                crate('gone',),
              ],
            },),).toStrictEqual([crate('service-app',),],);
          },
        },),
      ],
    },),
    describe({
      name: decideWindowsCrateTestsCheck.name,
      children: [
        it({
          name: 'tests the changed crate on the push that changes it, though its job runs on Windows',
          fn: async () => {
            /**
             The decision of a push that changed one crate.
             */
            const decision = await decisionFor({
              kind: 'push-main',
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              paths: [`${crate('pop-up-app',)}/src/main.rs`,],
            },);
            expect([decision.run, decision.packages, decision.record,],).toStrictEqual([
              true,
              crate('pop-up-app',),
              'on-success',
            ],);
          },
        },),
        it({
          name: 'runs every crate without a record and on a manual run, and nothing on the daily run',
          fn: async () => {
            expect((await decisionFor({
              kind: 'push-main',
              record: { kind: 'absent', },
            },)).packages,).toBe(CRATES.join(' ',),);
            expect((await decisionFor({
              kind: 'dispatch',
              record: { kind: 'absent', },
            },)).packages,).toBe(CRATES.join(' ',),);
            expect((await decisionFor({
              kind: 'schedule',
              record: { kind: 'absent', },
            },)).run,).toBe(false,);
          },
        },),
        it({
          name: 'tests the changed new crate on a push, every new crate on dispatch, and nothing on the daily run',
          fn: async () => {
            expect(await decisionFor({
              kind: 'push-main',
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              paths: ['package/putting-a-hook-into-every-shell/core-rust/src/lib.rs',],
              group: CRATE_GROUP,
            },),).toMatchObject({
              run: true,
              packages: 'package/async-prompt/cli package/putting-a-hook-into-every-shell/core-rust',
              record: 'on-success',
            },);
            expect((await decisionFor({
              kind: 'dispatch',
              record: { kind: 'absent', },
              group: CRATE_GROUP,
            },)).packages,).toBe(OTHER_CRATES.join(' ',),);
            expect((await decisionFor({
              kind: 'schedule',
              record: { kind: 'absent', },
              group: CRATE_GROUP,
            },)).run,).toBe(false,);
          },
        },),
        it({
          name: 'lets a manual run name both new crates and starts only this check with them',
          fn: async () => {
            /**
             The plan's answers for a manual run naming this check and its two crates.
             */
            const decisions = await planOf({
              kind: 'dispatch',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: CHECK_CATALOGUE,
              graph: {
                folderOfName: new Map(),
                declares: new Map(),
              },
              cargoFolders: new Set<string>(),
              recordOf: function absent() {
                return { kind: 'absent', } as const;
              },
              changedPathsFrom: async function wholeTree(start: string,): Promise<ChangedPaths> {
                return {
                  start,
                  paths: new Set<string>(),
                };
              },
              namedChecks: [WINDOWS_CRATE_TESTS_CHECK_ID,],
              namedPackages: OTHER_CRATES,
            },);
            /**
             The checks the check chooser starts.
             */
            const running = decisions.filter(function runs(decision,): boolean {
              return decision.run;
            },);
            expect(running.map(function named(decision,): string {
              return decision.id;
            },),).toStrictEqual([WINDOWS_CRATE_TESTS_CHECK_ID,],);
            expect(running[0]?.packages,).toBe(OTHER_CRATES.join(' ',),);
          },
        },),
        it({
          name: 'records a pass at this head when nothing reached a crate and none is red, and fails when the record cannot be read',
          fn: async () => {
            /**
             A push that changed no crate.
             */
            const untouched = await decisionFor({
              kind: 'push-main',
              record: {
                kind: 'found',
                commit: BASE,
                state: 'state=0',
              },
              paths: ['README.md',],
            },);
            expect([untouched.run, untouched.record,],).toStrictEqual([false, 'always',],);
            expect((await decisionFor({
              kind: 'push-main',
              record: {
                kind: 'unreadable',
                message: 'the read failed',
              },
            },)).fail,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'what the job is made of',
      children: [
        it({
          name: 'reads the jobs out of the workflow, and switches the firewall on for the firewall job alone',
          fn: async () => {
            expect(JOB,).toContain('runs-on: windows-latest',);
            expect(CRATE_JOB,).toContain('runs-on: windows-latest',);
            expect(JOB,).toContain("SWITCH_FIREWALL_ON: 'true'",);
            expect(CRATE_JOB,).not.toContain('SWITCH_FIREWALL_ON',);
            expect(jobBlockOf({
              text: 'jobs:\n  a:\n    runs-on: x\n# c\n\n    needs: y\n  b:\n    runs-on: z\n',
              job: 'a',
            },),).toBe('    runs-on: x\n    needs: y',);
          },
        },),
        it({
          name: 'names every crate folder under package/windows-firewall in the firewall crate list',
          fn: async () => {
            /**
             The crate folders the checkout holds under the firewall package.
             */
            const folders = readdirSync(
              join(
                REPOSITORY_ROOT,
                WINDOWS_FIREWALL_FOLDER,
              ),
              { withFileTypes: true, },
            )
              .filter(function isFolder(entry,): boolean {
                return entry.isDirectory();
              },)
              .map(function folderOf(entry,): string {
                return `${WINDOWS_FIREWALL_FOLDER}${entry.name}`;
              },);
            expect(folders.toSorted(),).toStrictEqual([...CRATES,].toSorted(),);
          },
        },),
        it({
          name: 'reads the two tools out of the lock, and nothing out of a text that is no lock',
          fn: async () => {
            /**
             A lock that names both tools.
             */
            const lock = toolLock({
              rust: 'nightly-2026-12-24',
              nextest: '0.9.154',
              other: '1',
            },);
            expect(jobToolsOf(lock,),).toBe('["nightly-2026-12-24","0.9.154"]',);
            expect(jobToolsOf('not a lock',),).toBe('',);
          },
        },),
        it({
          name: 'names every module each job\'s programs import, so a change to one of them tests every crate',
          fn: async () => {
            for (const group of GROUPS) {
              /**
               The job's own lines.
               */
              const job = jobOfGroup(group,);
              /**
               The composite actions the job uses.
               */
              const actions = job.split('uses: ./',)
                .slice(1,)
                .map(function actionOf(after: string,): string {
                  return textOf(`${after.split('\n',)[0] ?? ''}/action.yml`,);
                },);
              /**
               Every program the job's own steps and its actions run.
               */
              const programs = [
                job,
                ...actions,
              ].flatMap(programsOf,);
              expect(programs,).toContain('package/monorepo-task/core-exec/src/ci-push-checks-windows-crate-tests-changed.ts',);
              expect(programs,).toContain('package/monorepo-task/core-exec/src/rust-toolchain-setup.ts',);
              expect(programs,).toContain('package/monorepo-task/core-exec/src/pants-setup.ts',);
              expect(programs.filter(function runsSomething(program: string,): boolean {
                return !PROGRAMS_THAT_ONLY_REPORT.has(program,);
              },)
                .flatMap(modulesOf,)
                .filter(function isUnnamed(module: string,): boolean {
                  return !(IMPORTS_THAT_CHANGE_NOTHING.has(module,) || isUnderOne({
                    path: module,
                    patterns: WINDOWS_CRATE_TESTS_JOB_INPUT_PATTERNS,
                  },));
                },),).toStrictEqual([],);
            }
          },
        },),
        it({
          name: 'checks out every folder each job\'s crates are built from and every outside file their tests read',
          fn: async () => {
            /**
             The folders and outside files each job's sparse checkout leaves out.
             */
            const missing = await Promise.all(GROUPS.map(async function missingOf(group,) {
              /**
               The job's lines.
               */
              const lines = jobOfGroup(group,)
                .split('\n',)
                .map(function trimmed(line: string,): string {
                  return line.trim();
                },);
              /**
               Where the job's sparse checkout lines start.
               */
              const start = lines.indexOf('sparse-checkout: |',);
              if (start === (-1)) throw new Error(`the job ${group.id} has no sparse checkout`,);
              /**
               Where the job's sparse checkout lines end.
               */
              const end = lines.indexOf('sparse-checkout-cone-mode: false',);
              if (end === (-1)) throw new Error(`the job ${group.id} has no sparse checkout end`,);
              /**
               The job's sparse checkout patterns.
               */
              const patterns = lines.slice(start + 1, end,)
                .filter(function isPattern(line: string,): boolean {
                  return line !== '';
                },);
              /**
               Every folder any of the group's crates is built from.
               */
              const folders = (await Promise.all(group.crates.map(async function closureOf(folder: string,) {
                return await cargoClosureOf({
                  folder,
                  headCommit: HEAD,
                  textAt: readerWith(),
                },);
              },),)).flat();
              return [
                ...folders.filter(function isMissing(folder: string,): boolean {
                  return !isUnderOne({
                    path: `${folder}/Cargo.toml`,
                    patterns,
                  },);
                },),
                ...group.crates.flatMap(function extraReadsOf(folder: string,): readonly string[] {
                  return (CRATE_TEST_EXTRA_READS[folder] ?? []).filter(function isMissingExtra(pattern: string,): boolean {
                    return !isUnderOne({
                      path: pattern,
                      patterns,
                    },);
                  },);
                },),
              ];
            },),);
            expect(missing.flat(),).toStrictEqual([],);
          },
        },),
      ],
    },),
  ],
},);
