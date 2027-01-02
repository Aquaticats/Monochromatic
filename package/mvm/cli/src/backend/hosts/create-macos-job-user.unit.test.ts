/**
 The macOS job user creation and removal scripts on stand-ins for macOS's own
 commands: a second create changes nothing, a failed create takes back what it
 made, and removal refuses a user it did not make. Files are real, in a
 throwaway folder; no Mac is reached.
 */

import { spawnSync, } from 'node:child_process';
import {
  lstat,
  mkdir,
  mkdtempDisposable,
  readFile,
  rm,
  stat,
  symlink,
  writeFile,
  type DisposableTempDir,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createMacosJobUser,
  endMacosJobAndRemoveFolder,
  endMacosJobUserProcesses,
  JOB_USER_REMOVAL_SCRIPT_NAMES,
  jobUserInstalledNode,
  jobUserRemoveCommandPath,
  jobUserSandboxProfile,
  jobUserToolsFolder,
  macosJobUserRunnerCommand,
  removeMacosJobUser,
  removeTheJobUser,
  setUpMacosJobUser,
  type CommandRunner,
} from '../../../dist/final/node/index.mjs';

/**
 Administrator's user and group ids handed to the scripts through `sudo`.
 */
const ADMIN_UID = '501';
const ADMIN_GID = '20';
/**
 Administrator's ids as one owner argument.
 */
const ADMIN_IDS = `${ADMIN_UID}:${ADMIN_GID}`;
/**
 Root's ids as one owner argument.
 */
const ROOT_IDS = '0:0';

process.env.SUDO_UID = ADMIN_UID;
process.env.SUDO_GID = ADMIN_GID;

/**
 One process the fake Mac shows to `ps`, `lsof`, `kill` and `pkill`; the
 `lsof -a -u <uid> -Fn` output shape is the one measured on macOS 27.3.1
 (`p<pid>`, `fcwd`, `n<path>`, `f<fd>`, `n<path>`).
 */
type SimulatedProcess = {
  readonly pid: number;
  readonly ppid: number;
  readonly uid: number;
  readonly cwd: string;
  readonly openFiles?: readonly string[];
  readonly ignoresTerm?: boolean;
  readonly survivesKill?: boolean;
};

/**
 Creates a throwaway folder under the run's scratch folder for one test.
 */
async function newJobUserTestFolder(): Promise<DisposableTempDir> {
  await mkdir(
    join(
      homedir(),
      'temp',
      'agent',
    ),
    { recursive: true, },
  );
  return await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'jobuser-test-',
  ),);
}

/**
 Runs an operation and hands back the error it threw.

 @param operation - call expected to fail

 @returns the Error the call threw
 */
async function failureOf(operation: () => Promise<void>,): Promise<Error> {
  try {
    await operation();
  }
  catch (error: unknown) {
    if (Error.isError(error,))
      return error;
    throw new Error('the call threw a value that is not an Error', { cause: error },);
  }
  throw new Error('the call was expected to fail and did not',);
}

/**
 Whether a path stands on the filesystem.

 @param path - path to test

 @returns whether the path can be reached
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  }
  catch (error: unknown) {
    return false;
  }
}

/**
 One fake macOS machine: records every command, keeps users and groups,
 processes, and lets a test make one command fail.
 */
function fakeMac({
  failCommand = '',
  groupAnswersAfter = 0,
  groupAnswersAfterByCreate,
  simulatedProcesses = [],
  userAnswersAfter = 0,
  userAnswersAfterByCreate,
}: {
  readonly failCommand?: string;
  readonly groupAnswersAfter?: number;
  readonly groupAnswersAfterByCreate?: readonly number[];
  readonly simulatedProcesses?: readonly SimulatedProcess[];
  readonly userAnswersAfter?: number;
  readonly userAnswersAfterByCreate?: readonly number[];
} = {}) {
  const calls: { command: string; args: readonly string[]; input?: string }[] = [];
  const users = new Map<string, number>();
  const groups = new Map<string, number>();
  const processes = new Map<number, SimulatedProcess>(
    simulatedProcesses.map((process,) => [process.pid, process,] as const,),
  );
  const processesAliveAtDelete: number[] = [];
  const state = {
    groupCreates: 0,
    pendingGroupAnswers: 0,
    pendingUserAnswers: 0,
    userCreates: 0,
  };
  const runner: CommandRunner = async (request,) => {
    const {
      args,
      command,
      input,
    } = request;
    calls.push({
      args,
      command,
      ...(input === undefined ? {} : { input, }),
    },);
    if ((failCommand !== '') && `${command} ${args.join(' ',)}`.includes(failCommand,))
      return {
        code: 1,
        stderr: `${command} failed`,
        stdout: '',
      };
    if ((command === 'dscl') && (args[1] === '-read') && ((args[2] ?? '').startsWith('/Users/',))) {
      if (state.pendingUserAnswers > 0) {
        state.pendingUserAnswers -= 1;
        return {
          code: 1,
          stderr: '',
          stdout: '',
        };
      }
      const name = (args[2] ?? '').slice('/Users/'.length,);
      const uid = users.get(name,);
      return uid === undefined
        ? {
          code: 1,
          stderr: 'not found',
          stdout: '',
        }
        : {
          code: 0,
          stderr: '',
          stdout: `UniqueID: ${String(uid,)}\n`,
        };
    }
    if ((command === 'dscl') && (args[1] === '-read') && ((args[2] ?? '').startsWith('/Groups/',))) {
      const name = (args[2] ?? '').slice('/Groups/'.length,);
      if ((name !== 'com.apple.access_ssh') && (state.pendingGroupAnswers > 0)) {
        state.pendingGroupAnswers -= 1;
        return {
          code: 1,
          stderr: '',
          stdout: '',
        };
      }
      if (name === 'com.apple.access_ssh') {
        return {
          code: 0,
          stderr: '',
          stdout: 'RecordName: com.apple.access_ssh\n',
        };
      }
      return groups.has(name,)
        ? {
          code: 0,
          stderr: '',
          stdout: `PrimaryGroupID: ${String(groups.get(name,),)}\n`,
        }
        : {
          code: 1,
          stderr: 'not found',
          stdout: '',
        };
    }
    if ((command === 'dscl') && (args[1] === '-list') && (args[2] === '/Users')) {
      return {
        code: 0,
        stderr: '',
        stdout: [
          ...[...users,].map(([name, uid,]) => `${name} ${String(uid,)}`),
          'root 0',
          'mvm 501',
        ].join('\n',),
      };
    }
    if ((command === 'dscl') && (args[1] === '-list') && (args[2] === '/Groups')) {
      return {
        code: 0,
        stderr: '',
        stdout: [
          ...[...groups,].map(([name, gid,]) => `${name} ${String(gid,)}`),
          'root 0',
          'staff 20',
        ].join('\n',),
      };
    }
    if ((command === 'dscl') && (args[1] === '-create')) {
      return {
        code: 0,
        stderr: '',
        stdout: '',
      };
    }
    if ((command === 'dseditgroup') && (args[0] === '-o')) {
      const [, verb,] = args;
      if (verb === 'create') {
        const gidAt = args.indexOf('-i',);
        groups.set(args.at(-1,) ?? '', Number(args[gidAt + 1],),);
        state.pendingGroupAnswers = groupAnswersAfterByCreate?.[state.groupCreates] ?? groupAnswersAfter;
        state.groupCreates += 1;
        return {
          code: 0,
          stderr: '',
          stdout: '',
        };
      }
      if (verb === 'delete') {
        const name = args[2] ?? '';
        if (!groups.has(name,)) {
          return {
            code: 64,
            stderr: 'Group not found.',
            stdout: '',
          };
        }
        groups.delete(name,);
        return {
          code: 0,
          stderr: '',
          stdout: '',
        };
      }
      if (verb === 'checkmember') {
        return {
          code: 1,
          stderr: '',
          stdout: '',
        };
      }
      if (verb === 'edit') {
        return {
          code: 0,
          stderr: '',
          stdout: '',
        };
      }
    }
    if ((command === 'sysadminctl') && (args[0] === '-addUser')) {
      const name = args[1] ?? '';
      const gidAt = args.indexOf('-GID',);
      const gid = Number(args[gidAt + 1],);
      users.set(name, 600 + users.size,);
      groups.set(name, gid,);
      state.pendingUserAnswers = userAnswersAfterByCreate?.[state.userCreates] ?? userAnswersAfter;
      state.userCreates += 1;
      return {
        code: 0,
        stderr: '',
        stdout: '',
      };
    }
    if ((command === 'sysadminctl') && (args[0] === '-deleteUser')) {
      const name = args[1] ?? '';
      const uid = users.get(name,);
      processesAliveAtDelete.push(
        uid === undefined
          ? 0
          : [...processes.values(),].filter((process,) => process.uid === uid,).length,
      );
      users.delete(name,);
      return {
        code: 0,
        stderr: '',
        stdout: '',
      };
    }
    if (command === 'ps') {
      const rows = [...processes.values(),]
        .map((process,) => `${String(process.pid,)} ${String(process.ppid,)} ${String(process.uid,)}`,);
      return {
        code: 0,
        stderr: '',
        stdout: (rows.length === 0) ? '' : `${rows.join('\n',)}\n`,
      };
    }
    if (command === 'lsof') {
      const uidAt = args.indexOf('-u',);
      const uid = Number(args[uidAt + 1],);
      const lines: string[] = [];
      for (const process of processes.values()) {
        if (process.uid !== uid)
          continue;
        lines.push(
          `p${String(process.pid,)}`,
          'fcwd',
          `n${process.cwd}`,
        );
        for (const file of process.openFiles ?? []) {
          lines.push(
            'f0',
            `n${file}`,
          );
        }
      }
      return (lines.length === 0)
        ? {
          code: 1,
          stderr: '',
          stdout: '',
        }
        : {
          code: 0,
          stderr: '',
          stdout: `${lines.join('\n',)}\n`,
        };
    }
    if (command === 'kill') {
      const forced = args.includes('-KILL',) || args.includes('-9',);
      const pids = args.filter(function isProcessNumber(word: string,): boolean {
        return !word.startsWith('-',);
      },).map(Number,);
      let code = 0;
      for (const pid of pids) {
        const process = processes.get(pid,);
        if (process === undefined) {
          code = 1;
          continue;
        }
        if ((process.survivesKill === true)
          || ((!forced) && (process.ignoresTerm === true)))
          continue;
        processes.delete(pid,);
      }
      return {
        code,
        stderr: '',
        stdout: '',
      };
    }
    if (command === 'pkill') {
      const forced = args.includes('-KILL',) || args.includes('-9',);
      const uidAt = args.indexOf('-U',);
      const uid = Number(args[uidAt + 1],);
      let matched = 0;
      for (const [pid, process,] of processes) {
        if (process.uid !== uid)
          continue;
        matched += 1;
        if ((process.survivesKill === true)
          || ((!forced) && (process.ignoresTerm === true)))
          continue;
        processes.delete(pid,);
      }
      return {
        code: (matched === 0) ? 1 : 0,
        stderr: '',
        stdout: '',
      };
    }
    if (command === 'ssh-keygen') {
      const at = args.indexOf('-f',);
      const keyPath = args.at(at + 1,) ?? '';
      await mkdir(
        join(
          keyPath,
          '..',
        ),
        { recursive: true, },
      );
      await writeFile(
        keyPath,
        'PRIVATE KEY\n',
        { mode: 0o600, },
      );
      await writeFile(`${keyPath}.pub`, 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITest jobuser\n',);
      return {
        code: 0,
        stderr: '',
        stdout: '',
      };
    }
    if ((command === 'chown') || (command === 'chmod')) {
      return {
        code: 0,
        stderr: '',
        stdout: '',
      };
    }
    return {
      code: 0,
      stderr: '',
      stdout: '',
    };
  };
  return {
    calls,
    groups,
    processes,
    processesAliveAtDelete,
    runner,
    users,
  };
}

await describe({
  name: 'the macOS job user scripts',
  children: [
    it({
      name: 'create makes a group, user, key, profile and marker, with the password only on standard input',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        const lines: string[] = [];
        await createMacosJobUser({
          log: (line,) => {
            lines.push(line,);
          },
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        expect(mac.users.has('jobuser',),).toBe(true,);
        expect(mac.groups.get('jobuser',),).toBeGreaterThan(0,);
        expect(lines.length,).toBeGreaterThan(0,);
        const add = mac.calls.find((call,) => (call.command === 'sysadminctl') && (call.args[0] === '-addUser'),);
        expect(add,).toBeDefined();
        const passwordLine = (add?.input ?? '')
          .trim();
        expect(passwordLine.length,).toBeGreaterThan(24,);
        expect(add?.args
          .join(' ',)
          .includes(passwordLine,),).toBe(false,);
        expect(await readFile(
          join(
            dir,
            'markers',
            'jobuser.json',
          ),
          'utf8',
        ),).toContain('"name":"jobuser"',);
        expect(await readFile(
          join(
            dir,
            'users',
            'jobuser',
            'home',
            '.ssh',
            'authorized_keys',
          ),
          'utf8',
        ),).toContain('ssh-ed25519',);
        expect(await readFile(
          join(
            dir,
            'markers',
            'jobuser',
            'job-user.sb',
          ),
          'utf8',
        ),).toContain('/Volumes/MacData',);
        const folderStats = await stat(join(
          dir,
          'users',
          'jobuser',
        ),);
        expect(folderStats.mode & 0o777,).toBe(0o755,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'create puts the profile and key pair under the marker folder with root and administrator ownership and modes',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const root = join(
          dir,
          'users',
        );
        const base = join(
          root,
          'jobuser',
        );
        const internal = join(
          markerDir,
          'jobuser',
        );
        const sshFolder = join(
          internal,
          'ssh',
        );
        const keyPath = join(
          sshFolder,
          'id_ed25519',
        );
        const profilePath = join(
          internal,
          'job-user.sb',
        );
        const oldProfilePath = join(
          base,
          'job-user.sb',
        );
        const oldSshFolder = join(
          base,
          'ssh',
        );
        const authorizedKeys = join(
          base,
          'home',
          '.ssh',
          'authorized_keys',
        );
        const mac = fakeMac();
        await createMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          root,
          run: mac.runner,
        },);
        expect(await pathStands(profilePath,),).toBe(true,);
        expect(await pathStands(oldProfilePath,),).toBe(false,);
        expect(await pathStands(keyPath,),).toBe(true,);
        expect(await pathStands(oldSshFolder,),).toBe(false,);
        expect(await pathStands(authorizedKeys,),).toBe(true,);
        expect((await stat(markerDir,)).mode & 0o777,).toBe(0o711,);
        expect((await stat(internal,)).mode & 0o777,).toBe(0o711,);
        expect((await stat(sshFolder,)).mode & 0o777,).toBe(0o700,);
        expect((await stat(keyPath,)).mode & 0o777,).toBe(0o600,);
        expect((await stat(profilePath,)).mode & 0o777,).toBe(0o644,);
        expect((await stat(base,)).mode & 0o777,).toBe(0o755,);
        const chowns = mac.calls
          .filter((call,) => call.command === 'chown',)
          .map((call,) => call.args,);
        expect(chowns,).toContainEqual([ROOT_IDS, markerDir],);
        expect(chowns,).toContainEqual([ROOT_IDS, internal],);
        expect(chowns,).toContainEqual([ROOT_IDS, profilePath],);
        expect(chowns,).toContainEqual([ADMIN_IDS, sshFolder],);
        expect(chowns,).toContainEqual(['-R', ADMIN_IDS, sshFolder],);
      },
      timeout: 30_000,
    },),
    it({
      name: 'the written profile allows writes only in home and work and denies the profile and key folder',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const base = join(
          dir,
          'users',
          'jobuser',
        );
        const internal = join(
          markerDir,
          'jobuser',
        );
        const sshFolder = join(
          internal,
          'ssh',
        );
        const mac = fakeMac();
        await createMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        const profile = await readFile(
          join(
            internal,
            'job-user.sb',
          ),
          'utf8',
        );
        expect(profile,).toContain(`(allow file-write* (subpath ${JSON.stringify(join(
          base,
          'home',
        ),)}))`,);
        expect(profile,).toContain(`(allow file-write* (subpath ${JSON.stringify(join(
          base,
          'work',
        ),)}))`,);
        expect(profile,).not.toContain(`(allow file-write* (subpath ${JSON.stringify(base,)}))`,);
        expect(profile,).toContain(`(deny file-write* (subpath ${JSON.stringify(join(
          base,
          'home',
          '.ssh',
        ),)}))`,);
        expect(profile,).toContain(`(deny file-read* (subpath ${JSON.stringify(sshFolder,)}))`,);
        expect(profile,).toContain(`(deny file-write* (subpath ${JSON.stringify(internal,)}))`,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a failed create after writing the profile takes back the internal profile, key folder and folder',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const base = join(
          dir,
          'users',
          'jobuser',
        );
        const internal = join(
          markerDir,
          'jobuser',
        );
        const markerPath = join(
          markerDir,
          'jobuser.json',
        );
        const mac = fakeMac({ failCommand: 'dseditgroup -o edit', },);
        let profileStoodAtFailure = false;
        const run: CommandRunner = async (request,) => {
          if ((request.command === 'dseditgroup') && request.args.includes('edit',)) {
            profileStoodAtFailure = await pathStands(join(
              internal,
              'job-user.sb',
            ),);
          }
          return await mac.runner(request,);
        };
        const lines: string[] = [];
        const caught = await failureOf(async function createFailingAfterProfile() {
          await createMacosJobUser({
            log: (line,) => {
              lines.push(line,);
            },
            markerDir,
            name: 'jobuser',
            root: join(
              dir,
              'users',
            ),
            run,
          },);
        },);
        expect(caught.message,).toContain('com.apple.access_ssh',);
        expect(profileStoodAtFailure,).toBe(true,);
        expect(lines.some((line,) => line.includes(`take back: folder ${internal}`),),).toBe(true,);
        expect(await pathStands(internal,),).toBe(false,);
        expect(await pathStands(base,),).toBe(false,);
        expect(await pathStands(markerPath,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'the sandbox profile lets a job read its ancestors but nothing else on the big disk',
      fn: async () => {
        const profile = jobUserSandboxProfile({
          base: '/Volumes/MacData/agent/trial/users/jobuser',
          internalFolder: '/var/db/macos-job-users/jobuser',
          sshFolder: '/var/db/macos-job-users/jobuser/ssh',
        },);
        expect(profile,).toContain('(allow file-read* (literal "/Volumes/MacData"))',);
        expect(profile,).toContain('(allow file-read* (literal "/Volumes/MacData/agent/trial/users"))',);
        expect(profile,).toContain('(deny file-read* (subpath "/Volumes/MacData"))',);
        expect(profile.split('\n',)
          .filter((line,) => line.startsWith('(allow file-read* (literal',),)
          .length,).toBe(4,);
      },
    },),
    it({
      name: 'the sandbox profile lets no job write its authorized_keys or the profile or read the key folder',
      fn: async () => {
        const base = '/Volumes/MacData/job-users/jobtest';
        const internalFolder = '/var/db/macos-job-users/jobtest';
        const sshFolder = '/var/db/macos-job-users/jobtest/ssh';
        const profile = jobUserSandboxProfile({
          base,
          internalFolder,
          sshFolder,
        },);
        expect(profile,).toContain(`(allow file-write* (subpath "${base}/home"))`,);
        expect(profile,).toContain(`(allow file-write* (subpath "${base}/work"))`,);
        expect(profile,).not.toContain(`(allow file-write* (subpath "${base}"))`,);
        expect(profile,).toContain(`(deny file-write* (subpath "${base}/home/.ssh"))`,);
        expect(profile,).toContain(`(deny file-read* (subpath "${sshFolder}"))`,);
        expect(profile,).toContain(`(deny file-write* (subpath "${internalFolder}"))`,);
        const lines = profile.split('\n',);
        const allowHome = lines.findIndex((line,) => line.includes(`(allow file-write* (subpath "${base}/home"))`,),);
        const allowWork = lines.findIndex((line,) => line.includes(`(allow file-write* (subpath "${base}/work"))`,),);
        const denySshWrite = lines.findIndex((line,) => line.includes(`(deny file-write* (subpath "${base}/home/.ssh"))`,),);
        const denyProfileWrite = lines.findIndex((line,) => line.includes(`(deny file-write* (subpath "${internalFolder}"))`,),);
        expect(allowHome,).toBeGreaterThan(-1,);
        expect(allowWork,).toBeGreaterThan(-1,);
        expect(denySshWrite,).toBeGreaterThan(allowHome,);
        expect(denySshWrite,).toBeGreaterThan(allowWork,);
        expect(denyProfileWrite,).toBeGreaterThan(-1,);
      },
    },),
    it({
      name: 'the sandbox profile denies removing or renaming the home and work folders themselves',
      fn: async () => {
        const base = '/Volumes/MacData/job-users/jobtest';
        const profile = jobUserSandboxProfile({
          base,
          internalFolder: '/var/db/macos-job-users/jobtest',
          sshFolder: '/var/db/macos-job-users/jobtest/ssh',
        },);
        const lines = profile.split('\n',);
        const allowHome = lines.findIndex((line,) => line.includes(`(allow file-write* (subpath "${base}/home"))`,),);
        const allowWork = lines.findIndex((line,) => line.includes(`(allow file-write* (subpath "${base}/work"))`,),);
        const denyFolders = lines.indexOf(`(deny file-write-unlink file-write-create (literal "${base}/home") (literal "${base}/work"))`,);
        expect(allowHome,).toBeGreaterThan(-1,);
        expect(allowWork,).toBeGreaterThan(-1,);
        expect(denyFolders,).toBeGreaterThan(allowHome,);
        expect(denyFolders,).toBeGreaterThan(allowWork,);
      },
    },),
    it({
      name: 'the sandbox profile denies hard links outside home and work and inside .ssh',
      fn: async () => {
        const base = '/Volumes/MacData/job-users/jobtest';
        const profile = jobUserSandboxProfile({
          base,
          internalFolder: '/var/db/macos-job-users/jobtest',
          sshFolder: '/var/db/macos-job-users/jobtest/ssh',
        },);
        const lines = profile.split('\n',);
        const denyAll = lines.indexOf('(deny file-link)',);
        const allowHome = lines.indexOf(`(allow file-link (subpath "${base}/home"))`,);
        const allowWork = lines.indexOf(`(allow file-link (subpath "${base}/work"))`,);
        const denySsh = lines.indexOf(`(deny file-link (subpath "${base}/home/.ssh"))`,);
        expect(denyAll,).toBeGreaterThan(-1,);
        expect(allowHome,).toBeGreaterThan(denyAll,);
        expect(allowWork,).toBeGreaterThan(denyAll,);
        expect(denySsh,).toBeGreaterThan(allowHome,);
        expect(denySsh,).toBeGreaterThan(allowWork,);
      },
    },),
    it({
      name: 'the sandbox profile lets no job run the programs that start work outside it',
      fn: async () => {
        const profile = jobUserSandboxProfile({
          base: '/Volumes/MacData/job-users/jobtest',
          internalFolder: '/var/db/macos-job-users/jobtest',
          sshFolder: '/var/db/macos-job-users/jobtest/ssh',
        },);
        expect(profile,).toContain('(deny process-exec (literal "/usr/bin/crontab") (literal "/usr/bin/at") (literal "/bin/launchctl") (literal "/usr/bin/open") (literal "/usr/bin/osascript"))',);
        expect(profile,).toContain('(deny job-creation)',);
        expect(profile,).toContain('(deny appleevent-send)',);
      },
    },),
    it({
      name: 'the sandbox profile lets no job reach LaunchServices or this computer on port 22',
      fn: async () => {
        const profile = jobUserSandboxProfile({
          base: '/Volumes/MacData/job-users/jobtest',
          internalFolder: '/var/db/macos-job-users/jobtest',
          sshFolder: '/var/db/macos-job-users/jobtest/ssh',
        },);
        expect(profile,).toContain(String.raw`(deny mach-lookup (global-name "com.apple.coreservices.launchservicesd") (global-name-regex #"^com\.apple\.lsd\.") (global-name-regex #"^com\.apple\.coreservices\.launch"))`,);
        expect(profile,).toContain('(deny network-outbound (remote ip "localhost:22"))',);
      },
    },),
    it({
      name: 'ending a job user runs pkill for its numeric id and stops nothing else',
      fn: async () => {
        const calls: { command: string; args: readonly string[] }[] = [];
        const run: CommandRunner = async (request,) => {
          calls.push({
            args: request.args,
            command: request.command,
          },);
          return {
            code: (request.command === 'ps') ? 0 : 1,
            stderr: '',
            stdout: '',
          };
        };
        await endMacosJobUserProcesses({
          pollMs: 2,
          run,
          timeoutMs: 20,
          uid: 502,
        },);
        expect(calls,).toEqual([{
          args: [
            '-U',
            '502',
          ],
          command: 'pkill',
        }, {
          args: [
            '-axo',
            'pid=,ppid=,uid=',
          ],
          command: 'ps',
        },],);
      },
    },),
    it({
      name: 'ending a job user forces a process that ignores the ask and waits until it is gone',
      fn: async () => {
        const uid = 502;
        const stubborn = 4_500;
        const mac = fakeMac({
          simulatedProcesses: [{
            cwd: '/',
            ignoresTerm: true,
            pid: stubborn,
            ppid: 1,
            uid,
          },],
        },);
        await endMacosJobUserProcesses({
          pollMs: 2,
          run: mac.runner,
          timeoutMs: 20,
          uid,
        },);
        expect(mac.processes.has(stubborn,),).toBe(false,);
        const pkillCalls = mac.calls
          .filter((call,) => call.command === 'pkill',)
          .map((call,) => call.args.join(' ',),);
        expect(pkillCalls,).toEqual([
          '-U 502',
          '-KILL -U 502',
        ],);
        expect(mac.calls.some((call,) => call.command === 'ps',),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ending a job user fails naming every process still standing after the force',
      fn: async () => {
        const uid = 502;
        const stuckOne = 4_510;
        const stuckTwo = 4_511;
        const mac = fakeMac({
          simulatedProcesses: [{
            cwd: '/',
            ignoresTerm: true,
            pid: stuckOne,
            ppid: 1,
            survivesKill: true,
            uid,
          }, {
            cwd: '/',
            ignoresTerm: true,
            pid: stuckTwo,
            ppid: 1,
            survivesKill: true,
            uid,
          },],
        },);
        const caught = await failureOf(async function endStuckUser() {
          await endMacosJobUserProcesses({
            pollMs: 2,
            run: mac.runner,
            timeoutMs: 20,
            uid,
          },);
        },);
        expect(caught.message,).toContain(String(stuckOne,),);
        expect(caught.message,).toContain(String(stuckTwo,),);
        expect(mac.calls.some((call,) => (call.command === 'pkill')
          && call.args.includes('-KILL',),),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a create refused for a leftover user says how to clear it',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        mac.users.set('leftover', 610,);
        mac.groups.set('leftover', 610,);
        const caught = await failureOf(async function createLeftover() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'leftover',
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain('sysadminctl -deleteUser leftover',);
        expect(caught.message,).toContain('dseditgroup -o delete leftover',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'create refuses a leftover folder without a marker before making anything and keeps its contents',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        const userFolder = join(
          dir,
          'users',
          'jobuser',
        );
        await mkdir(
          userFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            userFolder,
            'kept.txt',
          ),
          'kept',
        );
        const caught = await failureOf(async function createOverFolder() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'jobuser',
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain(userFolder,);
        expect(mac.calls.some((call,) => (call.command === 'sysadminctl')
          || ((call.command === 'dseditgroup') && (call.args[1] === 'create')),),).toBe(false,);
        expect(await readFile(
          join(
            userFolder,
            'kept.txt',
          ),
          'utf8',
        ),).toBe('kept',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a second create changes nothing and says each step is already there',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        const options = {
          log: (_line: string,) => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        };
        await createMacosJobUser(options,);
        const count = mac.calls.length;
        const lines: string[] = [];
        await createMacosJobUser({
          ...options,
          log: (line,) => {
            lines.push(line,);
          },
        },);
        const mutating = mac.calls
          .slice(count,)
          .filter((call,) => [
            'sysadminctl',
            'ssh-keygen',
          ].includes(call.command,) || ((call.command === 'dseditgroup') && (call.args[2] !== 'checkmember')),);
        expect(mutating,).toEqual([],);
        expect(lines.some((line,) => line.includes('already',),),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a failed step takes back the group, user, folder and marker',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac({ failCommand: 'ssh-keygen', },);
        const caught = await failureOf(async function createFailing() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'jobuser',
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain('ssh-keygen',);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        const userFolder = join(
          dir,
          'users',
          'jobuser',
        );
        const markerFile = join(
          dir,
          'markers',
          'jobuser.json',
        );
        expect(await pathStands(userFolder,),).toBe(false,);
        expect(await pathStands(markerFile,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'create waits for a fresh group and user record to answer',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac({
          groupAnswersAfter: 2,
          userAnswersAfter: 2,
        },);
        await createMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          recordWait: {
            pollMs: 1,
            timeoutMs: 1_000,
          },
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        expect(mac.users.has('jobuser',),).toBe(true,);
        const groupReads = mac.calls.filter((call,) => (call.command === 'dscl') && (call.args[2] === '/Groups/jobuser'),);
        expect(groupReads.length,).toBeGreaterThan(2,);
        const userReads = mac.calls.filter((call,) => (call.command === 'dscl') && (call.args[2] === '/Users/jobuser'),);
        expect(userReads.length,).toBeGreaterThan(3,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'create gives up on a user record with a sentence naming the user and the bound',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac({ userAnswersAfter: 10_000, },);
        const caught = await failureOf(async function createUserBound() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'jobuser',
            recordWait: {
              pollMs: 2,
              timeoutMs: 30,
            },
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect(caught.message,).toContain('user jobuser has no UniqueID',);
        expect(caught.message,).toContain('ms',);
        expect(mac.users.has('jobuser',),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'create gives up on a group record with a sentence naming the group and the bound',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac({ groupAnswersAfter: 10_000, },);
        const caught = await failureOf(async function createGroupBound() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'jobuser',
            recordWait: {
              pollMs: 2,
              timeoutMs: 30,
            },
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught,).toBeInstanceOf(Error,);
        expect(caught.message,).toContain('group jobuser has no PrimaryGroupID',);
        expect(caught.message,).toContain('ms',);
        expect(mac.groups.has('jobuser',),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a create that times out on the user record takes back the user and group and a repeat create works',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac({ userAnswersAfterByCreate: [10_000, 0,], },);
        const caught = await failureOf(async function createLateUser() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'jobuser',
            recordWait: {
              pollMs: 2,
              timeoutMs: 20,
            },
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain('user jobuser has no UniqueID',);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        await createMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          recordWait: {
            pollMs: 2,
            timeoutMs: 1_000,
          },
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        expect(mac.users.has('jobuser',),).toBe(true,);
        expect(mac.groups.has('jobuser',),).toBe(true,);
        const repeatedUserFolder = join(
          dir,
          'users',
          'jobuser',
        );
        const repeatedMarker = join(
          dir,
          'markers',
          'jobuser.json',
        );
        expect(await pathStands(repeatedUserFolder,),).toBe(true,);
        expect(await pathStands(repeatedMarker,),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a create that times out on the group record takes back the group and a repeat create works',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac({ groupAnswersAfterByCreate: [10_000, 0,], },);
        const caught = await failureOf(async function createLateGroup() {
          await createMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'jobuser',
            recordWait: {
              pollMs: 2,
              timeoutMs: 20,
            },
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain('group jobuser has no PrimaryGroupID',);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        await createMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          recordWait: {
            pollMs: 2,
            timeoutMs: 1_000,
          },
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        expect(mac.users.has('jobuser',),).toBe(true,);
        expect(mac.groups.has('jobuser',),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'the runner command puts sandbox-exec around run.sh in the runner folder',
      fn: async () => {
        const line = macosJobUserRunnerCommand({
          profilePath: "/var/db/macos-job-users/it's/job-user.sb",
          runnerFolder: "/Volumes/MacData/job-users/it's/work/runner",
        },);
        expect(line,).toBe(
          `cd '/Volumes/MacData/job-users/it'\\''s/work/runner' && /usr/bin/sandbox-exec -f '/var/db/macos-job-users/it'\\''s/job-user.sb' ./run.sh`,
        );
      },
    },),
    it({
      name: 'ending a job kills its processes before removing its folder and keeps a sibling',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const jobFolder = join(
          dir,
          'runner',
        );
        const sibling = join(
          dir,
          'other',
        );
        await mkdir(
          join(
            jobFolder,
            'nested',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            jobFolder,
            'nested',
            'file.txt',
          ),
          'gone',
        );
        await mkdir(
          sibling,
          { recursive: true, },
        );
        await writeFile(
          join(
            sibling,
            'kept.txt',
          ),
          'kept',
        );
        let folderExistedAtKill = false;
        const calls: { command: string; args: readonly string[] }[] = [];
        const run: CommandRunner = async (request,) => {
          calls.push({
            args: request.args,
            command: request.command,
          },);
          if (request.command === 'pkill')
            folderExistedAtKill = await pathStands(jobFolder,);
          return {
            code: 0,
            stderr: '',
            stdout: '',
          };
        };
        await endMacosJobAndRemoveFolder({
          folder: jobFolder,
          run,
          uid: 502,
        },);
        expect(calls.some((call,) => (call.command === 'pkill') && (call.args.join(' ',) === '-U 502'),),).toBe(true,);
        expect(folderExistedAtKill,).toBe(true,);
        expect(await pathStands(jobFolder,),).toBe(false,);
        expect(await readFile(
          join(
            sibling,
            'kept.txt',
          ),
          'utf8',
        ),).toBe('kept',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ending one job ends its processes and its detached process without ending the other job',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const work = join(
          dir,
          'work',
        );
        const jobFolder = join(
          work,
          'runner-one',
        );
        const siblingFolder = join(
          work,
          'runner-two',
        );
        await mkdir(
          jobFolder,
          { recursive: true, },
        );
        await mkdir(
          siblingFolder,
          { recursive: true, },
        );
        const uid = 502;
        const jobRunner = 4_100;
        const jobWorker = 4_101;
        const jobStep = 4_102;
        const jobDetached = 4_103;
        const jobChangedCwd = 4_104;
        const jobOpenFile = 4_105;
        const otherRunner = 4_200;
        const otherStep = 4_201;
        const otherUserAgent = 50;
        const mac = fakeMac({
          simulatedProcesses: [
            {
              cwd: '/',
              pid: otherUserAgent,
              ppid: 1,
              uid,
            },
            {
              cwd: jobFolder,
              pid: jobRunner,
              ppid: 1,
              uid,
            },
            {
              cwd: join(
                jobFolder,
                'bin',
              ),
              pid: jobWorker,
              ppid: jobRunner,
              uid,
            },
            {
              cwd: join(
                jobFolder,
                '_work',
                'repo',
              ),
              pid: jobStep,
              ppid: jobWorker,
              uid,
            },
            {
              cwd: join(
                jobFolder,
                '_work',
                'repo',
              ),
              pid: jobDetached,
              ppid: 1,
              uid,
            },
            {
              cwd: '/',
              pid: jobChangedCwd,
              ppid: jobStep,
              uid,
            },
            {
              cwd: '/',
              openFiles: [join(
                jobFolder,
                '_work',
                'kept.log',
              ),],
              pid: jobOpenFile,
              ppid: 1,
              uid,
            },
            {
              cwd: siblingFolder,
              pid: otherRunner,
              ppid: 1,
              uid,
            },
            {
              cwd: join(
                siblingFolder,
                '_work',
                'repo',
              ),
              pid: otherStep,
              ppid: otherRunner,
              uid,
            },
          ],
        });
        await endMacosJobAndRemoveFolder({
          folder: jobFolder,
          run: mac.runner,
          uid,
        },);
        expect(mac.processes.has(jobRunner,),).toBe(false,);
        expect(mac.processes.has(jobWorker,),).toBe(false,);
        expect(mac.processes.has(jobStep,),).toBe(false,);
        expect(mac.processes.has(jobDetached,),).toBe(false,);
        expect(mac.processes.has(jobChangedCwd,),).toBe(false,);
        expect(mac.processes.has(jobOpenFile,),).toBe(false,);
        expect(mac.processes.has(otherRunner,),).toBe(true,);
        expect(mac.processes.has(otherStep,),).toBe(true,);
        expect(mac.processes.has(otherUserAgent,),).toBe(true,);
        expect(mac.calls.some((call,) => call.command === 'pkill',),).toBe(false,);
        expect(await pathStands(jobFolder,),).toBe(false,);
        const siblingStats = await lstat(siblingFolder,);
        expect(siblingStats.isDirectory(),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ending one job forces its stubborn process before removing its folder and keeps the sibling',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const work = join(
          dir,
          'work',
        );
        const jobFolder = join(
          work,
          'runner-one',
        );
        const siblingFolder = join(
          work,
          'runner-two',
        );
        await mkdir(
          jobFolder,
          { recursive: true, },
        );
        await mkdir(
          siblingFolder,
          { recursive: true, },
        );
        const uid = 502;
        const stubborn = 4_310;
        const siblingRunner = 4_320;
        const mac = fakeMac({
          simulatedProcesses: [{
            cwd: jobFolder,
            ignoresTerm: true,
            pid: stubborn,
            ppid: 1,
            uid,
          }, {
            cwd: siblingFolder,
            pid: siblingRunner,
            ppid: 1,
            uid,
          },],
        },);
        await endMacosJobAndRemoveFolder({
          folder: jobFolder,
          pollMs: 2,
          run: mac.runner,
          timeoutMs: 20,
          uid,
        },);
        expect(mac.processes.has(stubborn,),).toBe(false,);
        expect(mac.processes.has(siblingRunner,),).toBe(true,);
        const killCalls = mac.calls
          .filter((call,) => call.command === 'kill',)
          .map((call,) => call.args.join(' ',),);
        expect(killCalls,).toEqual([
          `-TERM ${String(stubborn,)}`,
          `-KILL ${String(stubborn,)}`,
        ],);
        expect(await pathStands(jobFolder,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ending one job fails naming its stubborn process and leaves its folder standing',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const work = join(
          dir,
          'work',
        );
        const jobFolder = join(
          work,
          'runner-one',
        );
        const siblingFolder = join(
          work,
          'runner-two',
        );
        await mkdir(
          jobFolder,
          { recursive: true, },
        );
        await mkdir(
          siblingFolder,
          { recursive: true, },
        );
        const uid = 502;
        const stuckJob = 4_330;
        const siblingRunner = 4_340;
        const mac = fakeMac({
          simulatedProcesses: [{
            cwd: jobFolder,
            ignoresTerm: true,
            pid: stuckJob,
            ppid: 1,
            survivesKill: true,
            uid,
          }, {
            cwd: siblingFolder,
            pid: siblingRunner,
            ppid: 1,
            uid,
          },],
        },);
        const caught = await failureOf(async function endStuckJob() {
          await endMacosJobAndRemoveFolder({
            folder: jobFolder,
            pollMs: 2,
            run: mac.runner,
            timeoutMs: 20,
            uid,
          },);
        },);
        expect(caught.message,).toContain(String(stuckJob,),);
        expect(await pathStands(jobFolder,),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ending the last job leaves its folder while a process of its user still stands',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const jobFolder = join(
          dir,
          'work',
          'runner-one',
        );
        await mkdir(
          jobFolder,
          { recursive: true, },
        );
        const uid = 502;
        const stuckJob = 4_350;
        const mac = fakeMac({
          simulatedProcesses: [{
            cwd: jobFolder,
            ignoresTerm: true,
            pid: stuckJob,
            ppid: 1,
            survivesKill: true,
            uid,
          },],
        },);
        const caught = await failureOf(async function endStuckLastJob() {
          await endMacosJobAndRemoveFolder({
            folder: jobFolder,
            pollMs: 2,
            run: mac.runner,
            timeoutMs: 20,
            uid,
          },);
        },);
        expect(caught.message,).toContain(String(stuckJob,),);
        expect(await pathStands(jobFolder,),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'ending the last job of its user ends the leftover process it cannot tie to a folder',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const jobFolder = join(
          dir,
          'work',
          'runner-one',
        );
        await mkdir(
          jobFolder,
          { recursive: true, },
        );
        const uid = 502;
        const jobRunner = 4_300;
        const stray = 4_301;
        const systemAgent = 51;
        const mac = fakeMac({
          simulatedProcesses: [
            {
              cwd: '/',
              pid: systemAgent,
              ppid: 1,
              uid,
            },
            {
              cwd: jobFolder,
              pid: jobRunner,
              ppid: 1,
              uid,
            },
            {
              cwd: '/',
              pid: stray,
              ppid: 1,
              uid,
            },
          ],
        });
        await endMacosJobAndRemoveFolder({
          folder: jobFolder,
          run: mac.runner,
          uid,
        },);
        expect(mac.calls.some((call,) => (call.command === 'pkill') && (call.args.join(' ',) === '-U 502'),),).toBe(true,);
        expect(mac.processes.has(stray,),).toBe(false,);
        expect(mac.processes.has(jobRunner,),).toBe(false,);
        expect(await pathStands(jobFolder,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'remove ends the job user processes before deleting its user',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        await createMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        const uid = mac.users.get('jobuser',);
        expect(uid,).toBeDefined();
        const jobRunner = 4_400;
        mac.processes.set(jobRunner, {
          cwd: join(
            dir,
            'users',
            'jobuser',
            'work',
            'runner-one',
          ),
          pid: jobRunner,
          ppid: 1,
          uid: uid ?? 0,
        },);
        await removeMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          run: mac.runner,
        },);
        expect(mac.processesAliveAtDelete,).toEqual([0,],);
        expect(mac.processes.has(jobRunner,),).toBe(false,);
        const deleteAt = mac.calls.findIndex((call,) => (call.command === 'sysadminctl') && (call.args[0] === '-deleteUser'),);
        const killAt = mac.calls.findIndex((call,) => call.command === 'pkill',);
        expect(killAt,).toBeGreaterThanOrEqual(0,);
        expect(killAt,).toBeLessThan(deleteAt,);
        expect(mac.calls.slice(deleteAt + 1,)
          .some((call,) => call.command === 'pkill',),).toBe(false,);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        const userFolder = join(
          dir,
          'users',
          'jobuser',
        );
        expect(await pathStands(userFolder,),).toBe(false,);
        const markerFile = join(
          dir,
          'markers',
          'jobuser.json',
        );
        expect(await pathStands(markerFile,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'remove refuses a name that has no creation marker',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        mac.users.set('stranger', 700,);
        const caught = await failureOf(async function removeStranger() {
          await removeMacosJobUser({
            log: () => {},
            markerDir: join(
              dir,
              'markers',
            ),
            name: 'stranger',
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain('refusing stranger',);
        expect(caught.message,).toContain('no creation marker stands',);
        expect(mac.users.has('stranger',),).toBe(true,);
        expect(mac.calls.some((call,) => call.args.includes('-deleteUser',),),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'remove deletes the created user, group, key folder and marker and leaves a sibling alone',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const mac = fakeMac();
        await createMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        const sibling = join(
          dir,
          'users',
          'other',
          'kept.txt',
        );
        await mkdir(
          join(
            dir,
            'users',
            'other',
          ),
          { recursive: true, },
        );
        await writeFile(sibling, 'kept',);
        await removeMacosJobUser({
          log: () => {},
          markerDir: join(
            dir,
            'markers',
          ),
          name: 'jobuser',
          run: mac.runner,
        },);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        const removedFolder = join(
          dir,
          'users',
          'jobuser',
        );
        const removedMarker = join(
          dir,
          'markers',
          'jobuser.json',
        );
        expect(await pathStands(removedFolder,),).toBe(false,);
        expect(await pathStands(removedMarker,),).toBe(false,);
        expect(await readFile(sibling, 'utf8',),).toBe('kept',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'remove deletes the internal profile and key folder and leaves a sibling internal folder alone',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const internal = join(
          markerDir,
          'jobuser',
        );
        const profilePath = join(
          internal,
          'job-user.sb',
        );
        const keyPath = join(
          internal,
          'ssh',
          'id_ed25519',
        );
        const markerPath = join(
          markerDir,
          'jobuser.json',
        );
        const mac = fakeMac();
        await createMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
        },);
        expect(await pathStands(profilePath,),).toBe(true,);
        expect(await pathStands(keyPath,),).toBe(true,);
        const sibling = join(
          markerDir,
          'other',
          'kept.txt',
        );
        await mkdir(
          join(
            markerDir,
            'other',
          ),
          { recursive: true, },
        );
        await writeFile(sibling, 'kept',);
        await removeMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          run: mac.runner,
        },);
        expect(await pathStands(internal,),).toBe(false,);
        expect(await pathStands(markerPath,),).toBe(false,);
        expect(await readFile(sibling, 'utf8',),).toBe('kept',);
      },
      timeout: 30_000,
    },),
    it({
      // On a Mac `/var` is a link to `/private/var`, and both scripts live below it there.
      // A script that compares its own path with the typed one does nothing and says nothing when it is started so:
      // on 2027-01-02 the first create on the real Mac ended with status 0 and made no user.
      name: 'both scripts run when they are started through a link to their folder',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        /**
         Link that stands for the folder of the scripts.
         */
        const link = join(
          folder.path,
          'linked',
        );
        await symlink(
          new URL(
            '.',
            import.meta.url,
          ).pathname,
          link,
        );
        for (
          const script of [
            'create-macos-job-user.ts',
            'remove-macos-job-user.ts',
          ]
        ) {
          /**
           Answer of the script without the name it needs.
           */
          const answer = spawnSync(
            process.execPath,
            [join(
              link,
              script,
            ),],
            { encoding: 'utf8', },
          );
          expect(answer.stderr,).toContain(`usage: ${script} <name>`,);
          expect(answer.status,).toBe(1,);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'set-up installs Node, the removal scripts and the remove command and checks the user',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const root = join(
          dir,
          'users',
        );
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac();
        const lines: string[] = [];
        await setUpMacosJobUser({
          log: (line,) => {
            lines.push(line,);
          },
          markerDir,
          name: 'jobuser',
          nodePath: nodeSource,
          root,
          run: mac.runner,
          scriptDir: new URL(
            '.',
            import.meta.url,
          ).pathname,
        },);
        expect(mac.users.has('jobuser',),).toBe(true,);
        expect(mac.groups.has('jobuser',),).toBe(true,);
        const toolsFolder = jobUserToolsFolder(markerDir,);
        const nodePath = jobUserInstalledNode(markerDir,);
        expect(await readFile(nodePath, 'utf8',),).toBe('fake-node\n',);
        expect((await stat(toolsFolder,)).mode & 0o777,).toBe(0o700,);
        expect((await stat(nodePath,)).mode & 0o777,).toBe(0o700,);
        await Promise.all(JOB_USER_REMOVAL_SCRIPT_NAMES.map(async function checkScript(script,) {
          const path = join(
            toolsFolder,
            script,
          );
          expect(await pathStands(path,),).toBe(true,);
          expect((await stat(path,)).mode & 0o777,).toBe(0o600,);
        },),);
        const commandPath = jobUserRemoveCommandPath(markerDir,);
        expect(await pathStands(commandPath,),).toBe(true,);
        expect((await stat(commandPath,)).mode & 0o777,).toBe(0o700,);
        const command = await readFile(commandPath, 'utf8',);
        expect(command,).toContain(nodePath,);
        expect(command,).toContain(join(
          toolsFolder,
          'remove-the-job-user.ts',
        ),);
        expect(command,).toContain('jobuser',);
        expect(command,).toContain(markerDir,);
        expect(mac.calls.some((call,) => (call.command === 'chown')
          && call.args.includes(ROOT_IDS,),),).toBe(true,);
        expect(lines,).toContain('ok: user jobuser',);
        expect(lines,).toContain('ok: group jobuser',);
        expect(lines.some((line,) => line.startsWith('ok: folders ',),),).toBe(true,);
        expect(lines.some((line,) => line.startsWith('ok: profile ',),),).toBe(true,);
        expect(lines.some((line,) => line.startsWith('ok: key ',),),).toBe(true,);
        expect(lines.some((line,) => line.startsWith('ok: marker ',),),).toBe(true,);
        expect(lines.every((line,) => !line.startsWith('missing: ',),),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'set-up takes over the tools and remove command of an earlier attempt',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const toolsFolder = jobUserToolsFolder(markerDir,);
        await mkdir(
          toolsFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            toolsFolder,
            'old-script.ts',
          ),
          'old script',
        );
        await writeFile(
          join(
            toolsFolder,
            'node',
          ),
          'old node',
        );
        const commandPath = jobUserRemoveCommandPath(markerDir,);
        await writeFile(commandPath, 'old command\n',);
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'new-node\n',);
        const mac = fakeMac();
        await setUpMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          nodePath: nodeSource,
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
          scriptDir: new URL(
            '.',
            import.meta.url,
          ).pathname,
        },);
        const oldScript = join(
          toolsFolder,
          'old-script.ts',
        );
        expect(await pathStands(oldScript,),).toBe(false,);
        expect(await readFile(
          join(
            toolsFolder,
            'node',
          ),
          'utf8',
        ),).toBe('new-node\n',);
        expect(await readFile(commandPath, 'utf8',),).toContain(jobUserInstalledNode(markerDir,),);
        expect(mac.users.has('jobuser',),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'the set-up script runs through a link and installs the scripts beside the link',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const link = join(
          folder.path,
          'linked',
        );
        await symlink(
          new URL(
            '.',
            import.meta.url,
          ).pathname,
          link,
        );
        const answer = spawnSync(
          process.execPath,
          [join(
            link,
            'set-up-macos-job-user.ts',
          ),],
          { encoding: 'utf8', },
        );
        expect(answer.stderr,).toContain('usage: set-up-macos-job-user.ts <name>',);
        expect(answer.status,).toBe(1,);
        const markerDir = join(
          folder.path,
          'markers',
        );
        const nodeSource = join(
          folder.path,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac();
        await setUpMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          nodePath: nodeSource,
          root: join(
            folder.path,
            'users',
          ),
          run: mac.runner,
          scriptDir: link,
        },);
        const toolsFolder = jobUserToolsFolder(markerDir,);
        const removeScript = join(
          toolsFolder,
          'remove-the-job-user.ts',
        );
        expect(await pathStands(removeScript,),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a create that fails in the middle takes back the tools, command and folder it made',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac({ failCommand: 'ssh-keygen', },);
        const caught = await failureOf(async function setUpFailingCreate() {
          await setUpMacosJobUser({
            log: () => {},
            markerDir,
            name: 'jobuser',
            nodePath: nodeSource,
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
            scriptDir: new URL(
              '.',
              import.meta.url,
            ).pathname,
          },);
        },);
        expect(caught.message,).toContain('ssh-keygen',);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        const toolsFolder = jobUserToolsFolder(markerDir,);
        const commandPath = jobUserRemoveCommandPath(markerDir,);
        expect(await pathStands(toolsFolder,),).toBe(false,);
        expect(await pathStands(commandPath,),).toBe(false,);
        expect(await pathStands(markerDir,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a failed create restores the tools and command of an earlier attempt',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const toolsFolder = jobUserToolsFolder(markerDir,);
        await mkdir(
          toolsFolder,
          { recursive: true, },
        );
        await writeFile(
          join(
            toolsFolder,
            'old-script.ts',
          ),
          'old script',
        );
        const commandPath = jobUserRemoveCommandPath(markerDir,);
        await writeFile(commandPath, 'old command\n',);
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'new-node\n',);
        const mac = fakeMac({ failCommand: 'ssh-keygen', },);
        const caught = await failureOf(async function setUpFailingOverOld() {
          await setUpMacosJobUser({
            log: () => {},
            markerDir,
            name: 'jobuser',
            nodePath: nodeSource,
            root: join(
              dir,
              'users',
            ),
            run: mac.runner,
            scriptDir: new URL(
              '.',
              import.meta.url,
            ).pathname,
          },);
        },);
        expect(caught.message,).toContain('ssh-keygen',);
        expect(await readFile(
          join(
            toolsFolder,
            'old-script.ts',
          ),
          'utf8',
        ),).toBe('old script',);
        expect(await readFile(commandPath, 'utf8',),).toBe('old command\n',);
        const nodePath = join(
          toolsFolder,
          'node',
        );
        expect(await pathStands(nodePath,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a check that finds something missing says so and takes back what the run made',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac();
        let userAnswered = false;
        const run: CommandRunner = async (request,) => {
          if ((request.command === 'dscl') && (request.args[1] === '-read')
            && (request.args[2] === '/Users/jobuser')) {
            if (userAnswered) {
              return {
                code: 1,
                stderr: 'not found',
                stdout: '',
              };
            }
            const answer = await mac.runner(request,);
            if (answer.code === 0)
              userAnswered = true;
            return answer;
          }
          return await mac.runner(request,);
        };
        const lines: string[] = [];
        const caught = await failureOf(async function setUpMissingUser() {
          await setUpMacosJobUser({
            log: (line,) => {
              lines.push(line,);
            },
            markerDir,
            name: 'jobuser',
            nodePath: nodeSource,
            root: join(
              dir,
              'users',
            ),
            run,
            scriptDir: new URL(
              '.',
              import.meta.url,
            ).pathname,
          },);
        },);
        expect(caught.message,).toContain('missing',);
        expect(caught.message,).toContain('user jobuser',);
        expect(lines,).toContain('missing: user jobuser',);
        expect(lines.some((line,) => line.startsWith('ok: marker ',),),).toBe(true,);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        const toolsFolder = jobUserToolsFolder(markerDir,);
        const commandPath = jobUserRemoveCommandPath(markerDir,);
        expect(await pathStands(toolsFolder,),).toBe(false,);
        expect(await pathStands(commandPath,),).toBe(false,);
        expect(await pathStands(markerDir,),).toBe(false,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'a failed check leaves the user of an earlier run standing and names the missing file',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const root = join(
          dir,
          'users',
        );
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac();
        await setUpMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          nodePath: nodeSource,
          root,
          run: mac.runner,
          scriptDir: new URL(
            '.',
            import.meta.url,
          ).pathname,
        },);
        const profilePath = join(
          markerDir,
          'jobuser',
          'job-user.sb',
        );
        await rm(profilePath,);
        const lines: string[] = [];
        const caught = await failureOf(async function setUpMissingProfile() {
          await setUpMacosJobUser({
            log: (line,) => {
              lines.push(line,);
            },
            markerDir,
            name: 'jobuser',
            nodePath: nodeSource,
            root,
            run: mac.runner,
            scriptDir: new URL(
              '.',
              import.meta.url,
            ).pathname,
          },);
        },);
        expect(caught.message,).toContain(`profile ${profilePath}`,);
        expect(lines,).toContain(`missing: profile ${profilePath}`,);
        expect(mac.users.has('jobuser',),).toBe(true,);
        expect(mac.groups.has('jobuser',),).toBe(true,);
        const userFolder = join(
          root,
          'jobuser',
        );
        const markerPath = join(
          markerDir,
          'jobuser.json',
        );
        expect(await pathStands(userFolder,),).toBe(true,);
        expect(await pathStands(markerPath,),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'the remove command deletes the user, folders, tools and itself and says nothing is left',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const root = join(
          dir,
          'users',
        );
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac();
        await setUpMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          nodePath: nodeSource,
          root,
          run: mac.runner,
          scriptDir: new URL(
            '.',
            import.meta.url,
          ).pathname,
        },);
        const lines: string[] = [];
        await removeTheJobUser({
          log: (line,) => {
            lines.push(line,);
          },
          markerDir,
          name: 'jobuser',
          run: mac.runner,
        },);
        expect(mac.users.has('jobuser',),).toBe(false,);
        expect(mac.groups.has('jobuser',),).toBe(false,);
        const userFolder = join(
          root,
          'jobuser',
        );
        const internalFolder = join(
          markerDir,
          'jobuser',
        );
        const markerPath = join(
          markerDir,
          'jobuser.json',
        );
        const toolsFolder = jobUserToolsFolder(markerDir,);
        const commandPath = jobUserRemoveCommandPath(markerDir,);
        expect(await pathStands(userFolder,),).toBe(false,);
        expect(await pathStands(root,),).toBe(false,);
        expect(await pathStands(internalFolder,),).toBe(false,);
        expect(await pathStands(markerPath,),).toBe(false,);
        expect(await pathStands(toolsFolder,),).toBe(false,);
        expect(await pathStands(commandPath,),).toBe(false,);
        expect(await pathStands(markerDir,),).toBe(false,);
        expect(lines,).toContain('nothing is left',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'the remove command names what is left when something remains',
      fn: async () => {
        await using folder = await newJobUserTestFolder();
        const dir = folder.path;
        const markerDir = join(
          dir,
          'markers',
        );
        const nodeSource = join(
          dir,
          'node-source',
        );
        await writeFile(nodeSource, 'fake-node\n',);
        const mac = fakeMac();
        await setUpMacosJobUser({
          log: () => {},
          markerDir,
          name: 'jobuser',
          nodePath: nodeSource,
          root: join(
            dir,
            'users',
          ),
          run: mac.runner,
          scriptDir: new URL(
            '.',
            import.meta.url,
          ).pathname,
        },);
        const leftover = join(
          markerDir,
          'leftover.txt',
        );
        await writeFile(leftover, 'left',);
        const lines: string[] = [];
        const caught = await failureOf(async function removeWithLeftover() {
          await removeTheJobUser({
            log: (line,) => {
              lines.push(line,);
            },
            markerDir,
            name: 'jobuser',
            run: mac.runner,
          },);
        },);
        expect(caught.message,).toContain('left',);
        expect(caught.message,).toContain(markerDir,);
        expect(lines.some((line,) => line.startsWith('left: ',) && line.includes(markerDir,),),).toBe(true,);
        expect(await pathStands(leftover,),).toBe(true,);
      },
      timeout: 30_000,
    },),
  ],
},);
