/**
 The disposable runner the forbidden-strings scan suite drives: a stand-in `PATH`, a run-list fixture, a runner temporary
 folder, and the program started the way `.github/workflows/forbidden-strings.yml` starts it.

 The program is the source file the workflow runs, not a built copy, because the workflow runs it right after checkout with
 the runner's Node and no installed dependencies. The scanner is the repository's own release binary, so a case's finding
 is the scanner's real answer rather than a stand-in's, which is what the cases of issue 6632 need: that failure was the
 scanner refusing to open a tracked link to a folder.

 Nothing in a fixture reaches the network, a registry or the developer's tools, and every secret in it is a fake.

 @module
 */

import {
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  createScanFixtureRepository,
  type ScanFixtureRepository,
  WORKFLOW_FILE_PATH,
  type WorkflowRevision,
} from './forbidden-strings-scan-fixture-repository.ts';
import { SHARED_APPENDIX_PATH, } from './forbidden-strings-scan-rules-file.ts';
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
  collect,
  writeScript,
} from './github-actions-step-fixture-process.ts';

export type {
  GitlinkRequest,
  LinkRequest,
  PutRequest,
  ScanFixtureRepository,
} from './forbidden-strings-scan-fixture-repository.ts';
export type { RunListRow, WorkflowRevision, } from './forbidden-strings-scan-fixture-programs.ts';

/**
 The scan program the workflow runs, which is the file this suite starts.
 */
export const SCAN_PROGRAM = join(import.meta.dirname, 'forbidden-strings-cli-scan.ts',);

/**
 The repository root, which the fixture reads the real workflow file from.
 */
const REPOSITORY_ROOT = join(import.meta.dirname, '../../../..',);

/**
 The scanner crate's folder, whose release binary is the scanner every case uses.
 */
const SCANNER_CRATE_FOLDER = join(
  REPOSITORY_ROOT,
  'package/forbidden-strings/cli',
);

/**
 The rule name of the fixture's content rule.
 */
export const FIXTURE_RULE = 'ci-scope-fixture-sentinel';

/**
 The literal the fixture's content rule forbids.
 */
export const SENTINEL = 'zzq-scope-violation-sentinel';

/**
 The rule name of the fixture's pathname rule, which matches one whole name segment.
 */
export const NAME_RULE = 'ci-scope-fixture-name';

/**
 The name segment the fixture's pathname rule forbids.
 */
export const NAME_SENTINEL = 'zzqnametoken';

/**
 The rule name of the fixture rule that spans a space, so a name split there stops matching.
 */
export const SPACE_RULE = 'ci-scope-fixture-space';

/**
 The rule name of the fixture rule that spans a comma, for the same reason.
 */
export const COMMA_RULE = 'ci-scope-fixture-comma';

/**
 The fixture deny-list, in the scanner's tail rule-file format, holding one named rule per planted violation.

 Each rule is named so an assertion can say which rule fired; a name rule matches a whole segment, and the space and comma
 rules span the byte a shell would split a name at.
 */
export const FIXTURE_RULES = [
  '# Fixture deny-list for the CI scan-scope regression tests.',
  `==> ${FIXTURE_RULE} <==`,
  SENTINEL,
  `==> ${NAME_RULE} <==`,
  NAME_SENTINEL,
  `==> ${SPACE_RULE} <==`,
  'zzq name',
  `==> ${COMMA_RULE} <==`,
  'zzq,name',
  '==> ci-scope-fixture-line <==',
  'zzqline',
  '',
].join('\n',);

/**
 A workflow revision from before the scope marker, which no run may stand as a baseline for.
 */
const MARKER_FREE_WORKFLOW = [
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
  readonly writeRuns: (rows: readonly RunListRow[],) => void;
  /**
   Runs the scan program once, as the workflow runs it.
   */
  readonly runScan: (request: ScanRunRequest,) => Promise<ScanRun>;
  /**
   Answers the arguments of every Git command the scan started, in order.
   */
  readonly gitCalls: () => readonly (readonly string[])[];
  /**
   Answers the arguments of every `gh run list` the scan started, in order.
   */
  readonly ghCalls: () => readonly (readonly string[])[];
  /**
   Whether the composed deny-list is still under the runner temporary folder.
   */
  readonly rulesFilePresent: () => boolean;
  /**
   Reads one file under the runner temporary folder.
   */
  readonly readStateFile: (name: string,) => string;
  /**
   Removes the fixture when a `await using` scope ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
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
 The scanner binary every case drives.

 `FORBIDDEN_STRINGS_BIN` names another one, which is how a case can prove the suite fails when the binary is missing.

 @returns The binary's path

 @throws {@link Error} When it is not built, naming the task that builds it

 @example
 ```ts
 const scanner = scannerBinary();
 ```
 */
function scannerBinary(): string {
  /**
   The binary's path, as the crate's own build task leaves it.
   */
  const binary = process.env.FORBIDDEN_STRINGS_BIN
    ?? join(SCANNER_CRATE_FOLDER, 'target/release/forbidden-strings',);
  if (!existsSync(binary,)) {
    throw new Error(
      `The scanner binary ${binary} is not built, and every case of this suite drives the real scanner. Build it with \`mise run //package/forbidden-strings/cli:build\`, or set FORBIDDEN_STRINGS_BIN to a built scanner.`,
    );
  }
  return binary;
}

/**
 The workflow's two revisions, read once: the repository's real file and a stand-in from before the marker.
 */
function workflowRevision(): WorkflowRevision {
  return {
    marked: readFileSync(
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
 Reads the JSON lines a stand-in recorded.

 @param path - The record file

 @returns One parsed argument list per line, in the order the calls were made

 @example
 ```ts
 const calls = readCalls(join(records, GH_CALLS_FILE));
 ```
 */
function readCalls(path: string,): readonly (readonly string[])[] {
  return readFileSync(
    path,
    'utf8',
  )
    .split('\n',)
    .filter(function isLine(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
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
   Everything of this fixture lives under one disposable folder.
   */
  const root = mkdtempSync(join(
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
   The stand-ins' records and the folders they read.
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
  for (const folder of [
    runnerTemp,
    records,
    programs,
    scannerCache,
  ]) {
    mkdirSync(
      folder,
      { recursive: true, },
    );
  }
  /**
   The run-list fixture the stand-in `gh` answers from, empty until a case plants rows.
   */
  const runs = join(
    records,
    'runs.tsv',
  );
  writeFileSync(
    runs,
    '',
  );
  /**
   The file the stand-in `git` appends one JSON line per command to, and the one the stand-in `gh` records its calls in.
   */
  const gitCallsFile = join(
    records,
    'git-calls.jsonl',
  );
  const ghCallsFile = join(
    records,
    GH_CALLS_FILE,
  );
  for (const callsFile of [
    gitCallsFile,
    ghCallsFile,
  ]) {
    writeFileSync(
      callsFile,
      '',
    );
  }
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
  /**
   The scanner, found on `PATH` under the name the program asks for.
   */
  symlinkSync(
    scannerBinary(),
    join(
      programs,
      'forbidden-strings',
    ),
  );
  /**
   The repository a case builds its history in.
   */
  const repository = createScanFixtureRepository({
    folder: checkout,
    workflowRevision: workflowRevision(),
  },);
  // The committed shared appendix the deny-list is composed from, as every real checkout has it; the scanner skips its
  // own rules files by name, so the fixture's rules never match themselves.
  repository.put({
    path: SHARED_APPENDIX_PATH,
    content: FIXTURE_RULES,
  },);
  /**
   The state files one run writes, which the next run in the same fixture must not read.
   */
  const stateFiles = [
    'forbidden-strings.comparison',
    'forbidden-strings.changed-raw',
    'forbidden-strings.whole-tree',
    'forbidden-strings.link-and-gitlink-raw',
  ];
  return {
    repository,
    checkout,
    runnerTemp,
    records,
    writeRuns(rows: readonly RunListRow[],): void {
      writeFileSync(
        runs,
        rows.map(function lineOf(row: RunListRow,) {
          return `${runListLine({ row, })}\n`;
        },)
          .join('',),
      );
    },
    async runScan({ eventName, headLabel, branch, secret = '', runListFails = false, }: ScanRunRequest,): Promise<ScanRun> {
      // A CI job starts with an empty runner temporary folder; clearing what the steps hand each other keeps a second run
      // in one fixture from reading the first one's decision.
      for (const name of stateFiles)
        rmSync(
          join(
            runnerTemp,
            name,
          ),
          { force: true, },
        );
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
          FORBIDDEN_STRINGS_BIN: scannerBinary(),
          SCAN_FIXTURE_RECORD_DIRECTORY: records,
          SCAN_FIXTURE_GH_READ_FAILS: runListFails ? '1' : '0',
          [RUN_LIST_FIXTURE_VARIABLE]: runs,
          [GIT_CALLS_FIXTURE_VARIABLE]: gitCallsFile,
          [REAL_GIT_FIXTURE_VARIABLE]: '/usr/bin/git',
        },
        cwd: checkout,
      },);
    },
    gitCalls(): readonly (readonly string[])[] {
      return readCalls(gitCallsFile,);
    },
    ghCalls(): readonly (readonly string[])[] {
      return readCalls(ghCallsFile,);
    },
    rulesFilePresent(): boolean {
      return existsSync(join(
        runnerTemp,
        'forbidden-strings.rules.txt',
      ),);
    },
    readStateFile(name: string,): string {
      return readFileSync(
        join(
          runnerTemp,
          name,
        ),
        'utf8',
      );
    },
    async [Symbol.asyncDispose]() {
      await Promise.resolve();
      rmSync(
        root,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
