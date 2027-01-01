/**
 The decision the check after a merge to this package's source makes of the `gh-login.json` its stand-in Pi writes: a run whose
 `gh` reached the issue has a login, and every other record is refused naming the file and what it held.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  GH_LOGIN_FILE_NAME,
  ghLoginOfARunFolder,
  THE_ISSUE_THE_CHECK_ASKS_FOR,
} from '../dist/final/node/index.mjs';

/**
 The folder under a run folder the stand-in Pi writes its temporary files in.
 */
const TEMPORARY_FOLDER_NAME = 'temporary-files-pi-wrote';

/**
 A folder of this test, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes one folder under the test harness's scratch root.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder this test writes a run folder in.
   */
  const path = await mkdtemp(join(scratchRoot(), 'gh-login-of-a-run-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes the `gh-login.json` a stand-in Pi would leave.

 @param folder - the test's folder

 @param text - what the record holds, or nothing to leave the file out

 @returns the run folder's path

 @example
 ```ts
 const runFolder = await runFolderHolding({ folder: folder.path, text: '{}', });
 ```
 */
async function runFolderHolding({
  folder,
  text,
}: {
  readonly folder: string;
  readonly text?: string;
},): Promise<string> {
  /**
   The run folder the test reads.
   */
  const runFolder = join(folder, 'runs', 'a-1',);
  /**
   The run's temporary folder, where the stand-in Pi writes its record.
   */
  const temporary = join(runFolder, TEMPORARY_FOLDER_NAME,);
  await mkdir(temporary, { recursive: true, },);
  if (text !== undefined) {
    await writeFile(join(temporary, GH_LOGIN_FILE_NAME,), text,);
  }
  return runFolder;
}

await describe({
  name: ghLoginOfARunFolder.name,
  children: [
    it({
      name: 'passes a record whose gh issue view named the issue, naming the file and the answer it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding the passing record.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: JSON.stringify({
            status: 0,
            stdout: `${JSON.stringify({ number: Number(THE_ISSUE_THE_CHECK_ASKS_FOR,), })}\n`,
            stderr: '',
          },),
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(true,);
        expect(verdict.loggedIn ? verdict.evidence : '',).toContain(join(runFolder, TEMPORARY_FOLDER_NAME, GH_LOGIN_FILE_NAME,),);
        expect(verdict.loggedIn ? verdict.evidence : '',).toContain(`issue ${THE_ISSUE_THE_CHECK_ASKS_FOR}`,);
      },
    },),
    it({
      name: 'refuses a run folder with no gh-login record, naming the file that is not there',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder with no record.
         */
        const runFolder = await runFolderHolding({ folder: folder.path, },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain(join(runFolder, TEMPORARY_FOLDER_NAME, GH_LOGIN_FILE_NAME,),);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('never wrote what its gh issue view answered',);
      },
    },),
    it({
      name: 'refuses a record that is not JSON, naming the file and what it held',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding a record that is not JSON.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: 'not json\n',
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('holds no JSON this check can read',);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('not json',);
      },
    },),
    it({
      name: 'refuses a record that is not an object',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding a JSON array.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: '[]\n',
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('holds no object this check can read',);
      },
    },),
    it({
      name: 'refuses a record whose command ended non-zero, naming the status and both streams',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding a command that failed with no login.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: JSON.stringify({
            status: 1,
            stdout: '',
            stderr: 'HTTP 401: Requires authentication\n',
          },),
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('ended with status 1',);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('HTTP 401: Requires authentication',);
      },
    },),
    it({
      name: 'refuses a record whose standard output is not JSON',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding a command that printed something else.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: JSON.stringify({
            status: 0,
            stdout: 'not json\n',
            stderr: '',
          },),
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('standard output was no JSON this check can read',);
      },
    },),
    it({
      name: 'refuses a record that named another issue, naming both numbers',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding an answer about a different issue.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: JSON.stringify({
            status: 0,
            stdout: `${JSON.stringify({ number: `${THE_ISSUE_THE_CHECK_ASKS_FOR}0`, })}\n`,
            stderr: '',
          },),
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain(`instead of ${THE_ISSUE_THE_CHECK_ASKS_FOR}`,);
      },
    },),
    it({
      name: 'refuses a record whose output names no issue',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding an answer with no number.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: JSON.stringify({
            status: 0,
            stdout: '{}\n',
            stderr: '',
          },),
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(false,);
        expect(verdict.loggedIn ? '' : verdict.refusal,).toContain('named issue none',);
      },
    },),
    it({
      name: 'passes a record whose issue number is printed as a string as well as one printed as a number',
      fn: async () => {
        await using folder = await makeFolder();
        /**
         The run folder holding a string number.
         */
        const runFolder = await runFolderHolding({
          folder: folder.path,
          text: JSON.stringify({
            status: 0,
            stdout: `${JSON.stringify({ number: THE_ISSUE_THE_CHECK_ASKS_FOR, })}\n`,
            stderr: '',
          },),
        },);

        /**
         What the decision answered.
         */
        const verdict = await ghLoginOfARunFolder({
          runFolder,
          expectedIssue: THE_ISSUE_THE_CHECK_ASKS_FOR,
        },);

        expect(verdict.loggedIn,).toBe(true,);
      },
    },),
  ],
},);
