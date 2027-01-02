/**
 The macOS job user creation and removal scripts on stand-ins for macOS's own
 commands: a second create changes nothing, a failed create takes back what it
 made, and removal refuses a user it did not make. Files are real, in a
 throwaway folder; no Mac is reached.
 */

import {
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  stat,
  writeFile,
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
  jobUserSandboxProfile,
  macosJobUserRunnerCommand,
  removeMacosJobUser,
  type CommandRunner,
} from '../../../dist/final/node/index.mjs';

/**
 One fake macOS machine: records every command, keeps users and groups, and
 lets a test make one command fail.
 */
function fakeMac({
  failCommand = '',
  groupAnswersAfter = 0,
  userAnswersAfter = 0,
}: {
  readonly failCommand?: string;
  readonly groupAnswersAfter?: number;
  readonly userAnswersAfter?: number;
} = {}) {
  const calls: { command: string; args: readonly string[]; input?: string }[] = [];
  const users = new Map<string, number>();
  const groups = new Map<string, number>();
  let pendingUserAnswers = 0;
  let pendingGroupAnswers = 0;
  const runner: CommandRunner = async (command, _args, input?) => {
    const args = _args;
    calls.push({ args, command, ...(input === undefined ? {} : { input, }), },);
    if (failCommand !== '' && `${command} ${args.join(' ',)}`.includes(failCommand,)) {
      return { code: 1, stderr: `${command} failed`, stdout: '', };
    }
    if (command === 'dscl' && args[1] === '-read' && (args[2] ?? '').startsWith('/Users/',)) {
      if (pendingUserAnswers > 0) {
        pendingUserAnswers -= 1;
        return { code: 1, stderr: '', stdout: '', };
      }
      const name = (args[2] ?? '').slice('/Users/'.length,);
      const uid = users.get(name,);
      return uid === undefined
        ? { code: 1, stderr: 'not found', stdout: '', }
        : { code: 0, stderr: '', stdout: `UniqueID: ${String(uid,)}\n`, };
    }
    if (command === 'dscl' && args[1] === '-read' && (args[2] ?? '').startsWith('/Groups/',)) {
      const name = (args[2] ?? '').slice('/Groups/'.length,);
      if ((name !== 'com.apple.access_ssh') && (pendingGroupAnswers > 0)) {
        pendingGroupAnswers -= 1;
        return { code: 1, stderr: '', stdout: '', };
      }
      if (name === 'com.apple.access_ssh') {
        return { code: 0, stderr: '', stdout: 'RecordName: com.apple.access_ssh\n', };
      }
      return groups.has(name,)
        ? { code: 0, stderr: '', stdout: `PrimaryGroupID: ${String(groups.get(name,),)}\n`, }
        : { code: 1, stderr: 'not found', stdout: '', };
    }
    if (command === 'dscl' && args[1] === '-list' && args[2] === '/Users') {
      return {
        code: 0,
        stderr: '',
        stdout: [...users,].map(([n, u,]) => `${n} ${String(u,)}`)
          .concat(['root 0', 'mvm 501',],)
          .join('\n',),
      };
    }
    if (command === 'dscl' && args[1] === '-list' && args[2] === '/Groups') {
      return {
        code: 0,
        stderr: '',
        stdout: [...groups,].map(([n, g,]) => `${n} ${String(g,)}`)
          .concat(['root 0', 'staff 20',],)
          .join('\n',),
      };
    }
    if (command === 'dscl' && args[1] === '-create') {
      return { code: 0, stderr: '', stdout: '', };
    }
    if (command === 'dseditgroup' && args[0] === '-o') {
      const verb = args[1];
      if (verb === 'create') {
        const gidAt = args.indexOf('-i',);
        groups.set(args[args.length - 1] ?? '', Number(args[gidAt + 1],),);
        pendingGroupAnswers = groupAnswersAfter;
        return { code: 0, stderr: '', stdout: '', };
      }
      if (verb === 'delete') {
        const name = args[2] ?? '';
        if (!groups.has(name,)) {
          return { code: 64, stderr: 'Group not found.', stdout: '', };
        }
        groups.delete(name,);
        return { code: 0, stderr: '', stdout: '', };
      }
      if (verb === 'checkmember') {
        return { code: 1, stderr: '', stdout: '', };
      }
      if (verb === 'edit') {
        return { code: 0, stderr: '', stdout: '', };
      }
    }
    if (command === 'sysadminctl' && args[0] === '-addUser') {
      const name = args[1] ?? '';
      const gidAt = args.indexOf('-GID',);
      const gid = Number(args[gidAt + 1],);
      users.set(name, 600 + users.size,);
      groups.set(name, gid,);
      pendingUserAnswers = userAnswersAfter;
      return { code: 0, stderr: '', stdout: '', };
    }
    if (command === 'sysadminctl' && args[0] === '-deleteUser') {
      users.delete(args[1] ?? '',);
      return { code: 0, stderr: '', stdout: '', };
    }
    if (command === 'ssh-keygen') {
      const at = args.indexOf('-f',);
      const keyPath = args[at + 1] ?? '';
      await mkdir(join(keyPath, '..',), { recursive: true, },);
      await writeFile(keyPath, 'PRIVATE KEY\n', { mode: 0o600, },);
      await writeFile(`${keyPath}.pub`, 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAITest jobuser\n',);
      return { code: 0, stderr: '', stdout: '', };
    }
    if (command === 'chown' || command === 'chmod') {
      return { code: 0, stderr: '', stdout: '', };
    }
    return { code: 0, stderr: '', stdout: '', };
  };
  return {
    calls,
    groups,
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
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac();
          const lines: string[] = [];
          await createMacosJobUser({
            log: (line) => lines.push(line,),
            markerDir: join(folder, 'markers',),
            name: 'jobuser',
            root: join(folder, 'users',),
            run: mac.runner,
          },);
          expect(mac.users.has('jobuser',),).toBe(true,);
          expect(mac.groups.get('jobuser',),).toBeGreaterThan(0,);
          expect(lines.length,).toBeGreaterThan(0,);
          const add = mac.calls.find((call,) => call.command === 'sysadminctl' && call.args[0] === '-addUser',);
          expect(add,).toBeDefined();
          const passwordLine = (add?.input ?? '').trim();
          expect(passwordLine.length,).toBeGreaterThan(24,);
          expect(add?.args.join(' ',).includes(passwordLine,),).toBe(false,);
          const marker = JSON.parse(await readFile(join(folder, 'markers', 'jobuser.json',), 'utf8',),);
          expect(marker.name,).toBe('jobuser',);
          expect(await readFile(join(folder, 'users', 'jobuser', 'home', '.ssh', 'authorized_keys',), 'utf8',),).toContain('ssh-ed25519',);
          expect(await readFile(join(folder, 'users', 'jobuser', 'job-user.sb',), 'utf8',),).toContain('/Volumes/MacData',);
          expect((await stat(join(folder, 'users', 'jobuser',),)).mode & 0o777,).toBe(0o755,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'the sandbox profile lets a job read its ancestors but nothing else on the big disk',
      fn: async () => {
        const profile = jobUserSandboxProfile('/Volumes/MacData/agent/trial/users/jobuser',);
        expect(profile,).toContain('(allow file-read* (literal "/Volumes/MacData"))',);
        expect(profile,).toContain('(allow file-read* (literal "/Volumes/MacData/agent/trial/users"))',);
        expect(profile,).toContain('(deny file-read* (subpath "/Volumes/MacData"))',);
        expect(profile.split('\n',).filter((line,) => line.startsWith('(allow file-read* (literal',),).length,).toBe(4,);
      },
    },),
    it({
      name: 'the sandbox profile lets no job write its authorized_keys or read the key folder',
      fn: async () => {
        const profile = jobUserSandboxProfile('/Volumes/MacData/job-users/jobtest',);
        expect(profile,).toContain('(deny file-write* (subpath "/Volumes/MacData/job-users/jobtest/home/.ssh"))',);
        expect(profile,).toContain('(deny file-read* (subpath "/Volumes/MacData/job-users/jobtest/ssh"))',);
        const lines = profile.split('\n',);
        const allowBase = lines.findIndex((line,) => line.includes('(allow file-write* (subpath "/Volumes/MacData/job-users/jobtest"))',),);
        const denySshWrite = lines.findIndex((line,) => line.includes('(deny file-write* (subpath "/Volumes/MacData/job-users/jobtest/home/.ssh"))',),);
        expect(allowBase,).toBeGreaterThan(-1,);
        expect(denySshWrite,).toBeGreaterThan(allowBase,);
      },
    },),
    it({
      name: 'the sandbox profile lets no job run the programs that start work outside it',
      fn: async () => {
        const profile = jobUserSandboxProfile('/Volumes/MacData/job-users/jobtest',);
        expect(profile,).toContain('(deny process-exec (literal "/usr/bin/crontab") (literal "/usr/bin/at") (literal "/bin/launchctl") (literal "/usr/bin/open") (literal "/usr/bin/osascript"))',);
        expect(profile,).toContain('(deny job-creation)',);
        expect(profile,).toContain('(deny appleevent-send)',);
      },
    },),
    it({
      name: 'the sandbox profile lets no job reach LaunchServices or this computer on port 22',
      fn: async () => {
        const profile = jobUserSandboxProfile('/Volumes/MacData/job-users/jobtest',);
        expect(profile,).toContain('(deny mach-lookup (global-name "com.apple.coreservices.launchservicesd") (global-name-regex #"^com\\.apple\\.lsd\\.") (global-name-regex #"^com\\.apple\\.coreservices\\.launch"))',);
        expect(profile,).toContain('(deny network-outbound (remote ip "localhost:22"))',);
      },
    },),
    it({
      name: 'ending a job user runs pkill for its numeric id and stops nothing else',
      fn: async () => {
        const calls: { command: string; args: readonly string[] }[] = [];
        const run: CommandRunner = async (command, args,) => {
          calls.push({ args, command, },);
          return { code: 1, stderr: '', stdout: '', };
        };
        await endMacosJobUserProcesses({ run, uid: 502, },);
        expect(calls,).toEqual([{ args: ['-U', '502',], command: 'pkill', },],);
      },
    },),
    it({
      name: 'a create refused for a leftover user says how to clear it',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac();
          mac.users.set('leftover', 610,);
          mac.groups.set('leftover', 610,);
          await expect(createMacosJobUser({
            log: () => {},
            markerDir: join(folder, 'markers',),
            name: 'leftover',
            root: join(folder, 'users',),
            run: mac.runner,
          },),).rejects.toThrow(/sysadminctl -deleteUser leftover/,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'a second create changes nothing and says each step is already there',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac();
          const options = {
            log: (_line: string,) => {},
            markerDir: join(folder, 'markers',),
            name: 'jobuser',
            root: join(folder, 'users',),
            run: mac.runner,
          };
          await createMacosJobUser(options,);
          const count = mac.calls.length;
          const lines: string[] = [];
          await createMacosJobUser({ ...options, log: (line) => lines.push(line,), },);
          const mutating = mac.calls.slice(count,).filter((call,) => [
            'sysadminctl',
            'ssh-keygen',
          ].includes(call.command,) || (call.command === 'dseditgroup' && call.args[2] !== 'checkmember'),);
          expect(mutating,).toEqual([],);
          expect(lines.some((line,) => line.includes('already',),),).toBe(true,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'a failed step takes back the group, user, folder and marker',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac({ failCommand: 'ssh-keygen', },);
          await expect(createMacosJobUser({
            log: () => {},
            markerDir: join(folder, 'markers',),
            name: 'jobuser',
            root: join(folder, 'users',),
            run: mac.runner,
          },),).rejects.toThrow();
          expect(mac.users.has('jobuser',),).toBe(false,);
          expect(mac.groups.has('jobuser',),).toBe(false,);
          await expect(lstat(join(folder, 'users', 'jobuser',),)).rejects.toThrow();
          await expect(lstat(join(folder, 'markers', 'jobuser.json',),)).rejects.toThrow();
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'create waits for a fresh group and user record to answer',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac({ groupAnswersAfter: 2, userAnswersAfter: 2, },);
          await createMacosJobUser({
            log: () => {},
            markerDir: join(folder, 'markers',),
            name: 'jobuser',
            recordWait: { pollMs: 1, timeoutMs: 1_000, },
            root: join(folder, 'users',),
            run: mac.runner,
          },);
          expect(mac.users.has('jobuser',),).toBe(true,);
          const groupReads = mac.calls.filter((call,) => call.command === 'dscl' && call.args[2] === '/Groups/jobuser',);
          expect(groupReads.length,).toBeGreaterThan(2,);
          const userReads = mac.calls.filter((call,) => call.command === 'dscl' && call.args[2] === '/Users/jobuser',);
          expect(userReads.length,).toBeGreaterThan(3,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'create gives up on a user record with a sentence naming the user and the bound',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac({ userAnswersAfter: 10_000, },);
          let caught: unknown;
          try {
            await createMacosJobUser({
              log: () => {},
              markerDir: join(folder, 'markers',),
              name: 'jobuser',
              recordWait: { pollMs: 2, timeoutMs: 30, },
              root: join(folder, 'users',),
              run: mac.runner,
            },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toMatch(/user jobuser has no UniqueID/u,);
          expect((caught as Error).message,).toContain('ms',);
          expect(mac.users.has('jobuser',),).toBe(false,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'create gives up on a group record with a sentence naming the group and the bound',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac({ groupAnswersAfter: 10_000, },);
          let caught: unknown;
          try {
            await createMacosJobUser({
              log: () => {},
              markerDir: join(folder, 'markers',),
              name: 'jobuser',
              recordWait: { pollMs: 2, timeoutMs: 30, },
              root: join(folder, 'users',),
              run: mac.runner,
            },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(Error,);
          expect((caught as Error).message,).toMatch(/group jobuser has no PrimaryGroupID/u,);
          expect((caught as Error).message,).toContain('ms',);
          expect(mac.groups.has('jobuser',),).toBe(false,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'the runner command puts sandbox-exec around run.sh in the runner folder',
      fn: async () => {
        const line = macosJobUserRunnerCommand({
          profilePath: '/Volumes/MacData/job-users/it\'s/job-user.sb',
          runnerFolder: '/Volumes/MacData/job-users/it\'s/work/runner',
        },);
        expect(line,).toBe(
          `cd '/Volumes/MacData/job-users/it'\\''s/work/runner' && /usr/bin/sandbox-exec -f '/Volumes/MacData/job-users/it'\\''s/job-user.sb' ./run.sh`,
        );
      },
    },),
    it({
      name: 'ending a job kills its processes before removing its folder and keeps a sibling',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const jobFolder = join(folder, 'runner',);
          const sibling = join(folder, 'other',);
          await mkdir(join(jobFolder, 'nested',), { recursive: true, },);
          await writeFile(join(jobFolder, 'nested', 'file.txt',), 'gone',);
          await mkdir(sibling, { recursive: true, },);
          await writeFile(join(sibling, 'kept.txt',), 'kept',);
          let folderExistedAtKill = false;
          const calls: { command: string; args: readonly string[] }[] = [];
          const run: CommandRunner = async (command, args,) => {
            calls.push({ args, command, },);
            if (command === 'pkill') {
              folderExistedAtKill = await lstat(jobFolder,).then(() => true, () => false,);
            }
            return { code: 0, stderr: '', stdout: '', };
          };
          await endMacosJobAndRemoveFolder({ folder: jobFolder, run, uid: 502, },);
          expect(calls,).toEqual([{ args: ['-U', '502',], command: 'pkill', },],);
          expect(folderExistedAtKill,).toBe(true,);
          await expect(lstat(jobFolder,)).rejects.toThrow();
          expect(await readFile(join(sibling, 'kept.txt',), 'utf8',),).toBe('kept',);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'remove refuses a name that has no creation marker',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac();
          mac.users.set('stranger', 700,);
          await expect(removeMacosJobUser({
            log: () => {},
            markerDir: join(folder, 'markers',),
            name: 'stranger',
            run: mac.runner,
          },),).rejects.toThrow(/refus/i,);
          expect(mac.users.has('stranger',),).toBe(true,);
          expect(mac.calls.some((call,) => call.args.includes('-deleteUser',),),).toBe(false,);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
    it({
      name: 'remove deletes the created user, group, key folder and marker and leaves a sibling alone',
      fn: async () => {
        const folder = await mkdtemp(join(homedir(), 'temp', 'agent', 'jobuser-test-',),);
        try {
          const mac = fakeMac();
          await createMacosJobUser({
            log: () => {},
            markerDir: join(folder, 'markers',),
            name: 'jobuser',
            root: join(folder, 'users',),
            run: mac.runner,
          },);
          const sibling = join(folder, 'users', 'other', 'kept.txt',);
          await mkdir(join(folder, 'users', 'other',), { recursive: true, },);
          await writeFile(sibling, 'kept',);
          await removeMacosJobUser({
            log: () => {},
            markerDir: join(folder, 'markers',),
            name: 'jobuser',
            run: mac.runner,
          },);
          expect(mac.users.has('jobuser',),).toBe(false,);
          expect(mac.groups.has('jobuser',),).toBe(false,);
          await expect(lstat(join(folder, 'users', 'jobuser',),)).rejects.toThrow();
          await expect(lstat(join(folder, 'markers', 'jobuser.json',),)).rejects.toThrow();
          expect(await readFile(sibling, 'utf8',),).toBe('kept',);
        }
        finally {
          await rm(folder, { force: true, recursive: true, },);
        }
      },
      timeout: 30_000,
    },),
  ],
},);
