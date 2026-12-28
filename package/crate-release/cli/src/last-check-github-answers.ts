/**
 Readers of the GitHub REST answers the last-checks report asks for: workflow runs, a run's jobs, and a run's
 artifacts.

 @module
 */

import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import type {
  ProgramResult,
} from './run-program.ts';

/**
 One workflow run as the report needs it.
 */
export type ListedRun = {
  readonly id: string;
  readonly headSha: string;
  readonly createdAt: string;
  readonly status: string;
  readonly conclusion: string;
  readonly htmlUrl: string;
};

/**
 One job of a run as the report needs it.
 */
export type ListedJob = {
  readonly id?: string;
  readonly name: string;
  readonly status: string;
  readonly conclusion: string;
};

/**
 One artifact a run keeps.
 */
export type ListedArtifact = {
  readonly name: string;
  readonly expired: boolean;
};

/**
 Flatten text to one line for a diagnostic.

 @param text - text that may hold line breaks

 @returns the text with runs of whitespace made single spaces, trimmed

 @example
 ```ts
 oneLine('a\n  b');
 ```
 */
export function oneLine(text: string): string {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one whitespace run over one diagnostic text; linear, no nested quantifier.
  return text.replaceAll(
    /\s+/gu,
    ' '
  )
    .trim();
}

/**
 Read a numeric GitHub identifier as text.

 @param value - the field as GitHub answers it

 @returns the identifier, or a miss when it is no number or digit text
 */
function identifierOf(value: unknown): Lookup<string> {
  if ((typeof value) === 'number')
    return foundValue(String(value));
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why regex: one numeric GitHub identifier; anchored digit class, linear.
  if (((typeof value) === 'string') && (/^\d+$/u).test(value))
    return foundValue(value);
  return missingValue('No numeric identifier.');
}

/**
 Read the runs out of a workflow runs listing, newest first.

 @param body - JSON text of the runs endpoint

 @returns the readable runs, newest first, or a miss saying why the answer was unusable

 @example
 ```ts
 parseListedRuns();
 ```
 */
export function parseListedRuns(body: string): Lookup<readonly ListedRun[]> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if ((!isRecord(answer.value)) || (!Array.isArray(answer.value
    .workflow_runs)))
    return missingValue('The workflow runs answer holds no list of runs.');
  /**
   Runs with the fields the report reads.
   */
  const runs = (answer.value
    .workflow_runs as readonly unknown[]).flatMap(function parseRun(entry): ListedRun[] {
      if (!isRecord(entry))
        return [];
    /**
     Run identifier.
     */
      const id = identifierOf(entry.id);
      if ((!id.found) || ((typeof entry.head_sha) !== 'string')
        || ((typeof entry.created_at) !== 'string')
        || Number.isNaN(Date.parse(entry.created_at as string))
        || ((typeof entry.status) !== 'string'))
        return [];
      return [{
        id: id.value,
        headSha: entry.head_sha as string,
        createdAt: entry.created_at as string,
        status: entry.status as string,
        conclusion: ((typeof entry.conclusion) === 'string') ? entry.conclusion as string : '',
        htmlUrl: ((typeof entry.html_url) === 'string') ? entry.html_url as string : '',
      }];
    });
  return foundValue(runs.toSorted(function newestFirst(
    first,
    second
  ) {
    return Date.parse(second.createdAt) - Date.parse(first.createdAt);
  }));
}

/**
 Read the jobs out of a jobs listing.

 @param body - JSON text of the jobs endpoint

 @returns the readable jobs, or a miss saying why the answer was unusable

 @example
 ```ts
 parseListedJobs();
 ```
 */
export function parseListedJobs(body: string): Lookup<readonly ListedJob[]> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if ((!isRecord(answer.value)) || (!Array.isArray(answer.value
    .jobs)))
    return missingValue('The jobs answer holds no list of jobs.');
  return foundValue((answer.value
    .jobs as readonly unknown[]).flatMap(function parseJob(entry): ListedJob[] {
      if ((!isRecord(entry)) || ((typeof entry.name) !== 'string')
        || ((typeof entry.status) !== 'string'))
        return [];
    /**
     Job identifier, when GitHub gave one.
     */
      const id = identifierOf(entry.id);
      return [{
        ...(id.found ? { id: id.value } : {}),
        name: entry.name as string,
        status: entry.status as string,
        conclusion: ((typeof entry.conclusion) === 'string') ? entry.conclusion as string : '',
      }];
    }));
}

/**
 Read the artifacts out of an artifacts listing.

 @param body - JSON text of the artifacts endpoint

 @returns the artifacts, or a miss saying why the answer was unusable

 @example
 ```ts
 parseListedArtifacts();
 ```
 */
export function parseListedArtifacts(body: string): Lookup<readonly ListedArtifact[]> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if ((!isRecord(answer.value)) || (!Array.isArray(answer.value
    .artifacts)))
    return missingValue('The artifacts answer holds no list of artifacts.');
  return foundValue((answer.value
    .artifacts as readonly unknown[]).flatMap(function parseArtifact(entry): ListedArtifact[] {
      if ((!isRecord(entry)) || ((typeof entry.name) !== 'string'))
        return [];
      return [{
        name: entry.name as string,
        expired: entry.expired === true,
      }];
    }));
}

/**
 Say why a failed GitHub call returned nothing, as one line.

 @param result - failed program call

 @returns its error text, its output text, or its exit status

 @example
 ```ts
 failureText();
 ```
 */
export function failureText(result: ProgramResult): string {
  /**
   The call's standard error, trimmed.
   */
  const error = oneLine(result.stderr);
  if (error !== '')
    return error;
  /**
   The call's standard output, trimmed.
   */
  const output = oneLine(result.stdout);
  return output === '' ? `gh exited with status ${String(result.status)}` : output;
}

/**
 Whether a job's name is one of a check's jobs or one of its matrix jobs.

 @param names - check job names, exact or the prefix of a matrix job

 @param jobName - job name from the jobs listing

 @returns true when it matches

 @example
 ```ts
 jobMatches();
 ```
 */
export function jobMatches({
  names,
  jobName,
}: {
  readonly names: readonly string[];
  readonly jobName: string;
}): boolean {
  return names.some(function startsWithName(name) {
    return (jobName === name) || jobName.startsWith(name);
  });
}
