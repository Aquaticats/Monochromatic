/**
 Stand-in programs for the forbidden-strings scan suite: a `gh` that answers from a run-list fixture the way the server's
 own filters answer, and a `git` that records each command so a case can read what the scan asked.

 Each is the text of a Node script written into a folder that comes first on `PATH`, so the scan program started with this
 `PATH` reaches neither the network nor the developer's own tools: the real Git the fixture repository needs is the one the
 fixture itself starts by absolute path, and the scanner is the repository's own release binary.

 The `gh` stand-in implements the documented server-side filter semantics honestly: a filter the caller omits is not
 applied, so dropping `--status`, `--event`, `--branch` or `--workflow` from the program leaks the extra fixture rows into
 the candidate list and a case fails. It also refuses any argument or output shape it does not model, so a changed call
 surfaces as a failure instead of a silent pass.

 @module
 */

/**
 Name of the environment variable that holds the path of the run-list fixture the stand-in `gh` answers from.
 */
export const RUN_LIST_FIXTURE_VARIABLE = 'SCAN_FIXTURE_RUN_LIST';

/**
 Name of the environment variable that holds the file the stand-in `git` appends one JSON line per command to.
 */
export const GIT_CALLS_FIXTURE_VARIABLE = 'SCAN_FIXTURE_GIT_CALLS';

/**
 Name of the environment variable that holds the real Git the stand-in `git` hands each command to.
 */
export const REAL_GIT_FIXTURE_VARIABLE = 'SCAN_FIXTURE_REAL_GIT';

/**
 File, in the fixture's record folder, with one JSON line per `gh run list` call holding its arguments.
 */
export const GH_CALLS_FILE = 'gh-run-list-calls.jsonl';

/**
 Fields of one run-list fixture row, in the order `RunRows` writes them.
 */
const RUN_ROW_FIELDS = [
  'conclusion',
  'event',
  'headBranch',
  'workflow',
  'headSha',
] as const;

/**
 Source of the stand-in `gh`.

 It models `gh run list` alone: it accepts the seven options the program passes with their values, requires `--json
 headSha` and `--jq '.[].headSha'`, records its arguments, and prints one head per fixture row that survives every filter
 the caller supplied.
 */
export const FAKE_GH_SOURCE: string = `
const fs = require('node:fs');
const path = require('node:path');
const records = process.env.SCAN_FIXTURE_RECORD_DIRECTORY;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(records, '${GH_CALLS_FILE}'), JSON.stringify(args) + '\\n');
const flags = ['--repo', '--status', '--event', '--branch', '--workflow', '--json', '--jq', '--limit'];
const values = {};
let position = 0;
while (position < args.length) {
  const word = args[position];
  if (word === 'run' || word === 'list') { position += 1; continue; }
  if (!flags.includes(word)) {
    process.stderr.write('gh run list stand-in: unsupported argument: ' + word + '\\n');
    process.exit(2);
  }
  values[word] = args[position + 1];
  position += 2;
}
if (values['--json'] !== 'headSha') {
  process.stderr.write('gh run list stand-in: unsupported --json value: ' + String(values['--json']) + '\\n');
  process.exit(2);
}
if (values['--jq'] !== '.[].headSha') {
  process.stderr.write('gh run list stand-in: unsupported --jq expression: ' + String(values['--jq']) + '\\n');
  process.exit(2);
}
if (process.env.SCAN_FIXTURE_GH_READ_FAILS === '1') {
  process.stderr.write('gh run list stand-in: the run list could not be read\\n');
  process.exit(1);
}
const kept = [];
for (const line of fs.readFileSync(process.env['${RUN_LIST_FIXTURE_VARIABLE}'], 'utf8').split('\\n')) {
  if (line === '') { continue; }
  const fields = line.split('\\t');
  const row = {
    conclusion: fields[0], event: fields[1], headBranch: fields[2], workflow: fields[3], headSha: fields[4],
  };
  if (values['--status'] !== undefined && row.conclusion !== values['--status']) { continue; }
  if (values['--event'] !== undefined && row.event !== values['--event']) { continue; }
  if (values['--branch'] !== undefined && row.headBranch !== values['--branch']) { continue; }
  if (values['--workflow'] !== undefined) {
    const wanted = values['--workflow'];
    const alsoMatchesWithoutExtension = wanted === row.workflow.replace(/\\.yml$/, '');
    if (wanted !== row.workflow && !alsoMatchesWithoutExtension) { continue; }
  }
  kept.push(row);
}
process.stdout.write(kept.map((row) => row.headSha + '\\n').join(''));
`;

/**
 Source of the stand-in `git`.

 It records the arguments of every command and hands the command to the real Git by absolute path, since the scan's own
 `git` lookup reaches this script first on `PATH`.
 */
export const FAKE_GIT_SOURCE: string = `
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const args = process.argv.slice(2);
fs.appendFileSync(process.env['${GIT_CALLS_FIXTURE_VARIABLE}'], JSON.stringify(args) + '\\n');
const real = spawnSync(process.env['${REAL_GIT_FIXTURE_VARIABLE}'], args, { stdio: 'inherit' });
if (real.signal !== null) { process.kill(process.pid, real.signal); }
process.exit(real.status === null ? 1 : real.status);
`;

/**
 One row of a run-list fixture, as the stand-in `gh` reads it.
 */
export type RunListRow = {
  /**
   The run's conclusion, such as `success`, `cancelled` or `failure`.
   */
  readonly conclusion: string;
  /**
   The event that started it, such as `push` or `pull_request`.
   */
  readonly event: string;
  /**
   The branch its head was on.
   */
  readonly headBranch: string;
  /**
   The workflow file GitHub lists it under.
   */
  readonly workflow: string;
  /**
   The commit it ran against.
   */
  readonly headSha: string;
};

/**
 Writes one run-list fixture row in the tab-separated shape the stand-in `gh` reads.

 @param row - The row

 @returns The line, without its line break

 @example
 ```ts
 const line = runListLine({ row });
 ```
 */
export function runListLine({ row, }: { readonly row: RunListRow; },): string {
  return RUN_ROW_FIELDS.map(function fieldOf(field: (typeof RUN_ROW_FIELDS)[number],) {
    return row[field];
  },)
    .join('\t',);
}
