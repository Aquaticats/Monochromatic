/* oxlint-disable stylistic/chain-per-line, stylistic/no-mixed-operators, stylistic/argument-per-line, stylistic/destructure-per-line, stylistic/type-property-per-line, stylistic/object-property-per-line -- compact report log parser; fixed patterns over bounded run logs. */
/**
 Readers of the log lines a red release check keeps: nextest's `FAIL` and `Summary` lines, and the gate's stage and
 PID-namespace control lines.

 @module
 */
import {
  ghProgram,
} from './constants.ts';
import {
  failureReason,
} from './follow-run.ts';
import type {
  ArtifactReader,
  LastCheckRunner,
} from './release-check-runs.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import type {
  ReleaseCheckSpec,
} from './release-checks.ts';
import type {
  RunJob,
} from './run-outcome.ts';
import {
  buildJobLogArguments,
} from './service-arguments.ts';

/** Flatten text to one line.

 @param text - text that may hold line breaks

 @returns the text with whitespace runs made single spaces

 @example
 ```ts
 oneLine('a\n b');
 ```
 */
export function oneLine(text: string): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one whitespace run over one diagnostic line; linear.
  return text.replaceAll(/\s+/gu, ' ').trim();
}

/**

 Split a log into lines.

 @param text - input

 @returns the result
 */
function linesOf(text: string): readonly string[] {
  return text.split('\n').map(function withoutCarriageReturn(line) {
    return line.replaceAll('\r', '');
  });
}

/** Red test names of a nextest log.

 @param text - nextest log or job log

 @returns red test names without duplicates

 @example
 ```ts
 parseNextestFailures('FAIL [0.3s] (1/2) crate a::test\n');
 ```
 */
export function parseNextestFailures(text: string): readonly string[] {
  /**
   names.
   */
  const names: string[] = [];
  for (const line of linesOf(text)) {
    /**
     match.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one nextest FAIL line from a bounded log; non-nested classes.
    const match = /FAIL\s+\[\s*[^\]]*\]\s*\(\s*[^)]*\)\s*(?<rest>.*)$/u.exec(line);
    if (match === null) continue;
    /**
     rest.
     */
    let rest = (match.groups?.rest ?? '').trim();
    /**
     noteAt.
     */
    const noteAt = rest.indexOf(' (');
    if (noteAt !== (-1)) rest = rest.slice(0, noteAt).trim();
    /**
     spaceAt.
     */
    const spaceAt = rest.indexOf(' ');
    /**
     name.
     */
    const name = (spaceAt === (-1) ? rest : rest.slice(spaceAt + 1)).trim();
    if (name !== '' && !names.includes(name)) names.push(name);
  }
  return names;
}

/** Last Summary line of a nextest log.

 @param text - nextest log or job log

 @returns the summary text, or empty

 @example
 ```ts
 parseNextestSummary('Summary [ 1.0s] 1 test failed\n');
 ```
 */
export function parseNextestSummary(text: string): string {
  /**
   summary.
   */
  let summary = '';
  for (const line of linesOf(text)) {
    /**
     match.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one Summary line from a bounded log; linear classes.
    const match = /Summary\s+\[[^\]]*\]\s*(?<rest>.*)$/u.exec(line);
    if (match !== null) summary = (match.groups?.rest ?? '').trim();
  }
  return summary;
}

/** Red stages and PID-namespace control tests of the gate log.

 @param text - `rented-gate.log`

 @returns red test and stage names in log order

 @example
 ```ts
 parseGateFailures('1798450624 stage compile: status 100\n');
 ```
 */
export function parseGateFailures(text: string): {
  readonly tests: readonly string[];
  readonly stages: readonly string[];
} {
  /**
   tests.
   */
  const tests: string[] = [];
  /**
   stages.
   */
  const stages: string[] = [];
  for (const line of linesOf(text)) {
    /**
     plain.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one leading Unix timestamp on one gate log line; fixed repetition.
    const plain = line.replace(/^\d+\s+/u, '');
    /**
     control.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one failed control line with its note in parentheses; bounded by the first parenthesis.
    const control = /^PID NAMESPACE CONTROL FAILED:\s*(?<name>.+?)\s*\(/u.exec(plain);
    if (control !== null) {
      /**
       name.
       */
      const name = (control.groups?.name ?? '').trim();
      if (name !== '' && !tests.includes(name)) tests.push(name);
      continue;
    }
    /**
     stage.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one stage line split at its fixed colon; bounded classes.
    const stage = /^stage (?<name>[^:]+):\s*(?<detail>.*)$/u.exec(plain);
    if (stage === null) continue;
    /**
     name.
     */
    const name = (stage.groups?.name ?? '').trim();
    /**
     detail.
     */
    const detail = (stage.groups?.detail ?? '').trim();
    /**
     status.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: fixed word status and one signed integer; linear.
    const status = /status\s+(?<code>-?\d+)\b/u.exec(detail);
    /**
     refusal.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: fixed alternation of refusal words on one stage line.
    const refusal = /not green|never began|left no|failed|error/iu.test(detail);
    /**
     red.
     */
    const red = status === null ? refusal : Number(status.groups?.code) !== 0;
    if (name !== '' && red && !stages.includes(name)) stages.push(name);
  }
  return {
    tests,
    stages,
  };
}

/**
 Whether a job name matches one of the names.

 @param names - exact names or prefixes

 @param jobName - job name

 @returns true when it matches
 */
function matchesJob({ names, jobName }: { readonly names: readonly string[]; readonly jobName: string }): boolean {
  return names.some(function startsWithName(name) {
    return jobName === name || jobName.startsWith(name);
  });
}
/**
 Read the red test and stage names of a red candidate.

 @param check - the check

 @param candidate - the candidate run

 @param jobs - its jobs

 @param run - GitHub request runner

 @param root - repository root

 @param repo - repository owner/name

 @param readArtifact - artifact reader

 @returns names, or why a log is gone

 @example
 ```ts
 await redNamesOf({ check, candidate, jobs, run, root: '/r', repo: 'o/r', readArtifact });
 ```
 */
export async function redNamesOf({
  check,
  candidate,
  jobs,
  run,
  root,
  repo,
  readArtifact,
}: {
  readonly check: ReleaseCheckSpec;
  readonly candidate: { readonly run: { readonly runId: string } };
  readonly jobs: readonly RunJob[];
  readonly run: LastCheckRunner;
  readonly root: string;
  readonly repo: string;
  readonly readArtifact: ArtifactReader;
}): Promise<Lookup<{
  readonly tests: readonly string[];
  readonly stages: readonly string[];
}>> {
  /**
   tests.
   */
  const tests: string[] = [];
  /**
   stages.
   */
  const stages: string[] = [];
  /**
   summaries.
   */
  const summaries: string[] = [];
  for (const source of check.sources) {
    /**
     text.
     */
    // oxlint-disable-next-line eslint/init-declarations -- assigned in every branch before use.
    let text: Lookup<string>;
    if (source.kind === 'jobLog') {
      /**
       job.
       */
      const job = jobs.find(function isSourceJob(entry) {
        return matchesJob({ names: [source.job], jobName: entry.name });
      });
      if (job === undefined || job.databaseId === undefined) {
        text = missingValue(`job ${JSON.stringify(source.job)} is not in run ${candidate.run.runId}`);
      }
      else {
        /**
         result.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- sources are read in declared order and a gone log stops the scan.
        const result = await run({
          program: ghProgram,
          args: buildJobLogArguments({
            jobId: String(job.databaseId),
            repo,
          }),
          cwd: root,
        });
        text = result.status === 0
          ? foundValue(result.stdout)
          : missingValue(`log of job ${JSON.stringify(job.name)} is gone: ${failureReason(result)}`);
      }
    }
    else {
      // oxlint-disable-next-line eslint/no-await-in-loop -- artifacts are read in declared order and a gone log stops the scan.
      text = await readArtifact({
        runId: candidate.run.runId,
        artifact: source.artifact,
        file: source.file,
      });
    }
    if (!text.found)
      return text;
    if (source.kind === 'gateLog') {
      /**
       gate.
       */
      const gate = parseGateFailures(text.value);
      for (const test of gate.tests) {
        if (!tests.includes(test))
          tests.push(test);
      }
      for (const stage of gate.stages) {
        if (!stages.includes(stage))
          stages.push(stage);
      }
    }
    else {
      for (const test of parseNextestFailures(text.value)) {
        if (!tests.includes(test))
          tests.push(test);
      }
      /**
       summary.
       */
      const summary = parseNextestSummary(text.value);
      if (summary !== '' && !summaries.includes(summary))
        summaries.push(summary);
    }
  }
  if (tests.length === 0 && stages.length === 0 && summaries.length > 0)
    stages.push(...summaries.map(function summaryText(summary) {
      return `Summary: ${summary}`;
    }));
  return foundValue({
    tests,
    stages,
  });
}

/**
 skippedText.
 */
