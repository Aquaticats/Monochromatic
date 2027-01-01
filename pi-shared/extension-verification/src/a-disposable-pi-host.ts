/**
 Starting and reading one throwaway Pi host for a gated verification.

 A plugin that checks its built extension in a real Pi process starts that host
 in a throwaway home, gives it the files the verification needs, closes standard
 input so RPC mode exits on its own, and reads the JSON lines its probe writes to
 standard error. This module holds what those runs share; each plugin states its
 own home folder name, the files it writes into the home, its probe marker, and
 how it reads one probe record.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  open,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Constants

/**
 Wall-clock bound for one disposable host run.
 */
const HOST_TIMEOUT_MS = 120_000;

//endregion Constants

//region Types

/**
 One throwaway home a disposable Pi host runs in.
 */
export type DisposablePiHome = {
  /**
   Throwaway root holding the home and agent directory, removed afterwards.
   */
  readonly root: string;
  /**
   Home the host process sees.
   */
  readonly home: string;
  /**
   Agent directory the host reads settings and models from.
   */
  readonly agentDir: string;
};

/**
 Output one disposable host run produced.
 */
export type HostRun = {
  /**
   Everything the host wrote to stdout.
   */
  readonly stdout: string;
  /**
   Everything the host wrote to stderr.
   */
  readonly stderr: string;
};

/**
 One file name and the content its fixture writes into the agent directory.
 */
type NamedFileContent = readonly [
  name: string,
  content: string,
];

/**
 Outcome of parsing one stderr line.
 */
type LineParse = {
  /**
   Parsed record, when the line was JSON.
   */
  readonly record?: unknown;
  /**
   Text of the parse failure, when the line was not JSON.
   */
  readonly malformed?: string;
};

//endregion Types

//region Host setup

/**
 Resolve the installed pi CLI entry from the package's own bin metadata layout.

 @returns absolute path of pi's bundled CLI script

 @example
 ```typescript
 piCliPath(); // '/.../pi-coding-agent/dist/bundle/cli.js'
 ```
 */
export function piCliPath(): string {
  /**
   Package entry the resolver reports, which sits beside the bundled CLI.
   */
  const packageEntry = fileURLToPath(import.meta.resolve('@earendil-works/pi-coding-agent'),);
  return join(
    dirname(packageEntry,),
    'bundle',
    'cli.js',
  );
}

/**
 Environment a disposable host starts with: only the throwaway home on disk,
 offline flags, no telemetry or credential names, and the inherited search path.

 @param home - throwaway home this run owns

 @param agentDir - agent directory inside the throwaway home

 @returns the child environment map

 @example
 ```typescript
 disposableHostEnvironment({ home: host.home, agentDir: host.agentDir });
 ```
 */
export function disposableHostEnvironment(
  {
    home,
    agentDir,
  }: {
    readonly home: string;
    readonly agentDir: string;
  },
): NodeJS.ProcessEnv {
  return {
    PATH: process.env
      .PATH
      ?? '',
    HOME: home,
    PI_CODING_AGENT_DIR: agentDir,
    PI_OFFLINE: '1',
    PI_TELEMETRY: '0',
    PI_SKIP_VERSION_CHECK: '1',
  };
}

/**
 Create one throwaway home with an agent directory holding the fixture files.

 @param prefix - name prefix of the throwaway root, saying which verification made it

 @param files - file names and contents written into the agent directory

 @returns the root to delete afterwards, the home, and the agent directory

 @example
 ```typescript
 const host = await createDisposableHome({
   prefix: 'pi-example-host-',
   files: { 'models.json': '{"providers":{}}\n' },
 });
 ```
 */
export async function createDisposableHome(
  {
    prefix,
    files,
  }: {
    readonly prefix: string;
    readonly files: Readonly<Record<string, string>>;
  },
): Promise<DisposablePiHome> {
  /**
   Throwaway root holding everything this run writes, owned from creation so
   failed setup removes it.
   */
  const directory = await usingTempDirectory({ prefix, },);
  /**
   Owned disposables, disarmed once setup succeeds because the caller removes
   the root by path.
   */
  await using cleanup = new AsyncDisposableStack();
  cleanup.use(directory,);
  /**
   Home the host process sees.
   */
  const home = join(
    directory.path,
    'home',
  );
  /**
   Agent directory the host reads settings and models from.
   */
  const agentDir = join(
    home,
    '.pi',
    'agent',
  );
  await mkdir(
    agentDir,
    { recursive: true, },
  );
  await Promise.all(Object.entries(files,)
    .map(function writeFileIntoAgentDirectory(
      [
        name,
        content,
      ]: NamedFileContent,
    ) {
      return writeFile(
        join(
          agentDir,
          name,
        ),
        content,
        'utf8',
      );
    },),);
  cleanup.move();
  return {
    root: directory.path,
    home,
    agentDir,
  };
}

/**
 Delete a throwaway root, ignoring a directory that is already gone.

 @param root - directory to remove

 @example
 ```typescript
 await removeDisposableHome({ root });
 ```
 */
export async function removeDisposableHome(
  {
    root,
  }: {
    readonly root: string;
  },
): Promise<void> {
  await rm(
    root,
    {
      recursive: true,
      force: true,
    },
  );
}

//endregion Host setup

//region Probe output parsing

/**
 Parse one stderr line, keeping the failure text instead of discarding it.

 @param line - one line of host stderr

 @returns the parsed record, or the reason the line was not JSON

 @example
 ```typescript
 parseJsonLine({ line: '{}' }); // { record: {} }
 ```
 */
function parseJsonLine({ line, }: { readonly line: string; },): LineParse {
  try {
    return { record: JSON.parse(line,) as unknown, };
  } catch (error) {
    return { malformed: caughtValueText(error,), };
  }
}

/**
 Read the probe records a host run reported.

 @param stderr - everything the host wrote to stderr

 @param marker - text every probe record line carries, which picks the lines to parse

 @param isSnapshot - guard saying whether a parsed JSON value is one probe record

 @returns the plugin's probe records in emission order

 @example
 ```typescript
 readProbeSnapshots({ stderr: run.stderr, marker: PROBE_MARKER, isSnapshot });
 ```
 */
export function readProbeSnapshots<TSnapshot,>(
  {
    stderr,
    marker,
    isSnapshot,
  }: {
    readonly stderr: string;
    readonly marker: string;
    readonly isSnapshot: (value: unknown) => value is TSnapshot;
  },
): TSnapshot[] {
  /**
   Probe records collected so far.
   */
  const snapshots: TSnapshot[] = [];
  for (const line of stderr.split('\n',)) {
    if (!line.includes(marker,))
      continue;
    /**
     Parse outcome for this line.
     */
    const parsed = parseJsonLine({ line, },);
    if (parsed.malformed !== undefined)
      continue;
    if (isSnapshot(parsed.record,))
      snapshots.push(parsed.record,);
  }
  return snapshots;
}

//endregion Probe output parsing

//region Host run

/**
 Run one disposable pi host with its stdin closed.

 Closing stdin is what makes RPC mode start a session and then exit on its own, since an
 idle pipe would hold the host open until the watchdog fired.

 Both output streams go to files, not pipes. A host that exits while a pipe is full loses what
 it had not written yet, and a probe record of a whole model catalog is larger than a pipe:
 one CI run of 2026-12-31 ended in the middle of the second record.

 @param args - pi CLI arguments following the node executable

 @param cwd - directory the host runs in

 @param env - environment the host sees

 @returns everything the host wrote to both streams

 @example
 ```typescript
 await runDisposableHost({ args, cwd, env });
 ```
 */
export async function runDisposableHost(
  {
    args,
    cwd,
    env,
  }: {
    readonly args: readonly string[];
    readonly cwd: string;
    readonly env: NodeJS.ProcessEnv;
  },
): Promise<HostRun> {
  /**
   Folder of the two output files, removed when this run ends.
   */
  await using directory = await usingTempDirectory({ prefix: 'pi-host-output-', },);
  /**
   File standard output goes to.
   */
  const stdoutPath = join(
    directory.path,
    'stdout.txt',
  );
  /**
   File standard error goes to.
   */
  const stderrPath = join(
    directory.path,
    'stderr.txt',
  );
  {
    /**
     Standard output's open file, closed once the host has ended.
     */
    await using stdoutFile = await open(
      stdoutPath,
      'w',
    );
    /**
     Standard error's open file, closed once the host has ended.
     */
    await using stderrFile = await open(
      stderrPath,
      'w',
    );
    /**
     Host child process, killed by the watchdog signal when it overruns.
     */
    const child = spawn(
      process.execPath,
      args,
      {
        cwd,
        env,
        signal: AbortSignal.timeout(HOST_TIMEOUT_MS,),
        stdio: [
          'pipe',
          stdoutFile.fd,
          stderrFile.fd,
        ],
      },
    );
    /**
     End of the host, asked for before standard input closes so it cannot be missed.
     */
    const closed = once(
      child,
      'close',
    );
    child.stdin
      ?.end();
    await closed;
  }
  /**
   Both files, complete because the host has ended.
   */
  const [stdout, stderr,] = await Promise.all([
    readFile(
      stdoutPath,
      'utf8',
    ),
    readFile(
      stderrPath,
      'utf8',
    ),
  ],);
  return {
    stdout,
    stderr,
  };
}

//endregion Host run
