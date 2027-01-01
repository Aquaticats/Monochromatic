// leftovers and summary for inspect-language.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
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
 Assert a package manifest carries a text version.

 @param value - The parsed package JSON.

 @returns Whether the value matches the shape.

 @internal
 */
function assertPackageVersion(value: unknown): value is { readonly version: string } {
  return isJsonObject(value) && ((typeof value.version) === 'string');
}
/**
 Processes whose working directory is inside the fixture, read from /proc.
 
 @returns The leftovers result.

 @internal
 */
export async function leftovers(): Promise<string[]> {
  /**
   One entry list for each process whose working directory was read.
   */
  const found = await Promise.all((await readdir('/proc'))
    .filter(function filterName(name) { return isProcessNumberName(name); })
    .map(async function mapPid(pid) {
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
    }));
  return found.flat();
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
}): Promise<string> { return ((await spawnProcess({
  program: command,
  args,
  options: { encoding: 'utf8' }
}))
  .stdout
  ?? '').trim(); }
/**
 The tsrs package manifest text.
 */
const typescriptPackageText = (await readFile(
  join(
    ts,
    'node_modules',
    'tsrs',
    'package.json'
  ),
  'utf8'
));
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
    tsrs: parseJsonAs({
      text: typescriptPackageText,
      guard: assertPackageVersion
    })
      .version,
  },
  cases: [],
};
