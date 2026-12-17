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
import { profile, size, VALUE_120_000, VALUE_300, settleMs, VALUE_500, scenario, width, VALUE_3, height, scrollDelta, steps, stepMs, VALUE_55, grab, dragEnd, VALUE_700 } from './inspect-cadence.arguments.ts';
import { socket, artifact, fontConfig, binary, project, sourceFile, framesDirectory } from './inspect-cadence.disposable-inputs.ts';

/**
/**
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
