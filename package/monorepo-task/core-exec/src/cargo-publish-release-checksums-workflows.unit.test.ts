/**
 Checks that every job of `.github/workflows/cargo-publish.yml` which creates a release with archives attached writes the
 release's checksums file, and writes it before the release is created.

 A reader who downloads one archive to compare two releases has no file of the release to check it against otherwise,
 and the digest GitHub records per asset is not the file the release's own notes send them to (issue 6704). The
 repository's own install does not need the file: `toolchain.lock.json` carries the archive's own SHA-256.

 The journal of the release groups, as this check's subject reads it: `nws-`, `ss-`, `ms-`, `ps-`, `fec-` and `cgs-`
 jobs write the file, and the linter named in the issue (`ml-`) did not until this check existed.

 Every release here is immutable, so `gh release create` must name every asset at creation time and a second upload is
 impossible: a checksums step placed after the create step would ship no file at all. That is why the order is checked
 too, not only the presence of the step.

 The files are read as text, because a workflow is checked exactly as the runner reads it, and a plain YAML parse would
 still hide a command the release job never reaches.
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
 The job id of a line that opens a job under `jobs:`, which is a key at two spaces of indentation.

 Job ids in this workflow are plain words, so a line at exactly two spaces that ends with a colon and holds no space of
 its own opens a job; every other line at that depth is a comment or a key of the `on:` block above `jobs:`.

 @param line - one line of the workflow

 @returns the job id, or `undefined` when the line opens no job
 */
function jobIdOf(line: string,): string | undefined {
  if (indentOf(line,) !== 2) return undefined;
  const trimmed = line.trim();
  if (trimmed.startsWith('#',) || !trimmed.endsWith(':',)) return undefined;
  const id = trimmed.slice(0, -1,);
  return (id === '') || id.includes(' ',) ? undefined : id;
}

/**
 One job of the workflow: its id and its lines, without the line that opens it.
 */
type Job = {
  readonly id: string;
  readonly lines: readonly string[];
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
  let open: { id: string; lines: string[]; } | undefined;
  for (const line of lines.slice(jobsAt + 1,)) {
    // A key at the file's own left margin ends the `jobs:` block.
    if ((line.trim() !== '') && (indentOf(line,) === 0)) break;
    const id = jobIdOf(line,);
    if (id !== undefined) {
      open = { id, lines: [], };
      jobs.push(open,);
      continue;
    }
    if (open !== undefined) open.lines.push(line,);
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
 The line index of the job's `gh release create` command, and the text of that command with every line continuation
 joined into one, so an archive folder named on a later line still counts.

 @param job - one job

 @returns the line index and the command's text, or `undefined` when the job creates no release
 */
function releaseOf(job: Job,): { readonly at: number; readonly command: string; } | undefined {
  const at = job.lines.findIndex(createsRelease,);
  if (at === (-1)) return undefined;
  const command: string[] = [];
  for (const line of job.lines.slice(at,)) {
    const continued = line.trimEnd()
      .endsWith('\\',);
    command.push(continued ? line.trimEnd()
      .slice(0, -1,)
      : line,);
    if (!continued) break;
  }
  return { at, command: command.join(' ',), };
}

/**
 Whether the job attaches files to its release, which is the case when the create command names a folder of assets.

 @param command - text of the job's `gh release create` command

 @returns true when the release is created with assets
 */
function attachesArchives(command: string,): boolean {
  return command.includes('assets/',);
}

/**
 Whether a line writes the release's checksums file: it runs `sha256sum` and names the file the other release groups
 publish beside their archives.

 A comment, and the release notes that send a reader to the checksums file, never run a command, so they cannot satisfy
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
function checksumsAt(job: Job,): number {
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
 Every job that creates a GitHub release.
 */
const RELEASE_JOBS: readonly {
  readonly job: Job;
  readonly at: number;
  readonly command: string;
}[] = JOBS.flatMap(function releaseOfJob(job,) {
  const release = releaseOf(job,);
  return release === undefined ? [] : [{ job, at: release.at, command: release.command, },];
},);

/**
 The jobs whose release carries an archive, which are the ones that must also carry the checksums file.
 */
const ARCHIVE_RELEASE_JOBS = RELEASE_JOBS.filter(function attaches(job,) {
  return attachesArchives(job.command,);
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
        const missing = ARCHIVE_RELEASE_JOBS.filter(function writesNone(entry,) {
          return checksumsAt(entry.job,) === (-1);
        },)
          .map(function name(entry,) {
            return `${entry.job.id}: creates the release with archives and writes no ${'-sha256sums.txt'} file`;
          },);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'write the checksums file before the release is created, because an immutable release cannot take it afterwards',
      fn: async function writesBeforeRelease() {
        const late = ARCHIVE_RELEASE_JOBS.filter(function writesAfter(entry,) {
          const at = checksumsAt(entry.job,);
          return (at !== (-1)) && (at > entry.at);
        },)
          .map(function name(entry,) {
            return `${entry.job.id}: writes the checksums file after the release is created`;
          },);
        expect(late,).toEqual([],);
      },
    },),
  ],
},);
