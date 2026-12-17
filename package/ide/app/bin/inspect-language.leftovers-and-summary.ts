// leftovers and summary for inspect-language.
import {
  readFile,
  readdir,
  readlink
} from 'node:fs/promises';
import { isProcessNumberName } from './process-number-name.ts';
import { join } from 'node:path';
import { spawnProcess } from './async-child-process.ts';
import {
  base,
  ts
} from './inspect-language.disposable-fixtures.ts';
/**
 Processes whose working directory is inside the fixture, read from /proc.
 
 @returns The leftovers result.

 @internal
 */
export async function leftovers(): Promise<Array<Promise<string[]>>> {
  return (await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
    .flatMap(async function flatMapPid(pid) {
      try {
      /**
       The cwd value.
       */
        const cwd = (await readlink(join(
          '/proc',
          pid,
          'cwd'
        )));
        return cwd.startsWith(base) ? [`${pid  } ${  cwd  } ${  (await readFile(
        join(
          '/proc',
          pid,
          'comm'
        ),
        'utf8'
      )).trim()}`] : [];
      } catch (error) { return []; }
    });
}

/**
 The version function.

 @returns The version result.
 */
async function version({
  command,
  args
}: {
  readonly command: string;
  readonly args: readonly string[]
}): Promise<string> { return ((await spawnProcess(
  command,
  args,
  { encoding: 'utf8' }
))
  .stdout
  ?? '').trim(); }
/**
 The summary value.
 */
export const summary: {
  readonly base: string;
  readonly versions: Record<string, string>;
  readonly cases: unknown[]
} = {
  base,
  versions: {
    rustAnalyzer: (await version({
      command: 'rust-analyzer',
      args: ['--version']
    })),
    node: (await version({
      command: 'node',
      args: ['--version']
    })),
    typescript: JSON.parse((await readFile(
      join(
        ts,
        'node_modules',
        'typescript',
        'package.json'
      ),
      'utf8'
    )))
      .version,
  },
  cases: [],
};
