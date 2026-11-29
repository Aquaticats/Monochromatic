/**
 Checks that every job of `.github/workflows/cargo-publish.yml` which creates a release with archives attached writes the
 release's checksums file, and writes it before the release is created.

 A reader who downloads one archive to compare two releases has no file of the release to check it against otherwise,
 and the digest GitHub records per asset is not the file a release's notes can send them to (issue 6704). The
 repository's own install does not need the file: `toolchain.lock.json` carries the archive's own SHA-256.

 The release groups as this check's subject reads them: the `nws-`, `ss-`, `ms-`, `ps-`, `fec-` and `cgs-` jobs write the
 file, and the three the issue is about, `create-release` (forbidden-strings), `ml-create-release` (monochromatic-lint) and
 `gpc-create-release` (monochromatic-git-policy-cli), did not until the workflow learned to.

 Every release here is immutable, so `gh release create` must name every asset at creation time and a second upload is
 impossible: a checksums step placed after the create step would ship no file at all. That is why the order is checked
 too, and not only the presence of the step.

 The file is read as text, because a workflow is checked exactly as the runner reads it.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';

//region Reading a workflow's jobs

/**
 The workflow that creates the Rust crates' GitHub releases.
 */
const WORKFLOW_PATH = '.github/workflows/cargo-publish.yml';

/**
 How many spaces start a line.
 */
function indentOf(line: string,): number {
  return line.length - line.trimStart()
    .length;
}

/**
 Whether a line opens a job under `jobs:`: a key at two spaces of indentation, whose name is one plain word, ending with
 a colon.

 Every other line at exactly two spaces of indentation is a comment or a key of the `on:` block above `jobs:`, and a
 block scalar's own lines are indented past its `run:` key and so never reach this depth.

 @param line - one line of the workflow

 @returns true when the line opens a job
 */
function opensJob(line: string,): boolean {
  if (indentOf(line,) !== 2) return false;
  const trimmed = line.trim();
  if ((trimmed.startsWith('#',)) || (!trimmed.endsWith(':',))) return false;
  const id = trimmed.slice(0, -1,);
  return (id !== '') && (!id.includes(' ',));
}

/**
 The job id of a line that opens a job.

 @param line - a line for which {@link opensJob} is true

 @returns the id the line opens
 */
function jobIdOf(line: string,): string {
  return line.trim()
    .slice(0, -1,);
}

/**
 One job of the workflow: its id and its lines, without the line that opens it.
 */
type Job = {
  readonly id: string;
  readonly lines: string[];
};

/**
 The jobs of a workflow, in file order.

 @param lines - lines of the workflow

 @returns one entry per key at two spaces of indentation below the `jobs:` key, empty for a file without jobs
 */
function jobsOf(lines: readonly string[],): readonly Job[] {
  const jobsAt = lines.indexOf('jobs:',);
  if (jobsAt === (-1)) return [];
  const jobs: Job[] = [];
  for (const line of lines.slice(jobsAt + 1,)) {
    // A key at the file's own left margin ends the `jobs:` block.
    if ((line.trim() !== '') && (indentOf(line,) === 0)) break;
    if (opensJob(line,)) {
      jobs.push({ id: jobIdOf(line,), lines: [], },);
      continue;
    }
    const open = jobs.at(-1,);
    if (open === undefined) continue;
    open.lines.push(line,);
  }
  return jobs;
}

//endregion

//region Finding a job's release and its checksums file

/**
 Whether a line runs the command that creates the job's GitHub release.

 @param line - one line of a job

 @returns true for the first line of a `gh release create` command
 */
function createsRelease(line: string,): boolean {
  return line.trim()
    .startsWith('gh release create ',);
}

/**
 The line index of the job's `gh release create` command.

 @param job - one job

 @returns the line index, or `-1` when the job creates no release
 */
function releaseIndex(job: Job,): number {
  return job.lines.findIndex(createsRelease,);
}

/**
 The text of the release command that starts at a line, with every line continuation joined into one, so an archive
 folder named on a later line still counts.

 @param options - the job and the index {@link releaseIndex} returned for it

 @returns the command's text
 */
function releaseCommand({ job, at, }: {
  readonly job: Job;
  readonly at: number;
},): string {
  const command: string[] = [];
  for (const line of job.lines.slice(at,)) {
    const continued = line.trimEnd()
      .endsWith('\\',);
    command.push(continued ? line.trimEnd()
      .slice(0, -1,) : line,);
    if (!continued) break;
  }
  return command.join(' ',);
}

/**
 Whether the release command attaches files, which is the case when it names a folder of assets.

 @param command - text of the job's `gh release create` command

 @returns true when the release is created with assets
 */
function attachesArchives(command: string,): boolean {
  return command.includes('assets/',);
}

/**
 Whether a line writes the release's checksums file: it runs `sha256sum` and names the file the other release groups
 publish beside their archives.

 A comment, and a release note that sends a reader to the checksums file, never runs a command, so neither can satisfy
 this.

 @param line - one line of a job

 @returns true for a command line that hashes an archive into the checksums file
 */
function writesChecksums(line: string,): boolean {
  const trimmed = line.trim();
  if (trimmed.startsWith('#',)) return false;
  return trimmed.includes('sha256sum',) && trimmed.includes('-sha256sums.txt',);
}

/**
 The line index of the job's checksums file write.

 @param job - one job

 @returns the line index, or `-1` when the job writes no checksums file
 */
function checksumsIndex(job: Job,): number {
  return job.lines.findIndex(writesChecksums,);
}

//endregion

//region The release jobs

/**
 Lines of the workflow under test.
 */
const LINES: readonly string[] = (await readFile(
  new URL(`../../../../${WORKFLOW_PATH}`, import.meta.url,),
  'utf8',
)).split('\n',);

/**
 Every job of the workflow.
 */
const JOBS = jobsOf(LINES,);

/**
 One job that creates a GitHub release: where its create command starts and what that command says.
 */
type ReleaseJob = {
  readonly job: Job;
  readonly at: number;
  readonly command: string;
};

/**
 Every job that creates a GitHub release.
 */
const RELEASE_JOBS: readonly ReleaseJob[] = JOBS.flatMap(function releaseOfJob(job,) {
  const at = releaseIndex(job,);
  return at === (-1) ? [] : [{ job, at, command: releaseCommand({ job, at, },), },];
},);

/**
 The jobs whose release carries an archive, which are the ones that must also carry the checksums file.
 */
const ARCHIVE_RELEASE_JOBS = RELEASE_JOBS.filter(function attaches(release,) {
  return attachesArchives(release.command,);
},);

/**
 Every `gh release create` command line of the file, which the job walk above must account for one for one: a command
 at a depth this walk does not read would otherwise leave its job unchecked.
 */
const RELEASE_COMMAND_LINES = LINES.filter(createsRelease,);

//endregion

await describe({
  name: 'cargo-publish release jobs',
  children: [
    it({
      name: 'are read from the workflow that exists in this repository, so an empty selection cannot pass the checks below',
      fn: async function readsTheWorkflow() {
        expect(JOBS.length,).toBeGreaterThan(0,);
        expect(RELEASE_COMMAND_LINES.length,).toBeGreaterThan(0,);
        expect(RELEASE_JOBS.length,).toBe(RELEASE_COMMAND_LINES.length,);
        expect(ARCHIVE_RELEASE_JOBS.length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'write the checksums file that carries the archive digests of their release',
      fn: async function writesChecksumsFile() {
        const missing = ARCHIVE_RELEASE_JOBS.filter(function writesNone(release,) {
          return checksumsIndex(release.job,) === (-1);
        },)
          .map(function name(release,) {
            return `${release.job.id}: creates the release with archives and writes no -sha256sums.txt file`;
          },);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'write the checksums file before the release is created, because an immutable release cannot take it afterwards',
      fn: async function writesBeforeRelease() {
        const late = ARCHIVE_RELEASE_JOBS.filter(function writesAfter(release,) {
          const at = checksumsIndex(release.job,);
          return (at !== (-1)) && (at > release.at);
        },)
          .map(function name(release,) {
            return `${release.job.id}: writes the checksums file after the release is created`;
          },);
        expect(late,).toEqual([],);
      },
    },),
  ],
},);
