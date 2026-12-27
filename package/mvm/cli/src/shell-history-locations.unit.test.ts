/**
 Unit tests for the shared shell-history list: a throwaway image root holding
 a history of each shell reports it as `shell-history` and loses it after the
 removal lines run, while a similar file beside each stays.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  join,
} from 'node:path';

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  machineTracesRemovalScript,
  privateMaterialFindingsIn,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';

//region Fixtures

/**
 One shell history location, its shell and a similar file kept beside it.
 */
const HISTORY_FILES = [
  {
    accountRelativePath: '.bash_history',
    beside: '.bash_history.keep',
    shell: 'bash',
  },
  {
    accountRelativePath: '.zsh_history',
    beside: '.zsh_history.keep',
    shell: 'zsh',
  },
  {
    accountRelativePath: '.local/share/fish/fish_history',
    beside: '.local/share/fish/fish_history_other',
    shell: 'fish',
  },
  {
    accountRelativePath: '.local/share/powershell/PSReadLine/ConsoleHost_history.txt',
    beside: '.local/share/powershell/PSReadLine/ConsoleHost_history.txt.keep',
    shell: 'pwsh on Linux',
  },
  {
    accountRelativePath: 'AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine/ConsoleHost_history.txt',
    beside: 'AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine/ConsoleHost_history.txt.keep',
    shell: 'powershell and pwsh on Windows',
  },
] as const;

/**
 Writes one file inside an image root, making its folders.

 @param root - image root

 @param path - absolute path inside the root

 @param content - file bytes

 @example
 ```ts
 await writeInRoot('/tmp/root', '/etc/machine-id', 'abc');
 ```
 */
async function writeInRoot(root: string, path: string, content: string,): Promise<void> {
  /**
   Host path of the file.
   */
  const hostPath = join(root, path,);
  await mkdir(join(hostPath, '..',), { recursive: true, },);
  await writeFile(hostPath, content,);
}

/**
 Whether one file stands inside an image root.

 @param root - image root

 @param path - absolute path inside the root

 @returns whether the file exists

 @example
 ```ts
 await fileInRoot('/tmp/root', '/root/.bash_history');
 ```
 */
async function fileInRoot(root: string, path: string,): Promise<boolean> {
  try {
    await stat(join(root, path,),);
    return true;
  }
  catch (error) {
    if (Error.isError(error,))
      return false;
    throw error;
  }
}

/**
 Moves every absolute word of a guest script under an image root, so the
 removal lines touch only the throwaway folder.

 @param script - guest shell script text

 @param root - throwaway image root

 @returns script text with each absolute path under the root

 @example
 ```ts
 moveUnderRoot('rm --force /root/.bash_history', '/tmp/root');
 ```
 */
function moveUnderRoot(script: string, root: string,): string {
  /**
   Root text without a trailing slash.
   */
  const base = root.endsWith('/') ? root.slice(0, -1) : root;
  return script.split('\n',)
    .map(function moveLine(line,) {
      return line.split(' ',)
        .map(function moveWord(word,) {
          return word.startsWith('/') ? `${base}${word}` : word;
        },)
        .join(' ',);
    },)
    .join('\n',);
}

//endregion Fixtures

await describe({
  name: 'shell history locations',
  children: [
    it({
      name: 'reports a history of each shell in an account home and not a similar file beside it',
      fn: async () => {
        /**
         Throwaway image root holding the histories.
         */
        const root = await mkdtemp(join(scratchRoot(), 'mvm-shell-history-scan-',),);
        for (const history of HISTORY_FILES) {
          for (const account of ['/root', '/home/builder',]) {
            const historyPath = `${account}/${history.accountRelativePath}`;
            const besidePath = `${account}/${history.beside}`;
            // oxlint-disable-next-line no-await-in-loop -- one fixture file at a time keeps each path clear
            await writeInRoot(root, historyPath, 'typed secret\n',);
            // oxlint-disable-next-line no-await-in-loop -- one fixture file at a time keeps each path clear
            await writeInRoot(root, besidePath, 'kept\n',);
          }
        }
        /**
         Findings the scan reports for the root.
         */
        const findings = await privateMaterialFindingsIn({ root, },);
        /**
         Paths reported as shell history.
         */
        const reported = findings
          .filter(function isHistory(finding,) {
            return finding.kind === 'shell-history';
          },)
          .map(function pathOf(finding,) {
            return finding.path;
          },)
          .toSorted();
        /**
         Paths the scan must report, and the similar files it must not.
         */
        const expected = HISTORY_FILES.flatMap(function pathsOf(history,) {
          return [
            `/home/builder/${history.accountRelativePath}`,
            `/root/${history.accountRelativePath}`,
          ];
        },)
          .toSorted();
        expect(reported,).toEqual(expected,);
      },
    },),
    it({
      name: 'removes every shell history under the image root, keeps each similar file, and succeeds when a history is absent',
      fn: async () => {
        /**
         Throwaway image root the removal lines run against.
         */
        const root = await mkdtemp(join(scratchRoot(), 'mvm-shell-history-remove-',),);
        /**
         Stand-in sync so the removal script never flushes this computer's disk.
         */
        const sync = await installGuestSyncStandIn({ home: join(root, 'test-tools'), },);
        await writeInRoot(root, '/etc/machine-id', '0123456789abcdef0123456789abcdef\n',);
        for (const history of HISTORY_FILES) {
          for (const account of ['/root', '/home/builder',]) {
            const historyPath = `${account}/${history.accountRelativePath}`;
            const besidePath = `${account}/${history.beside}`;
            // oxlint-disable-next-line no-await-in-loop -- one fixture file at a time keeps each path clear
            await writeInRoot(root, historyPath, 'typed secret\n',);
            // oxlint-disable-next-line no-await-in-loop -- one fixture file at a time keeps each path clear
            await writeInRoot(root, besidePath, 'kept\n',);
          }
        }
        /**
         Removal script with every path moved under the throwaway root.
         */
        const script = moveUnderRoot(machineTracesRemovalScript(), root,);
        /**
         Environment whose first `sync` is the stand-in.
         */
        const env = {
          PATH: [
            sync.directory,
            process.env.PATH ?? '',
          ].join(delimiter,),
        };
        for (let run = 0; run < 2; run += 1) {
          // oxlint-disable-next-line no-await-in-loop -- the second run proves absent histories do not end the script
          const answer = spawnSync(
            '/bin/sh',
            ['-eu',],
            {
              encoding: 'utf8',
              env,
              input: script,
            },
          );
          expect(answer.status,).toBe(0,);
          expect(answer.stderr,).toBe('',);
        }
        for (const history of HISTORY_FILES) {
          for (const account of ['/root', '/home/builder',]) {
            const historyPath = `${account}/${history.accountRelativePath}`;
            const besidePath = `${account}/${history.beside}`;
            // oxlint-disable-next-line no-await-in-loop -- one fixture path at a time keeps failures clear
            expect(await fileInRoot(root, historyPath,),).toBe(false,);
            // oxlint-disable-next-line no-await-in-loop -- one fixture path at a time keeps failures clear
            expect(await fileInRoot(root, besidePath,),).toBe(true,);
          }
        }
      },
    },),
  ],
},);
