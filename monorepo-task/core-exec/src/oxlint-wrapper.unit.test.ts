import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import spawn, { SubprocessError, } from 'nano-spawn';
import {
  chmodSync,
  mkdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

/**
 This package's directory, where the built wrapper and the fixture folders live.
 */
const PACKAGE_DIRECTORY = join(import.meta.dirname, '..',);
/**
 Built command-line wrapper under test, the file every `lint:oxlint` task runs.
 */
const ENTRY = join(PACKAGE_DIRECTORY, 'dist', 'final', 'node', 'oxlint-wrapper.mjs',);
/**
 Exit status the wrapper reports when it lets Oxlint's own status decide.
 */
const FINDINGS_EXIT = 1;
/**
 Env variable that tells the stand-in Oxlint which run to imitate.
 */
const STUB_MODE_VARIABLE = 'STUB_MODE';
/**
 What the stand-in Oxlint prints as its summary on a clean run.
 */
const CLEAN_SUMMARY = 'Found 0 warnings and 0 errors.';
/**
 What the stand-in prints as its summary when it produced a diagnostic.
 */
const FINDINGS_SUMMARY = 'Found 0 warnings and 1 errors.';
/**
 Rust panic report the real tsrs-lint 7.1.0 backend printed under Oxlint with
 `TSRS_CHECKER_ASSIGNMENT=bogus`, quoted in
 `doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md`.
 */
const CRASH_REPORT = "\nthread 'lint-program-0' (1705693) panicked at crates/tsrs_compiler/src/checkerpool.rs:2242:9:\n"
  + 'unknown checker assignment "bogus" (locality, go, file:<path>, random:<seed>)\n'
  + 'note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n'
  + "\nthread 'tsrs-lint' (1705639) panicked at crates/tsrs_lint/src/engine.rs:472:5:\n"
  + 'a scoped thread panicked\ntsrs-lint panicked\n';
/**
 First line of the captured Rust panic report, which the wrapper names in its failure.
 */
const CRASH_HEADER
  = "thread 'lint-program-0' (1705693) panicked at crates/tsrs_compiler/src/checkerpool.rs:2242:9:";
/**
 Captured report with every single quote shell-escaped for embedding in the stand-in's single-quoted
 `printf` argument.
 */
const CRASH_REPORT_SHELL = CRASH_REPORT.replaceAll("'", String.raw`'\''`,);
/**
 Text the wrapper must print when the run's analysis crashed, which names the consequence.
 */
const INCOMPLETE_RUN_NOTE = 'findings are incomplete';
/**
 Source file the stand-in reports missing semantic evidence for.
 */
const LOST_SOURCE_FILE = '/repo/package/pi-plugin/cost-dismissal/src/credential.ts';
/**
 Second source file the stand-in reports missing semantic evidence for.
 */
const SECOND_LOST_SOURCE_FILE = '/repo/package/pi-plugin/cost-dismissal/src/index.ts';
/**
 File outside every configured project, whose refusal is a known state in a good run.
 */
const KNOWN_GAP_FILE = '/repo/package/pi-plugin/cost-dismissal/standalone.ts';
/**
 Warning the plugin prints when the semantic bridge dies, copied from the capture in
 `doc/troubleshooting/typescript-7-config-registry-nil-panic.md` ("Symptom"), with the checkout path and source
 name replaced.
 */
const LOST_EVIDENCE_WARNING = `[warn] [2026-12-16T03:48:20.949Z] [preference] semantic evidence unavailable for ${LOST_SOURCE_FILE}: api-unavailable: SemanticBridgeError: TypeScript 7.1.0-beta synchronous API stopped accepting requests: Error: Unexpected EOF while reading from child process (unknown reason)\n`;
/**
 One warning per file that lost its evidence, as the plugin prints them for a dead bridge.
 */
const LOST_EVIDENCE_WARNINGS = `${LOST_EVIDENCE_WARNING}[warn] [2026-12-16T03:48:20.950Z] [preference] semantic evidence unavailable for ${SECOND_LOST_SOURCE_FILE}: api-unavailable: SemanticBridgeError: TypeScript 7.1.0-beta synchronous API was retired after a terminal channel failure; this process does not start a replacement channel.\n`;
/**
 Warning a good run prints for a task file outside every configured project, copied from the
 capture in `package/pi-shared/subagent-driver/doc/lint/semantic-evidence-the-readonly-rule-could-not-read.md`,
 with the checkout path replaced.
 */
const KNOWN_GAP_WARNING = `[warn] [2026-12-16T03:43:23.502Z] [preference] semantic evidence unavailable for ${KNOWN_GAP_FILE}: project-not-found: SemanticBridgeError: TypeScript found no configured project for ${KNOWN_GAP_FILE}.\n`;

/**
 Stand-in `oxlint` that imitates one run shape, chosen by `STUB_MODE`.

 `clean` and `findings` are ordinary runs. `crash-clean` prints a crash report on standard
 error while reporting a clean summary, which is the shape a crashed analyzer leaves behind.
 `crash-findings` adds a diagnostic to that shape. `half-report` prints a crash header with no
 runtime report beside it, which is not a crash. `evidence-loss-clean` and `evidence-loss-findings`
 print the warnings a dead semantic bridge leaves while reporting the summary of each run shape.
 `known-gap-clean` prints only the warning a good run gives for a file outside every configured
 project. `crash-and-evidence` prints both a crash report and the lost-evidence warnings.
 */
const STUB = `#!/bin/sh
case "$${STUB_MODE_VARIABLE}" in
  clean) echo '${CLEAN_SUMMARY}'; exit 0 ;;
  findings) echo '${FINDINGS_SUMMARY}'; exit ${FINDINGS_EXIT} ;;
  crash-clean) printf '%s' '${CRASH_REPORT_SHELL}' >&2; echo '${CLEAN_SUMMARY}'; exit 0 ;;
  crash-findings) printf '%s' '${CRASH_REPORT_SHELL}' >&2; echo '${FINDINGS_SUMMARY}'; exit ${FINDINGS_EXIT} ;;
  half-report) printf '%s\n' "thread 'tsrs-lint' panicked at a.ts:1:1:" >&2; echo '${CLEAN_SUMMARY}'; exit 0 ;;
  evidence-loss-clean) printf '%s' '${LOST_EVIDENCE_WARNINGS}' >&2; echo '${CLEAN_SUMMARY}'; exit 0 ;;
  evidence-loss-findings) printf '%s' '${LOST_EVIDENCE_WARNINGS}' >&2; echo '${FINDINGS_SUMMARY}'; exit ${FINDINGS_EXIT} ;;
  known-gap-clean) printf '%s' '${KNOWN_GAP_WARNING}' >&2; echo '${CLEAN_SUMMARY}'; exit 0 ;;
  crash-and-evidence) printf '%s%s' '${CRASH_REPORT_SHELL}' '${LOST_EVIDENCE_WARNING}' >&2; echo '${CLEAN_SUMMARY}'; exit 0 ;;
  echo-args) printf '%s\\n' "$@"; echo '${CLEAN_SUMMARY}'; exit 0 ;;
esac
echo "unknown STUB_MODE: $${STUB_MODE_VARIABLE}" >&2
exit 64
`;

/**
 One wrapper run's outcome.
 */
type WrapperRun = {
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Fixture folder that removes itself when the run is over.
 */
type FixtureDirectory = {
  readonly path: string;
  readonly [Symbol.dispose]: () => void;
};

/**
 Makes a fixture folder holding a stand-in `oxlint` for one run shape.

 @param mode - Run shape the stand-in imitates

 @returns The folder and the `PATH` that finds its stand-in

 @example
 ```ts
 using fixture = makeFixture({ mode: 'clean', },);
 ```
 */
function makeFixture({
  mode,
}: {
  readonly mode: string;
},): FixtureDirectory {
  /**
   Fresh folder under this package's test scratch, so parallel cases never share one.
   */
  const path = join(
    PACKAGE_DIRECTORY,
    'dist',
    'temp',
    'test',
    `oxlint-wrapper-${mode}-${Date.now()}-${Math.random().toString(36,).slice(2, 8,)}`,
  );
  mkdirSync(path, { recursive: true, },);
  /**
   Stand-in program, which the wrapper finds by name on `PATH`.
   */
  const stubPath = join(path, 'oxlint',);
  writeFileSync(stubPath, STUB,);
  chmodSync(stubPath, 0o755,);
  return {
    path,
    [Symbol.dispose]() {
      rmSync(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the built wrapper with a stand-in `oxlint` first on `PATH`.

 @param mode - Run shape the stand-in imitates

 @returns Exit status and both captured streams

 @example
 ```ts
 const run = await runWrapper({ mode: 'crash-clean', },);
 ```
 */
async function runWrapper({
  mode,
}: {
  readonly mode: string;
}): Promise<WrapperRun> {
  using fixture = makeFixture({ mode, },);
  try {
    const result = await spawn(process.execPath, [ENTRY,], {
      cwd: fixture.path,
      env: { PATH: `${fixture.path}:/usr/bin:/bin`, [STUB_MODE_VARIABLE]: mode, },
    },);
    return { exitCode: 0, stdout: result.stdout, stderr: result.stderr, };
  }
  catch (error) {
    if (!(error instanceof SubprocessError))
      throw error;
    return { exitCode: error.exitCode ?? (-1), stdout: error.stdout, stderr: error.stderr, };
  }
}

await describe({
  name: 'task-oxlint analysis integrity',
  children: [
    //region A crashed analysis fails the run

    it({
      name: 'fails a run whose analyzer crashed while reporting a clean summary',
      fn: async () => {
        const run = await runWrapper({ mode: 'crash-clean', },);
        expect(run.exitCode,).toBe(FINDINGS_EXIT,);
        expect(run.stdout,).toContain(CLEAN_SUMMARY,);
        expect(run.stderr,).toContain('[task-oxlint]',);
        expect(run.stderr,).toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),
    it({
      name: 'fails a run whose analyzer crashed beside a reported diagnostic',
      fn: async () => {
        const run = await runWrapper({ mode: 'crash-findings', },);
        expect(run.exitCode,).toBe(FINDINGS_EXIT,);
        expect(run.stdout,).toContain(FINDINGS_SUMMARY,);
        expect(run.stderr,).toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),

    it({
      name: 'fails a clean-looking run that lost a file\'s semantic evidence and names the files it did not judge',
      fn: async () => {
        const run = await runWrapper({ mode: 'evidence-loss-clean', },);
        expect(run.exitCode,).toBe(FINDINGS_EXIT,);
        expect(run.stdout,).toContain(CLEAN_SUMMARY,);
        expect(run.stderr,).toContain(LOST_SOURCE_FILE,);
        expect(run.stderr,).toContain(SECOND_LOST_SOURCE_FILE,);
        expect(run.stderr,).toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),
    it({
      name: 'fails a run with diagnostics whose lost evidence left files unjudged',
      fn: async () => {
        const run = await runWrapper({ mode: 'evidence-loss-findings', },);
        expect(run.exitCode,).toBe(FINDINGS_EXIT,);
        expect(run.stdout,).toContain(FINDINGS_SUMMARY,);
        expect(run.stderr,).toContain(LOST_SOURCE_FILE,);
        expect(run.stderr,).toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),
    it({
      name: 'names the lost files once in one failure when a crash report accompanies them',
      fn: async () => {
        const run = await runWrapper({ mode: 'crash-and-evidence', },);
        expect(run.exitCode,).toBe(FINDINGS_EXIT,);
        expect(run.stderr,).toContain(LOST_SOURCE_FILE,);
        expect(run.stderr,).toContain(CRASH_HEADER,);
        expect(run.stderr,).toContain('UnjudgedAnalysisError:');
        expect(run.stderr,).not.toContain('AnalysisCrashError:');
        expect(
          run.stderr
            .split('\n',)
            .filter(function isErrorLine(line,) {
              return line.startsWith('UnjudgedAnalysisError: ',);
            },).length,
        ).toBe(1,);
      },
    },),

    //endregion A crashed analysis fails the run

    //region Known semantic gaps keep a right run green

    it({
      name: 'passes a run whose only semantic gap is a file outside every configured project',
      fn: async () => {
        const run = await runWrapper({ mode: 'known-gap-clean', },);
        expect(run.exitCode,).toBe(0,);
        expect(run.stdout,).toContain(CLEAN_SUMMARY,);
        expect(run.stderr,).toContain(KNOWN_GAP_FILE,);
        expect(run.stderr,).not.toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),

    //endregion Known semantic gaps keep a right run green

    //region Runs without a crash keep Oxlint's own status

    it({
      name: 'passes a clean run and says nothing about a crash',
      fn: async () => {
        const run = await runWrapper({ mode: 'clean', },);
        expect(run.exitCode,).toBe(0,);
        expect(run.stdout,).toContain(CLEAN_SUMMARY,);
        expect(run.stderr,).not.toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),
    it({
      name: 'keeps the findings status and says nothing about a crash',
      fn: async () => {
        const run = await runWrapper({ mode: 'findings', },);
        expect(run.exitCode,).toBe(FINDINGS_EXIT,);
        expect(run.stdout,).toContain(FINDINGS_SUMMARY,);
        expect(run.stderr,).not.toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),
    it({
      name: 'passes a run whose standard error quotes a crash header alone',
      fn: async () => {
        const run = await runWrapper({ mode: 'half-report', },);
        expect(run.exitCode,).toBe(0,);
        expect(run.stderr,).not.toContain(INCOMPLETE_RUN_NOTE,);
      },
    },),
    it({
      name: 'forwards --ignore-pattern **/uses so oxlint prunes Rust crate uses/ symlink folders',
      fn: async () => {
        const run = await runWrapper({ mode: 'echo-args', },);
        expect(run.exitCode,).toBe(0,);
        expect(run.stdout,).toContain('--ignore-pattern\n**/uses',);
      },
    },),

    //endregion Runs without a crash keep Oxlint's own status
  ],
},);
