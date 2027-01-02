/**
 Creates the macOS user GitHub jobs run as: hidden on the login screen, not an
 administrator, in a group of its own, with a random password made here and
 handed to `sysadminctl` only on standard input, an SSH keypair, its home and
 work folders below `/Volumes/MacData`, and a small sandbox profile that hides
 the rest of that disk. A second run changes nothing, and a failed step takes
 back what it made.

 Runs on the Mac as root (`sudo node create-macos-job-user.ts <name> [root]`).

 @module
 */

import { randomBytes, } from 'node:crypto';
import { spawn, } from 'node:child_process';
import {
  access,
  chmod,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

//region Types

/**
 One command's answer.
 */
export type CommandAnswer = {
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Runs one program with its words and optional standard input, never printing
 the input.
 */
export type CommandRunner = (
  command: string,
  args: readonly string[],
  input?: string,
) => Promise<CommandAnswer>;

/**
 How long a fresh directory record is awaited and how often it is read.
 */
export type DirectoryRecordWait = {
  readonly timeoutMs?: number;
  readonly pollMs?: number;
};

/**
 What creating a job user needs; tests replace the runner and folders.
 */
export type CreateJobUserOptions = {
  readonly name: string;
  readonly root?: string;
  readonly markerDir?: string;
  readonly run?: CommandRunner;
  readonly log?: (line: string) => void;
  readonly recordWait?: DirectoryRecordWait;
};

/**
 A user created by this script, recorded so removal can refuse a user it did
 not make.
 */
export type JobUserMarker = {
  readonly name: string;
  readonly uid: number;
  readonly gid: number;
  readonly root: string;
  readonly base: string;
};

//endregion Types

//region Constants

/**
 Default root of every job user's folder; each user gets `<root>/<name>`.
 */
export const DEFAULT_JOB_USER_ROOT: string = '/Volumes/MacData/job-users';

/**
 Folder holding one marker per user this script made.
 */
export const DEFAULT_MARKER_DIR: string = '/var/db/macos-job-users';

/**
 Longest wait for a fresh user's directory record, in milliseconds.
 */
export const USER_RECORD_WAIT_MS: number = 30_000;

/**
 Longest wait for a fresh group's directory record, in milliseconds.
 */
export const GROUP_RECORD_WAIT_MS: number = 30_000;

/**
 Time between two reads of a fresh directory record, in milliseconds.
 */
export const DIRECTORY_RECORD_POLL_MS: number = 500;

/**
 Allowed user name: a lower-case letter and then lower-case letters or digits.
 */
export const JOB_USER_NAME_PATTERN: RegExp = /^[a-z][a-z0-9]{0,30}$/u;

/**
 Small sandbox profile that refuses only reads and writes on `/Volumes/MacData`
 outside the user's own folder. The folder's ancestors stay listable because
 tools that resolve their own path walk them.
 */
export function jobUserSandboxProfile(base: string,): string {
  const lines = [
    '(version 1)',
    '(allow default)',
    '(deny file-read* (subpath "/Volumes/MacData"))',
    '(deny file-write* (subpath "/Volumes/MacData"))',
  ];
  let ancestor = '';
  for (const part of base.split('/').filter(Boolean,)) {
    ancestor += `/${part}`;
    if (ancestor === base) {
      break;
    }
    if (ancestor.startsWith('/Volumes/MacData',)) {
      lines.push(`(allow file-read* (literal ${JSON.stringify(ancestor,)}))`,);
    }
  }
  lines.push(
    `(allow file-read* (subpath ${JSON.stringify(base,)}))`,
    `(allow file-write* (subpath ${JSON.stringify(base,)}))`,
    `(deny file-write* (subpath ${JSON.stringify(join(base, 'home', '.ssh',),)}))`,
    `(deny file-read* (subpath ${JSON.stringify(join(base, 'ssh',),)}))`,
    '(deny process-exec (literal "/usr/bin/crontab") (literal "/usr/bin/at") (literal "/bin/launchctl") (literal "/usr/bin/open") (literal "/usr/bin/osascript"))',
    '(deny job-creation)',
    '(deny appleevent-send)',
    '(deny mach-lookup (global-name "com.apple.coreservices.launchservicesd") (global-name-regex #"^com\\.apple\\.lsd\\.") (global-name-regex #"^com\\.apple\\.coreservices\\.launch"))',
    '(deny network-outbound (remote ip "localhost:22"))',
    '',
  );
  return lines.join('\n',);
}

//endregion Constants

//region Running

/**
 Runs a program with its words and optional standard input, keeping both
 streams.

 @param command - program to run

 @param args - its words

 @param input - text handed to standard input, absent for none

 @returns exit code and both streams

 @example
 ```ts
 await defaultRunner('dscl', ['/Local/Default', '-read', '/Users/mvm']);
 ```
 */
export async function defaultRunner(
  command: string,
  args: readonly string[],
  input?: string,
): Promise<CommandAnswer> {
  return await new Promise(function runProgram(resolve,) {
    const child = spawn(
      command,
      args,
      {
        stdio: [
          'pipe',
          'pipe',
          'pipe',
        ],
      },
    );
    let stdout = '';
    let stderr = '';
    child.stdout.on('data', (chunk: Buffer,) => {
      stdout += chunk.toString('utf8',);
    },);
    child.stderr.on('data', (chunk: Buffer,) => {
      stderr += chunk.toString('utf8',);
    },);
    child.on('error', (error: Error,) => {
      resolve({
        code: 127,
        stderr: error.message,
        stdout,
      },);
    },);
    child.on('close', (code: number | null,) => {
      resolve({
        code: code ?? 1,
        stderr,
        stdout,
      },);
    },);
    child.stdin.end(input ?? '',);
  },);
}

/**
 Throws when a command did not exit zero.

 @param what - step name for the message

 @param answer - command answer

 @throws Error when the exit code is not zero
 */
function requireOk(what: string, answer: CommandAnswer,): void {
  if (answer.code !== 0) {
    throw new Error(`${what} failed with status ${String(answer.code,)}: ${answer.stderr.trim()}`,);
  }
}

/**
 Reads a numeric attribute from `dscl -read` output.

 @param output - `dscl` text

 @param key - attribute name, such as `UniqueID`

 @returns number, or undefined when absent
 */
function attributeNumber(output: string, key: string,): number | undefined {
  const match = new RegExp(`${key}:\\s*(\\d+)`, 'u',).exec(output,);
  return (match === null) ? undefined : Number(match[1],);
}

/**
 Waits until a fresh directory record answers one numeric attribute, with a
 bound of its own.

 @param options - record path, attribute, name, wait settings and runner

 @returns the attribute number, or undefined when the bound runs out
 */
async function waitForDirectoryAttribute({
  attribute,
  path,
  recordWait,
  run,
}: {
  readonly attribute: string;
  readonly path: string;
  readonly recordWait: DirectoryRecordWait | undefined;
  readonly run: CommandRunner;
},): Promise<number | undefined> {
  const timeoutMs = recordWait?.timeoutMs ?? (
    attribute === 'UniqueID' ? USER_RECORD_WAIT_MS : GROUP_RECORD_WAIT_MS
  );
  const pollMs = recordWait?.pollMs ?? DIRECTORY_RECORD_POLL_MS;
  const deadline = Date.now() + timeoutMs;
  while (true) {
    // oxlint-disable-next-line no-await-in-loop -- a fresh account's directory record answers after a moment
    const answer = await run('dscl', ['/Local/Default', '-read', path,],);
    const value = attributeNumber(answer.stdout, attribute,);
    if (value !== undefined) {
      return value;
    }
    if (Date.now() >= deadline) {
      return undefined;
    }
    // oxlint-disable-next-line no-await-in-loop -- wait for the directory cache before trying again
    await delay(pollMs,);
  }
}

/**
 Lists the numbers of a `dscl -list` two-column table.

 @param output - `dscl` text

 @returns used numbers
 */
function listedNumbers(output: string,): readonly number[] {
  const numbers: number[] = [];
  for (const line of output.split('\n',)) {
    const match = /\s(\d+)\s*$/u.exec(line,);
    if (match !== null) {
      numbers.push(Number(match[1],),);
    }
  }
  return numbers;
}

/**
 Chooses the first free group identifier at or above 600.

 @param used - group identifiers already taken

 @returns free identifier
 */
function freeGroupId(used: readonly number[],): number {
  const taken = new Set(used,);
  let candidate = 600;
  while (taken.has(candidate,)) {
    candidate += 1;
  }
  return candidate;
}

//endregion Running

//region Creating and taking back

/**
 Creates the macOS job user, or says each step is already there when a
 complete user of that name stands.

 @param options - user name, root, marker folder and stand-ins

 @returns nothing

 @throws Error when the name or root is invalid, an unrelated record exists,
 a step fails (after taking back what was made), or a marker is incomplete
 */
export async function createMacosJobUser({
  log = (line: string,) => {
    process.stdout.write(`${line}\n`,);
  },
  markerDir = DEFAULT_MARKER_DIR,
  name,
  recordWait,
  root = DEFAULT_JOB_USER_ROOT,
  run = defaultRunner,
}: CreateJobUserOptions,): Promise<void> {
  if (!JOB_USER_NAME_PATTERN.test(name,)) {
    throw new Error(`refusing user name ${JSON.stringify(name,)}: use a lower-case letter then lower-case letters or digits`,);
  }
  const base = join(root, name,);
  const home = join(base, 'home',);
  const work = join(base, 'work',);
  const sshFolder = join(base, 'ssh',);
  const keyPath = join(sshFolder, 'id_ed25519',);
  const authorizedKeys = join(home, '.ssh', 'authorized_keys',);
  const profilePath = join(base, 'job-user.sb',);
  const markerPath = join(markerDir, `${name}.json`,);

  let marker: JobUserMarker | undefined;
  try {
    marker = JSON.parse(await readFile(markerPath, 'utf8',),) as JobUserMarker;
  }
  catch {
    marker = undefined;
  }
  const userRead = await run('dscl', ['/Local/Default', '-read', `/Users/${name}`,],);
  if (marker !== undefined) {
    const folderStands = await access(base,).then(() => true, () => false,);
    if ((marker.name !== name) || (userRead.code !== 0) || (!folderStands)) {
      throw new Error(`refusing ${name}: its creation marker does not match a complete user`,);
    }
    log(`already exists: user ${name} (unchanged)`,);
    log(`already exists: group ${name} (unchanged)`,);
    log(`already exists: home and work folders under ${base} (unchanged)`,);
    log(`already exists: SSH key and authorized key (unchanged)`,);
    log(`already exists: sandbox profile ${profilePath} (unchanged)`,);
    log(`already exists: creation marker ${markerPath} (unchanged)`,);
    return;
  }
  const groupRead = await run('dscl', ['/Local/Default', '-read', `/Groups/${name}`,],);
  if ((userRead.code === 0) || (groupRead.code === 0)) {
    throw new Error(`refusing ${name}: a user or group of that name exists but has no creation marker; if an earlier create was interrupted, delete them with sysadminctl -deleteUser ${name} and, when the group still stands, dseditgroup -o delete ${name}, then run again`,);
  }

  const usedGroups = listedNumbers((await run('dscl', ['/Local/Default', '-list', '/Groups', 'PrimaryGroupID',],)).stdout,);
  const gid = freeGroupId(usedGroups,);
  const password = randomBytes(32,).toString('base64url',);
  let createdGroup = false;
  let createdUser = false;
  let createdBase = false;
  let addedSshGroup = false;
  let createdMarker = false;
  const adminIds = `${process.env.SUDO_UID ?? '0'}:${process.env.SUDO_GID ?? '0'}`;

  log(`step: create group ${name} with GID ${String(gid,)}`,);
  try {
    requireOk('create group', await run('dseditgroup', ['-o', 'create', '-i', String(gid,), name,],),);
    createdGroup = true;
    const groupRecord = await waitForDirectoryAttribute({
      attribute: 'PrimaryGroupID',
      path: `/Groups/${name}`,
      recordWait,
      run,
    },);
    if (groupRecord === undefined) {
      const bound = recordWait?.timeoutMs ?? GROUP_RECORD_WAIT_MS;
      throw new Error(`created group ${name} has no PrimaryGroupID after ${String(bound,)} ms`,);
    }

    log(`step: create user ${name} with home ${home} and work folder ${work}`,);
    requireOk(
      'create user',
      await run(
        'sysadminctl',
        [
          '-addUser',
          name,
          '-fullName',
          'GitHub job user',
          '-shell',
          '/bin/zsh',
          '-home',
          home,
          '-GID',
          String(gid,),
          '-password',
          '-',
        ],
        `${password}\n`,
      ),
    );
    createdUser = true;
    const uid = await waitForDirectoryAttribute({
      attribute: 'UniqueID',
      path: `/Users/${name}`,
      recordWait,
      run,
    },);
    if (uid === undefined) {
      const bound = recordWait?.timeoutMs ?? USER_RECORD_WAIT_MS;
      throw new Error(`created user ${name} has no UniqueID after ${String(bound,)} ms`,);
    }
    requireOk('hide user', await run('dscl', ['/Local/Default', '-create', `/Users/${name}`, 'IsHidden', '1',],),);
    await run('id', [name],);
    let leftStaff = false;
    for (let attempt = 0; attempt < 10; attempt += 1) {
      await run('dseditgroup', ['-o', 'edit', '-d', name, '-t', 'user', 'staff',],);
      // oxlint-disable-next-line no-await-in-loop -- a fresh user's group cache settles after creation
      const staffMember = await run('dseditgroup', ['-o', 'checkmember', '-m', name, 'staff',],);
      if (staffMember.code !== 0) {
        leftStaff = true;
        break;
      }
      // oxlint-disable-next-line no-await-in-loop -- wait for the directory cache before trying again
      await delay(1_000,);
    }
    if (!leftStaff) {
      throw new Error(`user ${name} is still in the staff group`,);
    }
    log(`step: ensure ${name} is not in staff`,);

    log(`step: create home, work and key folders under ${base}`,);
    await mkdir(sshFolder, { recursive: true, },);
    createdBase = true;
    await mkdir(home, { recursive: true, },);
    await mkdir(work, { recursive: true, },);
    await chmod(base, 0o755,);
    requireOk('own home and work', await run('chown', [`${String(uid,)}:${String(gid,)}`, home, work,],),);
    await chmod(home, 0o700,);
    await chmod(work, 0o700,);
    requireOk('own key folder', await run('chown', [adminIds, sshFolder,],),);
    await chmod(sshFolder, 0o700,);

    log(`step: generate SSH key ${keyPath}`,);
    requireOk('generate SSH key', await run('ssh-keygen', ['-t', 'ed25519', '-f', keyPath, '-N', '', '-C', name,],),);
    await chmod(sshFolder, 0o700,);
    requireOk('own SSH key', await run('chown', ['-R', adminIds, sshFolder,],),);
    const publicKey = (await readFile(`${keyPath}.pub`, 'utf8',)).trim();
    await mkdir(join(home, '.ssh',), { recursive: true, },);
    await writeFile(authorizedKeys, `${publicKey}\n`, { mode: 0o600, },);
    requireOk('own home folder', await run('chown', ['-R', `${String(uid,)}:${String(gid,)}`, home,],),);
    await chmod(join(home, '.ssh',), 0o700,);
    await chmod(authorizedKeys, 0o600,);
    log(`step: install SSH public key in ${authorizedKeys}`,);

    log(`step: write sandbox profile ${profilePath}`,);
    await writeFile(profilePath, jobUserSandboxProfile(base,), { mode: 0o644, },);
    requireOk('own sandbox profile', await run('chown', [adminIds, profilePath,],),);

    const accessSsh = await run('dscl', ['/Local/Default', '-read', '/Groups/com.apple.access_ssh',],);
    if (accessSsh.code === 0) {
      const member = await run('dseditgroup', ['-o', 'checkmember', '-m', name, 'com.apple.access_ssh',],);
      if (member.code !== 0) {
        requireOk(
          'add to com.apple.access_ssh',
          await run('dseditgroup', ['-o', 'edit', '-a', name, '-t', 'user', 'com.apple.access_ssh',],),
        );
        addedSshGroup = true;
      }
      log(`step: allow SSH sign-in through com.apple.access_ssh for ${name}`,);
    }
    else {
      log('step: com.apple.access_ssh is absent, so remote login is not limited by it',);
    }

    const written: JobUserMarker = { base, gid, name, root, uid, };
    await mkdir(markerDir, { recursive: true, },);
    await writeFile(markerPath, `${JSON.stringify(written,)}\n`, { mode: 0o600, },);
    createdMarker = true;
    log(`step: write creation marker ${markerPath}`,);
  }
  catch (error: unknown) {
    if (createdMarker) {
      await rm(markerPath, { force: true, },);
      log(`take back: creation marker ${markerPath}`,);
    }
    if (addedSshGroup) {
      await run('dseditgroup', ['-o', 'edit', '-d', name, '-t', 'user', 'com.apple.access_ssh',],);
      log(`take back: ${name} from com.apple.access_ssh`,);
    }
    if (createdBase) {
      await rm(base, { force: true, recursive: true, },);
      log(`take back: folder ${base}`,);
    }
    if (createdUser) {
      await run('sysadminctl', ['-deleteUser', name,],);
      log(`take back: user ${name}`,);
    }
    if (createdGroup) {
      await run('dseditgroup', ['-o', 'delete', name,],);
      log(`take back: group ${name}`,);
    }
    throw error;
  }
}

//endregion Creating and taking back

//region Command line

/**
 Runs the script from its command line: `<name> [root]`.

 @param args - command-line words after the program name
 */
async function main(args: readonly string[],): Promise<void> {
  const [name, root,] = args;
  if (name === undefined) {
    throw new Error('usage: create-macos-job-user.ts <name> [root]',);
  }
  await createMacosJobUser({
    name,
    ...(root === undefined ? {} : { root, }),
  },);
}

if (import.meta.url === `file://${process.argv[1] ?? ''}`) {
  main(process.argv.slice(2,),).catch((error: unknown,) => {
    const message = (error instanceof Error) ? error.message : String(error,);
    process.stderr.write(`${message}\n`,);
    process.exitCode = 1;
  },);
}

//endregion Command line
