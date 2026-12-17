#!/usr/bin/env node
/* oxlint-disable no-restricted-syntax/no-regex -- why-regex: fixed literal format or wording checked against known strings; input-bound: one line or a short completed output; backtracking-safety: linear patterns with no nested quantifiers. */
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Record how the IDE's picture changes, frame by frame, while a scroll or a held minimap drag runs.
//
// The IDE binary of the chosen profile runs in the repository's nested compositor over a disposable copy of a project.
// The compositor records its screen at a steady 60 Hz whether or not the application drew (`record DIR 60 bmp`), so a
// recorded frame equal to the one before it during the input means the picture did not move for that tick. This script
// sends the input, hashes every recorded frame, and prints how many frames in the input window changed or stayed
// identical, the longest run of identical frames, and every run. The pattern analysis is in cadence.ts (tested in
// cadence.test.ts); this file only drives the compositor.
//
// A debug build of the dependencies draws too slowly to keep the cadence, a release build keeps it: that pair is the
// positive control of this check. Read a difference only when it exceeds the spread of repeated runs of one build.
import { spawn } from 'node:child_process';
import { createConnection } from 'node:net';
import {
  mkdir,
  mkdtemp,
  open,
  readFile,
  readdir,
  realpath,
  rm,
  stat,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { homedir } from 'node:os';
import {
  join,
  resolve,
  sep
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  compositor,
  demandCurrentCompositor,
  endSession
} from './nested-compositor.ts';
import {
  analyzeCadence,
  formatCadenceReport,
  frameHash,
  inputWindow,
  recordFps
} from './cadence.ts';

/**
 The PRIVATE_GROUP_OTHER_BITS value used by this script.
 */
const PRIVATE_GROUP_OTHER_BITS = 0o077;
/**
 The VALUE_120_000 value used by this script.
 */
const VALUE_120_000 = 120_000;
/**
 The VALUE_300 value used by this script.
 */
const VALUE_300 = 300;
/**
 The VALUE_500 value used by this script.
 */
const VALUE_500 = 500;
/**
 The VALUE_3 value used by this script.
 */
const VALUE_3 = 3;
/**
 The VALUE_55 value used by this script.
 */
const VALUE_55 = 55;
/**
 The VALUE_700 value used by this script.
 */
const VALUE_700 = 700;

/**
 region arguments
 The task passes its arguments as usage_* variables; optional tuning comes from IDE_CADENCE_* variables.
 */
const scenario = process.env
  .usage_scenario;
if ((scenario !== 'scroll') && (scenario !== 'drag')) throw new Error(`scenario must be scroll or drag, not ${  String(scenario)}`);
/**
 The profile value.
 */
const profile = process.env
  .usage_profile
  ?? 'debug';
if ((profile !== 'debug') && (profile !== 'release')) throw new Error(`profile must be debug or release, not ${  profile}`);
/**
 The size value.
 */
const size = process.env
  .usage_size
  ?? '1100x660';
if (!/^[1-9][0-9]*x[1-9][0-9]*$/u.test(size)) throw new Error('size must be WIDTHxHEIGHT');
/**
 The anonymous value.
 */
const [widthText = '', heightText = ''] = size.split('x');
/**
 The width value.
 */
const width = Number(widthText);
/**
 The height value.
 */
const height = Number(heightText);
/**
 The whole function.

 @returns The whole result.
 */
function whole({
  name,
  text,
  minimum = 1
}: {
  readonly name: string;
  readonly text: string;
  readonly minimum?: number
}): number {
  /**
   The value value.
   */
  const value = Number(text);
  if ((!Number.isInteger(value)) || (value < minimum)) throw new Error(`${name  } must be a whole number of at least ${
     String(minimum)
     }, not ${
     text}`);
  return value;
}
/**
 The steps value.
 */
const steps = whole({
  name: 'steps',
  text: process.env
    .usage_steps
    ?? '120'
});
/**
 The step ms value.
 */
const stepMs = whole({
  name: 'IDE_CADENCE_STEP_MS',
  text: process.env
    .IDE_CADENCE_STEP_MS
    ?? '16'
});
/**
 The settle ms value.
 */
const settleMs = whole({
  name: 'IDE_CADENCE_SETTLE',
  text: process.env
    .IDE_CADENCE_SETTLE
    ?? '10000',
  minimum: 0
});
/**
 The pointer grabs the minimap viewport box 55 pixels from the right edge, inside the strip the minimap fills.
 */
const grab = whole({
  name: 'IDE_CADENCE_GRAB',
  text: process.env
    .IDE_CADENCE_GRAB
    ?? '60',
  minimum: 0
});
/**
 The drag end value.
 */
const dragEnd = Math.min(
  grab + whole({
    name: 'IDE_CADENCE_DISTANCE',
    text: process.env
      .IDE_CADENCE_DISTANCE
      ?? '400'
  }),
  height - 1
);
/**
 The scroll delta value.
 */
const scrollDelta = whole({
  name: 'IDE_CADENCE_SCROLL',
  text: process.env
    .IDE_CADENCE_SCROLL
    ?? '3000'
});
if ((!process.env
  .usage_project) || (!process.env
    .usage_file)) throw new Error('Name the project directory and the file in it');
// endregion

/**
 region disposable inputs
 As inspect:native: language servers run confined and cannot write into the project, and a directory below the
 agent scratch root is required so that a session never points real servers at a real project.
 */
const disposableRoot = join(
  homedir(),
  'temp',
  'agent'
);
(await mkdir(
  disposableRoot,
  { recursive: true }
));
/**
 The project value.
 */
const project = (await realpath(process.env
  .usage_project));
if (!project.startsWith((await realpath(disposableRoot)) + sep)) throw new Error(`The project must be a disposable directory below ${  disposableRoot}`);
/**
 The source file value.
 */
const sourceFile = (await realpath(resolve(
  project,
  process.env
    .usage_file
)));
if (!sourceFile.startsWith(project + sep)) throw new Error('The file must be inside the project');
/**
 The binary value.
 */
const binary = resolve(
  'target',
  profile,
  'monochromatic-ide'
);
if (!(await pathExists(binary))) throw new Error(`Missing ${  binary
   }; the inspect:cadence task builds it`);
await demandCurrentCompositor();
/**
 The private root value.
 */
const privateRoot = join(
  homedir(),
  'temp',
  'agent'
);
(await mkdir(
  privateRoot,
  {
    recursive: true,
    mode: 0o700
  }
));
if (((await stat(privateRoot))
  .mode
  & PRIVATE_GROUP_OTHER_BITS) !== 0) throw new Error(`Scratch root must exclude group and other permissions: ${  privateRoot}`);
/**
 The artifact value.
 */
const artifact = (await mkdtemp(join(
  privateRoot,
  'ide-cadence-'
)));
for (const name of [
  'config',
  'cache',
  'data'
]) (await mkdir(join(
  artifact,
  name
)));
/**
 The font config value.
 */
const fontConfig = join(
  artifact,
  'fonts.conf'
);
(await writeFile(
  fontConfig,
  '<fontconfig><dir>/usr/share/fonts</dir><cachedir prefix="xdg">fontconfig</cachedir></fontconfig>'
));
/**
 The socket value.
 */
const socket = join(
  artifact,
  'nws.sock'
);
/**
 The frames directory value.
 */
const framesDirectory = join(
  artifact,
  'frames'
);
// endregion

/**
 region session
 
@param line - The line argument.
 
 @returns The control result.
 */
function control(line: string): Promise<string> {
  return new Promise(function resolveReplyCallback(
    _resolve,
    reject
  ) {
  /**
   The connection value.
   */
    const connection = createConnection(socket);
  /**
   The reply value.
   */
    let reply = '';
    connection.on(
      'error',
      reject
    );
    connection.on(
      'close',
      function valueCallback() {  reject(new Error(`closed without a reply to ${  line}`)); }
    );
    connection.on(
      'data',
      function chunkCallback(chunk) {
        reply += chunk.toString();
        if (reply.includes('\n')) {
          connection.end();
          _resolve(reply.trim());
        }
      }
    );
    connection.write(`${line  }\n`);
  });
}
/**
 The log value.
 */
const log = await open(
  join(
    artifact,
    'run.log'
  ),
  'w'
);
/**
 The environment value.
 */
const environment = {
  ...process.env,
  HELIX_RUNTIME: resolve(
    'target',
    profile,
    'runtime'
  ),
  SLINT_BACKEND: 'winit',
  RUST_LOG: process.env
    .RUST_LOG
    ?? 'warn',
  FONTCONFIG_FILE: fontConfig,
  XDG_CONFIG_HOME: join(
    artifact,
    'config'
  ),
  XDG_CACHE_HOME: join(
    artifact,
    'cache'
  ),
  XDG_DATA_HOME: join(
    artifact,
    'data'
  ),
};
/**
 The host value.
 */
const host = spawn(
  compositor,
  [
    '--socket',
    socket,
    '--size',
    size,
    '--scale',
    '1',
    '--color-scheme',
    'dark',
    '--',
    binary,
    project,
    '--file',
    sourceFile
  ],
  {
    env: environment,
    stdio: [
      'ignore',
      log.fd,
      log.fd
    ]
  }
);
/**
 The exited value.
 */
const exited = new Promise(function doneCallback(_resolve) {
  host.on(
    'exit',
    _resolve
  );
});
/**
 What the compositor reported and when, collected while the input runs and read by the report.
 */
type CadenceRun = {
  readonly record: string;
  readonly command: string;
  readonly commandReply: string;
  readonly inputMs: number;
  readonly offsetMs: number;
  readonly recordStop: string;
};
/**
 The run value.
 */
let run: CadenceRun | undefined;
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose]() {

      await endSession({
        ask: function askValue() { return control('quit'); },
        exited,
        kill: function killSignal(signal) { host.kill(signal); },
        leftovers: {
          compositorProcess: host.pid,
          application: binary,
          project
        },
      });
      await log.close();

    }
  };

  /**
   The deadline value.
   */
  const deadline = Date.now() + VALUE_120_000;
  /**
   The failure value.
   */
  let failure = 'the control socket has not answered yet';
  while (true) {
    if ((await pathExists(socket))) {
      try {
        if ((await control('ping')).startsWith('ok')) break;
        failure = 'the compositor answered its ping without ok';
      } catch (error) {
        // A compositor killed while it starts closes its socket instead of answering, which is not a slow compositor.
        failure = Error.isError(error,) ? error.message : String(error);
      }
    }
    if (Date.now() > deadline) throw new Error(`The compositor never answered ping: ${  failure}`);
    if (host.exitCode !== null) throw new Error(`The compositor ended early; read ${  join(
      artifact,
      'run.log'
    )}`);
    await wait(VALUE_300);
  }
  await wait(settleMs);
  await control(`screenshot ${  join(
    artifact,
    'before.png'
  )}`);
  /**
   The record value.
   */
  const record = await control(`record ${  framesDirectory
     } ${
     String(recordFps)
     } bmp`);
  /**
   The record started at value.
   */
  const recordStartedAt = Date.now();
  await wait(VALUE_500);
  /**
   The command value.
   */
  const command = scenario === 'scroll'
    ? `scroll ${  String(Math.round(width / VALUE_3))
       } ${
       String(Math.round(height / 2))
       } 0 ${
       String(scrollDelta)
       } steps=${
       String(steps)
       } step-ms=${
       String(stepMs)}`
    : `drag ${  String(width - VALUE_55)
       } ${
       String(grab)
       } ${
       String(width - VALUE_55)
       } ${
       String(dragEnd)
       } left steps=${
       String(steps)
       } step-ms=${
       String(stepMs)}`;
  /**
   The sent at value.
   */
  const sentAt = Date.now();
  /**
   The command reply value.
   */
  const commandReply = await control(command);
  /**
   The input ms value.
   */
  const inputMs = Date.now() - sentAt;
  /**
   The offset ms value.
   */
  const offsetMs = sentAt - recordStartedAt;
  await wait(VALUE_700);
  /**
   The record stop value.
   */
  const recordStop = await control('record stop');
  run = {
    record,
    command,
    commandReply,
    inputMs,
    offsetMs,
    recordStop
  };
  await control(`screenshot ${  join(
    artifact,
    'after.png'
  )}`);

}
// endregion

// region report
// The try block above assigns the run; a failure inside it ends the script before this point.
if (run === undefined) throw new Error('The compositor session ended without a recorded run');
/**
 The names value.
 */
const names = (await readdir(framesDirectory))
  .filter(function filterName(name) { return name.endsWith('.bmp'); })
  .toSorted();
/**
 The hashes value.
 */
const hashes = await Promise.all(names.map(async function mapName(name) {
  return frameHash(
    (await readFile(join(
      framesDirectory,
      name
    ))),
  );
}));
/**
 The window value.
 */
const window = inputWindow({
  offsetMs: run.offsetMs,
  inputMs: run.inputMs
});
/**
 The cadence value.
 */
const cadence = analyzeCadence({
  hashes,
  window
});
if (!process.env
  .IDE_CADENCE_KEEP_FRAMES) (await rm(
    framesDirectory,
    {
      recursive: true,
      force: true
    }
  ));
(await writeFile(
  join(
    artifact,
    'hashes.json'
  ),
  JSON.stringify(hashes)
));
/**
 The report value.
 */
const report = formatCadenceReport({
  hashes,
  cadence,
  run: {
    scenario,
    profile,
    size,
    sourceFile,
    command: run.command,
    commandReply: run.commandReply,
    inputMs: run.inputMs,
    record: run.record,
    recordStop: run.recordStop,
    artifact,
    failureLog: join(
      artifact,
      'run.log'
    ),
  },
});
for (const line of report) console.log(line);
// endregion
/* oxlint-enable eslint/no-await-in-loop */
/* oxlint-enable no-restricted-syntax/no-regex */
