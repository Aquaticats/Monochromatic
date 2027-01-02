/**
 Controls for the values the setup of a `run-commit` exports: the command, which
 runs in a shell of its own, has every one of them as the setup set it.

 The cases run both scripts with this computer's own shell and Git, in a folder
 of the case's own.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  exportedNamesOf,
  runCommitCommandScriptOf,
  runCommitSetupScriptOf,
} from '../dist/final/node/index.mjs';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { gitFixture, } from './fixture.pushed-commit.ts';
import { it, } from './fixture.test-limits.ts';

/**
 A value that a shell would read as commands, words and an end of its quotes.
 */
const HOSTILE_VALUE = String.raw`it's "two  words"; $(exit 3) \back\ *`;

/**
 Runs the setup of one run, then its command, each in a shell of its own.

 @param earlierPreparation - setup shell lines of a run before this one in the same checkout, when there was one

 @param preparation - setup shell lines after the checkout

 @param command - the caller's command line

 @returns what the command printed
 */
async function printedAfterSetup({
  command,
  earlierPreparation,
  preparation,
}: {
  readonly command: string;
  readonly earlierPreparation?: readonly string[];
  readonly preparation: readonly string[];
},): Promise<string> {
  const fixture = await gitFixture();
  await installGuestSyncStandIn({ home: fixture.root, });
  /**
   Folder that stands for the machine's checkout.
   */
  const repositoryDir = join(
    fixture.root,
    'machine',
    'repository',
  );
  /**
   Path of the run's own Git configuration.
   */
  const gitConfigPath = join(
    fixture.root,
    'machine',
    'gitconfig',
  );
  /**
   What the shell of each script printed, in order.
   */
  const printed = [
    ...((earlierPreparation === undefined) ? [preparation,] : [
      earlierPreparation,
      preparation,
    ]).map(function setupOf(lines,) {
      return runCommitSetupScriptOf({
        gitConfigPath,
        home: fixture.root,
        preparation: lines,
        repositoryDir,
        source: {
          commit: fixture.commit,
          remoteUrl: fixture.bare,
        },
      },);
    },),
    runCommitCommandScriptOf({
      gitConfigPath,
      home: fixture.root,
      repositoryDir,
      words: [command,],
    },),
  ].map(function runScript(script,) {
    const ran = spawnSync(
      'sh',
      ['-c', script,],
      {
        encoding: 'utf8',
        env: {
          ...fixtureGitEnvironment(),
          HOME: fixture.root,
        },
      },
    );
    expect(ran.stderr,).toBe('',);
    expect(ran.status,).toBe(0,);
    return ran.stdout;
  },);
  return printed.at(-1,) ?? '';
}

await describe({
  name: 'values the setup of a run-commit exports',
  children: [
    it({
      name: 'reach the command as the setup set them, whatever they hold',
      fn: async () => {
        expect(await printedAfterSetup({
          command: String.raw`printf '%s\n' "$FOLDER_THE_SETUP_MADE" "$HOSTILE" "$FROM_A_COMMAND"`,
          preparation: [
            'export FOLDER_THE_SETUP_MADE=/opt/android',
            `HOSTILE=${shellQuote(HOSTILE_VALUE,)}`,
            'export HOSTILE',
            'export HOSTILE="$HOSTILE"',
            'found=$(printf found)',
            'if test -n "$found"; then',
            '  export FROM_A_COMMAND="$found"',
            'fi',
          ],
        },),).toBe(`/opt/android\n${HOSTILE_VALUE}\nfound\n`,);
      },
    },),
    it({
      name: 'keep the search path of the setup, its own folders first',
      fn: async () => {
        /**
         The folder the setup puts first, and what stood there before it.
         */
        const path = await printedAfterSetup({
          command: String.raw`printf '%s' "$PATH"`,
          preparation: ['export PATH="/first-of-the-setup:$PATH"',],
        },);
        expect(path.split(':',)[0],).toBe('/first-of-the-setup',);
        expect(path.split(':',),).toContain('/usr/bin',);
      },
    },),
    it({
      name: 'are left out when only another shell of the setup had them',
      fn: async () => {
        expect(await printedAfterSetup({
          command: String.raw`printf '[%s]' "$IN_ANOTHER_SHELL"`,
          preparation: [
            "sh <<'END_OF_IT'",
            'export IN_ANOTHER_SHELL=1',
            'END_OF_IT',
          ],
        },),).toBe('[]',);
      },
    },),
    it({
      name: 'of an earlier run are gone when a later setup exports nothing',
      fn: async () => {
        expect(await printedAfterSetup({
          command: String.raw`printf '[%s]' "$FOLDER_THE_SETUP_MADE"`,
          earlierPreparation: ['export FOLDER_THE_SETUP_MADE=/opt/android',],
          preparation: [],
        },),).toBe('[]',);
      },
    },),
  ],
},);

await describe({
  name: exportedNamesOf.name,
  children: [
    it({
      name: 'names each exported value once and nothing else',
      fn: async () => {
        expect(exportedNamesOf([
          'export ONE=1',
          '  export TWO="$one"',
          'export ONE=again',
          'export WITHOUT_A_VALUE',
          'echo "export THREE=3"',
          'unset FOUR',
        ],),).toEqual(['ONE', 'TWO',],);
      },
    },),
  ],
},);
