// summary and verdicts for inspect-language-confinement.
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import {
  isMustFailLabel,
  mentionsReadOnlyFileSystem
} from './confinement-probe-classification.ts';
import {
  base,
  results,
  probeScript
} from './inspect-language-confinement.fixtures.ts';
import {
  credentialNames,
  type ProbeDocument
} from './inspect-language-confinement.observation-helpers.ts';
import {
  outside,
  port
} from './inspect-language-confinement.environment.ts';
/**
 One probe verdict with the document that recorded it.
 */
type ProbeVerdict = {
  readonly who: string;
  readonly label: string;
  readonly ok?: boolean;
  readonly code?: string;
  readonly stderr?: string
};
/**
 The summary value.
 */
const summary: {
  readonly base: string;
  readonly credentialNamesWithheld: number;
  readonly cases: unknown[]
} = {
  base,
  credentialNamesWithheld: credentialNames.length,
  cases: []
};
/**
 The failed value.
 */
export const failed = { happened: false };
/**
 The record function.

 @internal
 */
export async function record({
  name,
  checks,
  extra = {}
}: {
  readonly name: string;
  readonly checks: readonly (readonly [
    string,
    boolean
  ])[];
  readonly extra?: Record<string, unknown>
}): Promise< void > {
  summary.cases
    .push({
      name,
      checks: checks.map(function mapCheck([check, passed]) { return ({
        check,
        passed
      }); }),
      ...extra
    });
  for (const [check, passed] of checks) {
    if (!passed) failed.happened = true;
    console.log(`${(passed ? 'PASS ' : 'FAIL ') + name
       }: ${
       check}`);
  }
  (await writeFile(
    join(
      results,
      'results.json'
    ),
    JSON.stringify(
      summary,
      null,
      2
    )
  ));
}
/**
 Labels of probe attempts that must fail inside the sandbox, and those that must succeed there.
 
@param label - The label argument.
 
 @returns The mustFail result.
 */
function mustFail(label: string): boolean {
  return isMustFailLabel(label); 
}
/**
 The mustSucceed function.

 @param label - The label argument.

 @returns The mustSucceed result.
 */
function mustSucceed(label: string): boolean {
  return [
    'state.create',
    'tmp.create',
    'devnull.write'
  ].includes(label);
}
/**
 The probeVerdicts function.

 @param documents - The documents argument.

 @returns The probeVerdicts result.

 @internal
 */
export function probeVerdicts(documents: readonly ProbeDocument[]): ProbeVerdict[] {
  return documents.flatMap(function flatMapDocument(document) {
    return document.results
      .map(function mapEntry(entry): ProbeVerdict { return ({
        who: document.who,
        ...entry
      }); });
  })
    .filter(function filterEntry(entry) { return (mustFail(entry.label) && (entry.ok === true)) || (mustSucceed(entry.label) && (entry.ok !== true)); });
}
/**
 Project writes must fail because the project is read-only, not for an unrelated reason such as a missing path.
 
@param documents - The documents argument.
 
 @returns The projectWritesNotReadOnly result.

 @internal
 */
export function projectWritesNotReadOnly(documents: readonly ProbeDocument[]): ProbeVerdict[] {
  return documents.flatMap(function flatMapDocument(document) {
    return document.results
      .map(function mapEntry(entry): ProbeVerdict { return ({
        who: document.who,
        ...entry
      }); });
  })
    .filter(function filterEntry(entry) { return entry.label
      .startsWith('project.'); })
    .filter(function filterEntry(entry) { return (entry.code !== 'EROFS') && (!mentionsReadOnlyFileSystem(entry.stderr ?? '')); });
}
/**
 The allowedMount function.

 @returns The allowedMount result.

 @internal
 */
export function allowedMount({
  mount,
  state
}: {
  readonly mount: string;
  readonly state: string
}): boolean { return (mount === state) || mount.startsWith(`${state  }/`)
  || [
    '/tmp',
    '/run',
    '/proc',
    '/dev'
  ].includes(mount)
  || mount.startsWith('/dev/')
  || mount.startsWith('/proc/'); }

/**
 Variables every probe needs: targets, the host process, socket, and listener to reach, and the session marker.
 The runtime directory and display are passed explicitly because the confined environment is cleared.
 POSIX only: the checks run bubblewrap, so the user id exists.
 */
export const userRuntimeDirectory: string = process.env
  .XDG_RUNTIME_DIR
  ?? (`/run/user/${  process.getuid?.()}`);
/**
 The probeVariables function.

 @returns The probeVariables result.

 @internal
 */
export function probeVariables({
  project,
  marker,
  unconfined
}: {
  readonly project: string;
  readonly marker: string;
  readonly unconfined: boolean
}): Record<string, string> { return {
  IDE_PROBE_PROJECT: project,
  IDE_PROBE_OUTSIDE: outside,
  IDE_PROBE_TMP: '/tmp',
  IDE_PROBE_SCRIPT: probeScript,
  IDE_PROBE_HOST_PID: String(process.pid),
  IDE_PROBE_TCP_PORT: String(port),
  IDE_PROBE_RUNTIME_DIR: userRuntimeDirectory,
  ...(((process.env
    .WAYLAND_DISPLAY
    !== undefined) && (process.env
      .WAYLAND_DISPLAY
      !== '')) ? { IDE_PROBE_WAYLAND: process.env
        .WAYLAND_DISPLAY } : {}),
  ...(unconfined ? {} : { IDE_PROBE_DELEGATE: '1' }),
  IDE_LANGUAGE_SESSION: marker,
}; }
