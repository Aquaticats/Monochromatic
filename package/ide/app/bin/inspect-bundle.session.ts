/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// session for inspect-bundle.
import {
  compositor,
  demandCurrentCompositor,
  quietReply,
  silentFor
} from './nested-compositor.ts';
import { join } from 'node:path';
import {
  mkdir,
  readFile,
  writeFile
} from 'node:fs/promises';
import { spawn } from 'node:child_process';
import { withoutColourSequences } from './language-log-records.ts';
import { once } from 'node:events';
import { createConnection } from 'node:net';
import { setTimeout as wait } from 'node:timers/promises';
import {
  MINIMUM_DRAWN_SAMPLED_COLORS,
  sampledColors
} from './png-sampled-colors.ts';
import {
  demand,
  artifact,
  VALUE_2_000,
  VALUE_5_000,
  VALUE_120_000,
  VALUE_60_000,
  VALUE_50,
  VALUE_240,
  VALUE_250,
  VALUE_300
} from './inspect-bundle.setup.ts';
import {
  type SessionResult,
  settledOnSyntax,
  sweep
} from './inspect-bundle.sweep-and-settle.ts';
import { caughtValueText } from '../../../caught-value/core/src/index.ts';
/**
 The session function.

 @returns The session result.

 @internal
 */
export async function session({
  name,
  application,
  cache,
  config,
  settled = settledOnSyntax
}: {
  readonly name: string;
  readonly application: string;
  readonly cache: string;
  readonly config: string;
  readonly settled?: (text: string) => boolean;
}): Promise<SessionResult> {
  demand({
    condition: (process.env
      .WAYLAND_DISPLAY
      !== undefined) && (process.env
        .WAYLAND_DISPLAY
        !== ''),
    message: 'a Wayland session is needed to host the nested compositor'
  });
  await demandCurrentCompositor();
  /**
   The directory value.
   */
  const directory = join(
    artifact,
    name
  );
  /**
   The project value.
   */
  const project = join(
    directory,
    'project'
  );
  for (const part of [
    'data',
    'project'
  ]) (await mkdir(
    join(
      directory,
      part
    ),
    { recursive: true }
  ));
  (await mkdir(
    cache,
    { recursive: true }
  ));
  (await mkdir(
    config,
    { recursive: true }
  ));
  // SQL has a bundled grammar and no configured language server, so nothing but the application starts.
  (await writeFile(
    join(
      project,
      'fixture.sql'
    ),
    [
      '-- A comment, a keyword, a string, and a number.',
      "select 'cat' as name, 42 as answer from pets where name = 'cat';",
      ''
    ].join('\n')
  ));
/**
   Nothing may point at the source tree: no runtime variable, no Cargo variable, private XDG homes.
   */
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    XDG_CONFIG_HOME: config,
    XDG_CACHE_HOME: cache,
    XDG_DATA_HOME: join(
      directory,
      'data'
    )
  };
  for (const key of [
    'HELIX_RUNTIME',
    'CARGO_MANIFEST_DIR',
    'SLINT_BACKEND',
    'SLINT_SCALE_FACTOR',
    'RUST_LOG'
  ]) {
    Reflect.deleteProperty(
      env,
      key
    );
  }
  /**
   The socket value.
   */
  const socket = join(
    directory,
    'control.sock'
  );
  /**
   The started value.
   */
  const started = performance.now();
/**
   RUST_LOG asks the application for the debug records these checks read (a build whose default level is lower
   shows them only through it); it is set for the application alone, because the compositor reads it too.
   */
  const hosted = [
    '/usr/bin/env',
    'RUST_LOG=ide_app=debug,monochromatic_ide=debug',
    application,
    project,
    '--file',
    'fixture.sql'
  ];
  /**
   The child value.
   */
  const child = spawn(
    compositor,
    [
      '--socket',
      socket,
      '--size',
      '1100x660',
      '--color-scheme',
      'dark',
      '--',
      ...hosted
    ],
    {
      cwd: '/',
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe'
      ]
    }
  );
  /**
   The chunks value.
   */
  const chunks: Buffer[] = [];
  child.stdout
    .on(
    'data',
    function chunkCallback(chunk: Buffer) { chunks.push(chunk); }
    );
  child.stderr
    .on(
    'data',
    function chunkCallback(chunk: Buffer) { chunks.push(chunk); }
    );
  /**
   The output value.
   
   @returns The output result.
   */
  function output(): string {
    return withoutColourSequences(Buffer.concat(chunks)
      .toString());
  }
  /**
   The exited value.
   */
  const exited = once(
    child,
    'exit'
  );
  /**
   The control value.
   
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
    // A compositor that is going away may close the connection without a reply; that must not hang the check.
      connection.on(
        'close',
        function valueCallback() {  reject(new Error(`the compositor closed the control connection without replying to ${  line}`)); }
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
  const log = join(
    directory,
    'session.log'
  );
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose](): Promise<void> {

    // A failed session is asked to quit first and stopped by a signal only when that does not end it.
        if ((child.exitCode === null) && (child.signalCode === null)) {
/**
       A compositor already going away may close its socket instead of replying, so the reply is bounded too.
       */
          const asked = await Promise.race([
            quietReply(function valueCallback() { return control('quit'); }),
            silentFor(VALUE_2_000)
          ]);
      /**
       The force value.
       */
          const force = setTimeout(
            function valueCallback() { child.kill('SIGKILL'); },
            asked === 'ok' ? VALUE_5_000 : 0
          );
          await exited;
          clearTimeout(force);
        }
        (await writeFile(
          log,
          output()
        ));
    /**
     The left value.
     */
        const left = await sweep({
          compositorProcess: child.pid,
          application,
          project
        });
        if (left.length > 0) console.error(`Removed what the session left behind: ${  left.join('; ')}`);
  
      }
    };

/**
     The compositor's own start (its EGL setup) took 37 s at a host load of 77 on 2026-10-06, and it starts the
     application only after that; the application's 60 s count from the compositor's first control reply.
     */
    const compositorDeadline = performance.now() + VALUE_120_000;
    /**
     The failure value.
     */
    let failure: string | undefined;
    for (;;) {
      try {
        if ((await control('ping')).startsWith('ok')) break;
        failure = 'the compositor answered its ping without ok';
      } catch (error) {
        // A compositor killed while it starts closes its socket instead of answering; the deadline names the wait.
        failure = caughtValueText(error);
      }
      demand({
        condition: (child.exitCode === null) && (child.signalCode === null),
        message: `the session ended early with status ${  child.exitCode
           }; see ${
           log}`
      });
      demand({
        condition: performance.now() < compositorDeadline,
        message: `the compositor did not answer its control socket within 120 s; see ${  log
           }${failure === undefined ? '' : `: ${  failure}`}`
      });
      await wait(100);
    }
    /**
     The deadline value.
     */
    const deadline = performance.now() + VALUE_60_000;
    while (!settled(output())) {
      demand({
        condition: (child.exitCode === null) && (child.signalCode === null),
        message: `the session ended early with status ${  child.exitCode
           }; see ${
           log}`
      });
      demand({
        condition: performance.now() < deadline,
        message: `the expected application output did not appear within 60 s of the compositor answering; see ${  log}`
      });
      await wait(VALUE_50);
    }
    /**
     The settled after value.
     */
    const settledAfter = Math.round(performance.now() - started);
/**
     A frame counts once the window is drawn (more than eight sampled colors) and two screenshots 250 ms apart
     are identical. The rows are filtered per line, but these screenshots use no filter, so pixels read directly.
     */
    const frame = join(
      directory,
      'frame.png'
    );
    /**
     The previous value.
     */
    let previous: Buffer | undefined;
    /**
     The colors value.
     */
    let colors = 0;
    for (let attempt = 0; attempt < VALUE_240; attempt++) {
      demand({
        condition: await control(`screenshot ${  frame}`) === 'ok',
        message: 'the compositor refused a screenshot'
      });
      /**
       The bytes value.
       */
      const bytes = (await readFile(frame));
      colors = await sampledColors(bytes);
      if ((colors >= MINIMUM_DRAWN_SAMPLED_COLORS) && ((previous?.equals(bytes) === true))) break;
      previous = bytes;
      await wait(VALUE_250);
    }
    demand({
      condition: colors >= MINIMUM_DRAWN_SAMPLED_COLORS,
      message: `the window was not drawn within 60 s of the settled output; see ${  frame}`
    });
    demand({
      condition: await control('quit') === 'ok',
      message: 'the compositor refused quit'
    });
    /**
     The anonymous value.
     */
    const [code, signal] = await exited;
    /**
     The ending value.
     */
    let ending: string | undefined;
    // The compositor reports a client it had to kill as exit status 0, so the forced case is checked first.
    if (output()
      .includes('forcing shutdown')) ending = `the application did not exit within the compositor's 2 s after the close request and was stopped by force; see ${  log}`;
    else if ((code !== 0) || (signal !== null)) ending = `the session ended with status ${  code
       } and signal ${
       signal
       }; see ${
       log}`;
    else if (!output()
      .includes('hosted client exited with code 0')) ending = `the application did not exit with status 0; see ${  log}`;
    // The application's process may outlive the compositor's report by a moment; a real leftover outlives this wait.
    await wait(VALUE_300);
    /**
     The left value.
     */
    const left = await sweep({
      compositorProcess: child.pid,
      application,
      project
    });
    if ((ending === undefined) && (left.length > 0)) ending = `the session left behind: ${  left.join('; ')
       }; see ${
       log}`;
    return {
      output: output(),
      frame,
      settledAfter,
      ending
    };
  
  }
}
