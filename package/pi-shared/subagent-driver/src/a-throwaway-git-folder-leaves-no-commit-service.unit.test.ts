/**
 The folder a test's throwaway repositories lie in leaves no commit service of the wrapper running and no folder behind: a commit
 made through the wrapper starts its service in the fixture's own runtime directory with its journal in the fixture's own home, and
 the fixture's disposer asks that service to leave before it removes both folders.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  access,
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { makeThrowawayGitFolder, } from './git-of-a-throwaway-repository-fixture.ts';

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 The words a running commit service's command line holds, which say it is a commit service.
 */
const COMMIT_SERVICE_WORDS = 'monochromatic-git-policy-cli service run';

/**
 The processes whose command line names a journal under one fixture's home, which are the commit services this fixture started.

 @param home - the fixture's home, which its services write their journal under

 @returns one command line per such process

 @example
 ```ts
 const services = await commitServicesOf({ home: '/fixture/home', });
 ```
 */
async function commitServicesOf({ home, }: { readonly home: string },): Promise<readonly string[]> {
  /**
   The process table's command lines, which `ps` prints without a header.
   */
  const { stdout, } = await execFileAsync(
    'ps',
    ['-eo', 'args=',],
    {
      encoding: 'utf8',
      timeout: 30_000,
      killSignal: 'SIGKILL',
    },
  );
  /**
   The text each of this fixture's commit services holds in its command line.
   */
  const journalWord = `--journal ${home}`;
  return stdout.split('\n',).filter(function isThisFixturesService(line,) {
    return line.includes(COMMIT_SERVICE_WORDS,) && line.includes(journalWord,);
  },);
}

/**
 Says whether a path is there.

 @param path - the path to look at

 @returns whether the path exists

 @example
 ```ts
 const there = await pathExists('/fixture');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (caught) {
    /**
     The code the operating system answered with.
     */
    const code = (caught as { readonly code?: unknown }).code;
    if (code === 'ENOENT') {
      return false;
    }
    throw caught;
  }
}

await describe({
  name: '',
  children: [
    it({
      name: 'leaves no commit service process and no folder behind after a wrapper commit in its repository',
      timeout: 120_000,
      fn: async () => {
        /**
         What the fixture was, saved before its scope ends so the checks after it can name the folders.
         */
        const finished = await (async function commitInAFixture() {
          await using fixture = await makeThrowawayGitFolder({ prefix: 'pi-git-service-', },);
          /**
           The checkout the fixture's commit is made in.
           */
          const checkout = join(
            fixture.path,
            'checkout',
          );
          await mkdir(checkout, { recursive: true, },);
          /**
           What initialising the repository answered.
           */
          const initialized = await fixture.git({
            folder: checkout,
            words: ['init', '-q', '-b', 'main',],
          },);
          expect(initialized.status,).toBe(0,);
          /**
           What setting the commit identity answered.
           */
          const named = await fixture.git({
            folder: checkout,
            words: ['config', 'user.name', 'Fixture',],
          },);
          expect(named.status,).toBe(0,);
          /**
           What setting the commit email answered.
           */
          const emailed = await fixture.git({
            folder: checkout,
            words: ['config', 'user.email', 'fixture@example.invalid',],
          },);
          expect(emailed.status,).toBe(0,);
          /**
           What the commit made through the wrapper answered, which is what starts the service.
           */
          const committed = await fixture.wrapperGit({
            folder: checkout,
            words: ['commit', '--allow-empty', '--message', 'base',],
          },);
          if (committed.status !== 0) {
            throw new Error(`the wrapper's commit failed: ${committed.stderr}`,);
          }
          // A positive control: the commit started a service whose journal is in the fixture's home, so the absence checked
          // after the scope ends is not an absence of any service at all.
          expect((await commitServicesOf({ home: fixture.home, },)).length,).toBeGreaterThan(0,);
          return {
            home: fixture.home,
            path: fixture.path,
            runtimeDirectory: fixture.runtimeDirectory,
          };
        })();
        expect(await commitServicesOf({ home: finished.home, },),).toEqual([],);
        expect(await pathExists(finished.path,),).toBe(false,);
        expect(await pathExists(finished.runtimeDirectory,),).toBe(false,);
      },
    },),
  ],
},);
