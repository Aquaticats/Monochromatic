/**
 Bringing one file back from a Google Cloud `run-commit` machine.

 The guest command runs as root and its checkout lies below `/root`, which the
 Ubuntu image `run-commit` boots closes to every other account
 (`drwx------ root:root`, read on a Compute Engine machine of
 `ubuntu-2404-lts-amd64` on 2026-12-25). The machine is entered as `ubuntu`,
 so `scp` cannot fetch a file there, and it then says `No such file or
 directory`, the words it also has for a file that is not there. Every way here
 therefore reads as root.

 The file is asked for in two ways. First root copies it into a folder of the
 login account and `scp` fetches the copy. When that fails, root reads it as
 base64 on the SSH command's own output, which needs neither `scp` nor room on
 the machine for a copy. When neither brings it back, the error says what stands
 at the path, looked at while the machine still stands.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
import { gcloudPull, } from './scp.ts';
import { gcloudExec, } from './ssh.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Guest words -- the shell lines the machine runs

/**
 Makes a folder only the login account may enter, has root copy the named file
 into it as that account's own, and prints the folder.
 */
const STAGE_SCRIPT = [
  'set -eu',
  'folder=$(mktemp --directory)',
  'if ! sudo --non-interactive -- install --mode=0600 --owner="$(id --user)" -- "$1" "$folder/pulled"; then',
  '  rm --recursive --force -- "$folder"',
  '  exit 1',
  'fi',
  'printf \'%s\' "$folder"',
].join('\n',);

/**
 Prints each step of the path with its type, owner and permissions, then the
 entry itself with its size, or why there is none.
 */
const LOOK_SCRIPT = '{ namei --long -- "$1"; ls --directory -l -- "$1"; } 2>&1';

//endregion Guest words

//region The two ways

/**
 Runs one command of a transfer and answers its standard output.

 @param name - VM name without the mvm- prefix

 @param words - guest command words

 @returns the command's standard output

 @throws Error with the command's standard error when it exited nonzero
 */
async function outputOf({
  name,
  words,
}: {
  readonly name: string;
  readonly words: readonly string[];
},): Promise<string> {
  /**
   What the command answered.
   */
  const {
    exitCode,
    stderr,
    stdout,
  } = await gcloudExec({
    name,
    words,
  },);
  if (exitCode !== 0)
    throw new Error(`the command on the machine exited ${String(exitCode,)}: ${stderr.trim()}`,);
  return stdout;
}

/**
 The first way: root copies the file where the login account may read it, and
 `scp` fetches the copy, which is then removed because the machine's disk is
 kept for the next run.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the copy or the fetch fails
 */
async function copyByRootThenScp({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  /**
   Folder on the machine holding the copy.
   */
  const folder = (await outputOf({
    name,
    words: [
      'sh',
      '-c',
      STAGE_SCRIPT,
      'sh',
      guestPath,
    ],
  },)).trim();
  if (!folder.startsWith('/',))
    throw new Error(`the machine named no folder holding the copy, it printed '${folder}'`,);
  /**
   Removes the copy.
   */
  await using _copy = {
    async [Symbol.asyncDispose](): Promise<void> {
      try {
        await outputOf({
          name,
          words: [
            'rm',
            '--recursive',
            '--force',
            '--',
            folder,
          ],
        },);
      }
      catch (error: unknown) {
        tagged({
          tag: copyByRootThenScp.name,
          l,
        },)
          .warn(`the copy in ${folder} on ${name} was not removed: ${maskGcloudText({ text: caughtValueText(error,), },)}`,);
      }
    },
  };
  return await gcloudPull({
    guestPath: `${folder}/pulled`,
    name,
  },);
}

/**
 The second way: root reads the file and the SSH command's output carries it.
 The whole file is held as one base64 string, so V8's longest string bounds the
 size this way can carry.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @returns file contents

 @throws Error when the file cannot be read
 */
async function readByRootOverSsh({
  guestPath,
  name,
}: {
  readonly guestPath: string;
  readonly name: string;
},): Promise<Buffer> {
  return Buffer.from(
    await outputOf({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'base64',
        '--wrap=0',
        '--',
        guestPath,
      ],
    },),
    'base64',
  );
}

/**
 What stands at a path on the machine, in the machine's own words. Only the
 project id is masked in them: the other masking would hide long file names.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns the words, or why the machine could not be asked
 */
async function whatStandsAt({
  guestPath,
  name,
  project,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly project: string;
},): Promise<string> {
  try {
    /**
     What looking answered. A missing file makes the command exit nonzero, and
     its words still say so.
     */
    const {
      stderr,
      stdout,
    } = await gcloudExec({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'sh',
        '-c',
        LOOK_SCRIPT,
        'sh',
        guestPath,
      ],
    },);
    /**
     The machine's listing with the project id shortened.
     */
    const listing = (project === '')
      ? stdout
      : stdout.split(project,)
        .join(shortProjectForm(project,),);
    return `${listing}\n${
      maskGcloudText({
        project,
        text: stderr,
      },)
    }`.trim();
  }
  catch (error: unknown) {
    /**
     Why the machine could not be asked, masked.
     */
    const why = maskGcloudText({
      project,
      text: caughtValueText(error,),
    },);
    tagged({
      tag: whatStandsAt.name,
      l,
    },)
      .warn(`could not look at ${guestPath} on ${name}: ${why}`,);
    return `the machine could not be asked: ${why}`;
  }
}

//endregion The two ways

//region Pull

/**
 Pulls one file out of a `run-commit` machine, whoever on it may read the file.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns file contents

 @throws Error when both ways fail, saying what each answered and what stands at
 the path

 @example
 ```ts
 const bytes = await gcloudPullRunCommitFile({ guestPath: '/root/out', name: 'wt-e1a2b3c4', project: '' });
 ```
 */
export async function gcloudPullRunCommitFile({
  guestPath,
  name,
  project,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly project: string;
},): Promise<Buffer> {
  /**
   Logger of this pull.
   */
  const rl = tagged({
    tag: gcloudPullRunCommitFile.name,
    l,
  },);
  try {
    return await copyByRootThenScp({
      guestPath,
      name,
    },);
  }
  catch (first: unknown) {
    /**
     Why the first way failed, masked.
     */
    const firstWhy = maskGcloudText({
      project,
      text: caughtValueText(first,),
    },);
    rl.warn(`could not copy ${guestPath} by root and fetch it with scp, so root reads it over SSH: ${firstWhy}`,);
    try {
      return await readByRootOverSsh({
        guestPath,
        name,
      },);
    }
    catch (second: unknown) {
      /**
       Why the second way failed, masked.
       */
      const secondWhy = maskGcloudText({
        project,
        text: caughtValueText(second,),
      },);
      rl.warn(`could not read ${guestPath} over SSH either: ${secondWhy}`,);
      /**
       What the machine holds there, asked while it still stands.
       */
      const stands = await whatStandsAt({
        guestPath,
        name,
        project,
      },);
      throw new Error(
        [
          `pulling ${guestPath} from ${name} failed in both ways.`,
          `Copied by root and fetched with scp: ${firstWhy}`,
          `Read by root over SSH: ${secondWhy}`,
          'What stands at that path on the machine:',
          stands,
          'Check that the command writes a file at this path (a relative --pull path starts at the checkout root), then run it again.',
        ].join('\n',),
        // The caught error itself may name the project, so only its masked words travel on.
        { cause: new Error(secondWhy,), },
      );
    }
  }
}

//endregion Pull
