/**
 Reads what failed in a completed GitHub run: the red checks the push-checks status job names and the job behind each.

 @module
 */

import { logBodyLines, } from './github-run-log-failure-lines.ts';
import {
  isRecord,
  textOf,
} from './read-pi-fields.ts';

//region The words the answer is written in

/**
 The conclusion a job or step reports when its own work carried through or was passed over.
 */
const GREEN_CONCLUSIONS: ReadonlySet<string> = new Set([
  'success',
  'skipped',
],);

/**
 The absence of a Namespace leg number in a status job detail.
 */
const NO_LEG: unique symbol = Symbol('the status job detail names no Namespace leg');

/**
 A number of a Namespace leg, or the absence of one.
 */
type LegAnswer = number | typeof NO_LEG;

//endregion The words the answer is written in

//region The jobs and checks GitHub names

/**
 One step of a GitHub job, as `gh run view --json jobs` answers it.
 */
export type GithubJobStep = {
  /**
   The step's number inside its job.
   */
  readonly number: number;

  /**
   The step's name.
   */
  readonly name: string;

  /**
   How the step concluded, empty when GitHub gave none.
   */
  readonly conclusion: string;
};

/**
 One job of a GitHub run, as `gh run view --json jobs` answers it.
 */
export type GithubJob = {
  /**
   The job's number on GitHub, which its log URL carries.
   */
  readonly databaseId: number;

  /**
   The job's display name, which a matrix leg adds its shard to.
   */
  readonly name: string;

  /**
   How the job concluded, empty when GitHub gave none.
   */
  readonly conclusion: string;

  /**
   The job's steps.
   */
  readonly steps: readonly GithubJobStep[];
};

/**
 One red check the push-checks status job named, with the workflow job that carries it.
 */
export type RedCheck = {
  /**
   The check's id, as the plan and the status job spell it.
   */
  readonly id: string;

  /**
   The workflow job id the status job printed, such as `rust-lint`.
   */
  readonly jobId: string;

  /**
   The reason line the status job printed for this check.
   */
  readonly detail: string;

  /**
   The Namespace leg whose own outcome failed, when the status job named one.
   */
  readonly leg?: number;
};

/**
 Reads the jobs of a `gh run view --json jobs` answer.

 @param answer - the parsed JSON `gh run view` printed

 @returns every job with its steps

 @throws Error when the answer is no object holding a jobs list

 @example
 ```ts
 const jobs = jobsInAnswer({ answer: { jobs: [] } });
 ```
 */
export function jobsInAnswer({ answer, }: { readonly answer: unknown },): readonly GithubJob[] {
  if (!isRecord(answer,)) {
    throw new Error('gh run view answered no jobs object',);
  }
  /**
   The jobs list GitHub's answer holds.
   */
  const { jobs, } = answer;
  if (!Array.isArray(jobs,)) {
    throw new Error('gh run view answered no jobs list',);
  }
  /**
   The jobs, with any value that is no object left out.
   */
  const records = jobs.filter(function isJobRecord(value,) {
    return isRecord(value,);
  },);
  return records.map(function jobOf(value,): GithubJob {
    /**
     The job's steps list, empty when GitHub answered none.
     */
    const stepValues = Array.isArray(value.steps) ? value.steps : [];
    /**
     The job's steps, with any value that is no object left out.
     */
    const stepRecords = stepValues.filter(function isStepRecord(step,) {
      return isRecord(step,);
    },);
    return {
      databaseId: ((typeof value.databaseId) === 'number') ? value.databaseId : -1,
      name: textOf(value.name,),
      conclusion: textOf(value.conclusion,),
      steps: stepRecords.map(function stepOf(step,): GithubJobStep {
        return {
          number: ((typeof step.number) === 'number') ? step.number : -1,
          name: textOf(step.name,),
          conclusion: textOf(step.conclusion,),
        };
      },),
    };
  },);
}

/**
 Says whether a job or step conclusion is green or passed over.

 @param conclusion - the conclusion GitHub answered

 @returns whether it is success or skipped

 @example
 ```ts
 const green = isGreenConclusion({ conclusion: 'success' });
 ```
 */
export function isGreenConclusion({ conclusion, }: { readonly conclusion: string },): boolean {
  return GREEN_CONCLUSIONS.has(conclusion,);
}

/**
 Reads the red checks the push-checks status job named in its log.

 @param log - the status job's log text

 @returns every red check, its job id and its detail line

 @example
 ```ts
 const checks = redChecksInStatusLog({ log });
 ```
 */
export function redChecksInStatusLog({ log, }: { readonly log: string },): readonly RedCheck[] {
  /**
   The job's log lines without timestamps or escapes.
   */
  const lines = logBodyLines({ log, },);
  /**
   The checks the header line names, with the job id the header gives each.
   */
  const named: {
    readonly id: string;
    readonly jobId: string
  }[] = [];
  for (const line of lines) {
    /**
     The marker before the comma-separated check list.
     */
    const marker = ' check(s) did not pass: ';
    /**
     Where the check list starts in this line, or minus one when this is another line.
     */
    const markerAt = line.indexOf(marker,);
    if (markerAt === (-1)) continue;
    /**
     The check list's text after the marker.
     */
    const listText = line.slice(markerAt + marker.length,);
    for (const entry of listText.split(', ',)) {
      /**
       The marker before each entry's job id.
       */
      const jobMarker = ' (job ';
      /**
       Where the job id marker starts in this entry, or minus one when it has none.
       */
      const jobAt = entry.indexOf(jobMarker,);
      if (jobAt === (-1)) continue;
      /**
       The check id before the job id marker.
       */
      const id = entry.slice(
        0,
        jobAt,
      )
        .trim();
      /**
       The entry's job id text after the marker, with its closing parenthesis off.
       */
      const jobText = entry.slice(jobAt + jobMarker.length,)
        .trim();
      /**
       The job id without the closing parenthesis.
       */
      const jobId = jobText.endsWith(')') ? jobText.slice(
        0,
        -1,
      ) : jobText;
      if ((id !== '') && (jobId !== '')) {
        named.push({
          id,
          jobId,
        },);
      }
    }
    break;
  }
  return named.map(function checkOf(entry,): RedCheck {
    /**
     The start of the detail line that names this check and its job.
     */
    const detailLead = `${entry.id}, in the job "`;
    /**
     The detail line this check's id starts, or empty text when the log has none.
     */
    const detailLine = lines.find(function startsWithLead(line,) {
      return line.trimStart()
        .startsWith(detailLead,);
    },) ?? '';
    /**
     The detail text after the job's quoted name, empty when the log has no detail line.
     */
    const detail = (detailLine === '') ? '' : detailAfter({
      line: detailLine,
      detailLead,
    },);
    /**
     The job id the detail line printed, or the header's when it printed none.
     */
    const jobId = (detailLine === '') ? entry.jobId : jobIdAfter({
      line: detailLine,
      detailLead,
      fallback: entry.jobId,
    },);
    /**
     The Namespace leg number the detail names, or NO_LEG when it names none.
     */
    const leg = legOfDetail({ detail, },);
    return {
      id: entry.id,
      jobId,
      detail,
      ...((leg === NO_LEG) ? {} : { leg, }),
    };
  },);
}

/**
 Reads the detail text after a detail line's quoted job name.

 @param line - the detail line

 @param detailLead - the marker the line starts with after its indent

 @returns the detail text

 @example
 ```ts
 const detail = detailAfter({ line: '  rust-lint, in the job "rust-lint": the detail', detailLead });
 ```
 */
function detailAfter({
  line,
  detailLead,
}: {
  readonly line: string;
  readonly detailLead: string;
},): string {
  /**
   The line's text after the leading marker.
   */
  const afterLead = line.trimStart()
    .slice(detailLead.length,);
  /**
   Where the quoted job name closes, or minus one when the line has no closing quote.
   */
  const quoteEnd = afterLead.indexOf('"',);
  if (quoteEnd === (-1)) return '';
  /**
   The text after the quoted job name, trimmed at its start.
   */
  const afterQuote = afterLead.slice(quoteEnd + 1,)
    .trimStart();
  return afterQuote.startsWith(':') ? afterQuote.slice(1,)
    .trimStart() : afterQuote;
}

/**
 Reads the job id from a detail line's quoted job name.

 @param line - the detail line

 @param detailLead - the marker the line starts with after its indent

 @param fallback - the header's job id, used when the detail line prints none

 @returns the job id

 @example
 ```ts
 const jobId = jobIdAfter({ line, detailLead, fallback: 'rust-lint' });
 ```
 */
function jobIdAfter({
  line,
  detailLead,
  fallback,
}: {
  readonly line: string;
  readonly detailLead: string;
  readonly fallback: string;
},): string {
  /**
   The line's text after the leading marker.
   */
  const afterLead = line.trimStart()
    .slice(detailLead.length,);
  /**
   Where the quoted job name closes, or minus one when the line has no closing quote.
   */
  const quoteEnd = afterLead.indexOf('"',);
  if (quoteEnd === (-1)) return fallback;
  /**
   The job id between the quotes.
   */
  const printedJob = afterLead.slice(
    0,
    quoteEnd,
  );
  return (printedJob === '') ? fallback : printedJob;
}

/**
 Reads the Namespace leg number a status job detail names.

 @param detail - the check's detail line

 @returns the leg number, or NO_LEG when the detail names none

 @example
 ```ts
 const leg = legOfDetail({ detail: 'Its Namespace leg 1 ended "failure"' }); // 1
 ```
 */
function legOfDetail({ detail, }: { readonly detail: string },): LegAnswer {
  /**
   The marker before a Namespace leg number.
   */
  const marker = 'Its Namespace leg ';
  /**
   Where that marker starts in the detail, or minus one when it names no leg.
   */
  const markerAt = detail.indexOf(marker,);
  if (markerAt === (-1)) return NO_LEG;
  /**
   The detail text after the marker.
   */
  const rest = detail.slice(markerAt + marker.length,);
  /**
   Where the leading digits end, or minus one when every character is a digit.
   */
  const digitEnd = Array.from(rest,)
    .findIndex(function isNotDigit(character,) {
      return (character < '0') || (character > '9');
    },);
  /**
   The leading digit prefix of the detail text.
   */
  const digits = rest.slice(
    0,
    (digitEnd === (-1)) ? rest.length : digitEnd,
  );
  if (digits === '') return NO_LEG;
  return Number(digits,);
}

/**
 Says whether a job ran one check, by the record step the workflow names after its id.

 @param job - the job to read

 @param checkId - the check's id

 @returns whether the job has a record step for that check

 @example
 ```ts
 const ran = jobRunsCheck({ job, checkId: 'rust-lint' });
 ```
 */
export function jobRunsCheck({
  job,
  checkId,
}: {
  readonly job: GithubJob;
  readonly checkId: string;
},): boolean {
  /**
   The start of the record step's name for this check.
   */
  const lead = `record ${checkId}`;
  return job.steps
    .some(function isRecordStep(step,) {
      return (step.name === lead)
        || step.name
          .startsWith(`${lead} `,);
    },);
}

/**
 Selects the jobs that carry one red check, preferring the leg the status job named and a job that ended red.

 @param jobs - every job of the run

 @param check - the red check to place

 @returns the job or jobs that carry the check, empty when none has its record step

 @example
 ```ts
 const selected = redJobsOfCheck({ jobs, check });
 ```
 */
export function redJobsOfCheck({
  jobs,
  check,
}: {
  readonly jobs: readonly GithubJob[];
  readonly check: RedCheck;
},): readonly GithubJob[] {
  /**
   The jobs with a record step for this check.
   */
  const candidates = jobs.filter(function carriesCheck(job,) {
    return jobRunsCheck({
      job,
      checkId: check.id,
    },);
  },);
  if (candidates.length === 0) return candidates;
  if (check.leg !== undefined) {
    /**
     The shard marker a job name carries for this leg, such as `(1/`.
     */
    const legMarker = `(${String(check.leg,)}/`;
    /**
     The candidate jobs whose name names this leg.
     */
    const legJobs = candidates.filter(function isLeg(job,) {
      return job.name
        .includes(legMarker,);
    },);
    if (legJobs.length > 0) return legJobs;
  }
  if (candidates.length === 1) return candidates;
  /**
   The candidate jobs that ended red, or have a step that did.
   */
  const redJobs = candidates.filter(function isRedJob(job,) {
    if (!isGreenConclusion({ conclusion: job.conclusion, },)) return true;
    return job.steps
      .some(function isRedStep(step,) {
        return !isGreenConclusion({ conclusion: step.conclusion, },);
      },);
  },);
  return (redJobs.length > 0) ? redJobs : candidates;
}

//endregion The jobs and checks GitHub names
