import { spawnResult, } from './spawn.ts';

/**
 Sentinel returned by {@link gitRevList} when git failed or printed nothing.
 A missing listing is not a count of zero: git prints a legitimate zero count
 as `0`, so empty stdout means the count is not known.
 */
export const NO_REV_LIST: unique symbol = Symbol('git-clone-size/rev-list-output-unavailable',);

/**
 Output of a `git rev-list` listing: trimmed stdout, or {@link NO_REV_LIST}
 when git gave no usable answer.
 */
export type RevListOutput = string | typeof NO_REV_LIST;

/**
 Runs `git -C <clonePath> rev-list <args>` through one guarded spawn, so each
 probe keeps its own counting rule while every probe reads one rule for
 failure and empty output: only a zero exit with non-empty stdout yields a
 listing, and anything else yields {@link NO_REV_LIST}.
 
 @param clonePath - repository the listing runs in
 
 @param args - arguments handed to `git rev-list`
 
 @returns trimmed stdout, or {@link NO_REV_LIST} when git failed or printed nothing
 
 @example
 ```ts
 const stdout = await gitRevList({ clonePath, args: ['--count', 'HEAD'] });
 ```
 */
export async function gitRevList(
  {
    clonePath,
    args,
  }: {
    readonly clonePath: string;
    readonly args: readonly string[];
  },
): Promise<RevListOutput> {
  /**
   Captured stdout and exit code from the rev-list invocation.
   */
  const {
    exitCode,
    stdout,
  } = await spawnResult({
    command: 'git',
    args: [
      '-C',
      clonePath,
      'rev-list',
      ...args,
    ],
  },);
  if ((exitCode !== 0) || (stdout === ''))
    return NO_REV_LIST;
  return stdout;
}
