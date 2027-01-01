/**
 `run-commit --image windows` on Hyper-V against the stand-in host: its PowerShell
 scripts, its base check and refusals, the Windows pull path, a lost connection,
 and a machine gone after success, failure or a setup refusal.

 No claim about real Windows rests on the stand-in.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  execFileSync,
  spawn,
  type SpawnSyncReturns,
  spawnSync,
} from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  baseFileNameAtWindows,
  createHyperVRunCommitWindowsPort,
  createProviderRecordStore,
  HOST_ROOT_FOLDER_ENV,
  HOST_SCP_COMMAND_ENV,
  HOSTS_FILE_ENV,
  HYPERV_BASE_FOLDER_NAME,
  HYPER_V_DATA_DIR_ENV,
  HYPER_V_GUEST_SSH_COMMAND_ENV,
  hyperVRunCommit,
  readHyperVNotes,
  resultTargetsForOs,
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_FETCH_BOUNDS,
  runCommitInAMachine,
  runCommitWithPorts,
  windowsBaseDevToolsDigestOf,
  windowsRunCommitCommand,
  windowsRunCommitScriptBytes,
  windowsRunCommitSetupScript,
  WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
  WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH,
  WINDOWS_RUN_COMMIT_GIT_CONFIG_TEXT,
  WINDOWS_RUN_COMMIT_REPOSITORY_DIR,
} from '../../../dist/final/node/index.mjs';
import {
  copyGitRepository,
  FIXTURE_REMOTE_URL,
} from '../../fixture.git-repository.ts';
import { STAND_IN_RUNTIME, } from '../../fixture.stand-in-runtime.ts';
import { runtimeFolderOfThisTestFile, } from '../../fixture.runtime-folder-of-a-test-file.ts';

//region Fixtures

const SSH_STAND_IN = join(
  import.meta.dirname,
  '../hosts/fixture.ssh-stand-in.ts',
);

const GUEST_SSH_STAND_IN = join(
  import.meta.dirname,
  '../host-run-commit/fixture.run-commit-guest-ssh-stand-in.ts',
);

const HOST_ALIAS = 'x13-win';

const REPOSITORY_LOCK = join(
  import.meta.dirname,
  '../../../../../../chromapm.lock.json',
);

await mkdir(join(homedir(), 'temp', 'agent',), { recursive: true, },);
const ROOT = await mkdtemp(join(homedir(), 'temp', 'agent', 'hvrcwin-',),);
const RECORDS = createProviderRecordStore({
  dir: join(ROOT, 'provider-records',),
},);
const SHORT_RUNTIME = runtimeFolderOfThisTestFile();
process.env.XDG_RUNTIME_DIR = SHORT_RUNTIME;

/**
 SHA-256 of bytes in lower-case hexadecimal.

 @param bytes - bytes to hash

 @returns digest text
 */
function sha256Of(bytes: Buffer,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Seeds a whole Windows base with its record.

 @param folder - base folder on the host

 @param fileName - base disk file name

 @param bytes - base disk bytes

 @param digest - recipe digest, absent for a plain base

 @returns disk path and its length
 */
async function seedBase({
  bytes,
  digest,
  fileName,
  folder,
}: {
  readonly bytes: string;
  readonly digest?: string;
  readonly fileName: string;
  readonly folder: string;
},): Promise<{ readonly path: string; readonly size: number; }> {
  const path = join(folder, fileName,);
  const content = Buffer.from(bytes,);
  await writeFile(path, content,);
  await writeFile(
    `${path}.json`,
    JSON.stringify({
      ...(digest === undefined ? {} : { digest, }),
      fileName,
      madeAt: new Date()
        .toISOString(),
      sha256: sha256Of(content,),
      size: content.length,
    },),
  );
  return { path, size: content.length, };
}

/**
 Builds one stand-in world with a fresh base carrying this checkout's dev-tools
 recipe unless the case asks for no dev-tools base.

 @param options - whether to seed a dev-tools base and extra world fields

 @returns world paths and base paths
 */
async function worldOf({
  extraWorld = {},
  withDevToolsBase = true,
}: {
  readonly extraWorld?: Readonly<Record<string, unknown>>;
  readonly withDevToolsBase?: boolean;
} = {},): Promise<{
  readonly baseFolder: string;
  readonly lockRoot: string;
  readonly root: string;
  readonly state: string;
  readonly toolBasePath: string;
  readonly setWorld: (world: Record<string, unknown>,) => Promise<void>;
}> {
  const folder = await mkdtemp(join(ROOT, 'case-',),);
  const root = join(folder, 'host-root',);
  const state = join(folder, 'ssh-state',);
  const baseFolder = join(root, HYPERV_BASE_FOLDER_NAME,);
  await mkdir(baseFolder, { recursive: true, },);
  await mkdir(state, { recursive: true, },);
  const lockRoot = join(folder, 'lock',);
  await mkdir(lockRoot, { recursive: true, },);
  await writeFile(
    join(lockRoot, 'chromapm.lock.json',),
    await readFile(REPOSITORY_LOCK, 'utf8',),
  );
  const plainName = 'windows-server-2025-eval-20261227T000000Z.vhdx';
  const plainBytes = 'stand-in plain windows base disk bytes\n';
  await seedBase({
    bytes: plainBytes,
    fileName: plainName,
    folder: baseFolder,
  },);
  const toolBasePath = await (async function seedToolBase(): Promise<string> {
    if (!withDevToolsBase)
      return '';
    const digest = await windowsBaseDevToolsDigestOf({
      plain: {
        fileName: plainName,
        size: Buffer.byteLength(plainBytes,),
      },
      root: lockRoot,
    },);
    if ((typeof digest) === 'symbol')
      throw new Error('the checkout holds no Windows recipe digest',);
    const toolName = baseFileNameAtWindows({
      digest,
      madeAt: new Date(),
    },);
    const seeded = await seedBase({
      bytes: 'stand-in windows dev-tools base disk bytes\n',
      digest,
      fileName: toolName,
      folder: baseFolder,
    },);
    return seeded.path;
  })();
  await writeFile(
    join(baseFolder, 'windows-credentials.json',),
    JSON.stringify({ password: 'Stand-In-Password-1234', },),
  );
  async function setWorld(world: Record<string, unknown>,): Promise<void> {
    await writeFile(
      join(state, `${HOST_ALIAS}.json`,),
      JSON.stringify({
        mode: 'ok',
        ...extraWorld,
        ...world,
      },),
    );
  }
  await setWorld({},);
  await writeFile(
    join(state, 'hosts.jsonc',),
    JSON.stringify({ hosts: { [HOST_ALIAS]: { backends: ['hyper-v',], }, }, },),
  );
  return {
    baseFolder,
    lockRoot,
    root,
    setWorld,
    state,
    toolBasePath,
  };
}

/**
 Installs environment variables for one callback and restores them after.

 @param env - variables to set

 @param fn - callback that runs with them

 @returns what the callback answered
 */
async function withEnv<T>(
  env: Readonly<Record<string, string>>,
  fn: () => Promise<T>,
): Promise<T> {
  const prior = new Map<string, string>();
  for (const [key, value,] of Object.entries(env,)) {
    prior.set(key, process.env[key] ?? '',);
    process.env[key] = value;
  }
  using _restore = {
    [Symbol.dispose]() {
      for (const [key, value,] of prior) {
        if (value === '')
          Reflect.deleteProperty(process.env, key,);
        else
          process.env[key] = value;
      }
    },
  };
  return await fn();
}

/**
 Environment for one world.

 @param world - stand-in world

 @param extra - extra variables

 @returns environment variables
 */
function envOf(
  world: { readonly lockRoot: string; readonly root: string; readonly state: string; },
  extra: Readonly<Record<string, string>> = {},
): Readonly<Record<string, string>> {
  return {
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    [HOST_ROOT_FOLDER_ENV]: world.root,
    [HOST_SCP_COMMAND_ENV]: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN, '--scp',],),
    [HOSTS_FILE_ENV]: join(world.state, 'hosts.jsonc',),
    [HYPER_V_DATA_DIR_ENV]: join(world.root, 'data',),
    [HYPER_V_GUEST_SSH_COMMAND_ENV]: JSON.stringify([STAND_IN_RUNTIME, GUEST_SSH_STAND_IN,],),
    MVM_DEV_TOOLS_LOCK_ROOT: world.lockRoot,
    MVM_FAKE_HOST_ALIAS: HOST_ALIAS,
    MVM_FAKE_SSH_DIR: world.state,
    MVM_HOST_COMMAND_TIMEOUT_MS: '30000',
    MVM_HOST_CONNECTION_IDLE_SECONDS: '30',
    MVM_HOST_CONNECTION_PROBE_MS: '500',
    MVM_HOST_HOLD_WAIT_MS: '10000',
    MVM_HOST_SSH_COMMAND: JSON.stringify([STAND_IN_RUNTIME, SSH_STAND_IN,],),
    MVM_HYPER_V_WINDOWS_BASE_BAKE_START: '0',
    MVM_WINDOWS_EXEC_RETRY_DELAY_MS: '1',
    MVM_WINDOWS_EXEC_START_TIMEOUT_MS: '5000',
    XDG_RUNTIME_DIR: SHORT_RUNTIME,
    ...extra,
  };
}

/**
 Reads the Hyper-V machines the stand-in host holds.

 @param state - stand-in state folder

 @returns machine records
 */
async function standInMachines(state: string,): Promise<readonly Record<string, unknown>[]> {
  try {
    const parsed: unknown = JSON.parse(await readFile(
      join(state, HOST_ALIAS, 'hyperv-vms.json',),
      'utf8',
    ),);
    return Array.isArray(parsed,) ? parsed as readonly Record<string, unknown>[] : [];
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Reads the run-commit guest scripts the stand-in host recorded.

 @param state - stand-in state folder

 @returns recorded scripts
 */
async function recordedSteps(state: string,): Promise<readonly {
  readonly kind: string;
  readonly script: string;
}[]> {
  try {
    return (await readFile(
      join(state, HOST_ALIAS, 'windows-run-commit-steps.jsonl',),
      'utf8',
    ))
      .split('\n',)
      .filter(Boolean,)
      .map(function parsed(line,) {
        return JSON.parse(line,) as { readonly kind: string; readonly script: string; };
      },);
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return [];
  }
}

/**
 Waits by polling a condition, bounded.

 @param condition - predicate to reach

 @param label - what the wait names
 */
async function waitFor(condition: () => Promise<boolean>, label: string,): Promise<void> {
  const began = Date.now();
  // oxlint-disable-next-line no-await-in-loop -- bounded poll of the condition
  while (!await condition()) {
    if ((Date.now() - began) > 30_000)
      throw new Error(`timed out waiting for ${label}`,);
    // oxlint-disable-next-line no-await-in-loop -- bounded wait between looks
    await new Promise(function tick(resolve,) {
      setTimeout(resolve, 20,);
    },);
  }
}

/**
 Reads the host notes with the world's stand-in environment installed.

 @param world - stand-in world

 @returns host notes
 */
async function notesOf(world: { readonly lockRoot: string; readonly root: string; readonly state: string; },): Promise<Awaited<ReturnType<typeof readHyperVNotes>>> {
  return await withEnv(envOf(world,), async () => await readHyperVNotes(HOST_ALIAS,));
}

/**
 Runs one Git fixture command and answers what it printed.

 @param args - Git arguments

 @param env - fixture environment

 @returns standard output trimmed
 */
function fixtureGitOf({ args, env, }: { readonly args: readonly string[]; readonly env: NodeJS.ProcessEnv; },): string {
  return execFileSync(standingGitProgram, [...args,], {
    encoding: 'utf8',
    env,
  },).trim();
}

/**
 Makes a local remote with an old commit, stores it, then adds a new commit.

 @param root - folder for the fixture

 @returns paths, both commits and the fixture environment
 */
async function setupFixtureOf(root: string,): Promise<{
  readonly commit: string;
  readonly env: NodeJS.ProcessEnv;
  readonly oldCommit: string;
  readonly root: string;
  readonly source: string;
  readonly store: string;
}> {
  const runtime = join(root, 'runtime',);
  await mkdir(runtime, { recursive: true, },);
  const env: NodeJS.ProcessEnv = {
    ...fixtureGitEnvironment({ runtimeDirectory: runtime, },),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: root,
  };
  const source = join(root, 'origin.git',);
  const work = join(root, 'work',);
  const store = join(root, 'store.git',);
  fixtureGitOf({ args: ['init', '--bare', '--quiet', source,], env, },);
  fixtureGitOf({ args: ['init', '--quiet', '--initial-branch=main', work,], env, },);
  fixtureGitOf({ args: ['-C', work, 'config', 'user.email', 'test@example.invalid',], env, },);
  fixtureGitOf({ args: ['-C', work, 'config', 'user.name', 'Test',], env, },);
  const files = Array.from({ length: 24, }, function fileName(_, index,) {
    return `file-${String(index + 1,)}.txt`;
  },);
  await Promise.all(files.map(async function writeOld(file,) {
    await writeFile(join(work, file,), `old ${file}\n`.repeat(20,),);
  },),);
  fixtureGitOf({ args: ['-C', work, 'add', '--', ...files,], env, },);
  fixtureGitOf({ args: ['-C', work, 'commit', '--quiet', '--message', 'old', '--', ...files,], env, },);
  fixtureGitOf({ args: ['-C', work, 'push', '--quiet', source, 'main',], env, },);
  const oldCommit = fixtureGitOf({ args: ['-C', work, 'rev-parse', 'HEAD',], env, },);
  fixtureGitOf({ args: ['init', '--bare', '--quiet', store,], env, },);
  fixtureGitOf({ args: ['-C', store, 'fetch', '--quiet', '--depth=1', source, 'main',], env, },);
  const [changed,] = files;
  if (changed === undefined)
    throw new Error('the fixture holds no file',);
  await writeFile(join(work, changed,), `new ${changed}\n`.repeat(20,),);
  const added = 'added.txt';
  await writeFile(join(work, added,), 'added\n',);
  fixtureGitOf({ args: ['-C', work, 'add', '--', changed, added,], env, },);
  fixtureGitOf({ args: ['-C', work, 'commit', '--quiet', '--message', 'new', '--', changed, added,], env, },);
  fixtureGitOf({ args: ['-C', work, 'push', '--quiet', source, 'main',], env, },);
  return {
    commit: fixtureGitOf({ args: ['-C', work, 'rev-parse', 'HEAD',], env, },),
    env,
    oldCommit,
    root,
    source,
    store,
  };
}

/**
 Objects the checkout's own store holds, excluding alternate stores.

 @param repository - checkout folder

 @param env - fixture environment

 @returns loose plus packed object count
 */
function ownObjectCountOf(repository: string, env: NodeJS.ProcessEnv,): number {
  const text = execFileSync(standingGitProgram, ['-C', repository, 'count-objects', '-v',], {
    encoding: 'utf8',
    env,
  },);
  let total = 0;
  for (const line of text.split('\n',)) {
    if (line.startsWith('count: ',))
      total += Number(line.slice('count: '.length,),);
    if (line.startsWith('in-pack: ',))
      total += Number(line.slice('in-pack: '.length,),);
  }
  return total;
}

/**
 Objects the tree of one commit needs: its files and trees plus the commit.

 @param source - repository holding the commit

 @param commit - commit hash

 @param env - fixture environment

 @returns commit tree object count
 */
function treeObjectCountOf(source: string, commit: string, env: NodeJS.ProcessEnv,): number {
  const listed = fixtureGitOf({ args: ['--git-dir', source, 'ls-tree', '-r', '-t', commit,], env, },);
  return listed.split('\n',)
    .filter(Boolean,)
    .length + 2;
}

/**
 Runs the generated setup script under pwsh on Linux with local paths and Git.

 @param options - case name, fixture, store and URL file content

 @returns process result, checkout path and URL file path
 */
async function runSetupInPwsh({
  caseName,
  commit,
  env,
  extraEnv = {},
  gitProgram = standingGitProgram,
  remoteUrl,
  root,
  storePath,
  storeUrl,
}: {
  readonly caseName: string;
  readonly commit: string;
  readonly env: NodeJS.ProcessEnv;
  readonly extraEnv?: Readonly<Record<string, string>>;
  readonly gitProgram?: string;
  readonly remoteUrl: string;
  readonly root: string;
  readonly storePath: string;
  readonly storeUrl?: string;
},): Promise<{
  readonly ran: SpawnSyncReturns<string>;
  readonly repository: string;
  readonly urlPath: string;
}> {
  const folder = join(root, caseName,);
  const home = join(folder, 'home',);
  const repository = join(folder, 'machine', 'repository',);
  const gitConfigPath = join(folder, 'machine', 'gitconfig',);
  const urlPath = join(folder, 'repository-url',);
  await mkdir(home, { recursive: true, },);
  if (storeUrl !== undefined)
    await writeFile(urlPath, storeUrl, 'utf8',);
  const script = windowsRunCommitSetupScript({ source: { commit, remoteUrl, }, },)
    .replaceAll(WINDOWS_RUN_COMMIT_REPOSITORY_DIR, repository,)
    .replaceAll(WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH, gitConfigPath,)
    .replaceAll(WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH, storePath,)
    .replaceAll(WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH, urlPath,)
    .replaceAll('git.exe', gitProgram,);
  const scriptPath = join(folder, 'setup.ps1',);
  await writeFile(scriptPath, script, 'utf8',);
  const ran = spawnSync(
    'pwsh',
    ['-NoLogo', '-NoProfile', '-NonInteractive', '-File', scriptPath,],
    {
      encoding: 'utf8',
      env: {
        ...env,
        HOME: home,
        PATH: process.env.PATH ?? '',
        ...extraEnv,
      },
      timeout: 60_000,
    },
  );
  return {
    ran,
    repository,
    urlPath,
  };
}

//endregion Fixtures

await describe({
  name: 'Windows run-commit scripts and refusals',
  concurrency: 1,
  timeout: 60_000,
  children: [
    it({
      name: 'writes the checkout sequence with timed steps and wraps native programs',
      fn: async () => {
        const script = windowsRunCommitSetupScript({
          source: {
            commit: 'a'.repeat(40,),
            remoteUrl: 'https://example.invalid/repo.git',
          },
        },);
        for (const marker of [
          'Invoke-MvmNative',
          'git.exe',
          "'init'",
          "'remote'",
          "'add', 'origin'",
          "'fetch', '--quiet', '--depth=1', 'origin'",
          "'checkout', '--quiet', '--force', '--detach'",
          "'reset', '--hard', '--quiet'",
          "'clean', '--force', '-d', '--quiet'",
          'rev-parse HEAD',
          `[IO.File]::WriteAllText($c, "${WINDOWS_RUN_COMMIT_GIT_CONFIG_TEXT}")`,
          'GIT_CONFIG_GLOBAL',
          'GIT_CONFIG_NOSYSTEM',
          'GIT_TERMINAL_PROMPT',
          'GIT_LFS_SKIP_SMUDGE',
          'GIT_ASKPASS',
          `$env:GIT_HTTP_LOW_SPEED_LIMIT = '${String(RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,)}'`,
          `$env:GIT_HTTP_LOW_SPEED_TIME = '${String(RUN_COMMIT_FETCH_BOUNDS.lowSpeedTimeSeconds,)}'`,
          `for ($fetchAttempt = 1; $fetchAttempt -le ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)}; $fetchAttempt++)`,
          String.raw`Join-Path $d '.git\shallow.lock'`,
          'mvm run-commit: fetch attempt',
          'mvm run-commit: step',
          '{0:N2}s',
          'exit 125',
        ])
          expect(script,).toContain(marker,);
        expect(script,).not.toContain('sh -c',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'runs one word as a PowerShell line and several words as native arguments in the checkout',
      fn: async () => {
        const one = windowsRunCommitCommand({ words: ['Write-Output "hi"',], },);
        expect(one,).toContain(`Set-Location -LiteralPath '${WINDOWS_RUN_COMMIT_REPOSITORY_DIR}'`,);
        expect(one,).toContain(`[Environment]::CurrentDirectory = '${WINDOWS_RUN_COMMIT_REPOSITORY_DIR}'`,);
        expect(one,).toContain(`$env:GIT_CONFIG_GLOBAL = '${WINDOWS_RUN_COMMIT_GIT_CONFIG_PATH}'`,);
        expect(one,).toContain('Write-Output "hi"',);
        const several = windowsRunCommitCommand({ words: ['node.exe', 'a"b', '',], },);
        expect(several,).toContain('$mvmNativeArguments = @(',);
        expect(several,).toContain('@mvmNativeArguments',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'writes pushed scripts with the UTF-8 byte order mark Windows PowerShell 5.1 reads',
      fn: async () => {
        /**
         Text holding non-ASCII characters.
         */
        const text = 'Write-Output "é ü 日"';
        /**
         Bytes the push writes.
         */
        const bytes = windowsRunCommitScriptBytes(text,);
        expect(bytes.subarray(0, 3,)
          .equals(Buffer.from('\uFEFF', 'utf8',),),).toBe(true,);
        expect(bytes.subarray(3,)
          .equals(Buffer.from(text, 'utf8',),),).toBe(true,);
      },
      timeout: 30_000,
    },),
    it({
      name: 'maps Windows pull paths with a Windows basename and refuses an empty name',
      fn: async () => {
        expect(resultTargetsForOs({
          guestPaths: [String.raw`C:\Temp\out.txt`,],
          style: 'windows',
        },),).toEqual([{
          guestPath: String.raw`C:\Temp\out.txt`,
          hostPath: 'out.txt',
        },],);
        expect(() => resultTargetsForOs({ guestPaths: [''], style: 'windows', },),).toThrow('names no file',);
      },
      timeout: 30_000,
    },),
    it({
      name: 'refuses meanings Windows lacks, an unsupported image, another backend and an empty pull before a machine is made',
      fn: async () => {
        const world = await worldOf({},);
        const fixture = await copyGitRepository({ root: join(ROOT, 'refuse-git',), },);
        await withEnv(envOf(world,), async () => {
          let location: unknown;
          try {
            await hyperVRunCommit({
              host: HOST_ALIAS,
              image: 'windows',
              location: 'nowhere',
              memoryGiB: 1,
              vcpus: 1,
              words: ['true',],
            },);
          }
          catch (error: unknown) {
            location = error;
          }
          expect(String(location,),).toContain('--location',);
          let needs: unknown;
          try {
            await hyperVRunCommit({
              host: HOST_ALIAS,
              image: 'windows',
              memoryGiB: 1,
              needs: ['kvm',],
              vcpus: 1,
              words: ['true',],
            },);
          }
          catch (error: unknown) {
            needs = error;
          }
          expect(String(needs,),).toContain('--needs-vm',);
          let quota: unknown;
          try {
            await hyperVRunCommit({
              host: HOST_ALIAS,
              image: 'windows',
              memoryGiB: 1,
              quotaWaitSeconds: 0,
              vcpus: 1,
              words: ['true',],
            },);
          }
          catch (error: unknown) {
            quota = error;
          }
          expect(String(quota,),).toContain('--quota-wait-seconds',);
          let badImage: unknown;
          try {
            await hyperVRunCommit({
              host: HOST_ALIAS,
              image: 'plan9',
              memoryGiB: 1,
              vcpus: 1,
              words: ['true',],
            },);
          }
          catch (error: unknown) {
            badImage = error;
          }
          expect(String(badImage,),).toContain('does not support --image',);
          let emptyImage: unknown;
          try {
            await runCommitInAMachine({
              args: {
                cmd: 'runCommit',
                image: '',
                words: ['true',],
                pull: [],
              },
              backend: {} as never,
              kind: 'hyper-v',
            },);
          }
          catch (error: unknown) {
            emptyImage = error;
          }
          expect(String(emptyImage,),).toContain('does not support --image ""',);
          let otherBackend: unknown;
          try {
            await runCommitInAMachine({
              args: {
                cmd: 'runCommit',
                image: 'windows',
                words: ['true',],
                pull: [],
              },
              backend: {} as never,
              kind: 'beam',
            },);
          }
          catch (error: unknown) {
            otherBackend = error;
          }
          expect(String(otherBackend,),).toContain('hyper-v',);
          let emptyPull: unknown;
          try {
            await runCommitWithPorts({
              args: {
                image: 'windows',
                memoryGiB: 1,
                vcpus: 1,
                pull: [''],
                quietReport: true,
                words: ['true',],
              },
              attemptsFor: () => [{
                create: { memoryGiB: 1, vcpus: 1, },
                port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
                provider: 'hyper-v',
              },],
              guestOs: 'windows',
              records: RECORDS,
              root: fixture.work,
              validateName: () => {},
            },);
          }
          catch (error: unknown) {
            emptyPull = error;
          }
          expect(String(emptyPull,),).toContain('names no file',);
          expect(await standInMachines(world.state,),).toEqual([],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'refuses a dirty worktree and an unpushed commit before a machine is made',
      fn: async () => {
        const dirtyWorld = await worldOf({},);
        const dirty = await copyGitRepository({ root: join(ROOT, 'dirty-git',), },);
        await writeFile(join(dirty.work, 'file.txt',), 'changed\n',);
        await withEnv(envOf(dirtyWorld,), async () => {
          let refused: unknown;
          try {
            await runCommitWithPorts({
              args: { image: 'windows', memoryGiB: 1, quietReport: true, vcpus: 1, words: ['true',], },
              attemptsFor: () => [{
                create: { memoryGiB: 1, vcpus: 1, },
                port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
                provider: 'hyper-v',
              },],
              guestOs: 'windows',
              records: RECORDS,
              root: dirty.work,
              validateName: () => {},
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('not committed',);
          expect(await standInMachines(dirtyWorld.state,),).toEqual([],);
        },);
        const unpushedWorld = await worldOf({},);
        const unpushed = await copyGitRepository({ root: join(ROOT, 'unpushed-git',), },);
        execFileSync(standingGitProgram, ['-C', unpushed.work, 'commit', '--allow-empty', '--quiet', '--message', 'local only',], {
          env: {
            ...process.env,
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_CONFIG_NOSYSTEM: '1',
          },
        },);
        // The remote of the fixture is a folder behind a made-up address; the setting that leads there must hold in
        // every repository, because the run asks the remote from an empty one of its own.
        const remoteSettings = join(ROOT, 'unpushed-gitconfig',);
        await writeFile(remoteSettings, `[url "${unpushed.bare}"]\n\tinsteadOf = ${FIXTURE_REMOTE_URL}\n`,);
        await withEnv(envOf(unpushedWorld, { GIT_CONFIG_GLOBAL: remoteSettings, },), async () => {
          let refused: unknown;
          try {
            await runCommitWithPorts({
              args: { image: 'windows', memoryGiB: 1, quietReport: true, vcpus: 1, words: ['true',], },
              attemptsFor: () => [{
                create: { memoryGiB: 1, vcpus: 1, },
                port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
                provider: 'hyper-v',
              },],
              guestOs: 'windows',
              records: RECORDS,
              root: unpushed.work,
              validateName: () => {},
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).toContain('not pushed',);
          expect(await standInMachines(unpushedWorld.state,),).toEqual([],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'refuses a base without the dev-tools recipe, names the bake and the manual command, and says when a bake runs already',
      fn: async () => {
        const world = await worldOf({ withDevToolsBase: false, },);
        const fixture = await copyGitRepository({ root: join(ROOT, 'base-git',), },);
        await withEnv(envOf(world,), async () => {
          async function runOnce(): Promise<unknown> {
            try {
              await runCommitWithPorts({
                args: { image: 'windows', memoryGiB: 1, quietReport: true, vcpus: 1, words: ['true',], },
                attemptsFor: () => [{
                  create: { memoryGiB: 1, vcpus: 1, },
                  port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
                  provider: 'hyper-v',
                },],
                guestOs: 'windows',
                records: RECORDS,
                root: fixture.work,
                validateName: () => {},
              },);
            }
            catch (error: unknown) {
              return error;
            }
            return undefined;
          }
          const refused = await runOnce();
          const text = String(refused,);
          expect(text,).toContain('bake-dev-tools-template',);
          expect(text,).toContain(`env MVM_HYPER_V_WINDOWS_BASE_BAKE_HOST=${HOST_ALIAS} mvm --backend hyper-v bake-dev-tools-template`,);
          expect(text,).toContain('mvm-hyper-v-windows-base-bake',);
          expect(text,).toContain('no Windows dev-tools base bake runs',);
          expect(text,).toContain(`no Windows dev-tools base bake runs on host ${HOST_ALIAS} now; start the bake by hand with '`,);
          expect(text,).not.toContain('failed:',);
          expect(await standInMachines(world.state,),).toEqual([],);
          await writeFile(
            join(world.baseFolder, 'windows-base-bake-failure.json',),
            JSON.stringify({ failedAt: new Date().toISOString(), reason: 'stand-in failure', },),
          );
          const failedRun = await runOnce();
          expect(String(failedRun,),).toContain(`the last Windows dev-tools base bake on host ${HOST_ALIAS} failed: stand-in failure; start the bake by hand with '`,);
          await writeFile(
            join(world.baseFolder, 'making-tools.json',),
            JSON.stringify({ fileName: 'x.vhdx', startedAt: new Date().toISOString(), },),
          );
          const runningBake = await runOnce();
          expect(String(runningBake,),).toContain('runs already',);
          expect(String(runningBake,),).toContain('failed: stand-in failure; start the bake by hand with \'',);
        },);
      },
      timeout: 60_000,
    },),
  ],
},);

await describe({
  name: 'Windows run-commit against the stand-in host',
  concurrency: 1,
  timeout: 300_000,
  children: [
    it({
      name: 'creates a Windows differencing child of the dev-tools base and ends it',
      fn: async () => {
        const world = await worldOf({},);
        await withEnv(envOf(world,), async () => {
          const port = createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },);
          await port.createMachine({
            memoryGiB: 1,
            name: 'win-port',
            templateName: 't',
            templatePresent: false,
            vcpus: 1,
          },);
          const machines = await standInMachines(world.state,);
          expect(machines,).toHaveLength(1,);
          expect(machines[0]?.parentPath,).toBe(world.toolBasePath,);
          await port.destroyMachine({
            name: 'win-port',
            templatePresent: false,
            templateSaved: false,
          },);
          expect(await standInMachines(world.state,),).toEqual([],);
        },);
      },
      timeout: 60_000,
    },),
    it({
      name: 'runs a command live through the PowerShell scripts, pulls a file and leaves no machine',
      fn: async () => {
        const world = await worldOf({ extraWorld: { windowsPullSessionFailures: 1, }, },);
        const fixture = await copyGitRepository({ root: join(ROOT, 'ok-git',), },);
        const guestFile = join(
          world.state,
          HOST_ALIAS,
          'hyperv-guest',
          'C',
          'mvm-run-commit',
          'repository',
          'out.txt',
        );
        await mkdir(join(guestFile, '..',), { recursive: true, },);
        await writeFile(guestFile, 'pulled bytes\n',);
        const caller = await mkdtemp(join(ROOT, 'caller-',),);
        const originalCwd = process.cwd();
        await withEnv(envOf(world,), async () => {
          const originalWrite = process.stdout.write.bind(process.stdout,);
          const chunks: string[] = [];
          process.stdout.write = (function capture(chunk: unknown,) {
            chunks.push(String(chunk,),);
            return true;
          }) as typeof process.stdout.write;
          process.chdir(caller,);
          using _restore = {
            [Symbol.dispose]() {
              process.stdout.write = originalWrite;
              process.chdir(originalCwd,);
            },
          };
          const outcome = await runCommitWithPorts({
            args: {
              image: 'windows',
              memoryGiB: 1,
              vcpus: 1,
              pull: ['out.txt',],
              quietReport: false,
              words: ['Write-Output', 'hi there',],
            },
            attemptsFor: () => [{
              create: { memoryGiB: 1, vcpus: 1, },
              port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
              provider: 'hyper-v',
            },],
            guestOs: 'windows',
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
          expect(outcome.exitCode,).toBe(0,);
          expect(chunks.join('',),).toContain('hi there',);
          expect(await readFile(join(caller, 'out.txt',), 'utf8',),).toBe('pulled bytes\n',);
          const steps = await recordedSteps(world.state,);
          expect(steps.map(function kindOf(step,) {
            return step.kind;
          },),).toEqual(['setup', 'command',],);
          expect(steps[0]?.script,).toContain('# mvm-windows-run-commit-setup',);
          expect(steps[1]?.script,).toContain('# mvm-windows-run-commit-command',);
          expect(steps.some(function noSh(step,) {
            return step.script.includes("'sh', '-c'",) || step.script.includes('sh -c');
          },),).toBe(false,);
          /**
           Bytes of the pushed command script the stand-in guest holds.
           */
          const pushedBytes = await readFile(
            join(world.state, HOST_ALIAS, 'hyperv-guest', 'C', 'c.ps1',),
          );
          expect(pushedBytes.subarray(0, 3,)
            .equals(Buffer.from('\uFEFF', 'utf8',),),).toBe(true,);
          expect(await readFile(
            join(world.state, HOST_ALIAS, 'pull-session-failures.txt',),
            'utf8',
          ),).toBe('1',);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'returns a command exit status of 7 and ends the machine',
      fn: async () => {
        const world = await worldOf({ extraWorld: { execStatus: 7, }, },);
        const fixture = await copyGitRepository({ root: join(ROOT, 'exit7-git',), },);
        await withEnv(envOf(world,), async () => {
          const outcome = await runCommitWithPorts({
            args: {
              image: 'windows',
              memoryGiB: 1,
              vcpus: 1,
              quietReport: true,
              words: ['Write-Output', 'ignored',],
            },
            attemptsFor: () => [{
              create: { memoryGiB: 1, vcpus: 1, },
              port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
              provider: 'hyper-v',
            },],
            guestOs: 'windows',
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
          expect(outcome.exitCode,).toBe(7,);
          expect(outcome.machineGone,).toBe(true,);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends the machine when setup fails before the command',
      fn: async () => {
        const world = await worldOf({ extraWorld: { windowsRunCommitSetupFails: true, }, },);
        await withEnv(envOf(world,), async () => {
          const port = createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },);
          const fixture = await copyGitRepository({ root: join(ROOT, 'setupfail-git',), },);
          const outcome = await runCommitWithPorts({
            args: {
              image: 'windows',
              memoryGiB: 1,
              vcpus: 1,
              quietReport: true,
              words: ['Write-Output', 'hi',],
            },
            attemptsFor: () => [{
              create: { memoryGiB: 1, vcpus: 1, },
              port,
              provider: 'hyper-v',
            },],
            guestOs: 'windows',
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
          expect(outcome.exitCode,).toBe(125,);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'ends the machine and its note after an interrupted run',
      fn: async () => {
        const world = await worldOf({ extraWorld: { windowsExecHang: true, }, },);
        const fixture = await copyGitRepository({ root: join(ROOT, 'interrupt-git',), },);
        await withEnv(envOf(world,), async () => {
          const childScript = `
const mod = await import(process.env.MVM_PROBE_ENTRY);
const port = mod.createHyperVRunCommitWindowsPort({ host: process.env.MVM_PROBE_HOST });
const records = mod.createProviderRecordStore({ dir: process.env.MVM_PROBE_RECORDS });
await mod.runCommitWithPorts({
  args: { image: 'windows', memoryGiB: 1, quietReport: true, vcpus: 1, words: ['Write-Output', 'hi'] },
  attemptsFor: () => [{ create: { memoryGiB: 1, vcpus: 1, }, port, provider: 'hyper-v' }],
  guestOs: 'windows',
  records,
  root: process.env.MVM_PROBE_WORK,
  validateName: () => {},
});
`;
          const child = spawn(
            process.execPath,
            ['--input-type=module-typescript', '-e', childScript,],
            {
              env: {
                ...process.env,
                MVM_PROBE_ENTRY: join(import.meta.dirname, '../../../dist/final/node/index.mjs',),
                MVM_PROBE_HOST: HOST_ALIAS,
                MVM_PROBE_RECORDS: RECORDS.dir,
                MVM_PROBE_WORK: fixture.work,
              },
              stdio: ['ignore', 'pipe', 'pipe',],
            },
          );
          await waitFor(async function commandStarted() {
            const steps = await recordedSteps(world.state,);
            return steps.some(function commandStep(step,) {
              return step.kind === 'command';
            },);
          }, 'the command to start',);
          child.kill('SIGINT',);
          await once(child, 'close',);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'sends a command line far longer than Windows command line limit whole as a pushed file',
      fn: async () => {
        const world = await worldOf({},);
        const fixture = await copyGitRepository({ root: join(ROOT, 'long-command-git',), },);
        /**
         Text much longer than Windows' command line limit, kept in the command script.
         */
        const longTail = 'Write-Output ok';
        const longLine = `# ${'a'.repeat(40_000,)}\n${longTail}`;
        await withEnv(envOf(world,), async () => {
          const outcome = await runCommitWithPorts({
            args: {
              image: 'windows',
              memoryGiB: 1,
              quietReport: true,
              vcpus: 1,
              words: [longLine,],
            },
            attemptsFor: () => [{
              create: { memoryGiB: 1, vcpus: 1, },
              port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
              provider: 'hyper-v',
            },],
            guestOs: 'windows',
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
          expect(outcome.exitCode,).toBe(0,);
          const steps = await recordedSteps(world.state,);
          expect(steps.find(function commandStep(step,) {
            return step.kind === 'command';
          },)?.script.includes(longLine,),).toBe(true,);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'reports a local folder failure before the script starts as the real error, not a lost connection',
      fn: async () => {
        const world = await worldOf({},);
        const fixture = await copyGitRepository({ root: join(ROOT, 'local-fail-git',), },);
        /**
         Data folder in which only the folder of the scripts cannot be made, so the machine is made first.
         */
        const dataFolder = join(world.root, 'data-with-blocked-scripts',);
        await mkdir(dataFolder, { recursive: true, },);
        await writeFile(join(dataFolder, 'run-commit-scripts',), 'not a folder\n',);
        await withEnv(envOf(world, { [HYPER_V_DATA_DIR_ENV]: dataFolder, },), async () => {
          let refused: unknown;
          try {
            await runCommitWithPorts({
              args: { image: 'windows', memoryGiB: 1, quietReport: true, vcpus: 1, words: ['true',], },
              attemptsFor: () => [{
                create: { memoryGiB: 1, vcpus: 1, },
                port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
                provider: 'hyper-v',
              },],
              guestOs: 'windows',
              records: RECORDS,
              root: fixture.work,
              validateName: () => {},
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).not.toContain('lost');
          expect(String(refused,),).toContain('run-commit-scripts',);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'reports a push failure before the script starts as the real error, not a lost connection',
      fn: async () => {
        const world = await worldOf({ extraWorld: { windowsCorruptTransfer: true, }, },);
        const fixture = await copyGitRepository({ root: join(ROOT, 'push-fail-git',), },);
        await withEnv(envOf(world,), async () => {
          let refused: unknown;
          try {
            await runCommitWithPorts({
              args: { image: 'windows', memoryGiB: 1, quietReport: true, vcpus: 1, words: ['true',], },
              attemptsFor: () => [{
                create: { memoryGiB: 1, vcpus: 1, },
                port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
                provider: 'hyper-v',
              },],
              guestOs: 'windows',
              records: RECORDS,
              root: fixture.work,
              validateName: () => {},
            },);
          }
          catch (error: unknown) {
            refused = error;
          }
          expect(String(refused,),).not.toContain('lost');
          expect(String(refused,),).toContain('did not match',);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
    it({
      name: 'reports a broken connection during the command as unknown, never 0, and ends the machine',
      fn: async () => {
        const world = await worldOf({
          extraWorld: {
            windowsExecChunks: [{ stream: 'O', text: 'first chunk\n', },],
            windowsExecFailAfterChunks: true,
          },
        },);
        const fixture = await copyGitRepository({ root: join(ROOT, 'lost-git',), },);
        await withEnv(envOf(world,), async () => {
          const outcome = await runCommitWithPorts({
            args: {
              image: 'windows',
              memoryGiB: 1,
              vcpus: 1,
              quietReport: true,
              words: ['Write-Output', 'hi',],
            },
            attemptsFor: () => [{
              create: { memoryGiB: 1, vcpus: 1, },
              port: createHyperVRunCommitWindowsPort({ host: HOST_ALIAS, },),
              provider: 'hyper-v',
            },],
            guestOs: 'windows',
            records: RECORDS,
            root: fixture.work,
            validateName: () => {},
          },);
          expect(outcome.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
          expect(outcome.exitCode,).not.toBe(0,);
        },);
        expect(await standInMachines(world.state,),).toEqual([],);
        expect(await notesOf(world,),).toEqual([],);
      },
      timeout: 120_000,
    },),
  ],
},);

await describe({
  name: 'Windows run-commit setup uses stored repository objects in pwsh',
  concurrency: 1,
  timeout: 120_000,
  children: [
    it({
      name: 'fetches fewer objects than the tree has when the base holds the same remote commit',
      fn: async () => {
        const root = await mkdtemp(join(ROOT, 'pwsh-store-match-',),);
        const fixture = await setupFixtureOf(root,);
        expect(fixtureGitOf({
          args: ['-C', fixture.store, 'rev-parse', 'FETCH_HEAD',],
          env: fixture.env,
        },),).toBe(fixture.oldCommit,);
        const result = await runSetupInPwsh({
          caseName: 'match',
          commit: fixture.commit,
          env: fixture.env,
          remoteUrl: fixture.source,
          root: fixture.root,
          storePath: fixture.store,
          storeUrl: fixture.source,
        },);
        if (result.ran.status !== 0)
          throw new Error(`setup failed: ${result.ran.stderr}`,);
        expect(result.ran.status,).toBe(0,);
        expect(fixtureGitOf({
          args: ['-C', result.repository, 'rev-parse', 'HEAD',],
          env: fixture.env,
        },),).toBe(fixture.commit,);
        expect(
          ownObjectCountOf(result.repository, fixture.env,),
        ).toBeLessThan(treeObjectCountOf(fixture.source, fixture.commit, fixture.env,),);
      },
    },),
    it({
      name: 'uses the stored objects only when the base names the same remote address and fetches the whole tree otherwise',
      fn: async () => {
        const targetRoot = await mkdtemp(join(ROOT, 'pwsh-store-target-',),);
        const target = await setupFixtureOf(targetRoot,);
        const otherRoot = await mkdtemp(join(ROOT, 'pwsh-store-other-',),);
        const other = await setupFixtureOf(otherRoot,);
        const matching = await runSetupInPwsh({
          caseName: 'matching',
          commit: target.commit,
          env: target.env,
          remoteUrl: target.source,
          root: target.root,
          storePath: target.store,
          storeUrl: target.source,
        },);
        const mismatched = await runSetupInPwsh({
          caseName: 'mismatched',
          commit: target.commit,
          env: target.env,
          remoteUrl: target.source,
          root: target.root,
          storePath: other.store,
          storeUrl: other.source,
        },);
        if ((matching.ran.status !== 0) || (mismatched.ran.status !== 0))
          throw new Error(`setup failed: ${matching.ran.stderr}\n${mismatched.ran.stderr}`,);
        expect(fixtureGitOf({
          args: ['-C', mismatched.repository, 'rev-parse', 'HEAD',],
          env: target.env,
        },),).toBe(target.commit,);
        const matchingOwn = ownObjectCountOf(matching.repository, target.env,);
        const mismatchedOwn = ownObjectCountOf(mismatched.repository, target.env,);
        expect(matchingOwn,).toBeLessThan(treeObjectCountOf(target.source, target.commit, target.env,),);
        expect(mismatchedOwn,).toBe(treeObjectCountOf(target.source, target.commit, target.env,),);
        expect(mismatchedOwn,).toBeGreaterThan(matchingOwn,);
      },
    },),
    it({
      name: 'works as today when the base holds no stored objects',
      fn: async () => {
        const root = await mkdtemp(join(ROOT, 'pwsh-store-missing-',),);
        const fixture = await setupFixtureOf(root,);
        const matching = await runSetupInPwsh({
          caseName: 'matching',
          commit: fixture.commit,
          env: fixture.env,
          remoteUrl: fixture.source,
          root: fixture.root,
          storePath: fixture.store,
          storeUrl: fixture.source,
        },);
        const missing = await runSetupInPwsh({
          caseName: 'missing',
          commit: fixture.commit,
          env: fixture.env,
          remoteUrl: fixture.source,
          root: fixture.root,
          storePath: join(fixture.root, 'missing-store.git',),
        },);
        if ((matching.ran.status !== 0) || (missing.ran.status !== 0))
          throw new Error(`setup failed: ${matching.ran.stderr}\n${missing.ran.stderr}`,);
        expect(fixtureGitOf({
          args: ['-C', missing.repository, 'rev-parse', 'HEAD',],
          env: fixture.env,
        },),).toBe(fixture.commit,);
        const tree = treeObjectCountOf(fixture.source, fixture.commit, fixture.env,);
        expect(ownObjectCountOf(matching.repository, fixture.env,),).toBeLessThan(tree,);
        expect(ownObjectCountOf(missing.repository, fixture.env,),).toBe(tree,);
      },
    },),
    it({
      name: 'never fails when the base store is damaged',
      fn: async () => {
        const root = await mkdtemp(join(ROOT, 'pwsh-store-damaged-',),);
        const fixture = await setupFixtureOf(root,);
        const healthy = await runSetupInPwsh({
          caseName: 'healthy',
          commit: fixture.commit,
          env: fixture.env,
          remoteUrl: fixture.source,
          root: fixture.root,
          storePath: fixture.store,
          storeUrl: fixture.source,
        },);
        await writeFile(join(fixture.store, 'shallow',), 'not a commit\n',);
        const damaged = await runSetupInPwsh({
          caseName: 'damaged',
          commit: fixture.commit,
          env: fixture.env,
          remoteUrl: fixture.source,
          root: fixture.root,
          storePath: fixture.store,
          storeUrl: fixture.source,
        },);
        if ((healthy.ran.status !== 0) || (damaged.ran.status !== 0))
          throw new Error(`setup failed: ${healthy.ran.stderr}\n${damaged.ran.stderr}`,);
        expect(fixtureGitOf({
          args: ['-C', damaged.repository, 'rev-parse', 'HEAD',],
          env: fixture.env,
        },),).toBe(fixture.commit,);
        const tree = treeObjectCountOf(fixture.source, fixture.commit, fixture.env,);
        expect(ownObjectCountOf(healthy.repository, fixture.env,),).toBeLessThan(tree,);
        expect(ownObjectCountOf(damaged.repository, fixture.env,),).toBe(tree,);
        const alternatesPath = join(damaged.repository, '.git', 'objects', 'info', 'alternates',);
        expect(existsSync(alternatesPath,),).toBe(false,);
      },
    },),
    it({
      name: 'retries without the store after a fetch with it fails',
      fn: async () => {
        const root = await mkdtemp(join(ROOT, 'pwsh-store-retry-',),);
        const fixture = await setupFixtureOf(root,);
        const wrapperFolder = join(fixture.root, 'git-wrapper',);
        await mkdir(wrapperFolder, { recursive: true, },);
        const wrapperPath = join(wrapperFolder, 'git',);
        const logPath = join(fixture.root, 'fetch-wrapper.log',);
        const failedPath = join(fixture.root, 'fetch-wrapper-failed',);
        const alternatesPath = join(fixture.root, 'retry', 'machine', 'repository', '.git', 'objects', 'info', 'alternates',);
        const wrapper = [
          `#!${process.execPath}`,
          "const { appendFileSync, existsSync, writeFileSync } = require('node:fs');",
          "const { spawnSync } = require('node:child_process');",
          'const args = process.argv.slice(2);',
          `if (args.includes('fetch')) {`,
          `  const withStore = existsSync(${JSON.stringify(alternatesPath,)});`,
          `  appendFileSync(${JSON.stringify(logPath,)}, withStore ? 'with-store\\n' : 'without-store\\n');`,
          `  if (withStore && !existsSync(${JSON.stringify(failedPath,)})) {`,
          `    writeFileSync(${JSON.stringify(failedPath,)}, 'failed\\n');`,
          '    process.exit(128);',
          '  }',
          '}',
          `const result = spawnSync(${JSON.stringify(standingGitProgram,)}, args, { stdio: 'inherit' });`,
          'process.exit(result.status ?? 1);',
          '',
        ].join('\n',);
        await writeFile(wrapperPath, wrapper, 'utf8',);
        await chmod(wrapperPath, 0o700,);
        const result = await runSetupInPwsh({
          caseName: 'retry',
          commit: fixture.commit,
          env: fixture.env,
          gitProgram: wrapperPath,
          remoteUrl: fixture.source,
          root: fixture.root,
          storePath: fixture.store,
          storeUrl: fixture.source,
        },);
        if (result.ran.status !== 0)
          throw new Error(`setup failed: ${result.ran.stderr}`,);
        expect(result.ran.status,).toBe(0,);
        expect(result.ran.stderr,).toContain(`mvm run-commit: fetch attempt 1 of ${String(RUN_COMMIT_FETCH_BOUNDS.attempts,)} failed`,);
        expect(await readFile(logPath, 'utf8',),).toBe('with-store\nwithout-store\n',);
        expect(fixtureGitOf({
          args: ['-C', result.repository, 'rev-parse', 'HEAD',],
          env: fixture.env,
        },),).toBe(fixture.commit,);
        expect(
          ownObjectCountOf(result.repository, fixture.env,),
        ).toBe(treeObjectCountOf(fixture.source, fixture.commit, fixture.env,),);
      },
    },),
  ],
},);
