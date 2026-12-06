/**
 One run of the push-checks workflow, decided: the event's own names, the reads of Git and the Actions API, and the lines
 the step appends to `GITHUB_OUTPUT`.

 This module holds everything the step does that needs the runner it runs on; the entry beside it is the script that calls
 it, so the whole of a decision is reachable from a test that gives it a stand-in program.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { appendFile, readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  CHECK_CATALOGUE,
  recordStepNameOf,
} from './ci-push-checks-catalogue.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  checkoutDiffersUnder,
  commitBefore,
  commitOf,
  fileTextOf,
  fileTextsOf,
  isAncestorOf,
  mergeBaseOf,
  treePathsOf,
} from './ci-push-checks-git.ts';
import {
  type ManifestFile,
  manifestGraphOf,
} from './ci-push-checks-manifests.ts';
import {
  outputLinesOf,
  planOf,
  runKindOf,
} from './ci-push-checks-plan.ts';
import {
  readRecordsOf,
  RUNS_READ_LIMIT,
} from './ci-push-checks-records.ts';
import {
  type Absence,
  type ChangedPaths,
  NOTHING_FOUND,
  present,
  type ProgramRun,
  type ProgramRunner,
  type PushCheck,
  type RecordState,
  type WorkflowEventName,
} from './ci-push-checks-types.ts';

//region The event's own names

/**
 The events the workflow starts on, which are the only ones the plan decides for.
 */
const KNOWN_EVENTS: readonly WorkflowEventName[] = [
  'push',
  'pull_request',
  'merge_group',
  'schedule',
  'workflow_dispatch',
];

/**
 The part of `GITHUB_WORKFLOW_REF` that holds the workflow's own file name.

 `GITHUB_WORKFLOW_REF` holds `<owner>/<repository>/.github/workflows/<file>@<ref>`, so the file is what stands between its
 last folder separator and its last `@`.
 */
const WORKFLOW_FILE_LEAD = '.github/workflows/';
/**
 The byte that separates a workflow file's name from the ref `GITHUB_WORKFLOW_REF` names.
 */
const REF_SEPARATOR = '@';

/**
 The folder every tracked manifest sits under, which the graph is read from and nowhere else.
 */
const MANIFEST_FOLDER = 'package/';
/**
 The file name that makes a manifest a workspace package's.
 */
const PACKAGE_MANIFEST_NAME = 'package.json';
/**
 The file name that makes a manifest a crate's.
 */
const CARGO_MANIFEST_NAME = 'Cargo.toml';

/**
 The window the daily run counts back over: one day.

 The owner's answer of 2026-12-06 reads as "a macOS or Windows job starts when anything it depends on changed during the
 day", and the daily schedule is the day.
 */
const DAY_MILLISECONDS = 86_400_000;

//endregion The event's own names

//region Running the two programs the plan reads through

/**
 The longest a single `git` or `gh` read may take before it is ended, in milliseconds.

 A read that never returns would hold the whole workflow, and the step's own timeout would fail the run without naming
 which read stalled.
 */
const PROGRAM_DEADLINE_MILLISECONDS = 120_000;

/**
 The most one read may answer, in bytes.

 The tree listing of this repository is a few megabytes; the cap is what keeps a runaway answer from filling the runner's
 memory while staying far above anything a real answer reaches.
 */
const MAX_OUTPUT_BYTES = 67_108_864;

/**
 The status a read reports when the program ended without a status of its own, through the deadline, which is a failure.
 */
const UNREADABLE_STATUS = 1;

/**
 Runs one program without a shell, so no value it is given can become shell syntax.

 @param program - the program's own name, which stands once in front of its arguments

 @param args - the arguments after the program's name

 @param input - what is written to the program's standard input, or an empty string for a program that reads none

 @returns its status, its standard output and its standard error

 @throws {@link SelectionError} when the program cannot be started at all, which is not a failed read

 @example
 ```ts
 await runProgram({ program: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
export async function runProgram({
  program,
  args,
  input = '',
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly input?: string;
},): Promise<ProgramRun> {
  /**
   The child, whose deadline ends a read that never returns.
   */
  const child = spawn(program, [...args,], {
    stdio: ['pipe', 'pipe', 'pipe'],
    timeout: PROGRAM_DEADLINE_MILLISECONDS,
    windowsHide: true,
  },);
  child.stdin.end(input, 'utf8',);
  /**
   Everything the child wrote, and its own ending, collected together.
   */
  const [stdout, stderr, closed] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(child, 'close',),
  ],).catch(function refused(error: unknown,) {
    throw new SelectionError(`${program} could not be started: ${String(error,)}`,);
  },);
  /**
   The status the child ended with, which is the second word of the close event.
   */
  const code = closed[0] ?? UNREADABLE_STATUS;
  if (stdout.length > MAX_OUTPUT_BYTES || stderr.length > MAX_OUTPUT_BYTES) {
    throw new SelectionError(`${program} answered more than ${String(MAX_OUTPUT_BYTES,)} bytes`,);
  }
  return {
    code,
    stdout,
    stderr,
  };
}

//endregion Running the two programs the plan reads through

//region Reading what the runner says

/**
 One environment value, named once.

 @param name - the variable's name

 @returns the value, or an empty string when the variable is unset

 @example
 ```ts
 environmentOf('GITHUB_OUTPUT');
 ```
 */
function environmentOf(name: string,): string {
  return process.env[name] ?? '';
}

/**
 The first environment value that is set, in the order the caller prefers them.

 @param names - the variable names, most preferred first

 @returns the first value that is not empty, or an empty string when none is set

 @example
 ```ts
 firstOf(['CI_PUSH_CHECKS_EVENT', 'GITHUB_EVENT_NAME']);
 ```
 */
function firstOf(names: readonly string[],): string {
  for (const name of names) {
    /**
     The value this name holds, if it holds one.
     */
    const value = environmentOf(name,);
    if (value !== '') return value;
  }
  return '';
}

/**
 The event the run was started by.

 @returns the event's name

 @throws {@link SelectionError} when the name is missing or is not one the workflow starts on

 @example
 ```ts
 eventOf(); // 'push'
 ```
 */
export function eventOf(): WorkflowEventName {
  /**
   The name GitHub's own variable holds, which a caller may override for a replay.
   */
  const name = firstOf([
    'CI_PUSH_CHECKS_EVENT',
    'GITHUB_EVENT_NAME',
  ],);
  if (name === '') throw new SelectionError('GITHUB_EVENT_NAME is required to decide for a run',);
  for (const known of KNOWN_EVENTS) {
    if (known === name) return known;
  }
  throw new SelectionError(`this workflow has no rule for the ${name} event`,);
}

/**
 The workflow file the run belongs to, whose past runs the store is read from.

 @returns the file's name, as `push-checks.yml`

 @throws {@link SelectionError} when neither the override nor GitHub's own reference names a file

 @example
 ```ts
 workflowFileOf(); // 'push-checks.yml'
 ```
 */
export function workflowFileOf(): string {
  /**
   The file a caller named, which a test uses instead of GitHub's own reference.
   */
  const named = environmentOf('CI_PUSH_CHECKS_WORKFLOW_FILE',);
  if (named !== '') return named;
  /**
   The reference GitHub gives a run, which ends with the file and the ref it ran from.
   */
  const reference = environmentOf('GITHUB_WORKFLOW_REF',);
  /**
   Where the workflows folder ends and the file's own name begins.
   */
  const leadAt = reference.indexOf(WORKFLOW_FILE_LEAD,);
  if (leadAt === (-1)) {
    throw new SelectionError('GITHUB_WORKFLOW_REF names no workflow file, so past runs cannot be listed',);
  }
  /**
   Where the file's name ends and the ref begins.
   */
  const refAt = reference.lastIndexOf(REF_SEPARATOR,);
  if (refAt < leadAt) {
    throw new SelectionError('GITHUB_WORKFLOW_REF names no workflow file, so past runs cannot be listed',);
  }
  return reference.slice(
    leadAt + WORKFLOW_FILE_LEAD.length,
    refAt,
  );
}

/**
 The moment the daily window is counted back from.

 @returns the moment, which a caller may name instead of the clock

 @throws {@link SelectionError} when an override is not a moment

 @example
 ```ts
 momentOf(); // new Date()
 ```
 */
export function momentOf(): Date {
  /**
   The moment a caller named, which a test uses instead of the clock.
   */
  const named = environmentOf('CI_PUSH_CHECKS_NOW',);
  if (named === '') return new Date();
  /**
   The named moment as a number of milliseconds.
   */
  const parsed = Date.parse(named,);
  if (Number.isNaN(parsed,)) throw new SelectionError(`CI_PUSH_CHECKS_NOW is not a moment: ${named}`,);
  return new Date(parsed,);
}

/**
 How many runs of the workflow the store may read.

 @returns the cap, as the environment names it or as the module's own default

 @throws {@link SelectionError} when an override is not a positive whole number

 @example
 ```ts
 runsLimitOf(); // RUNS_READ_LIMIT
 ```
 */
export function runsLimitOf(): number {
  /**
   The cap a caller named, which a test uses to exercise the cap itself.
   */
  const named = environmentOf('CI_PUSH_CHECKS_RUNS',);
  if (named === '') return RUNS_READ_LIMIT;
  /**
   The cap as a number.
   */
  const parsed = Math.trunc(Number(named,),);
  if ((!Number.isSafeInteger(parsed,)) || (parsed < 1)) {
    throw new SelectionError(`CI_PUSH_CHECKS_RUNS is not a count of runs: ${named}`,);
  }
  return parsed;
}

//endregion Reading what the runner says

//region Reading the manifests the graph is built from

/**
 Every manifest the tree of one commit holds, with its text, read in parallel.

 The paths come from the commit's own tree rather than from a folder walk, so a generated file that no commit tracked can
 never add an edge to the graph.

 @param options - the commit whose tree is read, and the runner every read goes through

 @returns each workspace and crate manifest, with its text

 @example
 ```ts
 await manifestsOf({ commit: head, runner });
 ```
 */
/**
 Every manifest the tree of one commit holds, with its text, read in parallel.

 The paths come from the commit's own tree rather than from a folder walk, so a generated file that no commit tracked can
 never add an edge to the graph.

 @param commit - the commit whose own tree is read

 @param runner - the program every read goes through

 @returns each workspace and crate manifest, with its text

 @example
 ```ts
 await manifestsOf({ commit: head, runner });
 ```
 */
export async function manifestsOf({
  commit,
  runner,
}: {
  readonly commit: string;
  readonly runner: ProgramRunner;
},): Promise<readonly ManifestFile[]> {
  /**
   Every path the commit's tree holds under `package/` that is a manifest.
   */
  const paths = (await treePathsOf({
    runner,
    commit,
  },)).filter(function isManifest(path: string,): boolean {
    if (!path.startsWith(MANIFEST_FOLDER,)) return false;
    return path.endsWith(`/${PACKAGE_MANIFEST_NAME}`,) || path.endsWith(`/${CARGO_MANIFEST_NAME}`,);
  },);
  /**
   Whether the checkout's own folders differ from this commit, which decides where a manifest's text is read from.
   */
  const fromTheCommit = await checkoutDiffersUnder({
    runner,
    commit,
    folder: MANIFEST_FOLDER,
  },);
  /**
   Each manifest's text: one batch read of the commit's own blobs, or one disk read per file when the disk holds the
   commit.
   */
  const texts = fromTheCommit
    ? await fileTextsOf({
      runner,
      commit,
      paths,
    },)
    : await textsFromCheckout(paths,);
  /**
   The manifests, paired with the paths the tree listed.
   */
  const manifests: ManifestFile[] = [];
  for (const path of paths) {
    /**
     The text of this manifest, when the commit still holds it.
     */
    const text = texts.get(path,);
    if (text === undefined) continue;
    manifests.push({
      path,
      text,
    },);
  }
  return manifests;
}

/**
 Each manifest's text, read from the checkout's own disk, which holds the commit when the working tree is clean there.

 @param paths - every manifest path the commit's tree lists

 @returns each file's text by its path, and no entry for a file the disk no longer holds

 @example
 ```ts
 await textsFromCheckout(['package/logger/core/package.json']);
 ```
 */
async function textsFromCheckout(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
  /**
   Each file's text, by the path it was read from.
   */
  const texts = new Map<string, string>();
  for (const path of paths) {
    try {
      texts.set(path, await readFile(join(process.cwd(), path,), 'utf8',),);
    }
    catch {
      continue;
    }
  }
  return texts;
}

//endregion Reading the manifests the graph is built from

//region The plan

/**
 What a run that reads no records answers for every check.
 */
const NOTHING: {
  readonly stateOf: ReadonlyMap<string, RecordState>;
  readonly detail: string
} = {
  stateOf: new Map<string, RecordState>(),
  detail: 'this run reads no record',
};

/**
 The record steps the workflow must spell, one line each, printed by `--print-record-steps`.

 @returns one `id<TAB>step name` line per check

 @example
 ```ts
 recordStepLines(); // ['build-logger-core\trecord build-logger-core ci-push-checks-task-v1']
 ```
 */
export function recordStepLines(): readonly string[] {
  return CHECK_CATALOGUE.map(function lineOf(check: PushCheck,): string {
    return `${check.id}\t${recordStepNameOf({ check, },)}`;
  },);
}

/**
 One check's range, read at most once per anchor commit.

 @param options - the runner and this head

 @returns a reader that answers for one anchor commit

 @example
 ```ts
 const changedPathsFrom = changedPathsReader({ runner, headCommit });
 await changedPathsFrom(record);
 ```
 */
/**
 One check's range, read at most once per anchor commit.

 @param runner - the program every read goes through

 @param headCommit - the commit this run validates

 @returns a reader that answers for one anchor commit

 @example
 ```ts
 const changedPathsFrom = changedPathsReader({ runner, headCommit });
 await changedPathsFrom(record);
 ```
 */
export function changedPathsReader({
  runner,
  headCommit,
}: {
  readonly runner: ProgramRunner;
  readonly headCommit: string;
},): (start: string,) => Promise<ChangedPaths> {
  /**
   Each anchor's range, kept because several checks usually anchor at the same commit.
   */
  const kept = new Map<string, Promise<ChangedPaths>>();
  return function changedPathsAt(start: string,): Promise<ChangedPaths> {
    /**
     The range this anchor's own read answers, or the one an earlier check already read.
     */
    const held = kept.get(start,);
    if (held !== undefined) return held;
    /**
     The range, which a pull request compares against its merge base and a push against the commit itself.
     */
    const read = (async function readRange(): Promise<ChangedPaths> {
      /**
       The commit the comparison starts at: the merge base of a cumulative comparison, or the anchor itself.
       */
      const base = await mergeBaseOf({
        runner,
        left: start,
        right: headCommit,
      },);
      /**
       The commit the comparison reads from, which is the anchor when the two share no history.
       */
      const from = base.present ? base.value : start;
      return {
        start: from,
        paths: new Set(await changedPathsOf({
          runner,
          from,
          to: headCommit,
        },),),
      };
    })();
    kept.set(
      start,
      read,
    );
    return read;
  };
}

/**
 The whole plan for this run, written into `GITHUB_OUTPUT`.

 @param runner - every read goes through this program

 @returns the line the run's log ends with, saying what was planned

 @throws {@link SelectionError} when an input the plan needs is missing, or a read it needs fails

 @example
 ```ts
 await decideRun({ runner });
 ```
 */
export async function decideRun({
  runner,
}: {
  readonly runner: ProgramRunner;
},): Promise<string> {
  /**
   Where the lines are appended, which must be named before anything is decided.
   */
  const outputPath = environmentOf('GITHUB_OUTPUT',);
  if (outputPath === '') throw new SelectionError('GITHUB_OUTPUT is required to publish the plan',);
  /**
   The event the run was started by.
   */
  const event = eventOf();
  /**
   The kind of run the event and the ref name.
   */
  const kind = runKindOf({
    event,
    ref: firstOf([
      'CI_PUSH_CHECKS_REF',
      'GITHUB_REF',
    ],),
  },);
  /**
   The commit this run validates, as GitHub names it.
   */
  const namedHead = firstOf([
    'CI_PUSH_CHECKS_HEAD',
    'GITHUB_SHA',
  ],);
  if (namedHead === '') throw new SelectionError('GITHUB_SHA is required to name the commit this run validates',);
  /**
   The commit every read is anchored at, which this checkout must actually hold.
   */
  const held = await commitOf({
    runner,
    revision: namedHead,
  },);
  if (!held.present) throw new SelectionError(`this checkout does not hold ${namedHead}, so no range can be read`,);
  /**
   The commit this run validates, as this checkout names it.
   */
  const head = held.value;

  /**
   What the record store answered for each check, when this run reads it at all.
   */
  const records = kind === 'push-main'
    ? await readRecordsOf({
      runner,
      repository: firstOf([
        'CI_PUSH_CHECKS_REPOSITORY',
        'GITHUB_REPOSITORY',
      ],),
      workflowFile: workflowFileOf(),
      headCommit: head,
      ownRunId: Math.trunc(Number(firstOf([
        'CI_PUSH_CHECKS_RUN_ID',
        'GITHUB_RUN_ID',
      ],) || 0,),),
      checks: CHECK_CATALOGUE,
      isAncestorOf: async function descends(candidate: string,): Promise<boolean> {
        /**
         The candidate as this checkout names it, or nothing when a shallow clone does not hold it.
         */
        const commit = await commitOf({
          runner,
          revision: candidate,
        },);
        if (!commit.present) return false;
        return isAncestorOf({
          runner,
          candidate: commit.value,
          head,
        },);
      },
      runsLimit: runsLimitOf(),
    },)
    : NOTHING;
  /**
   What one check's record is, which a run that reads no records answers as absent for every check.

   @param id - the check's own id

   @returns what the store answered for it, or absent when this run read no records

   @example
   ```ts
   recordOfCheck('lint');
   ```
   */
  function recordOfCheck(id: string,): RecordState {
    return records.stateOf
      .get(id,)
      ?? { kind: 'absent', };
  }
  /**
   The commit the daily window starts at, which only the daily run reads.
   */
  const dayStart = kind === 'schedule'
    ? await commitBefore({
      runner,
      head,
      moment: new Date(momentOf()
        .getTime()
        - DAY_MILLISECONDS,),
    },)
    : NOTHING_FOUND;

  /**
   Every check's answer for this run.
   */
  const decisions = await planOf({
    kind,
    headCommit: head,
    baseCommit: firstOf(['CI_PUSH_CHECKS_BASE',],),
    dayStart: dayStart.present ? dayStart.value : '',
    checks: CHECK_CATALOGUE,
    graph: manifestGraphOf(await manifestsOf({
      commit: head,
      runner,
    },),),
    recordOf: recordOfCheck,
    changedPathsFrom: changedPathsReader({
      runner,
      headCommit: head,
    },),
  },);
  /**
   The lines the workflow reads, which are appended in one write so a half-written plan can never be read.
   */
  await appendFile(
    outputPath,
    `${outputLinesOf({
    event,
    headCommit: head,
    decisions,
    recordsDetail: records.detail,
  },)
      .join('\n',)}\n`,
    'utf8',
  );
  return `planned ${String(decisions.length,)} checks for a ${event} run at ${head}; ${records.detail}`;
}

//endregion The plan
