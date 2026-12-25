/**
 Moving one file into or out of a Google Cloud machine, reading and writing as
 root when the login account may not enter the path.

 The guest command runs as root and its checkout lies below `/root`, which the
 Ubuntu image `run-commit` boots closes to every other account
 (`drwx------ root:root`, read on a Compute Engine machine of
 `ubuntu-2404-lts-amd64` on 2026-12-25). The machine is entered as `ubuntu`,
 so `scp` cannot fetch a file there, and it then says `No such file or
 directory`, the words it also has for a file that is not there. Every fallback
 here therefore reads or writes as root.

 A pull tries the login account directly when the path is not below `/root`,
 then asks for the file in two ways. First root copies it into a folder of the
 login account and `scp` fetches the copy. When that fails, root reads it as
 base64 on the SSH command's own output, which needs neither `scp` nor room on
 the machine for a copy, and holds the whole file as one text, so it ends at
 about 400 MB. A push is the same two ways in reverse: `scp` carries the file
 into a folder of the login account and root installs it at the path, or root
 decodes base64 from the SSH command's own input.

 When neither way works, the error says what stands at the path, looked at while
 the machine still stands.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  maskGcloudText,
  shortProjectForm,
} from './masking.ts';
import {
  resolveGcloudProject,
} from './runner.ts';
import {
  gcloudPull,
  gcloudPush,
} from './scp.ts';
import { gcloudExec, } from './ssh.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Guest words: the shell lines the machine runs

/**
 Makes a folder only the login account may enter, has root copy the named file
 into it as that account's own, and prints the folder.
 */
const PULL_STAGE_SCRIPT = [
  'set -eu',
  'folder=$(mktemp --directory)',
  'if ! sudo --non-interactive -- install --mode=0600 --owner="$(id --user)" -- "$1" "$folder/pulled"; then',
  '  rm --recursive --force -- "$folder"',
  '  exit 1',
  'fi',
  'printf \'%s\' "$folder"',
].join('\n',);

/**
 Makes a folder the login account may write in, under its temporary folder or
 home, and prints it.
 */
const PUSH_STAGE_SCRIPT = [
  'set -eu',
  'base=${TMPDIR:-${HOME:-/tmp}}',
  'folder=$(mktemp --directory --tmpdir="$base")',
  'printf \'%s\' "$folder"',
].join('\n',);

/**
 Prints each step of the path with its type, owner and permissions, then the
 entry itself with its size, or why there is none.
 */
const LOOK_SCRIPT = '{ namei --long -- "$1"; ls --directory -l -- "$1"; } 2>&1';

//endregion Guest words

//region Shared commands

/**
 Resolves the project id a failure's words must mask, when the caller named
 none. It is asked only on a failure path, so a transfer that succeeds makes
 no extra call.

 @param project - project id the caller named, or empty text

 @returns project id to mask, or empty text when none could be read
 */
async function maskingProject(project: string,): Promise<string> {
  if (project !== '')
    return project;
  try {
    return (await resolveGcloudProject()).id;
  }
  catch (error: unknown) {
    tagged({
      tag: maskingProject.name,
      l,
    },)
      .debug(`could not read the project to mask failure words: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Runs one command of a transfer and answers its standard output.

 @param input - text handed to the command's standard input, when any

 @param name - VM name without the mvm- prefix

 @param words - guest command words

 @returns the command's standard output

 @throws Error with the command's standard error when it exited nonzero
 */
async function outputOf({
  input,
  name,
  words,
}: {
  readonly input?: string;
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
    ...(input === undefined ? {} : { input, }),
    name,
    words,
  },);
  if (exitCode !== 0)
    throw new Error(`the command on the machine exited ${String(exitCode,)}: ${stderr.trim()}`,);
  return stdout;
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

/**
 Whether the login account may reach a path itself: `/root` and every path
 below it belong to root alone on the images mvm boots.

 @param guestPath - absolute path on the machine

 @returns whether the login account may read or write it
 */
function loginAccountMayReach(guestPath: string,): boolean {
  return (guestPath !== '/root') && (!guestPath.startsWith('/root/',));
}

/**
 The mode word `install` and `chmod` read for a host file's permissions.

 @param hostPath - local file

 @returns four-digit octal mode

 @throws Error when the file cannot be read
 */
async function modeOfHostFile(hostPath: string,): Promise<string> {
  /**
   Host file's metadata.
   */
  const { mode, } = await stat(hostPath,);
  return `0${(mode & 0o777).toString(8)}`;
}

//endregion Shared commands

//region Pull

/**
 The first way of a pull: root copies the file where the login account may
 read it, and `scp` fetches the copy, which is then removed because the
 machine's disk is kept for the next run.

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
      PULL_STAGE_SCRIPT,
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
 The second way of a pull: root reads the file and the SSH command's output
 carries it. The whole file is held as one base64 string, so V8's longest
 string bounds the size this way can carry at about 400 MB.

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
 Pulls one file out of a Google Cloud machine, whoever on it may read the file.
 A path the login account may reach is fetched directly with one `scp`
 connection; a path only root may enter uses the two ways that read as root.

 @param guestPath - absolute path on the machine

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns file contents

 @throws Error when both ways fail, saying what each answered and what stands at
 the path

 @example
 ```ts
 const bytes = await pullFileFromGcloudMachine({ guestPath: '/root/out', name: 'wt-e1a2b3c4', project: '' });
 ```
 */
export async function pullFileFromGcloudMachine({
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
    tag: pullFileFromGcloudMachine.name,
    l,
  },);
  /**
   Project id to mask in failure words, resolved on first failure when the
   caller named none.
   */
  const knownProject = { id: project, };
  /**
   Answers the project id to mask, resolving it once.

   @returns project id, or empty text
   */
  async function projectToMask(): Promise<string> {
    if (project !== '')
      return project;
    if (knownProject.id === '')
      knownProject.id = await maskingProject('',);
    return knownProject.id;
  }
  if (loginAccountMayReach(guestPath,)) {
    try {
      return await gcloudPull({
        guestPath,
        name,
      },);
    }
    catch (error: unknown) {
      rl.debug(`could not fetch ${guestPath} with scp as the login account, so root copies it first: ${maskGcloudText({
        project: await projectToMask(),
        text: caughtValueText(error,),
      },)}`,);
    }
  }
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
      project: await projectToMask(),
      text: caughtValueText(first,),
    },);
    rl.warn(`could not copy ${guestPath} by root and fetch it with scp, so root reads it over SSH (this way holds the whole file as one text and ends at about 400 MB): ${firstWhy}`,);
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
        project: await projectToMask(),
        text: caughtValueText(second,),
      },);
      rl.warn(`could not read ${guestPath} over SSH either: ${secondWhy}`,);
      /**
       What the machine holds there, asked while it still stands.
       */
      const stands = await whatStandsAt({
        guestPath,
        name,
        project: await projectToMask(),
      },);
      throw new Error(
        [
          `pulling ${guestPath} from ${name} failed in both ways.`,
          `Copied by root and fetched with scp: ${firstWhy}`,
          `Read by root over SSH (this way holds the whole file as one text and ends at about 400 MB): ${secondWhy}`,
          'What stands at that path on the machine:',
          stands,
          'Check that the command writes a file at this path (a relative --pull path starts at the checkout root), then run it again.',
        ].join('\n',),
        { cause: second, },
      );
    }
  }
}

//endregion Pull

//region Push

/**
 The first way of a push: the login account makes a staging folder and `scp`
 puts the file there, then root installs it at the target path and the staging
 folder is removed.

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when the staging copy or the install fails
 */
async function copyByLoginThenRoot({
  guestPath,
  hostPath,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<string> {
  /**
   Staging folder the login account made.
   */
  const folder = (await outputOf({
    name,
    words: [
      'sh',
      '-c',
      PUSH_STAGE_SCRIPT,
    ],
  },)).trim();
  if (!folder.startsWith('/',))
    throw new Error(`the machine named no folder holding the copy, it printed '${folder}'`,);
  /**
   Removes the staging folder and any copy left in it.
   */
  await using _stage = {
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
          tag: copyByLoginThenRoot.name,
          l,
        },)
          .warn(`the staging folder ${folder} on ${name} was not removed: ${maskGcloudText({ text: caughtValueText(error,), },)}`,);
      }
    },
  };
  /**
   Guest path of the staged copy.
   */
  const stagedPath = `${folder}/pushed`;
  await gcloudPush({
    guestPath: stagedPath,
    hostPath,
    name,
  },);
  /**
   Permissions the target takes from the host file.
   */
  const mode = await modeOfHostFile(hostPath,);
  await outputOf({
    name,
    words: [
      'sudo',
      '--non-interactive',
      '--',
      'install',
      `--mode=${mode}`,
      '--',
      stagedPath,
      guestPath,
    ],
  },);
  return guestPath;
}

/**
 The second way of a push: the host file travels as base64 on the SSH command's
 own input, and root decodes it at the target path. The whole file is held as
 one text, so the same bound as the pull without a copy applies.

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @returns the guest path the file was written to

 @throws Error when the file cannot be written
 */
async function writeByRootOverSsh({
  guestPath,
  hostPath,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
},): Promise<string> {
  /**
   Bytes sent as base64.
   */
  const bytes = await readFile(hostPath,);
  /**
   Permissions the target takes from the host file.
   */
  const mode = await modeOfHostFile(hostPath,);
  await outputOf({
    input: bytes.toString('base64',),
    name,
    words: [
      'sudo',
      '--non-interactive',
      '--',
      'sh',
      '-c',
      `set -eu\nbase64 --decode > "$1"\nchmod ${mode} -- "$1"`,
      'sh',
      guestPath,
    ],
  },);
  return guestPath;
}

/**
 Pushes one host file into a Google Cloud machine, to a path the login account
 may write directly or as root when it may not enter that path.

 @param guestPath - absolute destination path on the machine

 @param hostPath - local source path

 @param name - VM name without the mvm- prefix

 @param project - project id to mask, or empty text

 @returns the guest path the file was written to

 @throws Error when both ways fail, saying what each answered and what stands at
 the path

 @example
 ```ts
 await pushFileToGcloudMachine({ guestPath: '/root/a', hostPath: '/tmp/a', name: 'dev-01', project: '' });
 ```
 */
export async function pushFileToGcloudMachine({
  guestPath,
  hostPath,
  name,
  project,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly name: string;
  readonly project: string;
},): Promise<string> {
  /**
   Logger of this push.
   */
  const rl = tagged({
    tag: pushFileToGcloudMachine.name,
    l,
  },);
  /**
   Project id to mask in failure words, resolved on first failure when the
   caller named none.
   */
  const knownProject = { id: project, };
  /**
   Answers the project id to mask, resolving it once.

   @returns project id, or empty text
   */
  async function projectToMask(): Promise<string> {
    if (project !== '')
      return project;
    if (knownProject.id === '')
      knownProject.id = await maskingProject('',);
    return knownProject.id;
  }
  if (loginAccountMayReach(guestPath,)) {
    try {
      return await gcloudPush({
        guestPath,
        hostPath,
        name,
      },);
    }
    catch (error: unknown) {
      rl.debug(`could not push ${hostPath} with scp as the login account, so root installs it: ${maskGcloudText({
        project: await projectToMask(),
        text: caughtValueText(error,),
      },)}`,);
    }
  }
  try {
    return await copyByLoginThenRoot({
      guestPath,
      hostPath,
      name,
    },);
  }
  catch (first: unknown) {
    /**
     Why the first way failed, masked.
     */
    const firstWhy = maskGcloudText({
      project: await projectToMask(),
      text: caughtValueText(first,),
    },);
    rl.warn(`could not copy ${hostPath} to ${name} with scp and install it by root, so root writes it over SSH (this way holds the whole file as one text and ends at about 400 MB): ${firstWhy}`,);
    try {
      return await writeByRootOverSsh({
        guestPath,
        hostPath,
        name,
      },);
    }
    catch (second: unknown) {
      /**
       Why the second way failed, masked.
       */
      const secondWhy = maskGcloudText({
        project: await projectToMask(),
        text: caughtValueText(second,),
      },);
      rl.warn(`could not write ${guestPath} over SSH either: ${secondWhy}`,);
      /**
       What the machine holds there, asked while it still stands.
       */
      const stands = await whatStandsAt({
        guestPath,
        name,
        project: await projectToMask(),
      },);
      throw new Error(
        [
          `pushing ${hostPath} into ${name} at ${guestPath} failed in both ways.`,
          `Copied through the login account and installed by root: ${firstWhy}`,
          `Written by root over SSH (this way holds the whole file as one text and ends at about 400 MB): ${secondWhy}`,
          'What stands at that path on the machine:',
          stands,
        ].join('\n',),
        { cause: second, },
      );
    }
  }
}

//endregion Push
