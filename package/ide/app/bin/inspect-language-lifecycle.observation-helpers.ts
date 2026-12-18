// observation helpers for inspect-language-lifecycle.
import {
  readFile,
  readdir,
  readlink
} from 'node:fs/promises';
import { isProcessNumberName } from './process-number-name.ts';
import { join } from 'node:path';
import {
  isMootErrorAnswer,
  isServerStandardErrorEnd,
  isServerStandardErrorLine,
  NO_LEVEL,
  withoutColourSequences
} from './language-log-records.ts';
import {
  VALUE_19,
  base
} from './inspect-language-lifecycle.disposable-projects.ts';
/**
 region observation helpers
 Every process, as { pid, parent, start, name }. The start time tells a reused process number from the original.
 */
type ProcessInfo = {
  readonly pid: number;
  readonly parent: number;
  readonly start: string;
  readonly name: string
};
/**
 The processes function.

 @returns The processes result.
 */
async function processes(): Promise< ProcessInfo[] > {
  /**
   The entries value.
   */
  const entries = await Promise.all((await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
    .map(async function mapPid(pid) {
      try {
      /**
       The stat value.
       */
        const stat = (await readFile(
          join(
            '/proc',
            pid,
            'stat'
          ),
          'utf8'
        ));
    // The command name is in parentheses and may contain spaces; fields follow the last `)`.
      /**
       The fields value.
       */
        const fields = stat.slice(stat.lastIndexOf(')') + 2)
          .split(' ');
        /**
         The process start time value.
         */
        const start = fields[VALUE_19];
        if (start === undefined) return [];
        return [{
          pid: Number(pid),
          parent: Number(fields[1]),
          start,
          name: stat.slice(
            stat.indexOf('(') + 1,
            stat.lastIndexOf(')')
          )
        }];
      } catch (error) { return []; }
    }));
  return entries.flat();
}
/**
 Every descendant of `root`, found before the application process is ended.
 
@param root - The root argument.
 
 @returns The descendants result.

 @internal
 */
export async function descendants(root?: number): Promise<ProcessInfo[]> {
  if (root === undefined) return [];
  /**
   The all value.
   */
  const all = (await processes());
  /**
   The found value.
   */
  const found: ProcessInfo[] = [];
  /**
   The frontier value.
   */
  let frontier: number[] = [root];
  while (frontier.length > 0) {
    /**
     The next value.
     */
    const next: ProcessInfo[] = [];
    for (const item of all) {
      if (frontier.includes(item.parent)) next.push(item);
    }
    found.push(...next);
    /**
     The frontier of the next round.
     */
    const nextFrontier: number[] = [];
    for (const item of next) nextFrontier.push(item.pid);
    frontier = nextFrontier;
  }
  return found;
}
/**
 Which of the recorded processes still exist (same process number and same start time).
 
@param recorded - The recorded argument.
 
 @returns The surviving result.

 @internal
 */
export async function surviving(recorded: ProcessInfo[]): Promise<ProcessInfo[]> {
  /**
   The now value.
   */
  const now = (await processes());
  return recorded.filter(function filterItem(item) {
    return now.some(function someCurrent(current) {
      return (current.pid === item.pid) && (current.start === item.start); 
    }); 
  });
}
/**
 Processes carrying the session marker in their environment, or working inside the fixture.
 
@param marker - The marker argument.
 
 @returns The marked result.

 @internal
 */
export async function marked(marker: string): Promise< string[] > {
  /**
   The entries value.
   */
  const entries = await Promise.all((await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
    .map(async function mapPid(pid) {
    /**
     The found value.
     */
      const found = { value: false };
      try {
        found.value = (await readFile(
          join(
            '/proc',
            pid,
            'environ'
          ),
          'latin1'
        )).includes(`IDE_LANGUAGE_SESSION=${  marker}`);
      } catch (error) { /* another user's process, or it ended */ }
      try {
        found.value ||= (await readlink(join(
          '/proc',
          pid,
          'cwd'
        ))).startsWith(base);
      } catch (error) { /* as above */ }
      try {
        return found.value ? [`${pid  } ${  (await readFile(
      join(
        '/proc',
        pid,
        'comm'
      ),
      'utf8'
    )).trim()}`] : [];
      } catch (error) { return []; }
    }));
  return entries.flat();
}
/**
 One record of the application log per line; ANSI color sequences removed.
 
@param text - The text argument.
 
 @returns The logRecords result.

 @internal
 */
export function logRecords(text: string): string[] {
  return withoutColourSequences(text)
    .split('\n')
    .filter(Boolean);
}
/**
 A phrase a process prints when it reports its own shutdown as a failure is a bare shutdown error when it reaches
 the log at WARN or ERROR, or outside any record; below WARN it is labelled for what it is.
 */
export const bareLevels: Set<string | typeof NO_LEVEL> = new Set<string | typeof NO_LEVEL>([
  'WARN',
  'ERROR',
  NO_LEVEL
]);
/**
 The three helix-lsp record shapes for a healthy server, worded as helix-lsp words them.
 */
export const helixShapes: [
  string,
  (line: string) => boolean
][] = [
  [
    'server standard error line',
    isServerStandardErrorLine
  ],
  [
    'end of server standard error',
    isServerStandardErrorEnd
  ],
  [
    'moot error answer',
    isMootErrorAnswer
  ],
];
/**
 The tomlTable function.

 @param variables - The variables argument.

 @returns The tomlTable result.

 @internal
 */
export function tomlTable(variables: Readonly<Record<string, string>>): string {
  return `{ ${
   Object.entries(variables)
     .map(function mapName([name, value]: readonly [
       string,
       string
     ]) { return `${name  } = ${  JSON.stringify(value)}`; })
     .join(', ')
   } }`;
}
// endregion
