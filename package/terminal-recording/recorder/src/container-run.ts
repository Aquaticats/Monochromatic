/**
 Running one scenario inside the recording container.

 The recorder's own Node process runs inside the container, so the
 pseudo-terminal, the shell and asciinema share one boundary. `node-pty`
spawns asciinema with a real pseudo-terminal (never `--headless`), asciinema
records the shell, and scenario keys travel through the outer pseudo-terminal
into asciinema's input.
 */

import {
  environmentWithoutGithubToken,
} from './child-environment.ts';
import {
  checkContainerRequirements,
} from './container-requirement-probe.ts';
import { RecordingEnvironmentError, } from './errors.ts';
import {
  INVENTED_IDENTITY,
} from './environment-arguments.ts';
import {
  placeInstalledHomePackage,
} from './installed-home-package.ts';
import {
  driveScenario,
} from './pty-driver.ts';
import {
  writeCaptionToRecordedTerminal,
} from './recorded-terminal.ts';
import {
  recordedShellOf,
} from './recorded-shell.ts';
import {
  placeScenarioSampleFiles,
  type ResolvedScenarioSampleFile,
} from './sample-files.ts';
import type {
  PtyDisposable,
  PtyExit,
  PtyLike,
  PtySpawner,
} from './pty-types.ts';
import {
  scenarioColumns,
  scenarioRows,
} from './scenario-dimensions.ts';
import type { Scenario, } from './scenario.ts';

/**
 The asciinema release binary inside the recording image.

 Locked to 3.2.1 with its release archive checksum by `chromapm.lock.json`
 (`doc/audit/tech-asciinema-vet-2026-12-21.md`, "Result and conditions").
 */
export const ASCIINEMA_PROGRAM = '/usr/local/bin/asciinema';

/**
 Shell asciinema records, with startup files off so the host's shell
 configuration never reaches the recording.

 `-i` makes it interactive so it prints the invented prompt.
 */
/**
 Shell entry of the default bash shell, used for the exported command below.
 */
const BASH_SHELL = recordedShellOf('bash',);
/**
 Shell command asciinema records for a scenario that names no shell.
 */
export const RECORDED_SHELL_COMMAND: string = BASH_SHELL.command;

/**
 Environment variables asciinema captures into the cast header.

 Only invented variables are captured, never the host's environment
 (`--capture-env` vet condition); `RECORDING_IMAGE` records which image the
 recording used.
 */
export const CAPTURED_ENVIRONMENT_VARIABLES = [
  'RECORDING_IMAGE',
  'SHELL',
  'TERM',
  'USER',
] as const;

/**
 Terminal surface returned by `node-pty`'s spawn function.
 */
type NodePtyTerminal = {
  readonly pid: number;
  readonly write: (data: string) => void;
  readonly kill: (signal?: string) => void;
  readonly resize: (
    cols: number,
    rows: number
  ) => void;
  readonly onData: (listener: (data: string) => void) => PtyDisposable;
  readonly onExit: (
    listener: (event: NodePtyExit) => void,
  ) => PtyDisposable;
};

/**
 Exit event shape `node-pty` delivers to its listener.
 */
type NodePtyExit = {
  readonly exitCode: number;
  readonly signal?: number;
};

/**
 `node-pty` module surface the in-container entry needs.
 */
type NodePtyModule = {
  readonly spawn: (
    file: string,
    args: string[],
    options: {
      readonly name: string;
      readonly cols: number;
      readonly rows: number;
      readonly cwd: string;
      readonly env: Record<string, string>;
    },
  ) => NodePtyTerminal;
};

/**
 Whether a dynamically imported module exposes `node-pty`'s `spawn`.

 @param value - loaded module namespace

 @returns whether the value can be used as {@link NodePtyModule}
 */
function isNodePtyModule(value: unknown,): value is NodePtyModule {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('spawn' in value)
    && ((typeof value.spawn) === 'function');
}

/**
 Loads `node-pty` at run time, inside the recording container.

 The host CLI never imports it at module load, so building or scanning casts
 on the host does not need the native module; the recording image provides
 `node-pty` 1.1.0 at `/recording/node_modules/node-pty` for the in-container entry.

 @returns the loaded module narrowed to {@link NodePtyModule}

 @throws RecordingEnvironmentError when the module has no spawn function
 */
async function loadNodePty(): Promise<NodePtyModule> {
  /**
   Module name kept in a variable so TypeScript does not require the optional
   package on non-Linux installs.
   */
  const nodePtyModuleName = 'node-pty';
  /**
   Loaded module namespace before narrowing.
   */
  const loaded: unknown = await import(nodePtyModuleName,);
  if (!isNodePtyModule(loaded,)) {
    throw new RecordingEnvironmentError(
      'the node-pty package has no spawn function; expected node-pty 1.1.0',
    );
  }
  return loaded;
}

/**
 Builds the asciinema argument list for one scenario.

 Kept pure so tests check the vet conditions without starting a container:
 non-headless recording, fixed window size, invented captured environment and
 the exit status returned to the caller.

 @param scenario - validated scenario deciding size and title
 
 @param castPath - cast output path inside the container

 @returns arguments after the asciinema program name

 @example
 ```ts
 const args = buildAsciinemaArguments({ scenario, castPath: '/recording/output/demo.cast' });
 ```
 */
export function buildAsciinemaArguments({
  scenario,
  castPath,
}: {
  readonly scenario: Scenario;
  readonly castPath: string;
},): readonly string[] {
  /**
   Shell entry chosen by the scenario, bash when the field is absent.
   */
  const recordedShell = recordedShellOf(scenario.shell,);
  return [
    'rec',
    '--overwrite',
    '--quiet',
    '--window-size',
    `${String(scenarioColumns(scenario,),)}x${String(scenarioRows(scenario,),)}`,
    '--command',
    recordedShell.command,
    '--capture-env',
    CAPTURED_ENVIRONMENT_VARIABLES.join(',',),
    '--title',
    scenario.title,
    '--return',
    castPath,
  ];
}

/**
 Reads the current environment as string entries.

 @param environment - process environment to copy

 @returns environment pairs with string values only

 @example
 ```ts
 const env = stringEnvironmentOf(process.env);
 ```
 */
export function stringEnvironmentOf(
  environment: NodeJS.ProcessEnv,
): Record<string, string> {
  /**
   Copied environment entries with string values.
   */
  const result: Record<string, string> = {};
  for (const [key, value,] of Object.entries(environment,)) {
    if ((typeof value) === 'string')
      result[key] = value;
  }
  return result;
}

/**
 Creates the `node-pty` spawner used inside the container.

 @returns a {@link PtySpawner} backed by `node-pty` 1.1.0

 @throws RecordingEnvironmentError on a platform other than Linux x64, which
   the `node-pty` vet excludes

 @example
 ```ts
 const spawnPty = createNodePtySpawner();
 const pty = await spawnPty(options);
 ```
 */
export function createNodePtySpawner(): PtySpawner {
  return async function spawnWithNodePty(options,): Promise<PtyLike> {
    if ((process.platform !== 'linux') || (process.arch !== 'x64')) {
      throw new RecordingEnvironmentError(
        `node-pty is approved only on Linux x64; this host is ${process.platform} ${process.arch}`,
      );
    }
    /**
     Loaded node-pty module.
     */
    const nodePty = await loadNodePty();
    /**
     Native pseudo-terminal handle created by node-pty.
     */
    const terminal = nodePty.spawn(
      options.command,
      [...options.args,],
      {
        name: 'xterm-256color',
        cols: options.cols,
        rows: options.rows,
        cwd: options.cwd,
        env: environmentWithoutGithubToken(options.env,),
      },
    );
    return {
      pid: terminal.pid,
      write(data,): void {
        terminal.write(data,);
      },
      kill(signal,): void {
        terminal.kill(signal,);
      },
      resize(
        cols,
        rows,
      ): void {
        terminal.resize(
          cols,
          rows,
        );
      },
      onData(listener,): PtyDisposable {
        return terminal.onData(listener,);
      },
      onExit(listener,): PtyDisposable {
        return terminal.onExit(function onTerminalExit(event,): void {
          /**
           Exit event mapped to this package's shape.
           */
          const mapped: {
            exitCode: number;
            signal?: number;
          } = {
            exitCode: event.exitCode,
            ...(((typeof event.signal) === 'number') && (event.signal !== 0))
              ? { signal: event.signal, }
              : {},
          };
          listener(mapped,);
        },);
      },
    };
  };
}

/**
 Runs one scenario with asciinema over a real pseudo-terminal inside the
 recording container.

 @param scenario - validated scenario to type
 
 @param castPath - cast output path inside the container

 @param sampleFiles - sample files placed in the invented home before recording

 @param inputDirectory - staged input folder holding an installed home package, when present

 @returns the exit event of the recorded program

 @throws ScenarioStepError when a step fails
 
 @throws RecordingEnvironmentError when the platform or `node-pty` is unusable

 @example
 ```ts
 const exit = await runScenarioInContainer({ scenario, castPath: '/recording/output/demo.cast' });
 ```
 */
export async function runScenarioInContainer({
  scenario,
  castPath,
  sampleFiles = [],
  inputDirectory,
}: {
  readonly scenario: Scenario;
  readonly castPath: string;
  readonly sampleFiles?: readonly ResolvedScenarioSampleFile[];
  readonly inputDirectory?: string;
},): Promise<PtyExit> {
  if (scenario.container !== undefined) {
    await checkContainerRequirements({ requirements: scenario.container, },);
  }
  if (inputDirectory !== undefined) {
    await placeInstalledHomePackage({
      inputDirectory,
      homeDirectory: INVENTED_IDENTITY.home,
    },);
  }
  await placeScenarioSampleFiles({
    homeDirectory: INVENTED_IDENTITY.home,
    files: sampleFiles,
  },);
  /**
   Spawner backed by node-pty.
   */
  const spawnPty = createNodePtySpawner();
  /**
   Pseudo-terminal running asciinema with the shell inside it.
   */
  const pty = await spawnPty({
    command: ASCIINEMA_PROGRAM,
    args: buildAsciinemaArguments({
      scenario,
      castPath,
    },),
    cwd: INVENTED_IDENTITY.home,
    env: stringEnvironmentOf(environmentWithoutGithubToken(process.env,),),
    cols: scenarioColumns(scenario,),
    rows: scenarioRows(scenario,),
  },);
  return await driveScenario({
    scenario,
    pty,
    async writeCaption(line,): Promise<void> {
      await writeCaptionToRecordedTerminal({
        ...pty.pid === undefined ? {} : { rootPid: pty.pid, },
        line,
      },);
    },
  },);
}
