/**
 The sandbox profile one macOS job user runs under: it reads its own folders,
 writes its home and work folders, walks the folders above it so tools that
 resolve their own path work, and is refused the rest of the big disk, hard
 links outside its home and work folders, the profile and key folder, and the
 ways out through system services.

 @module
 */

import {
  chmod,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import type {
  JobUserFolders,
} from './make-macos-job-user-folders.ts';
import {
  requireOk,
  type CommandRunner,
} from './run-a-macos-job-user-command.ts';

//region Constants

/**
 Big disk whose other folders the profile hides.
 */
const BIG_DISK_FOLDER = '/Volumes/MacData';

/**
 Profile lines that apply before the job user's own folder is allowed.
 */
const OPENING_LINES = [
  '(version 1)',
  '(allow default)',
  `(deny file-read* (subpath ${JSON.stringify(BIG_DISK_FOLDER,)}))`,
  `(deny file-write* (subpath ${JSON.stringify(BIG_DISK_FOLDER,)}))`,
  '(deny file-link)',
];

/**
 Mode of the sandbox profile file, which root owns and everyone may read.
 */
const PROFILE_MODE = 0o644;

/**
 Root's user and group ids as one owner argument.
 */
const ROOT_IDS = '0:0';

/**
 Profile lines that refuse the ways a job could reach work outside its own
 folder.
 */
const CLOSING_LINES = [
  '(deny process-exec (literal "/usr/bin/crontab") (literal "/usr/bin/at") (literal "/bin/launchctl") (literal "/usr/bin/open") (literal "/usr/bin/osascript"))',
  '(deny job-creation)',
  '(deny appleevent-send)',
  String.raw`(deny mach-lookup (global-name "com.apple.coreservices.launchservicesd") (global-name-regex #"^com\.apple\.lsd\.") (global-name-regex #"^com\.apple\.coreservices\.launch"))`,
  '(deny network-outbound (remote ip "localhost:22"))',
  '',
];

//endregion Constants

//region Profile text

/**
 Whether a path part is not empty.

 @param part - one part of a path split on slashes

 @returns whether the part holds text

 @example
 ```ts
 nonEmpty('a'); // true
 ```
 */
function nonEmpty(part: string,): boolean {
  return part !== '';
}

/**
 Builds the path of the first `count` parts of a path split on slashes.

 @param parts - non-empty parts of the path

 @param count - how many leading parts the path holds

 @returns path of those parts

 @example
 ```ts
 leadingPath({ count: 2, parts: ['Volumes', 'MacData', 'job-users'] }); // '/Volumes/MacData'
 ```
 */
function leadingPath({
  count,
  parts,
}: {
  readonly count: number;
  readonly parts: readonly string[];
},): string {
  return `/${parts
    .slice(
      0,
      count,
    )
    .join('/',)}`;
}

/**
 Builds the small sandbox profile that refuses writes on `/Volumes/MacData`
 outside the user's home and work folders, and refuses writes to the internal
 folder holding the profile and key pair. The folder's ancestors stay listable
 because tools that resolve their own path walk them.

 @param base - the job user's folder on the big disk

 @param internalFolder - folder on the internal disk holding the profile and key folder

 @param sshFolder - folder on the internal disk holding the SSH key pair

 @returns sandbox profile text

 @example
 ```ts
 jobUserSandboxProfile({ base: '/Volumes/MacData/job-users/jobtest', internalFolder: '/var/db/macos-job-users/jobtest', sshFolder: '/var/db/macos-job-users/jobtest/ssh' });
 ```
 */
export function jobUserSandboxProfile({
  base,
  internalFolder,
  sshFolder,
}: {
  readonly base: string;
  readonly internalFolder: string;
  readonly sshFolder: string;
},): string {
  /**
   Non-empty parts of the job user's folder path.
   */
  const parts = base.split('/',)
    .filter(nonEmpty,);
  /**
   Folders above the job user's folder that lie on the big disk.
   */
  const ancestors = parts
    .slice(
    0,
    -1,
    )
    .map(function ancestorAt(
      _part: string,
      index: number,
    ): string {
      return leadingPath({
        count: index + 1,
        parts,
      },);
    },)
    .filter(function onBigDisk(ancestor: string,): boolean {
      return ancestor.startsWith(BIG_DISK_FOLDER,);
    },);
  /**
   Every line of the profile, in reading order.
   */
  const lines = [
    ...OPENING_LINES,
    ...ancestors.map(function allowReadLiteral(ancestor: string,): string {
      return `(allow file-read* (literal ${JSON.stringify(ancestor,)}))`;
    },),
    `(allow file-read* (subpath ${JSON.stringify(base,)}))`,
    `(allow file-write* (subpath ${JSON.stringify(join(
      base,
      'home',
    ),)}))`,
    `(allow file-write* (subpath ${JSON.stringify(join(
      base,
      'work',
    ),)}))`,
    `(allow file-link (subpath ${JSON.stringify(join(
      base,
      'home',
    ),)}))`,
    `(allow file-link (subpath ${JSON.stringify(join(
      base,
      'work',
    ),)}))`,
    `(deny file-write-unlink file-write-create (literal ${JSON.stringify(join(
      base,
      'home',
    ),)}) (literal ${JSON.stringify(join(
      base,
      'work',
    ),)}))`,
    `(deny file-write* (subpath ${JSON.stringify(join(
      base,
      'home',
      '.ssh',
    ),)}))`,
    `(deny file-link (subpath ${JSON.stringify(join(
      base,
      'home',
      '.ssh',
    ),)}))`,
    `(deny file-read* (subpath ${JSON.stringify(sshFolder,)}))`,
    `(deny file-write* (subpath ${JSON.stringify(internalFolder,)}))`,
    ...CLOSING_LINES,
  ];
  return lines.join('\n',);
}

/**
 Writes the sandbox profile of one job user and hands it to root.

 @param folders - the job user's folder paths

 @param log - receives progress lines

 @param run - stand-in for running a program

 @throws Error when taking the profile file into root's ownership fails

 @example
 ```ts
 await writeJobUserSandboxProfile({ folders, log, run });
 ```
 */
export async function writeJobUserSandboxProfile({
  folders,
  log,
  run,
}: {
  readonly folders: JobUserFolders;
  readonly log: (line: string,) => void;
  readonly run: CommandRunner;
},): Promise<void> {
  log(`step: write sandbox profile ${folders.profilePath}`,);
  await writeFile(
    folders.profilePath,
    jobUserSandboxProfile({
      base: folders.base,
      internalFolder: folders.internalFolder,
      sshFolder: folders.sshFolder,
    },),
    { mode: PROFILE_MODE, },
  );
  await chmod(
    folders.profilePath,
    PROFILE_MODE,
  );
  requireOk({
    answer: await run({
      args: [
        ROOT_IDS,
        folders.profilePath,
      ],
      command: 'chown',
    },),
    what: 'own sandbox profile',
  },);
}

//endregion Profile text
