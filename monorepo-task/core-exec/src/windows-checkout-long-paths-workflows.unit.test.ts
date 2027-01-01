/**
 Checks that every job of `.github/workflows/` which runs on Windows enables Git's long paths before it checks the
 repository out.

 Git for Windows takes a path of about 260 characters unless `core.longpaths` is true, and tracked fixture paths pass
 that limit once the runner's workspace prefix is added
 (`doc/troubleshooting/depot-windows-long-path-checkout.md`). A job that checks out on Windows without the step fails
 before any of its consumers run. Each failing job is named with the workflow, the job, and the step it needs.

 The workflow files are read as text, because a workflow is checked exactly as the runner reads it. A job's runner is
 read from `runs-on` and its matrix, and a matrix that the music-player release plan publishes is resolved through the
 built platform table the workflow reads, so a new Windows leg is covered without restating its runner here.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

import {
  desktopHosts,
  PLATFORMS,
} from '../dist/final/node/testing-music-player-release.mjs';
import {
  machinesChosenBy,
  matrixKeysChosenBetween,
} from './machines-a-runs-on-expression-chooses-from-fixture.ts';

//region The step every Windows checkout needs

/**
 The name the step a Windows job lacks is to carry.
 */
const LONG_PATHS_STEP_NAME = 'Let Git write long paths';

/**
 The command that enables long paths for the rest of the runner's Git work.
 */
const LONG_PATHS_COMMAND = 'git config --global core.longpaths true';

/**
 The step a Windows job that lacks the setting has to add before its checkout, as the YAML lines it needs.
 */
const STEP_TO_ADD = `- name: ${LONG_PATHS_STEP_NAME}\n  run: ${LONG_PATHS_COMMAND}`;

/**
 The repository root, which a test file does not run from: a test file runs from its package folder.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

//endregion

//region Reading a workflow's jobs, runners and steps

/**
 How many spaces start a line.

 @param line - one line of a workflow

 @returns the number of leading spaces

 @example
 ```ts
 indentOf('  jobs:',); // 2
 ```
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 Whether a line is blank or a comment, which YAML strips before the runner reads the file.

 @param line - one line of a workflow

 @returns true for a blank line or a comment

 @example
 ```ts
 isIgnoredLine('  # a comment',); // true
 ```
 */
function isIgnoredLine(line: string,): boolean {
  const trimmed = line.trim();
  return (trimmed === '') || trimmed.startsWith('#',);
}

/**
 Whether a runner label names a Windows hosted runner.

 @param value - one runner label

 @returns true for a Windows label such as `windows-latest` or `windows-11-arm`

 @example
 ```ts
 isWindowsRunner('windows-latest',); // true
 ```
 */
function isWindowsRunner(value: string,): boolean {
  const lower = value.toLowerCase();
  return (lower === 'windows') || lower.startsWith('windows-',);
}

/**
 The lines below a key, ending at the first line that is not blank, not a comment, and not deeper than the key.

 @param options - the block's lines and the index of the key's line

 @returns the key's own block, without the key line

 @example
 ```ts
 childrenOf({ lines: ['matrix:', '  include: []',], keyAt: 0 });
 ```
 */
function childrenOf({
  lines,
  keyAt,
}: {
  readonly lines: readonly string[];
  readonly keyAt: number;
},): readonly string[] {
  const below = lines.slice(keyAt + 1,);
  const end = below.findIndex(function isOutside(line,) {
    return (!isIgnoredLine(line,)) && (indentOf(line,) <= indentOf(lines[keyAt] ?? '',));
  },);
  return end === (-1) ? below : below.slice(0, end,);
}

/**
 One job of a workflow: its identifier and its own lines, without the line that opens it.
 */
type Job = {
  readonly id: string;
  readonly lines: string[];
};

/**
 The jobs of a workflow, in file order.

 @param lines - lines of the workflow

 @returns one entry per key at two spaces of indentation below the `jobs:` key

 @example
 ```ts
 jobsOf(['jobs:', '  build:', '    runs-on: ubuntu-latest',]);
 ```
 */
function jobsOf(lines: readonly string[],): readonly Job[] {
  const jobsAt = lines.indexOf('jobs:',);
  if (jobsAt === (-1)) return [];
  const jobs: Job[] = [];
  for (const line of lines.slice(jobsAt + 1,)) {
    if ((!isIgnoredLine(line,)) && (indentOf(line,) === 0)) break;
    const trimmed = line.trim();
    const opensJob = (indentOf(line,) === 2) && trimmed.endsWith(':',) && (!trimmed.startsWith('#',))
      && (!trimmed.slice(0, -1,)
        .includes(' ',));
    if (opensJob) {
      jobs.push({ id: trimmed.slice(0, -1,), lines: [], },);
      continue;
    }
    const open = jobs.at(-1,);
    if (open !== undefined) open.lines.push(line,);
  }
  return jobs;
}

/**
 The lines of a job's `strategy.matrix` block.

 @param jobLines - the job's lines

 @returns the matrix block's lines, empty when the job declares no matrix

 @example
 ```ts
 matrixLinesOf(['    strategy:', '      matrix:', '        include: []',]);
 ```
 */
function matrixLinesOf(jobLines: readonly string[],): readonly string[] {
  const strategyAt = jobLines.findIndex(function isStrategy(line,) {
    return (!isIgnoredLine(line,)) && (indentOf(line,) === 4) && (line.trim() === 'strategy:');
  },);
  if (strategyAt === (-1)) return [];
  const strategyLines = childrenOf({ lines: jobLines, keyAt: strategyAt, },);
  const matrixAt = strategyLines.findIndex(function isMatrix(line,) {
    return (!isIgnoredLine(line,)) && (line.trim() === 'matrix:');
  },);
  if (matrixAt === (-1)) return [];
  return childrenOf({ lines: strategyLines, keyAt: matrixAt, },);
}

/**
 The text of a YAML value with a trailing comment removed and surrounding spaces trimmed.

 @param raw - the text after a key's colon

 @returns the value text

 @example
 ```ts
 withoutTrailingComment('windows-latest # the hosted runner',);
 ```
 */
function withoutTrailingComment(raw: string,): string {
  const commentAt = raw.indexOf(' #',);
  const value = (commentAt === (-1)) ? raw : raw.slice(0, commentAt,);
  return value.trim();
}

/**
 One token of a YAML scalar or flow list, with surrounding quotes removed.

 @param token - one comma-separated token

 @returns the token's text

 @example
 ```ts
 unquotedToken('"windows-latest"',); // 'windows-latest'
 ```
 */
function unquotedToken(token: string,): string {
  const trimmed = token.trim();
  const quoted = ((trimmed.startsWith('\'',)) && trimmed.endsWith('\'',))
    || ((trimmed.startsWith('"',)) && trimmed.endsWith('"',));
  return quoted ? trimmed.slice(1, -1,) : trimmed;
}

/**
 The values a scalar or flow list holds, with a trailing comment removed.

 @param raw - the text after a key's colon

 @returns the values, empty for a blank value

 @example
 ```ts
 scalarTokensOf('[windows-latest, ubuntu-latest] # comment',);
 ```
 */
function scalarTokensOf(raw: string,): readonly string[] {
  const withoutComment = withoutTrailingComment(raw,);
  if (withoutComment === '') return [];
  const body = (withoutComment.startsWith('[',) && withoutComment.endsWith(']',))
    ? withoutComment.slice(1, -1,)
    : withoutComment;
  return body.split(',',)
    .map(function tokenOf(token,) {
      return unquotedToken(token,);
    },)
    .filter(function notEmpty(token,) {
      return token !== '';
    },);
}

/**
 The values a matrix block holds for one key, from static entries and flow lists.

 @param options - the matrix block's lines and the matrix key

 @returns the values the key has in the block

 @example
 ```ts
 matrixValuesOf({ matrixLines: ['  runner: windows-latest',], key: 'runner' });
 ```
 */
function matrixValuesOf({
  matrixLines,
  key,
}: {
  readonly matrixLines: readonly string[];
  readonly key: string;
},): readonly string[] {
  const values: string[] = [];
  for (const line of matrixLines) {
    if (isIgnoredLine(line,)) continue;
    let content = line.trim();
    if (content.startsWith('- ',)) content = content.slice(2,)
      .trim();
    const colonAt = content.indexOf(':',);
    if (colonAt === (-1)) continue;
    if (content.slice(0, colonAt,)
      .trim() !== key) continue;
    const tokens = scalarTokensOf(content.slice(colonAt + 1,),);
    values.push(...tokens,);
  }
  return values;
}

/**
 The values a job's `runs-on` key holds.

 @param jobLines - the job's lines

 @returns the runner values, empty when the job declares no `runs-on`

 @example
 ```ts
 runsOnValuesOf(['    runs-on: windows-latest',]);
 ```
 */
function runsOnValuesOf(jobLines: readonly string[],): readonly string[] {
  const at = jobLines.findIndex(function isRunsOn(line,) {
    return (!isIgnoredLine(line,)) && (line.trim()
      .startsWith('runs-on:',));
  },);
  if (at === (-1)) return [];
  const rest = (jobLines[at] ?? '').trim()
    .slice('runs-on:'.length,)
    .trim();
  if (rest !== '') return scalarTokensOf(rest,);
  return childrenOf({ lines: jobLines, keyAt: at, },)
    .filter(function isListItem(line,) {
      return (!isIgnoredLine(line,)) && line.trim()
        .startsWith('-',);
    },)
    .flatMap(function valueOf(line,) {
      return scalarTokensOf(line.trim()
        .slice(1,),);
    },);
}

/**
 One matrix row, as the workflow's `fromJSON` expression reads it.
 */
type MatrixRow = Readonly<Record<string, unknown>>;

/**
 A release plan's legs as matrix rows.

 @param legs - one of the release plan's leg lists

 @returns one row per leg

 @example
 ```ts
 toMatrixRows(desktopHosts(PLATFORMS,));
 ```
 */
function toMatrixRows(legs: readonly object[],): readonly MatrixRow[] {
  return legs.map(function rowOf(leg,): MatrixRow {
    return { ...leg, } as MatrixRow;
  },);
}

/**
 Text of the crate registry, whose entries list the archives the publish workflow builds.
 */
const REGISTRY_TEXT = await readFile(
  new URL(
    '../../../crate-release/cli/releasable-crates.json',
    import.meta.url,
  ),
  'utf8',
);

/**
 The runner labels the publish workflow's test matrix can hold, read from the crate release helpers without adding a
 workspace dependency for one check.
 */
const { githubTestRunner, namespaceTestRunnerLabels } = await import(
  new URL('../../../crate-release/cli/src/test-runner-labels.ts', import.meta.url).href
) as {
  readonly githubTestRunner: string;
  readonly namespaceTestRunnerLabels: readonly string[];
};

/**
 The registry's entries, as much of each as this check reads.
 */
const REGISTRY = JSON.parse(REGISTRY_TEXT,) as Record<string, { readonly githubRelease?: { readonly builds: Record<string, string>; }; readonly testsOnNamespaceMachine?: boolean; }>;

/**
 Every archive the crate registry lists, as the rows of the publish workflow's build matrix: its runner and target.
 */
const PUBLISH_BUILDS: readonly { readonly target: string; readonly runner: string; }[] = Object.values(REGISTRY,)
  .flatMap(function buildsOf(entry,) {
    return Object.entries(entry.githubRelease?.builds ?? {},)
      .map(function rowOf([target, runner,],) {
        return {
          target,
          runner,
        };
      },);
  },);

/**
 Every crate's test job, as the rows of the publish workflow's test matrix: its runner.
 */
const PUBLISH_TEST_RUNS: readonly { readonly runner: string | readonly string[]; }[] = Object.values(REGISTRY,)
  .map(function testRunOf(entry,) {
    return {
      runner: entry.testsOnNamespaceMachine === true ? namespaceTestRunnerLabels : githubTestRunner,
    };
  },);

/**
 The matrix rows the release plan publishes, keyed by the expression a workflow's `fromJSON` names.

 Resolving the shared desktop matrix from the platform records means a
 platform added there is covered here too.
 */
const DYNAMIC_MATRIX_ROWS: ReadonlyMap<string, readonly MatrixRow[]> = new Map<string, readonly MatrixRow[]>([
  [
    'needs.detect.outputs.desktop_matrix',
    toMatrixRows(desktopHosts(PLATFORMS,),),
  ],
  // cargo-publish.yml builds one job per archive the crate registry lists, so its Windows legs are the registry's.
  [
    'needs.detect.outputs.build_binaries',
    toMatrixRows(PUBLISH_BUILDS,),
  ],
  // The ZFS suite's share jobs take a matrix of splits, and every share runs on a fixed Linux label.
  [
    'needs.build.outputs.matrix',
    [],
  ],
  // The share of the library's own ZFS tests takes its splits from the job that builds the library, on the same label.
  [
    'needs.library-build.outputs.matrix',
    [],
  ],
  // Its test, publish and release jobs take a matrix too, and every one of them runs on a fixed Linux label.
  [
    'needs.detect.outputs.crate_tests',
    toMatrixRows(PUBLISH_TEST_RUNS,),
  ],
  [
    'needs.detect.outputs.crate_speed_tests',
    toMatrixRows(PUBLISH_TEST_RUNS,),
  ],
  [
    'needs.detect.outputs.publish_stage_1',
    [],
  ],
  [
    'needs.detect.outputs.publish_stage_2',
    [],
  ],
  [
    'needs.detect.outputs.publish_stage_3',
    [],
  ],
  [
    'needs.detect.outputs.releases',
    [],
  ],
  [
    'needs.detect.outputs.publish_alpha',
    [],
  ],
  [
    'needs.detect.outputs.releases_alpha',
    [],
  ],
  [
    'needs.detect.outputs.releases_alpha_tested',
    [],
  ],
  [
    'needs.choose-checks.outputs.check-closure-rust-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-oxlint-packages-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-package-tests-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-rust-lint-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-rust-tests-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-container-tests-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-guard-inspections-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-fuzz-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-browser-tests-matrix',
    [{ shard: 1, shards: 1, },],
  ],
  [
    'needs.choose-checks.outputs.check-music-player-android-app-matrix',
    [{ shard: 1, shards: 1, linter: false, composeFromSlint: false, tools: '', savesGradleBuildCache: false, gradleFamily: 'music-player-gradle-build-v1', },],
  ],
  // The Android host checks of music-player-release.yml run on fixed Linux runners; only the job's matrix is read here.
  [
    'needs.detect.outputs.android_checks_matrix',
    [],
  ],
]);

/**
 The expressions one job's matrix block names inside `fromJSON(...)`.

 @param matrixLines - the job's matrix lines

 @returns each expression's text

 @example
 ```ts
 fromJsonExpressionsOf(['  include: ${{ fromJSON(needs.detect.outputs.desktop_matrix) }}',]);
 ```
 */
function fromJsonExpressionsOf(matrixLines: readonly string[],): readonly string[] {
  const visible = matrixLines.filter(function notIgnored(line,) {
    return !isIgnoredLine(line,);
  },).join('\n',);
  const marker = 'fromJSON(';
  const expressions: string[] = [];
  let at = visible.indexOf(marker,);
  while (at !== (-1)) {
    const open = at + marker.length;
    const close = visible.indexOf(')', open,);
    if (close === (-1)) break;
    expressions.push(visible.slice(open, close,)
      .trim(),);
    at = visible.indexOf(marker, close + 1,);
  }
  return expressions;
}

/**
 The matrix rows a job's matrix block builds from a `fromJSON` expression.

 @param options - the workflow path, the job, and the job's matrix lines

 @returns the rows of every dynamic matrix the job names

 @throws {@link Error} When the job builds a matrix from an expression this check cannot resolve, so a new dynamic
 matrix fails here rather than being skipped silently

 @example
 ```ts
 dynamicRowsOf({ workflowPath: 'x.yml', job: build, matrixLines });
 ```
 */
function dynamicRowsOf({
  workflowPath,
  job,
  matrixLines,
}: {
  readonly workflowPath: string;
  readonly job: Job;
  readonly matrixLines: readonly string[];
},): readonly MatrixRow[] {
  const rows: MatrixRow[] = [];
  for (const expression of fromJsonExpressionsOf(matrixLines,)) {
    const resolved = DYNAMIC_MATRIX_ROWS.get(expression,);
    if (resolved === undefined) {
      const hint = `${workflowPath}: job ${job.id} builds its matrix from ${expression}, whose Windows legs this check cannot resolve; add it beside the release plan's matrices in windows-checkout-long-paths-workflows.unit.test.ts.`;
      throw new Error(hint,);
    }
    rows.push(...resolved,);
  }
  return rows;
}

/**
 A `runs-on` value that names no matrix key and no expression this check can read.
 */
const PLAIN_RUNS_ON: unique symbol = Symbol('the runs-on value is a plain runner label carrying no matrix expression');

/**
 A `runs-on` expression whose matrix key or function this check cannot read.
 */
const UNRESOLVED_RUNS_ON: unique symbol = Symbol('the runs-on expression names a matrix key or function this check could not resolve');

/**
 How a `runs-on` value names its runner: by a matrix key string, by {@link PLAIN_RUNS_ON}, or by
 {@link UNRESOLVED_RUNS_ON}.
 */
type MatrixReference = string | typeof PLAIN_RUNS_ON | typeof UNRESOLVED_RUNS_ON;

/**
 Whether a character may stand in a matrix key.

 @param character - one character

 @returns true for a letter, a digit, `_` or `-`

 @example
 ```ts
 isMatrixKeyCharacter('a',); // true
 ```
 */
function isMatrixKeyCharacter(character: string,): boolean {
  return 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_-'.includes(character,);
}

/**
 Whether every character of a matrix key is one {@link isMatrixKeyCharacter} accepts.

 @param key - the matrix key

 @returns true when the key is not empty and holds only key characters

 @example
 ```ts
 isMatrixKey('runner',); // true
 ```
 */
function isMatrixKey(key: string,): boolean {
  if (key === '') return false;
  for (let index = 0; index < key.length; index += 1) {
    if (!isMatrixKeyCharacter(key.charAt(index,),)) return false;
  }
  return true;
}

/**
 What a `runs-on` value names.

 @param value - one `runs-on` value

 @returns the plain-or-matrix reading

 @example
 ```ts
 matrixReferenceOf('${{ matrix.runner }}',);
 ```
 */
function matrixReferenceOf(value: string,): MatrixReference {
  const trimmed = value.trim();
  if (!(trimmed.startsWith('${{',) && trimmed.endsWith('}}',))) return PLAIN_RUNS_ON;
  const inner = trimmed.slice(3, -2,)
    .trim();
  const prefix = 'matrix.';
  if (!inner.startsWith(prefix,)) return UNRESOLVED_RUNS_ON;
  const key = inner.slice(prefix.length,);
  if (!isMatrixKey(key,)) return UNRESOLVED_RUNS_ON;
  return key;
}

/**
 The label one token of a matrix value holds, whether the value is the label or the JSON of it or of a list.

 @param token - one comma-separated token of the value

 @returns the token without the marks of YAML and JSON

 @example
 ```ts
 labelInJson('\'["windows-latest"',); // 'windows-latest'
 ```
 */
function labelInJson(token: string,): string {
  return ['\'', '"', '[', ']',].reduce(function without(label, mark,) {
    return label.replaceAll(mark, '',);
  }, token,);
}

/**
 Whether a job runs on Windows: by a plain `runs-on` label, by a static matrix leg, by a release plan matrix leg, or not.

 @param options - the workflow path and the job

 @returns the reading: `runs-on`, `matrix` or `not-windows`

 @throws {@link Error} When the job's runner expression cannot be resolved, so it cannot be skipped silently

 @example
 ```ts
 windowsRunKindOf({ workflowPath: 'x.yml', job });
 ```
 */
function windowsRunKindOf({
  workflowPath,
  job,
}: {
  readonly workflowPath: string;
  readonly job: Job;
},): 'matrix' | 'not-windows' | 'runs-on' {
  const runsOn = runsOnValuesOf(job.lines,);
  if (runsOn.some(isWindowsRunner,)) return 'runs-on';
  const matrixLines = matrixLinesOf(job.lines,);
  const matrixRows = dynamicRowsOf({ workflowPath, job, matrixLines, },);
  for (const value of runsOn) {
    const chosen = machinesChosenBy(value,);
    if (chosen.some(isWindowsRunner,)) return 'runs-on';
    if (chosen.length > 0) continue;
    const eitherKey = matrixKeysChosenBetween(value,);
    if (eitherKey.length > 0) {
      for (const key of eitherKey) {
        const labels = matrixValuesOf({ matrixLines, key, },)
          .map(labelInJson,);
        if (labels.length === 0) {
          throw new Error(`${workflowPath}: job ${job.id} has matrix.${key}, whose values this check cannot resolve.`,);
        }
        if (labels.some(isWindowsRunner,)) return 'matrix';
      }
      continue;
    }
    const reference = matrixReferenceOf(value,);
    if (reference === UNRESOLVED_RUNS_ON) {
      if (value.includes('${{',)) {
        throw new Error(`${workflowPath}: job ${job.id} has runs-on ${value}, whose Windows status this check cannot resolve.`,);
      }
      continue;
    }
    if (reference === PLAIN_RUNS_ON) continue;
    const key = reference;
    const staticValues = matrixValuesOf({ matrixLines, key, },);
    if (staticValues.some(isWindowsRunner,)) return 'matrix';
    const dynamicValues = matrixRows.flatMap(function valueOf(row,) {
      const candidate = row[key];
      if ((typeof candidate) === 'string') return [candidate,];
      return [];
    },);
    if (dynamicValues.some(isWindowsRunner,)) return 'matrix';
    if ((staticValues.length === 0) && (matrixLines.length > 0) && (matrixRows.length === 0)) {
      throw new Error(`${workflowPath}: job ${job.id} has matrix.${key}, whose values this check cannot resolve.`,);
    }
  }
  return 'not-windows';
}

/**
 One step of a job: the lines the step holds.
 */
type Step = {
  readonly lines: string[];
};

/**
 The steps of a job, in file order.

 @param jobLines - the job's lines

 @returns one entry per step under the job's `steps:` key

 @example
 ```ts
 stepsOf(['    steps:', '    - name: Checkout', '      uses: actions/checkout@v4',]);
 ```
 */
function stepsOf(jobLines: readonly string[],): readonly Step[] {
  const stepsAt = jobLines.findIndex(function isSteps(line,) {
    return (!isIgnoredLine(line,)) && (indentOf(line,) === 4) && (line.trim() === 'steps:');
  },);
  if (stepsAt === (-1)) return [];
  const after = jobLines.slice(stepsAt + 1,);
  const first = after.find(function notIgnored(line,) {
    return !isIgnoredLine(line,);
  },);
  if (first === undefined) return [];
  const markerIndent = indentOf(first,);
  const steps: Step[] = [];
  for (const line of after) {
    if (isIgnoredLine(line,)) continue;
    const indent = indentOf(line,);
    const trimmed = line.trim();
    if (indent < markerIndent) break;
    if ((indent === markerIndent) && trimmed.startsWith('-',)) {
      steps.push({ lines: [line,], },);
      continue;
    }
    if ((indent === markerIndent) && (!trimmed.startsWith('-',))) break;
    const step = steps.at(-1,);
    if (step !== undefined) step.lines.push(line,);
  }
  return steps;
}

/**
 Whether a step checks the repository out.

 @param step - one step

 @returns true for a step whose `uses` names `actions/checkout`

 @example
 ```ts
 isCheckoutStep({ lines: ['      - uses: actions/checkout@v4',] }); // true
 ```
 */
function isCheckoutStep(step: Step,): boolean {
  return step.lines.some(function namesCheckout(line,) {
    if (isIgnoredLine(line,)) return false;
    const trimmed = line.trim();
    const content = trimmed.startsWith('- ',) ? trimmed.slice(2,)
      .trim() : trimmed;
    if (!content.startsWith('uses:',)) return false;
    const uses = content.slice('uses:'.length,);
    const withoutComment = withoutTrailingComment(uses,);
    const value = unquotedToken(withoutComment,);
    return (value === 'actions/checkout') || value.startsWith('actions/checkout@',);
  },);
}

/**
 Whether a step runs the command that enables Git's long paths.

 @param step - one step

 @returns true for a step whose command line runs {@link LONG_PATHS_COMMAND}

 @example
 ```ts
 enablesLongPaths({ lines: ['      - run: git config --global core.longpaths true',] }); // true
 ```
 */
function enablesLongPaths(step: Step,): boolean {
  return step.lines.some(function runsCommand(line,) {
    return (!isIgnoredLine(line,)) && line.includes(LONG_PATHS_COMMAND,);
  },);
}

//endregion

//region The repository's Windows jobs

/**
 One job that runs on Windows, with how its runner is chosen.
 */
type WindowsJob = {
  readonly workflowPath: string;
  readonly job: Job;
  readonly kind: 'matrix' | 'runs-on';
  readonly dynamicMatrix: boolean;
};

/**
 Repository-relative paths of every workflow file, in sorted order.
 */
const workflowPaths = (await Promise.all([
  Array.fromAsync(glob('.github/workflows/*.yml', { cwd: REPOSITORY_ROOT, },),),
  Array.fromAsync(glob('.github/workflows/*.yaml', { cwd: REPOSITORY_ROOT, },),),
])).flat()
  .toSorted();

/**
 Every workflow file of the repository.
 */
const workflows = await Promise.all(workflowPaths.map(async function read(path,) {
  return {
    path,
    lines: (await readFile(new URL(`../../../../${path}`, import.meta.url,), 'utf8',)).split('\n',),
  };
},),);

/**
 Every job of every workflow that runs on Windows, by `runs-on` or by a matrix leg.
 */
const windowsJobs: readonly WindowsJob[] = workflows.flatMap(function jobsOfWorkflow(workflow,) {
  return jobsOf(workflow.lines,)
    .flatMap(function windowsOfJob(job,) {
      const kind = windowsRunKindOf({ workflowPath: workflow.path, job, },);
      if (kind === 'not-windows') return [];
      const dynamicMatrix = matrixLinesOf(job.lines,)
        .some(function namesFromJson(line,) {
          return (!isIgnoredLine(line,)) && line.includes('fromJSON(',);
        },);
      return [{ workflowPath: workflow.path, job, kind, dynamicMatrix, },];
    },);
},);

/**
 The message naming a Windows job that checks out without the long-path step, and the step it needs.

 @param windowsJob - the offending job

 @returns one line naming the workflow, the job, and the step to add

 @example
 ```ts
 missingStepMessage(windowsJob);
 ```
 */
function missingStepMessage(windowsJob: WindowsJob,): string {
  return `${windowsJob.workflowPath}: job ${windowsJob.job.id} runs on Windows and checks the repository out without the long-path step before its checkout; add this step before the checkout:\n${STEP_TO_ADD}`;
}

//endregion

await describe({
  name: '',
  children: [
    describe({
      name: 'Windows jobs in this repository',
      children: [
        it({
          name: 'are found from a plain runs-on and from a matrix, so a change to the reader cannot pass on an empty set',
          fn: async () => {
            expect(windowsJobs.length,).toBeGreaterThan(0,);
            expect(windowsJobs.some(function plain(job,) {
              return job.kind === 'runs-on';
            },),).toBe(true,);
            expect(windowsJobs.some(function matrix(job,) {
              return job.kind === 'matrix';
            },),).toBe(true,);
            expect(windowsJobs.some(function dynamic(job,) {
              return job.dynamicMatrix;
            },),).toBe(true,);
            // No workflow lists a Windows runner in a matrix written out by hand any more, so the reader of one is held
            // to an invented job.
            expect(windowsRunKindOf({
              workflowPath: 'invented.yml',
              job: {
                id: 'build',
                lines: [
                  '    strategy:',
                  '      matrix:',
                  '        include:',
                  '        - runner: ubuntu-latest',
                  '        - runner: windows-latest',
                  // The expression as a workflow spells it, not a template of this file.
                  '    runs-on: ${'.concat('{ matrix.runner }}',),
                ],
              },
            },),).toBe('matrix',);
            // A choice between two keys of the matrix is read at both of them, the JSON one included.
            for (const [preferred, kind,] of [
              ['\'["windows-latest", "its-cache"]\'', 'matrix',],
              ['\'["a-linux-machine", "its-cache"]\'', 'not-windows',],
            ] as const) {
              expect(windowsRunKindOf({
                workflowPath: 'invented.yml',
                job: {
                  id: 'build',
                  lines: [
                    '    strategy:',
                    '      matrix:',
                    '        include:',
                    '        - runner: ubuntu-latest',
                    `          preferred: ${preferred}`,
                    '    runs-on: ${'.concat('{ (vars.ON == \'true\') && matrix.runner || fromJSON(matrix.preferred) }}',),
                  ],
                },
              },),).toBe(kind,);
            }
          },
        },),
        it({
          name: 'enable Git long paths in a step before every checkout',
          fn: async () => {
            const missing = windowsJobs.flatMap(function checkJob(windowsJob,) {
              const steps = stepsOf(windowsJob.job.lines,);
              const checkoutAt = steps.findIndex(isCheckoutStep,);
              if (checkoutAt === (-1)) return [];
              const hasLongPaths = steps.slice(0, checkoutAt,)
                .some(enablesLongPaths,);
              return hasLongPaths ? [] : [missingStepMessage(windowsJob,),];
            },);
            expect(missing,).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
