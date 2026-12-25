/**
 Whether a build's library declarations changed since its checksum file was last committed.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';

import { CHECKSUM_FILE, } from './checksum-file.ts';

/**
 Runs Git at the top of a repository, which this repository's Git wrapper asks of every command.

 @param repository - the repository's folder

 @param args - Git's arguments

 @returns what it printed, without the surrounding white space

 @throws {@link Error} When Git ends otherwise than with status 0

 @example
 ```ts
 await git({ repository: '.', args: ['status'], });
 ```
 */
async function git({
  repository,
  args,
}: {
  readonly repository: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   The running Git.
   */
  const child = spawn(
    'git',
    [
      '-C',
      repository,
      ...args,
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   What it printed so far.
   */
  const printed: string[] = [];
  child.stdout
    .on(
    'data',
    function keep(piece: Buffer,): void {
      printed.push(piece.toString('utf8',),);
    },
    );
  /**
   What the program's end reports: the exit status first.
   */
  const ended: unknown[] = await once(
    child,
    'close',
  );
  if (ended[0] !== 0) throw new Error(`git ${args.join(' ',)} ended with status ${String(ended[0],)} in ${repository}`,);
  return printed.join('',)
    .trim();
}

/**
 Whether a build's checksum file is older than what declares its libraries: the file is not committed yet, or one of the
 declarations differs from how it stood in the last commit that changed the file.

 @param repository - the Git checkout

 @param build - the build's folder, from the top of the checkout

 @param declarations - the declaring files, from the build's folder

 @returns whether the file is to be written again

 @example
 ```ts
 await declarationsMoved({ repository: '.', build: 'package/linter/kotlin', declarations: ['settings.gradle.kts'], });
 ```
 */
export async function declarationsMoved({
  repository,
  build,
  declarations,
}: {
  readonly repository: string;
  readonly build: string;
  readonly declarations: readonly string[];
},): Promise<boolean> {
  /**
   The last commit that changed the checksum file.
   */
  const commit = await git({
    repository,
    args: [
      'log',
      '-1',
      '--format=%H',
      '--',
      join(
        build,
        CHECKSUM_FILE,
      ),
    ],
  },);
  if (commit === '') return true;
  /**
   The declarations that differ from that commit.
   */
  const changed = await git({
    repository,
    args: [
      'diff',
      '--name-only',
      commit,
      '--',
      ...declarations.map(function fromTheTop(declaration: string,): string {
        return join(
          build,
          declaration,
        );
      },),
    ],
  },);
  return changed !== '';
}
