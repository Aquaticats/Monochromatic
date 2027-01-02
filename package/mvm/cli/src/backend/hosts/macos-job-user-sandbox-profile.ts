/**
 The sandbox profile one macOS job user runs under: it reads and writes its own
 folder, walks the folders above it so tools that resolve their own path work,
 and is refused the rest of the big disk and the ways out through system
 services.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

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
];

/**
 Profile mode: readable by the job user and the administrator only.
 */
const PROFILE_MODE = 0o644;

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
 Builds the small sandbox profile that refuses only reads and writes on
 `/Volumes/MacData` outside the user's own folder. The folder's ancestors stay
 listable because tools that resolve their own path walk them.

 @param base - the job user's own folder

 @returns sandbox profile text

 @example
 ```ts
 jobUserSandboxProfile('/Volumes/MacData/job-users/jobtest');
 ```
 */
export function jobUserSandboxProfile(base: string,): string {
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
    `(allow file-write* (subpath ${JSON.stringify(base,)}))`,
    `(deny file-write* (subpath ${JSON.stringify(join(
      base,
      'home',
      '.ssh',
    ),)}))`,
    `(deny file-read* (subpath ${JSON.stringify(join(
      base,
      'ssh',
    ),)}))`,
    ...CLOSING_LINES,
  ];
  return lines.join('\n',);
}

/**
 Writes the sandbox profile of one job user and hands it to the administrator.

 @param adminIds - owner of the profile file, as user and group id

 @param base - the job user's own folder

 @param log - receives progress lines

 @param profilePath - path the profile is written to

 @param run - stand-in for running a program

 @throws Error when taking the profile file into the administrator's ownership fails

 @example
 ```ts
 await writeJobUserSandboxProfile({ adminIds, base, log, profilePath, run });
 ```
 */
export async function writeJobUserSandboxProfile({
  adminIds,
  base,
  log,
  profilePath,
  run,
}: {
  readonly adminIds: string;
  readonly base: string;
  readonly log: (line: string,) => void;
  readonly profilePath: string;
  readonly run: CommandRunner;
},): Promise<void> {
  log(`step: write sandbox profile ${profilePath}`,);
  await writeFile(
    profilePath,
    jobUserSandboxProfile(base,),
    { mode: PROFILE_MODE, },
  );
  requireOk({
    answer: await run({
      args: [
        adminIds,
        profilePath,
      ],
      command: 'chown',
    },),
    what: 'own sandbox profile',
  },);
}

//endregion Profile text
