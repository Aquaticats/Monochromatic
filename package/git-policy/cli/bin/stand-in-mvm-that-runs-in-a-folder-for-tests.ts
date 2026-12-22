/**
 A stand-in `mvm` whose machine is one folder on this host, so two calls of one machine can be driven beside each other.

 The answering stand-in (`bin/stand-in-mvm-for-tests.ts`) reads every `mvm` verb out of a fixture file, which is enough for
 a driver that asks a question and reads the answer. It is not enough for a control of what two calls do to one machine at
 the same time: the calls have to write real logs into one real place, and each has to read back what the other wrote
 beside it. This fixture is that place.

 The machine this stand-in reaches is a folder that stands in for the guest's `/mnt/shared`, and the stand-in's one rule is
 that every word it is given and every file it is pushed has `/mnt/shared` replaced by that folder. A pushed file lands
 under its own base name, which is where the folder's own reader looks for it, and `mvm exec` hands the words after `--`
 to one shell by `mvm`'s own rule (`package/mvm/cli/src/exec-shell.ts`, `shellLineFromWords`; `package/mvm/cli/README.md`,
 "One word is the whole line; several words are words"): one word is the whole line, and each of several words is quoted
 so the shell reads it back as that one word. The rule is written out here a second time, because this package does not
 depend on `mvm`'s source. A stand-in that joined the words with spaces, which `mvm` did until 2026-12-01, let a page ask
 of several words pass here while the real `mvm` ran none of it (issue 6890). Nothing is answered from a list of
 canned lines: what a call reads back through this stand-in is what another call's script wrote.

 Two facts of a real machine are modelled rather than made:

 - the backend is `libvirt`, whose command needs no root words and whose `/mnt/shared` is the share `mvm create` mounts,
   so the words run as this account and no `install --directory` asks for a user this host does not have;
 - the machine's hostname is a program of the fixture's own (`hostname`), because a detached launcher's first line is
   `test "$(hostname)" = <the machine>` and the words run here rather than on a guest.

 It is a stand-in and nothing more. No claim about what the real `mvm` prints rests on it: the control that uses it asserts
 on the lines two calls wrote, and on nothing any provider would answer.

 Both programs are written by
 `package/test-harness/core/src/stand-in-node-program-files-for-tests.ts`, which gives each the running Node on its first
 line and gives their folder a module type of its own: an extensionless program written into a home a check names
 otherwise sits under this package's `"type": "module"` package file, where `require` is not defined (measured on
 2026-12-06, `doc/the-ten-unit-cases-the-rented-machine-failed-2026-12-06.md`).
 */
import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { environmentAFixtureChildMayInherit, } from './fixture-git-environment-for-tests.ts';
import {
  aStandInProgramThatEndsWithItsParent,
  writeStandInNodePrograms,
} from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';

/**
 Permission bits that give the owner alone access.
 */
const ownerOnlyMode = 0o700;

/**
 Scratch parent of every fixture directory; never the system temporary directory, whose backing device is unknowable.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The verbs the stand-in reads a command's own verb from, in the order `mvm` takes them: the backend words come first, so
 the verb is the first word one of these names.
 */
const MVM_VERBS: readonly string[] = [
  'list',
  'push',
  'exec',
  'create',
  'destroy',
];

/**
 The folder inside a guest every pushed file lands in and every guest script names, which this fixture's own folder stands
 for.
 */
const GUEST_SHARED_FOLDER = '/mnt/shared';

/**
 Environment variable naming the fixture folder that stands in for the machine's `/mnt/shared`.
 */
export const standInMvmSharedFolderVariable = 'MVM_STAND_IN_SHARED_FOLDER';

/**
 Environment variable naming the machine's hostname, which the fixture's `hostname` prints.
 */
export const standInMvmHostnameVariable = 'MVM_STAND_IN_HOSTNAME';

/**
 Environment variable naming the file this stand-in records its calls in.
 */
export const standInMvmFolderCallsVariable = 'MVM_STAND_IN_FOLDER_CALLS';

/**
 Environment variable naming milliseconds a `push` of this stand-in waits before it copies, for a control that kills its
 parent while it pushes.
 */
export const standInMvmPushDelayVariable = 'MVM_STAND_IN_PUSH_DELAY_MILLISECONDS';

/**
 The program written as `<programs>/mvm`: it records its words, then hands them to the machine's folder.

 `mvm push` copies the file it is given into the machine's folder under that file's base name, with the guest's shared
 folder written as the fixture's own; `mvm exec` hands the words after `--` to one shell by `mvm`'s own rule, one word as
 the whole line and each of several words quoted, with the guest's shared folder written as the fixture's own. The
 verb's own output is the caller's, so a follower reads the lines another call's script wrote and nothing of this
 program's.
 */
const standInMvmFolderProgram = `
const fs = require('node:fs')
const path = require('node:path')
const { spawnSync } = require('node:child_process')
const verbs = ${JSON.stringify(MVM_VERBS,)}
const args = process.argv.slice(2)
const verb = args.find((word) => verbs.includes(word)) ?? ''
const sharedFolder = process.env.${standInMvmSharedFolderVariable}
const callsPath = process.env.${standInMvmFolderCallsVariable}
if (typeof callsPath === 'string' && callsPath !== '') {
  fs.appendFileSync(callsPath, JSON.stringify({ verb, args }) + String.fromCharCode(10))
}
// Every word and every pushed file names the guest's shared folder, which on this host is the fixture's own.
function inTheMachine(text) {
  return text.split(${JSON.stringify(GUEST_SHARED_FOLDER,)}).join(sharedFolder)
}
if (verb === 'push') {
  const pauseMilliseconds = Number(process.env.${standInMvmPushDelayVariable} ?? '0')
  if (pauseMilliseconds > 0) await new Promise(function pause(resolve) { setTimeout(resolve, pauseMilliseconds) })
  const from = args[args.length - 2]
  const to = path.join(sharedFolder, path.basename(from))
  await fs.promises.mkdir(sharedFolder, { recursive: true })
  await fs.promises.writeFile(to, inTheMachine(await fs.promises.readFile(from, 'utf8')))
  process.stdout.write('pushed ' + from + ' -> ' + to + String.fromCharCode(10))
} else if (verb === 'exec') {
  const words = args.slice(args.indexOf('--') + 1)
  ${
  // One word is the whole line. Each of several words is closed in single quotes, with its own single quotes closed,
  // escaped and reopened, which is what `shellLineFromWords` of `mvm` does for a Linux guest.
  ''
}const quote = String.fromCharCode(39)
  const closedEscapedReopened = quote + String.fromCharCode(92) + quote + quote
  const line = words.length === 1
    ? words[0]
    : words.map((word) => quote + word.split(quote).join(closedEscapedReopened) + quote).join(' ')
  const ran = spawnSync('sh', ['-c', inTheMachine(line)], { stdio: 'inherit' })
  process.exitCode = ran.status ?? 1
}
`;

/**
 The program written as `<programs>/hostname`: the machine's own name, which the detached launcher's first line asks for.
 */
const standInHostnameProgram = `
console.log(process.env.${standInMvmHostnameVariable} ?? '')
`;

/**
 One fixture's stand-in machine: the folder that stands for the machine's shared folder, the programs that make it a
 machine, and the environment a call runs with.
 */
export type MvmFolderMachineStandIn = AsyncDisposable & {
  /**
   The fixture's own directory, which holds the programs, the records and, unless a case names its own, the machine's
   folder.
   */
  readonly directory: string;
  /**
   The folder standing in for the machine's `/mnt/shared`, where every call of this machine writes its log.
   */
  readonly sharedFolder: string;
  /**
   The file this stand-in records its calls in, one JSON object per line.
   */
  readonly callsPath: string;
  /**
   The environment a child driver runs with: no session place of this account, the stand-in's programs first on `PATH`,
   the `libvirt` backend the stand-in's words are read under, and the machine's own folder and hostname.
   */
  readonly environment: Readonly<Record<string, string>>;
};

/**
 Create the stand-in programs of one machine whose shared folder is a folder on this host.

 @param machineName - the name the machine answers `hostname` with, which its launcher's first line checks

 @param sharedFolder - the folder standing in for the machine's `/mnt/shared`; made when it is not there

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using machine = await createMvmFolderMachineStandIn({ machineName: 'zh-r1', sharedFolder: join(scratch, 'shared') });
 ```
 */
export async function createMvmFolderMachineStandIn({
  machineName,
  sharedFolder,
}: {
  readonly machineName: string;
  readonly sharedFolder: string;
},): Promise<MvmFolderMachineStandIn> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   The directory this fixture owns.
   */
  const directory = await mkdtemp(join(
    scratchParent,
    'git-policy-mvm-folder-machine-',
  ),);
  /**
   The directory that goes first on `PATH` and holds the stand-in programs.
   */
  const programs = join(
    directory,
    'path',
  );
  await mkdir(
    sharedFolder,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  await writeStandInNodePrograms({
    folder: programs,
    programs: {
      mvm: aStandInProgramThatEndsWithItsParent({ program: standInMvmFolderProgram, }),
      hostname: standInHostnameProgram,
    },
  },);
  /**
   The file this stand-in records its calls in.
   */
  const callsPath = join(
    directory,
    'mvm-calls.jsonl',
  );
  return {
    directory,
    sharedFolder,
    callsPath,
    environment: {
      ...environmentAFixtureChildMayInherit(),
      PATH: `${programs}:${process.env
        .PATH
        ?? ''}`,
      // The backend whose command needs no root words and whose shared folder is a mounted share, which is what lets the
      // machine's words run as this account inside a fixture folder.
      MVM_BACKEND: 'libvirt',
      [standInMvmSharedFolderVariable]: sharedFolder,
      [standInMvmHostnameVariable]: machineName,
      [standInMvmFolderCallsVariable]: callsPath,
    } as Readonly<Record<string, string>>,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        directory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
