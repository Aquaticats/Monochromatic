/**
 One pushed commit for the cases that run the guest script of `run-commit` with
 this computer's own shell and Git, in folders of the case's own.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { promisify, } from 'node:util';

import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 A promisified `execFile` typed through Node's own adapter contract, so the
 generic `promisify(execFile)` form does not trip `strict-void-return`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Starts one program and answers with what it printed once it ended.
 */
const execute = promisifyExecFile(execFile,);

/**
 Makes one checkout and bare remote under the scratch folder, with one commit
 pushed that holds `file.txt` and the files a case adds.

 @param files - contents of further files, by their path in the checkout

 @returns their paths and the pushed commit hash

 @example
 ```ts
 const { bare, commit, } = await gitFixture({ files: { '.gitignore': 'dist/\\n' } });
 ```
 */
export async function gitFixture({
  files = {},
}: {
  readonly files?: Readonly<Record<string, string>>;
} = {},): Promise<{
  readonly bare: string;
  readonly commit: string;
  readonly root: string;
  readonly work: string;
}> {
  /**
   Folder of this case.
   */
  const root = await mkdtemp(join(
    scratchRoot(),
    'mvm-pushed-commit-',
  ),);
  /**
   Repository the commit is pushed to.
   */
  const bare = join(
    root,
    'origin.git',
  );
  /**
   Checkout the commit is made in.
   */
  const work = join(
    root,
    'work',
  );
  /**
   Environment in which Git reads no configuration of this computer.
   */
  const env = {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: root,
  };
  /**
   Runs one Git command and answers with what it printed.

   @param words - words of the command

   @returns its standard output

   @example
   ```ts
   await git(['init', '--quiet', work]);
   ```
   */
  async function git(words: readonly string[],): Promise<string> {
    /**
     What the command printed.
     */
    const { stdout, } = await execute(
      standingGitProgram,
      [...words,],
      { env, },
    );
    return stdout;
  }
  await git([
    'init',
    '--bare',
    '--quiet',
    bare,
  ],);
  await git([
    'init',
    '--quiet',
    work,
  ],);
  await git([
    '-C',
    work,
    'config',
    'user.email',
    'test@example.invalid',
  ],);
  await git([
    '-C',
    work,
    'config',
    'user.name',
    'Test',
  ],);
  /**
   Everything the commit holds, by path.
   */
  const contents: Readonly<Record<string, string>> = {
    'file.txt': 'one\n',
    ...files,
  };
  /**
   Every path of the commit.
   */
  const paths = Object.keys(contents,);
  await Promise.all(paths.map(async function put(name: string,): Promise<void> {
    /**
     Where the file stands in the checkout.
     */
    const path = join(
      work,
      name,
    );
    await mkdir(
      dirname(path,),
      { recursive: true, },
    );
    await writeFile(
      path,
      contents[name] ?? '',
    );
  },),);
  await git([
    '-C',
    work,
    'add',
    '--',
    ...paths,
  ],);
  await git([
    '-C',
    work,
    'commit',
    '--quiet',
    '--message',
    'first',
    '--',
    ...paths,
  ],);
  await git([
    '-C',
    work,
    'push',
    '--quiet',
    bare,
    'HEAD:refs/heads/main',
  ],);
  /**
   Name of the pushed commit, with the line end Git prints.
   */
  const printed = await git([
    '-C',
    work,
    'rev-parse',
    'HEAD',
  ],);
  return {
    bare,
    commit: printed.trim(),
    root,
    work,
  };
}
