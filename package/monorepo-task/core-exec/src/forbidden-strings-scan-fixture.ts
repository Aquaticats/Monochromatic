/**
 The disposable runner the forbidden-strings scan suite drives: a stand-in `PATH`, a run-list fixture, a runner temporary
 folder, and the program started the way `.github/workflows/push-checks.yml` starts it: the step that workflow has run since
 2026-12-06, when it replaced `.github/workflows/forbidden-strings.yml`.

 The program is the source file the workflow runs, not a built copy, because the workflow runs it right after checkout with
 the runner's Node and no installed dependencies. The scanner is the repository's own release binary, so a case's finding is
 the scanner's real answer rather than a stand-in's, which is what the cases of issue 6632 need: that failure was the
 scanner refusing to open a tracked link to a folder.

 The runner's own file names are written here rather than imported from the program: a fixture reads the program only
 through the files it leaves behind, so a case would notice a renamed file as a missing one. The case that reads the
 comparison file is what pins the name this fixture clears.

 Nothing in a fixture reaches the network, a registry or the developer's tools, and every secret in it is a fake.

 @module
 */

import {
  access,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createScanFixtureRepository,
  type ScanFixtureRepository,
  WORKFLOW_FILE_PATH,
  type WorkflowRevision,
} from './forbidden-strings-scan-fixture-repository.ts';
import {
  FAKE_GH_SOURCE,
  FAKE_GIT_SOURCE,
  GIT_CALLS_FIXTURE_VARIABLE,
  GH_CALLS_FILE,
  REAL_GIT_FIXTURE_VARIABLE,
  RUN_LIST_FIXTURE_VARIABLE,
  type RunListRow,
  runListLine,
} from './forbidden-strings-scan-fixture-programs.ts';
import {
  readCalls,
  scannerBinary,
} from './forbidden-strings-scan-fixture-machine-reads.ts';
import {
  APPENDIX_PATH,
  FIXTURE_RULES,
} from './forbidden-strings-scan-fixture-rules.ts';
import {
  collect,
  writeScript,
} from './github-actions-step-fixture-process.ts';

export type {
  GitlinkRequest,
  LinkRequest,
  PutRawNameRequest,
  PutRequest,
  ScanFixtureRepository,
  WorkflowRevision,
} from './forbidden-strings-scan-fixture-repository.ts';
export type { RunListRow, } from './forbidden-strings-scan-fixture-programs.ts';
export {
  APPENDIX_PATH,
  COMMA_RULE,
  FIXTURE_RULE,
  FIXTURE_RULES,
  NAME_RULE,
  NAME_SENTINEL,
  SENTINEL,
  SPACE_RULE,
} from './forbidden-strings-scan-fixture-rules.ts';

/**
 The scan program the workflow runs, which is the file this suite starts.
 */
export const SCAN_PROGRAM: string = join(
  import.meta.dirname,
  'forbidden-strings-cli-scan.ts',
);

/**
 The repository root, which the fixture reads the real workflow file from.
 */
const REPOSITORY_ROOT: string = join(
  import.meta.dirname,
  '../../../..',
);

/**
 The deny-list's file name under the runner temporary folder, as the program writes it.
 */
const RULES_FILE_NAME: string = 'forbidden-strings.rules.txt';

/**
 The comparison file's name, which says what the changed entries were compared against.
 */
const COMPARISON_FILE_NAME: string = 'forbidden-strings.comparison';

/**
 Every file the program may leave under the runner temporary folder, cleared before each run so a second run in one
 fixture never reads the first one's decision.
 */
const STATE_FILE_NAMES: readonly string[] = [
  COMPARISON_FILE_NAME,
  'forbidden-strings.changed-raw',
  'forbidden-strings.whole-tree',
  'forbidden-strings.link-and-gitlink-raw',
  'forbidden-strings.link-target-text',
];

/**
 A workflow revision from before the scope marker, which no run may stand as a baseline for.
 */
const MARKER_FREE_WORKFLOW: string = [
  'name: forbidden-strings',
  '# Pre-marker revision: push runs here scan only their own push range.',
  '',
].join('\n',);

/**
 What one scan run printed and how it ended.
 */
export type ScanRun = {
  /**
   The step's exit status.
   */
  readonly status: number;
  /**
   Standard output, where the steps' own narration lines go.
   */
  readonly stdout: string;
  /**
   Standard error, where the scanner's findings go.
   */
  readonly stderr: string;
};

/**
 What one scan run needs to know about the event it models.
 */
export type ScanRunRequest = {
  /**
   The event GitHub reported.
   */
  readonly eventName: string;
  /**
   The label of the commit this run is for.
   */
  readonly headLabel: string;
  /**
   The branch this run is for.
   */
  readonly branch: string;
  /**
   The `FORBIDDEN_STRINGS_LIST` secret, when a case wants one appended.
   */
  readonly secret?: string;
  /**
   Whether the stand-in `gh` answers that the run list cannot be read, which is one fallback to the whole tree.
   */
  readonly runListFails?: boolean;
};

/**
 A disposable runner for one scan case.
 */
export type ScanFixture = {
  /**
   The fixture's checkout, which is the folder the scan runs in.
   */
  readonly repository: ScanFixtureRepository;
  /**
   The repository's folder.
   */
  readonly checkout: string;
  /**
   The runner temporary folder the scan reads and writes.
   */
  readonly runnerTemp: string;
  /**
   The folder of stand-in programs and their records.
   */
  readonly records: string;
  /**
   Writes the run-list fixture the stand-in `gh` answers from, newest row first.
   */
  readonly writeRuns: (rows: readonly RunListRow[],) => Promise<void>;
  /**
   Runs the scan program once, as the workflow runs it.
   */
  readonly runScan: (request: ScanRunRequest,) => Promise<ScanRun>;
  /**
   Answers the arguments of every Git command the scan started, in order.
   */
  readonly gitCalls: () => Promise<readonly (readonly string[])[]>;
  /**
   Answers the arguments of every `gh run list` the scan started, in order.
   */
  readonly ghCalls: () => Promise<readonly (readonly string[])[]>;
  /**
   Whether the composed deny-list is still under the runner temporary folder.
   */
  readonly rulesFilePresent: () => Promise<boolean>;
  /**
   Reads one file under the runner temporary folder.
   */
  readonly readStateFile: (name: string,) => Promise<string>;
  /**
   Removes the fixture when a `await using` scope ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Reads the workflow's two revisions: the repository's real file, and a stand-in from before the marker.

 @returns Both revisions

 @example
 ```ts
 const revision = await workflowRevision();
 ```
 */
async function workflowRevision(): Promise<WorkflowRevision> {
  return {
    marked: await readFile(
      join(
        REPOSITORY_ROOT,
        WORKFLOW_FILE_PATH,
      ),
      'utf8',
    ),
    markerFree: MARKER_FREE_WORKFLOW,
  };
}

/**
 Creates one disposable runner.

 @returns The runner, ready for a case to write history and run the scan

 @example
 ```ts
 await using fixture = await createScanFixture();
 ```
 */
export async function createScanFixture(): Promise<ScanFixture> {
  /**
   Everything of this fixture lives under one disposable folder of the test scratch root, never the system temporary
   folder.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'forbidden-strings-scan-',
  ),);
  /**
   The checkout the scan runs in.
   */
  const checkout = join(
    root,
    'checkout',
  );
  /**
   `RUNNER_TEMP`, which the scan reads and writes.
   */
  const runnerTemp = join(
    root,
    'runner-temp',
  );
  /**
   The stand-ins' records and the files they read.
   */
  const records = join(
    root,
    'records',
  );
  /**
   The folder that comes first on `PATH`.
   */
  const programs = join(
    root,
    'programs',
  );
  /**
   The scanner's own cache folder, which a run keeps out of the checkout.
   */
  const scannerCache = join(
    root,
    'scanner-cache',
  );
  await Promise.all([
    runnerTemp,
    records,
    programs,
    scannerCache,
  ].map(function make(folder: string,) {
    return mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  /**
   The run-list fixture the stand-in `gh` answers from, empty until a case plants rows.
   */
  const runs = join(
    records,
    'runs.tsv',
  );
  /**
   The file the stand-in `git` appends one JSON line per command to.
   */
  const gitCallsFile = join(
    records,
    'git-calls.jsonl',
  );
  /**
   The file the stand-in `gh` appends one JSON line per call to.
   */
  const ghCallsFile = join(
    records,
    GH_CALLS_FILE,
  );
  /**
   The scanner the program finds on `PATH`, under the name it asks for.
   */
  const scanner = await scannerBinary();
  await Promise.all([
    runs,
    gitCallsFile,
    ghCallsFile,
  ].map(function empty(file: string,) {
    return writeFile(
      file,
      '',
    );
  },),);
  await writeScript({
    path: join(
      programs,
      'gh',
    ),
    source: FAKE_GH_SOURCE,
  },);
  await writeScript({
    path: join(
      programs,
      'git',
    ),
    source: FAKE_GIT_SOURCE,
  },);
  await symlink(
    scanner,
    join(
      programs,
      'forbidden-strings',
    ),
  );
  /**
   The repository a case builds its history in.
   */
  const repository = await createScanFixtureRepository({
    folder: checkout,
    workflowRevision: await workflowRevision(),
  },);
  // The committed shared appendix the deny-list is composed from, as every real checkout has it. The scanner skips rules
  // files by name, so the fixture's own rules never match themselves.
  await repository.put({
    path: APPENDIX_PATH,
    content: FIXTURE_RULES,
  },);

  return {
    repository,
    checkout,
    runnerTemp,
    records,
    async writeRuns(rows: readonly RunListRow[],): Promise<void> {
      await writeFile(
        runs,
        rows.map(function lineOf(row: RunListRow,) {
          return `${runListLine({ row, })}\n`;
        },)
          .join('',),
      );
    },
    async runScan(
      {
        eventName,
        headLabel,
        branch,
        secret = '',
        runListFails = false,
      }: ScanRunRequest,
    ): Promise<ScanRun> {
      await Promise.all(STATE_FILE_NAMES.map(function clear(name: string,) {
        return rm(
          join(
            runnerTemp,
            name,
          ),
          {
            recursive: true,
            force: true,
          },
        );
      },),);
      return await collect({
        command: [
          process.execPath,
          SCAN_PROGRAM,
        ],
        env: {
          PATH: `${programs}:/usr/bin:/bin`,
          HOME: root,
          RUNNER_TEMP: runnerTemp,
          GITHUB_EVENT_NAME: eventName,
          GITHUB_SHA: repository.sha(headLabel,),
          GITHUB_REF_NAME: branch,
          GITHUB_REPOSITORY: 'fixture/fixture',
          GH_TOKEN: 'fixture-token',
          FORBIDDEN_STRINGS_LIST: secret,
          FORBIDDEN_STRINGS_CACHE_DIR: scannerCache,
          FORBIDDEN_STRINGS_BIN: scanner,
          SCAN_FIXTURE_RECORD_DIRECTORY: records,
          SCAN_FIXTURE_GH_READ_FAILS: runListFails ? '1' : '0',
          [RUN_LIST_FIXTURE_VARIABLE]: runs,
          [GIT_CALLS_FIXTURE_VARIABLE]: gitCallsFile,
          [REAL_GIT_FIXTURE_VARIABLE]: '/usr/bin/git',
        },
        cwd: checkout,
      },);
    },
    async gitCalls(): Promise<readonly (readonly string[])[]> {
      return await readCalls(gitCallsFile,);
    },
    async ghCalls(): Promise<readonly (readonly string[])[]> {
      return await readCalls(ghCallsFile,);
    },
    async rulesFilePresent(): Promise<boolean> {
      try {
        await access(join(
          runnerTemp,
          RULES_FILE_NAME,
        ),);
        return true;
      }
      catch (error) {
        // A deleted deny-list is the answer this asks about; anything else is a real failure.
        if (((typeof error) === 'object') && (error !== null)
          && ('code' in error)
          && (error.code === 'ENOENT'))
          return false;
        throw error;
      }
    },
    async readStateFile(name: string,): Promise<string> {
      return await readFile(
        join(
          runnerTemp,
          name,
        ),
        'utf8',
      );
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
