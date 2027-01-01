/**
 Cases for the nightly guard inspections check: which cases a change selects, what a manual run names, how the cases
 are cut into legs, and how a red case is named while the others still run.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GUARD_INSPECTION_SETUP_TASKS,
  GUARD_INSPECTIONS_CASES_PER_LEG,
  GUARD_INSPECTIONS_SHARED_INPUT_PATTERNS,
  decideGuardInspectionsCheck,
  guardCaseOutcomesOf,
  guardFailingLinesOf,
  guardInspectionsShardMatrixOf,
  guardInspectionsShardTasksOf,
  guardInspectionsSummaryLinesOf,
  loadGuardInspectionCases,
  resolveGuardInspectionCases,
  runGuardInspectionsLeg,
  selectGuardInspectionCases,
  type GuardInspectionCase,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/** The commit the range starts at. */
const BASE = 'a'.repeat(40,);
/** The commit under test. */
const HEAD = 'b'.repeat(40,);
/** The theme guard case list path. */
const THEME_CASES_FILE = 'package/ide/app/bin/inspect-theme-guards.cases.data.ts';
/** The theme guard task address. */
const THEME_TASK = '//package/ide/app:inspect.theme-guards';
/** The watch guard task address. */
const WATCH_TASK = '//package/ide/app:inspect.watch-guards';

/**
 One stand-in guard case.

 @param options - its task, name, file, test and entry text

 @returns the case
 */
function caseOf({
  task = THEME_TASK,
  name,
  file = 'src/native/render.rs',
  test = 'live_color_scheme_repaints_source_overlays_tree_find_bar_and_divider',
  canonical = `${name}-entry`,
}: {
  readonly task?: string;
  readonly name: string;
  readonly file?: string;
  readonly test?: string;
  readonly canonical?: string;
},): GuardInspectionCase {
  return {
    task,
    scriptFile: `package/ide/app/bin/inspect-${task.endsWith('theme-guards') ? 'theme' : 'watch'}-guards.ts`,
    casesFile: `package/ide/app/bin/inspect-${task.endsWith('theme-guards') ? 'theme' : 'watch'}-guards.cases.data.ts`,
    name,
    file,
    test,
    token: `${task}#${name}`,
    canonical,
  };
}

/** Three stand-in guard cases over two scripts. */
const CASES: readonly GuardInspectionCase[] = [
  caseOf({ name: 'theme-repaint', },),
  caseOf({ name: 'accent-color', file: 'src/native/render.rs', },),
  caseOf({ name: 'watch-filter', task: WATCH_TASK, file: 'src/watch/event.rs', test: 'change_watch::events::access_is_ignored', },),
];

/** A synthetic case list module holding two cases. */
const THEME_CASE_LIST = [
  '// Theme cases for the test.',
  'export type Guard = { readonly name: string; readonly file: string; readonly test: string; };',
  'export const cases: Guard[] = [',
  '  {',
  "    name: 'theme-repaint',",
  "    file: 'src/native/render.rs',",
  "    test: 'live_color_scheme_repaints_source_overlays_tree_find_bar_and_divider',",
  '  },',
  '  {',
  "    name: 'accent-color',",
  "    file: 'src/native/render.rs',",
  "    test: 'accent_color_change_keeps_the_source_image_current',",
  '  },',
  '];',
  '',
].join('\n',);

/**
 A range of changed paths.

 @param paths - the changed paths

 @param start - the commit the range starts at

 @returns the range
 */
function changedOf(paths: readonly string[], start = BASE,) {
  return {
    start,
    paths: new Set(paths,),
  };
}

/**
 A text reader over files filed as commit and path.

 @param files - the files

 @returns the reader
 */
function textAtWith(files: Readonly<Record<string, string>>,) {
  return async function textAt({ commit, path, }: { readonly commit: string; readonly path: string; },): Promise<string> {
    return files[`${commit}:${path}`] ?? '';
  };
}

/**
 A text reader that supplies only the theme case list.

 @param themeText - the theme case list text

 @returns the reader
 */
function makeTextAtForLoad(themeText: string,) {
  return async function textAt({ path, }: { readonly commit: string; readonly path: string; },): Promise<string> {
    return path === THEME_CASES_FILE ? themeText : '';
  };
}

await describe({
  name: 'the guard inspections check',
  children: [
    describe({
      name: 'the plan’s selection',
      children: [
        it({
          name: 'selects a case when its source file changed',
          fn: async () => {
            /**
             The selection of one changed source file.
             */
            const selection = await selectGuardInspectionCases({
              changed: changedOf(['package/ide/app/src/native/render.rs',],),
              redCases: [],
              cases: CASES,
              headCommit: HEAD,
              textAt: textAtWith({},),
            },);
            expect(selection,).toStrictEqual({
              all: false,
              packages: [`${THEME_TASK}#theme-repaint`, `${THEME_TASK}#accent-color`,],
            },);
          },
        },),
        it({
          name: 'selects a case when a changed Rust file holds the function its test names',
          fn: async () => {
            /**
             The selection of one changed Rust test file.
             */
            const selection = await selectGuardInspectionCases({
              changed: changedOf(['package/ide/app/src/watch/events_tests.rs',],),
              redCases: [],
              cases: CASES,
              headCommit: HEAD,
              textAt: textAtWith({
                [`${HEAD}:package/ide/app/src/watch/events_tests.rs`]: '#[test]\nfn access_is_ignored() {}\n',
              },),
            },);
            expect(selection.packages,).toStrictEqual([`${WATCH_TASK}#watch-filter`,],);
          },
        },),
        it({
          name: 'selects only the case whose own entry changed, and none for a comment',
          fn: async () => {
            /**
             The list with the second case changed.
             */
            const changedEntry = THEME_CASE_LIST.replace('accent_color_change', 'another_test',);
            /**
             The reader over the old and the new list.
             */
            const reader = textAtWith({
              [`${BASE}:${THEME_CASES_FILE}`]: THEME_CASE_LIST,
              [`${HEAD}:${THEME_CASES_FILE}`]: changedEntry,
            },);
            /**
             The current cases read from the changed list.
             */
            const current = await loadGuardInspectionCases({
              headCommit: HEAD,
              textAt: reader,
            },);
            /**
             The selection of the changed entry.
             */
            const selection = await selectGuardInspectionCases({
              changed: changedOf([THEME_CASES_FILE,],),
              redCases: [],
              cases: current,
              headCommit: HEAD,
              textAt: reader,
            },);
            expect(selection.packages,).toStrictEqual([`${THEME_TASK}#accent-color`,],);
            /**
             The reader over the old and the comment-only list.
             */
            const commentReader = textAtWith({
              [`${BASE}:${THEME_CASES_FILE}`]: THEME_CASE_LIST,
              [`${HEAD}:${THEME_CASES_FILE}`]: `// only a comment\n${THEME_CASE_LIST}`,
            },);
            /**
             The selection of a comment-only change.
             */
            const comment = await selectGuardInspectionCases({
              changed: changedOf([THEME_CASES_FILE,],),
              redCases: [],
              cases: await loadGuardInspectionCases({
                headCommit: HEAD,
                textAt: commentReader,
              },),
              headCommit: HEAD,
              textAt: commentReader,
            },);
            expect(comment.packages,).toStrictEqual([],);
          },
        },),
        it({
          name: 'runs one case of each script when a script or the shared runner changed',
          fn: async () => {
            /**
             The selection of a changed shared runner.
             */
            const selection = await selectGuardInspectionCases({
              changed: changedOf(['package/ide/app/bin/guard-inspection-container.ts',],),
              redCases: [],
              cases: CASES,
              headCommit: HEAD,
              textAt: textAtWith({},),
            },);
            expect(selection.packages,).toStrictEqual([`${THEME_TASK}#theme-repaint`, `${WATCH_TASK}#watch-filter`,],);
          },
        },),
        it({
          name: 'keeps red cases, drops unknown ones, and selects every case for a shared input',
          fn: async () => {
            /**
             The selection of a red case and an unknown one.
             */
            const selection = await selectGuardInspectionCases({
              changed: changedOf([],),
              redCases: [`${THEME_TASK}#theme-repaint`, '//package/ide/app:inspect.theme-guards#gone',],
              cases: CASES,
              headCommit: HEAD,
              textAt: textAtWith({},),
            },);
            expect(selection.packages,).toStrictEqual([`${THEME_TASK}#theme-repaint`,],);
            expect(GUARD_INSPECTIONS_SHARED_INPUT_PATTERNS,).toContain('pants.toml',);
            expect(await selectGuardInspectionCases({
              changed: changedOf(['pants.toml',],),
              redCases: [],
              cases: CASES,
              headCommit: HEAD,
              textAt: textAtWith({},),
            },),).toMatchObject({ all: true, },);
          },
        },),
      ],
    },),
    describe({
      name: 'a manual run',
      children: [
        it({
          name: 'names unique cases, script#case and full tokens, and refuses ambiguous or unknown ones',
          fn: async () => {
            expect(resolveGuardInspectionCases({
              names: ['theme-repaint', 'inspect.watch-guards#watch-filter',],
              cases: CASES,
            },),).toStrictEqual([`${THEME_TASK}#theme-repaint`, `${WATCH_TASK}#watch-filter`,],);
            expect(() => resolveGuardInspectionCases({
              names: ['gone',],
              cases: CASES,
            },),).toThrow('names no guard inspection case',);
            expect(() => resolveGuardInspectionCases({
              names: [`${THEME_TASK}#gone`,],
              cases: CASES,
            },),).toThrow('names no guard inspection case',);
          },
        },),
        it({
          name: 'runs the named cases on a dispatch and every case when the input is empty',
          fn: async () => {
            /**
             The decision for one named case.
             */
            const named = await decideGuardInspectionsCheck({
              record: { kind: 'absent', },
              kind: 'dispatch',
              isNamed: true,
              namedCases: ['theme-repaint',],
              requestChanged: changedOf([],),
              changedPathsFrom: async () => changedOf([],),
              headCommit: HEAD,
              textAt: makeTextAtForLoad(THEME_CASE_LIST,),
            },);
            expect(named.packages,).toBe(`${THEME_TASK}#theme-repaint`,);
            expect(named.record,).toBe('never',);
            /**
             The decision for a dispatch with no cases input.
             */
            const all = await decideGuardInspectionsCheck({
              record: { kind: 'absent', },
              kind: 'dispatch',
              isNamed: true,
              requestChanged: changedOf([],),
              changedPathsFrom: async () => changedOf([],),
              headCommit: HEAD,
              textAt: makeTextAtForLoad(THEME_CASE_LIST,),
            },);
            expect(all.packages.split(' ',),).toStrictEqual([`${THEME_TASK}#theme-repaint`, `${THEME_TASK}#accent-color`,],);
          },
        },),
        it({
          name: 'starts at night for the changed cases and starts no push or request',
          fn: async () => {
            /**
             The decision of a quiet night with a green record.
             */
            const quiet = await decideGuardInspectionsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'schedule',
              isNamed: false,
              requestChanged: changedOf([],),
              changedPathsFrom: async () => changedOf([],),
              headCommit: HEAD,
              textAt: makeTextAtForLoad(THEME_CASE_LIST,),
            },);
            expect([quiet.run, quiet.record,],).toStrictEqual([false, 'always',],);
            /**
             The decision of a night that changed one source file.
             */
            const changed = await decideGuardInspectionsCheck({
              record: { kind: 'found', commit: BASE, state: 'state=0', },
              kind: 'schedule',
              isNamed: false,
              requestChanged: changedOf([],),
              changedPathsFrom: async () => changedOf(['package/ide/app/src/native/render.rs',],),
              headCommit: HEAD,
              textAt: makeTextAtForLoad(THEME_CASE_LIST,),
            },);
            expect(changed.run,).toBe(true,);
            expect(changed.packages.split(' ',),).toStrictEqual([`${THEME_TASK}#theme-repaint`, `${THEME_TASK}#accent-color`,],);
            expect((await decideGuardInspectionsCheck({
              record: { kind: 'absent', },
              kind: 'push-main',
              isNamed: false,
              requestChanged: changedOf([],),
              changedPathsFrom: async () => changedOf([],),
              headCommit: HEAD,
              textAt: makeTextAtForLoad(THEME_CASE_LIST,),
            },)).run,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'the legs',
      children: [
        it({
          name: 'gives one case more than a leg holds a second leg',
          fn: async () => {
            /**
             More cases than one leg holds.
             */
            const packages = Array.from(
              { length: GUARD_INSPECTIONS_CASES_PER_LEG + 1, },
              function tokenAt(_value: unknown, index: number,): string {
                return `${THEME_TASK}#case-${String(index,)}`;
              },
            ).join(' ',);
            expect(guardInspectionsShardMatrixOf({ packages, },),).toBe('[{"shard":1,"shards":2},{"shard":2,"shards":2}]',);
            expect(guardInspectionsShardTasksOf({ packages, shard: { index: 1, total: 2, }, },).length,).toBe(
              GUARD_INSPECTIONS_CASES_PER_LEG,
            );
            expect(guardInspectionsShardTasksOf({ packages, shard: { index: 2, total: 2, }, },),).toStrictEqual([
              `${THEME_TASK}#case-${String(GUARD_INSPECTIONS_CASES_PER_LEG,)}`,
            ],);
          },
        },),
        it({
          name: 'takes from a red script the lines that say why',
          fn: async () => {
            expect(guardFailingLinesOf({
              output: 'noise\nError: Unexpected removed result for a; inspect /tmp/x\nmore noise\n',
            },),).toStrictEqual(['Error: Unexpected removed result for a; inspect /tmp/x',],);
          },
        },),
        it({
          name: 'counts a case as red when its script gave it no verdict, or ended red without a red verdict',
          fn: async () => {
            /**
             The verdict line of a case that held.
             */
            const passedLine = '{"guardCase":"a","verdict":"passed","reason":""}';
            /**
             What became of two cases after a script printed a text and ended with a status.
             */
            const verdictsAfter = ({ status, output, }: { readonly status: number; readonly output: string; },): readonly string[] =>
              guardCaseOutcomesOf({
                task: THEME_TASK,
                names: ['a', 'b',],
                run: { status, output, },
                milliseconds: 1,
              },).map(function wordsOf(outcome) {
                return `${outcome.verdict} ${outcome.reason}`;
              },);
            expect(verdictsAfter({ status: 0, output: passedLine, },),).toStrictEqual([
              'passed ',
              'failed its script ended with exit status 0 and no verdict on this case',
            ],);
            expect(verdictsAfter({
              status: 1,
              output: `${passedLine}\n{"guardCase":"b","verdict":"passed","reason":""}\n`,
            },),).toStrictEqual([
              'failed its script ended with exit status 1 and no red verdict that explains it',
              'failed its script ended with exit status 1 and no red verdict that explains it',
            ],);
          },
        },),
        it({
          name: 'starts a script once, names the red case with the script\'s reason, and stops for all when the setup breaks',
          fn: async () => {
            /**
             Every task the stand-in runner was asked for.
             */
            const asked: string[] = [];
            /**
             What the leg said about red cases.
             */
            const errors: string[] = [];
            /**
             What became of the leg.
             */
            const outcomes = await runGuardInspectionsLeg({
              tokens: [`${THEME_TASK}#a`, `${THEME_TASK}#b`, `${THEME_TASK}#c`,],
              cwd: '/checkout',
              runTask: async function standIn({ task, only, }) {
                asked.push(`${task}:${only ?? ''}`,);
                if (GUARD_INSPECTION_SETUP_TASKS.includes(task,)) return { status: 0, output: '', };
                return {
                  status: 1,
                  output: [
                    '{"name":"restored-x","phase":"restored","accepted":true}',
                    '{"guardCase":"a","verdict":"passed","reason":""}',
                    '{"guardCase":"b","verdict":"red","reason":"its test stays green without the safeguard"}',
                    '{"guardCase":"c","verdict":"passed","reason":""}',
                    'Error: 1 of 3 guard cases is red',
                  ].join('\n',),
                };
              },
              print: function ignore(): void {},
              printError: function keep(line: string,): void {
                errors.push(line,);
              },
            },);
            expect(outcomes.map(function verdictOf(outcome) {
              return `${outcome.token}:${outcome.verdict}`;
            },),).toStrictEqual([
              `${THEME_TASK}#a:passed`,
              `${THEME_TASK}#b:failed`,
              `${THEME_TASK}#c:passed`,
            ],);
            expect(asked.filter(function isScript(task: string,): boolean {
              return task.startsWith(THEME_TASK,);
            },),).toStrictEqual([`${THEME_TASK}:a,b,c`,],);
            expect(errors,).toStrictEqual([
              `::error::${THEME_TASK}#b is red: its test stays green without the safeguard`,
            ],);
            expect(guardInspectionsSummaryLinesOf({ outcomes, },),).toStrictEqual([
              '2 guard case(s) passed, 1 red',
              `red ${THEME_TASK}#b: its test stays green without the safeguard`,
            ],);
            /**
             A broken setup task marks every case red with its line.
             */
            const broken = await runGuardInspectionsLeg({
              tokens: [`${THEME_TASK}#a`, `${THEME_TASK}#b`,],
              cwd: '/checkout',
              runTask: async function standIn({ task, }) {
                return task === GUARD_INSPECTION_SETUP_TASKS[0]
                  ? { status: 1, output: 'Error: image build failed' }
                  : { status: 0, output: '', };
              },
              print: function ignore(): void {},
              printError: function ignore(): void {},
            },);
            expect(broken.every(function failed(outcome) {
              return (outcome.verdict === 'failed') && outcome.failingLines.includes('Error: image build failed');
            },),).toBe(true,);
          },
        },),
      ],
    },),
  ],
},);
