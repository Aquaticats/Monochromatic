/**
 What `run-commit --push` does with its local paths before a machine is rented,
 and putting them on the machine after setup and before the command starts.

 @module
 */

import {
  stat,
} from 'node:fs/promises';
import {
  posix,
  resolve,
} from 'node:path';

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import { RUN_COMMIT_REPOSITORY_DIR, } from './commit-checkout.ts';
import { RUN_COMMIT_NORMAL_ACCOUNT, } from './normal-user.ts';
import { phaseQuotedWord, } from './run-commit-phase-scripts.ts';
import type { RunCommitPort, } from './port.ts';
import { resolvedGuestPathOf, } from './run-commit-results.ts';

//region Shapes

/**
 One file the caller asked to put on the machine before its command.
 */
export type RunCommitPushTarget = {
  /**
   Local file the host reads.
   */
  readonly localPath: string;
  /**
   Absolute path the file is written to on the machine.
   */
  readonly guestPath: string;
};

/**
 One `--push` word split into its local path and optional guest target.
 */
type SplitPushSpec = {
  /**
   Local path the caller wrote.
   */
  readonly local: string;
  /**
   Guest target after the first unescaped `=`, absent for a bare path.
   */
  readonly guest?: string;
};

/**
 Folders outside the checkout a normal user of the guest may write in.
 */
const NORMAL_USER_WRITABLE_GUEST_DIRECTORIES: readonly string[] = [
  '/tmp/',
  '/var/tmp/',
  '/home/ubuntu/',
];

//endregion Shapes

//region Preflight

/**
 Splits one `--push` word into its local path and optional guest target,
 writing `=` and `\` in a name as `\=` and `\\`.

 @param spec - one `--push` word

 @returns the local path and the guest target when an unescaped `=` stands

 @example
 ```ts
 splitPushSpec(String.raw`a\=b.txt=odd=name.txt`); // { local: 'a=b.txt', guest: 'odd=name.txt' }
 ```
 */
function splitPushSpec(spec: string,): SplitPushSpec {
  /**
   Text built before and after the first unescaped separator.
   */
  const state: {
    guest: string;
    local: string;
    separated: boolean;
  } = {
    guest: '',
    local: '',
    separated: false,
  };
  for (let index = 0; index < spec.length; index += 1) {
    /**
     Current character.
     */
    const character = spec.charAt(index,);
    /**
     Character after this one, or empty at the end.
     */
    const next = spec.charAt(index + 1,);
    if ((character === '\\') && ((next === '=') || (next === '\\'))) {
      if (state.separated)
        state.guest += next;
      else
        state.local += next;
      index += 1;
      continue;
    }
    if ((character === '=') && (!state.separated)) {
      state.separated = true;
      continue;
    }
    if (state.separated)
      state.guest += character;
    else
      state.local += character;
  }
  if (!state.separated)
    return { local: state.local, };
  return {
    guest: state.guest,
    local: state.local,
  };
}

/**
 Whether a path names no file at all, as a folder or a relative dot.

 @param path - guest path the caller wrote

 @returns whether the path names no file

 @example
 ```ts
 guestPathNamesNoFile('logs/'); // true
 ```
 */
function guestPathNamesNoFile(path: string,): boolean {
  return (path.length === 0)
    || path.endsWith('/',)
    || path.endsWith('/.',)
    || path.endsWith('/..',)
    || (path === '.')
    || (path === '..');
}

/**
 Whether a normal user of the guest may write a path outside the checkout.

 @param guestPath - absolute normalized path on the machine

 @returns whether the path lies under a folder a normal user may write in

 @example
 ```ts
 normalUserMayWriteOutsideCheckout('/tmp/out.txt'); // true
 ```
 */
function normalUserMayWriteOutsideCheckout(guestPath: string,): boolean {
  return NORMAL_USER_WRITABLE_GUEST_DIRECTORIES.some(function under(folder,) {
    return guestPath.startsWith(folder,);
  },);
}

/**
 Maps each `--push` word to its local file and guest target, refusing before a
 machine is rented a missing or non-file local path, a target outside the
 checkout that a normal user may not write, and a repeated target.

 @param root - folder the command was typed in

 @param specs - words the caller gave after `--push`

 @returns the local files and guest targets, in the caller's order

 @throws Error when a path names no file, a local file is missing or a folder,
 a target is outside the checkout and not writable by a normal user, or a target
 is named twice

 @example
 ```ts
 await pushTargetsOf({ root: process.cwd(), specs: ['results.bin'], });
 ```
 */
export async function pushTargetsOf({
  root,
  specs,
}: {
  readonly root: string;
  readonly specs: readonly string[];
},): Promise<readonly RunCommitPushTarget[]> {
  /**
   Targets built so far, in the caller's order.
   */
  const targets: RunCommitPushTarget[] = [];
  /**
   Normalized guest paths already named.
   */
  const seen = new Set<string>();
  for (const spec of specs) {
    /**
     Local word and optional guest target of this word.
     */
    const {
      guest: separatedGuest,
      local,
    } = splitPushSpec(spec,);
    /**
     Guest target word the caller wrote, the local word when no separator stands.
     */
    const guestWord = separatedGuest ?? local;
    if (guestPathNamesNoFile(guestWord,)) {
      throw new Error(`run-commit --push needs a target file, and '${guestWord}' names no file`,);
    }
    /**
     Absolute normalized guest path.
     */
    const guestPath = posix.normalize(resolvedGuestPathOf({
      guestPath: guestWord,
      repositoryDir: RUN_COMMIT_REPOSITORY_DIR,
      style: 'posix',
    },),);
    /**
     Whether the target lies inside the checkout.
     */
    const insideCheckout = guestPath.startsWith(`${RUN_COMMIT_REPOSITORY_DIR}/`,);
    if ((!insideCheckout)
      && (!normalUserMayWriteOutsideCheckout(guestPath,))) {
      throw new Error(
        `run-commit --push cannot write '${guestWord}' on the machine: it is outside the checkout and a normal user may not write there`,
      );
    }
    if (seen.has(guestPath,)) {
      throw new Error(`run-commit --push names the target '${guestWord}' twice`,);
    }
    seen.add(guestPath,);
    if (local.length === 0) {
      throw new Error('run-commit --push needs a local file, and \'\' names no file',);
    }
    /**
     Absolute local path the host reads.
     */
    const localPath = resolve(
      root,
      local,
    );
    try {
      /**
       Metadata of the local file.
       */
      // oxlint-disable-next-line no-await-in-loop -- one path is checked before the next names its refusal
      const found = await stat(localPath,);
      if (found.isDirectory())
        throw new Error(`run-commit --push needs a local file, and '${local}' is a folder`);
      if (!found.isFile())
        throw new Error(`run-commit --push needs a local file, and '${local}' is not a regular file`);
    }
    catch (error: unknown) {
      if (
        Error.isError(error,)
          && ('code' in error)
          && (error.code === 'ENOENT')
      ) {
        throw new Error(
          `run-commit --push needs a local file, and '${local}' does not exist`,
          { cause: error, },
        );
      }
      throw error;
    }
    targets.push({
      guestPath,
      localPath,
    },);
  }
  return targets;
}

//endregion Preflight

//region Putting files on the machine

/**
 Quotes each word for a POSIX shell and joins them with spaces.

 @param words - words to quote

 @returns the quoted words

 @example
 ```ts
 quotedWordListOf(['/tmp/a', 'b c']); // `'/tmp/a' 'b c'`
 ```
 */
function quotedWordListOf(words: readonly string[],): string {
  /**
   One quoted word per input word.
   */
  const quoted: string[] = [];
  for (const word of words)
    quoted.push(phaseQuotedWord(word,),);
  return quoted.join(' ',);
}

/**
 Answers each target's guest path in the caller's order.

 @param pushes - local files and guest targets

 @returns the guest paths

 @example
 ```ts
guestPathsOf([{ guestPath: '/root/a', localPath: '/tmp/a' }]); // ['/root/a']
 ```
 */
function guestPathsOf(pushes: readonly RunCommitPushTarget[],): string[] {
  /**
   Guest paths collected so far.
   */
  const paths: string[] = [];
  for (const target of pushes)
    paths.push(target.guestPath,);
  return paths;
}

/**
 Runs one short guest shell action through the port and throws when it fails.

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param script - shell script the guest runs

 @param signal - abort signal of the run

 @throws Error when the guest shell exited nonzero

 @example
 ```ts
 await runGuestShell({ machineName: 'wt-1', port, script: 'true' });
 ```
 */
async function runGuestShell({
  machineName,
  port,
  script,
  signal,
}: {
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly script: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  /**
   Exit status the guest shell ended with.
   */
  const code = await port.streamCommand({
    name: machineName,
    ...((signal === undefined) ? {} : { signal, }),
    words: [
      'sh',
      '-c',
      script,
    ],
  },);
  if (code !== 0)
    throw new Error(`the guest shell exited ${String(code,)}`,);
}

/**
 Puts every pushed file on the machine, making its target folder first, and
 giving it to the normal account when `--as-normal-user` asks for that account.

 @param asNormalUser - whether the command runs as the normal account

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port, whose pushFile moves each file

 @param pushes - local files and guest targets, in the caller's order

 @param signal - abort signal of the run

 @throws Error when a target folder, push or ownership change fails

 @example
 ```ts
 await pushRunCommitFiles({ asNormalUser: false, machineName: 'wt-1', port, pushes: [] });
 ```
 */
export async function pushRunCommitFiles({
  asNormalUser,
  machineName,
  port,
  pushes,
  signal,
}: {
  readonly asNormalUser: boolean;
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly pushes: readonly RunCommitPushTarget[];
  readonly signal?: AbortSignal;
},): Promise<void> {
  /**
   Port's push operation, present because the core kept only ports that have one.
   */
  const { pushFile, } = port;
  if (pushFile === undefined)
    throw new Error('run-commit --push reached a provider port that cannot receive a file',);
  /**
   Folders the targets stand in, each once.
   */
  const directories: string[] = [];
  for (const target of pushes) {
    /**
     Folder of this target.
     */
    const directory = posix.dirname(target.guestPath,);
    if ((directory !== '/') && (!directories.includes(directory,)))
      directories.push(directory,);
  }
  if (directories.length > 0) {
    await runGuestShell({
      machineName,
      port,
      script: `mkdir --parents -- ${quotedWordListOf(directories,)}`,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  }
  for (const target of pushes) {
    // oxlint-disable-next-line no-await-in-loop -- one file is put on the machine at a time, as mvm push does
    await pushFile({
      guestPath: target.guestPath,
      hostPath: target.localPath,
      name: machineName,
    },);
  }
  if (asNormalUser) {
    /**
     Quoted guest paths given to the normal account.
     */
    const ownedPaths = quotedWordListOf(guestPathsOf(pushes,),);
    await runGuestShell({
      machineName,
      port,
      script: `chown ${RUN_COMMIT_NORMAL_ACCOUNT}:${RUN_COMMIT_NORMAL_ACCOUNT} -- ${ownedPaths}`,
      ...((signal === undefined) ? {} : { signal, }),
    },);
  }
}

/**
 Puts every pushed file on the machine and answers why they could not be put
 there when the attempt failed.

 @param asNormalUser - whether the command runs as the normal account

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param pushes - local files and guest targets, in the caller's order

 @param rl - logger that reports the failure

 @param signal - abort signal of the run

 @param templateState - flag destroy reads to decide whether to keep a template

 @returns whether every pushed file is on the machine, setting the template state when not

 @example
 ```ts
 const ok = await putPushedFilesOnMachine({ asNormalUser: false, machineName: 'wt-1', port, pushes: [], rl, signal, templateState });
 ```
 */
export async function putPushedFilesOnMachine({
  asNormalUser,
  machineName,
  port,
  pushes,
  rl,
  signal,
  templateState,
}: {
  readonly asNormalUser: boolean;
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly pushes: readonly RunCommitPushTarget[];
  readonly rl: { readonly error: (line: string,) => void; };
  readonly signal?: AbortSignal;
  readonly templateState: {
    noKeepReason?: string;
    saved: boolean;
  };
},): Promise<boolean> {
  try {
    await pushRunCommitFiles({
      asNormalUser,
      machineName,
      port,
      pushes,
      ...((signal === undefined) ? {} : { signal, }),
    },);
    return true;
  }
  catch (error: unknown) {
    templateState.saved = false;
    templateState.noKeepReason = 'a pushed file could not be put on the machine before the command started';
    rl.error(`could not put the pushed files on ${machineName}: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Removes every pushed path from the machine after the command and its pulled
 files are read, so the kept template or disk holds none of them.

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param pushes - local files and guest targets, in the caller's order

 @param signal - abort signal of the run

 @throws Error when the guest shell exited nonzero

 @example
 ```ts
 await removeRunCommitPushedFiles({ machineName: 'wt-1', port, pushes: [] });
 ```
 */
export async function removeRunCommitPushedFiles({
  machineName,
  port,
  pushes,
  signal,
}: {
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly pushes: readonly RunCommitPushTarget[];
  readonly signal?: AbortSignal;
},): Promise<void> {
  /**
   Quoted guest paths to remove.
   */
  const removedPaths = quotedWordListOf(guestPathsOf(pushes,),);
  await runGuestShell({
    machineName,
    port,
    script: `rm --recursive --force -- ${removedPaths}`,
    ...((signal === undefined) ? {} : { signal, }),
  },);
}

//endregion Putting files on the machine
