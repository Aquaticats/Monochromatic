/* oxlint-disable eslint/no-await-in-loop -- One compositor session is driven step by step: input, screenshots and shutdown follow the previous step's result. */
// The nested-compositor session both design capture scripts drive.
// What: the PNG flat-frame probe, one control-socket request, the readiness wait, the settled-screenshot loop,
//       the disposable project a session opens, and the session lifecycle: spawn with a scrubbed environment,
//       capture its own output, and quit-then-kill it.
// Why: two capture scripts take the same steps against the same compositor. A fix to the settle rule or to the
//      socket protocol applied to one copy would leave the other capturing a different frame set, and the two
//      copies had already drifted in shape while meaning the same thing.
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createConnection } from 'node:net';
import {
  mkdir,
  readFile,
  writeFile
} from 'node:fs/promises';
import {
  join,
  resolve
} from 'node:path';
import { inflate as inflateCallback } from 'node:zlib';
import { promisify } from 'node:util';
import {
  endSession,
  sweepSessionLeftovers
} from '../bin/nested-compositor.ts';

/**
 The VALUE_8 value used by this script.
 */
const VALUE_8 = 8;
/**
 The VALUE_4 value used by this script.
 */
const VALUE_4 = 4;
/**
 The VALUE_12 value used by this script.
 */
const VALUE_12 = 12;
/**
 The VALUE_61 value used by this script.
 */
const VALUE_61 = 61;

/**
 The nested compositor of this repository's toolchain, for a script given no other.

 What: the build the compositor package of this checkout produces.
 Why: a capture script is run from this checkout, and the tool on PATH is the one the inspection tasks require.
 */
export const defaultCompositor: string = resolve(
  import.meta.dirname,
  '../../../nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session'
);

/**
 How many attempts the settled-frame loop may spend before it gives up.
 */
export const SETTLE_ATTEMPTS = 120;

/**
 Milliseconds between two screenshots of the settled-frame loop.
 */
export const SETTLE_INTERVAL_MS = 300;

/**
 Attempts before which a frame may still be the first draw, so its being unchanged says nothing.
 */
export const SETTLE_DRAWN_ATTEMPTS = 5;

/**
 Milliseconds a compositor gets to answer its control socket before the session fails.
 */
export const READY_DEADLINE_MS = 120_000;

/**
 Milliseconds between two readiness pings.
 */
export const READY_INTERVAL_MS = 100;

/**
 Milliseconds a session gets to end after its quit request before it is killed.
 */
export const QUIT_PATIENCE_MS = 2_000;

/**
 What: a promise that resolves after `ms` milliseconds.
 Why: a compositor needs time to start, to draw, and to stop, and nothing waits on it otherwise.
 
 @param ms - milliseconds to wait
 
 @internal
 */
export function wait(ms: number): Promise<void> {
  return new Promise<void>(function doneCallback(_resolve) {
    setTimeout(
      _resolve,
      ms
    );
  });
}

/**
 What: whether a PNG holds at most eight sampled colors, which is what an undrawn window looks like.
 Why: a window that has not drawn yet is one flat color, and a screenshot of it must not count as the frame.

 
 @returns true when the sampled pixels hold at most eight distinct colors
 
 @param png - the encoded screenshot
 
 @internal
 */
export async function flat(png: Buffer): Promise<boolean> {
  /**
   The chunks value.
   */
  const chunks: Buffer[] = [];
  for (let offset = VALUE_8; offset < png.length;) {
    /**
     The length value.
     */
    const length = png.readUInt32BE(offset);
    if (png.toString(
      'latin1',
      offset + VALUE_4,
      offset + VALUE_8
    ) === 'IDAT') chunks.push(png.subarray(
      offset + VALUE_8,
      offset + VALUE_8
        + length
    ));
    offset += VALUE_12 + length;
  }
  /**
   The width value.
   */
  const width = png.readUInt32BE(16);
  /**
   The rows value.
   */
  const rows = await promisify(inflateCallback)(Buffer.concat(chunks));
  /**
   The stride value.
   */
  const stride = 1 + (width
    * VALUE_4);
  /**
   The colors value.
   */
  const colors = new Set<number>();
  for (let row = 0; (row * stride)
    < rows.length; row++) {
    for (let column = row % VALUE_61; column < width; column += VALUE_61) colors.add(rows.readUInt32BE((row * stride)
      + 1
      + (column
        * VALUE_4)));
  }
  return colors.size <= VALUE_8;
}

/**
 What: one request to a compositor's control socket, resolved with its reply line.
 Why: the compositor answers each line of its socket with one line, and every step of a session is such a request.

 
 @returns a function that sends one line and resolves with the trimmed reply
 
 @param socket - the control socket path the compositor was started with
 
 @internal
 */
export function controlTo(socket: string): (line: string) => Promise<string> {
  return function lineCallback(line: string): Promise<string> {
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
  };
}

/**
 What: wait until the compositor answers its control socket.
 Why: a session started before the compositor listens fails at its first request, and the compositor's own start
      (its EGL setup) can take tens of seconds on a busy host.

 
 
 @throws when the compositor has not answered `ok` by `deadline`, naming the last transport failure
 
 @param control - the control-socket request of this session
 
 @param deadline - the instant after which the session is declared unstarted
 
 @internal
 */
export async function waitForCompositor(
  control: (line: string) => Promise<string>,
  deadline: number = Date.now() + READY_DEADLINE_MS
): Promise<void> {
  /**
   The failure value.
   */
  let failure = 'the control socket has not answered yet';
  while (true) {
    try {
      if ((await control('ping')).startsWith('ok')) return;
      failure = 'the compositor answered its ping without ok';
    } catch (error) {
      // A compositor killed while it starts closes its socket instead of answering, and that is not a slow compositor:
      // keep the transport failure so the deadline report names what went wrong.
      failure = Error.isError(error,) ? error.message : String(error);
    }
    if (Date.now() > deadline) throw new Error(`the compositor did not answer: ${  failure}`);
    await wait(READY_INTERVAL_MS);
  }
}

/**
 What: take screenshots until two in a row are identical and the frame is drawn.
 Why: a screenshot requested before the window settled shows a transitional frame, and the frame sets these scripts
      record are read as the settled state.

 
 
 
 
 @throws when no two screenshots agree within `attempts`
 
 @param control - the control-socket request of this session
 
 @param path - where the compositor writes each screenshot
 
 @param attempts - how many screenshots may be taken
 
 @param intervalMs - milliseconds between two screenshots
 
 @internal
 */
export async function settleScreenshot({
  control,
  path,
  attempts = SETTLE_ATTEMPTS,
  intervalMs = SETTLE_INTERVAL_MS
}: {
  readonly control: (line: string) => Promise<string>;
  readonly path: string;
  readonly attempts?: number;
  readonly intervalMs?: number;
}): Promise<void> {
  /**
   The previous value.
   */
  let previous: Buffer | undefined;
  for (let attempt = 0; attempt < attempts; attempt++) {
    await control(`screenshot ${  path}`);
    /**
     The bytes value.
     */
    const bytes = (await readFile(path));
    if ((previous?.equals(bytes) === true) && (attempt > SETTLE_DRAWN_ATTEMPTS)
      && (!(await flat(bytes)))) return;
    previous = bytes;
    await wait(intervalMs);
  }
  throw new Error(`frame never settled: ${  path}`);
}

/**
 What: the disposable project a capture session opens, holding one sample source file.
 Why: the window must open a file whose lines are known, and the compositor writes its own session data beside it.

 
 
 @returns the project directory
 
 @param directory - the session's own directory
 
 @param sample - the source text written as `sample.rs`
 
 @internal
 */
export async function disposableProject({
  directory,
  sample
}: {
  readonly directory: string;
  readonly sample: string
}): Promise<string> {
  /**
   The project value.
   */
  const project = join(
    directory,
    'project'
  );
  (await mkdir(
    project,
    { recursive: true }
  ));
  (await mkdir(
    join(
      directory,
      'data'
    ),
    { recursive: true }
  ));
  (await writeFile(
    join(
      project,
      'sample.rs'
    ),
    sample
  ));
  return project;
}

/**
 What: the environment one capture session runs with.
 Why: a window that reads the caller's own configuration, fonts, or backend setting does not show the frame the
      script means to capture, and the session's own directories must hold everything it writes.

 
 
 @returns the environment for the spawned compositor
 
 @param directory - the session's own directory
 
 @param helixRuntime - the runtime directory the application reads, or nothing to leave the variable unset
 
 @internal
 */
export function sessionEnvironment({
  directory,
  helixRuntime
}: {
  readonly directory: string;
  readonly helixRuntime?: string
}): NodeJS.ProcessEnv {
  /**
   The env value.
   */
  const env: NodeJS.ProcessEnv = {
    ...process.env,
    XDG_CONFIG_HOME: join(
      directory,
      'config'
    ),
    XDG_CACHE_HOME: join(
      directory,
      'cache'
    ),
    XDG_DATA_HOME: join(
      directory,
      'data'
    ),
  };
  // A capture must not inherit the build directory, the window backend, or a scale the caller chose.
  for (const key of [
    'CARGO_MANIFEST_DIR',
    'SLINT_BACKEND',
    'SLINT_SCALE_FACTOR'
  ]) {
    Reflect.deleteProperty(
      env,
      key
    );
  }
  if (helixRuntime === undefined) delete env.HELIX_RUNTIME;
  else env.HELIX_RUNTIME = helixRuntime;
  return env;
}

/**
 What: run one nested-compositor session over a sample file and hand its control socket to `body`.
 Why: every capture script must start the same session, wait for it the same way, and end it the same way: asked to
      quit, then killed when it does not, with its own output kept for a failed run.

 
 
 @throws when the compositor does not answer, or when `body` fails
 
 @param body - the session's application, project, file, screen, and environment, and the requests this session makes through the control socket
 
 @internal
 */
export async function captureSession(
  {
    application,
    project,
    file,
    scheme,
    size,
    directory,
    env,
    logPath,
    compositor = defaultCompositor
  }: {
    readonly application: string;
    readonly project: string;
    readonly file: string;
    readonly scheme: string;
    readonly size: string;
    readonly directory: string;
    readonly env: NodeJS.ProcessEnv;
    readonly logPath: string;
    readonly compositor?: string;
  },
  body: (control: (line: string) => Promise<string>) => Promise<void>
): Promise<void> {
  /**
   The socket value.
   */
  const socket = join(
    directory,
    'control.sock'
  );
  /**
   The child value.
   */
  const child = spawn(
    compositor,
    [
      '--socket',
      socket,
      '--size',
      size,
      '--color-scheme',
      scheme,
      '--',
      application,
      project,
      '--file',
      file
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
    function chunkCallback(chunk) { chunks.push(chunk); }
    );
  child.stderr
    .on(
    'data',
    function chunkCallback(chunk) { chunks.push(chunk); }
    );
  /**
   The exited value.
   */
  const exited = once(
    child,
    'exit'
  );
  /**
   The control value.
   */
  const control = controlTo(socket);
  /**
   The leftovers value.
   */
  const leftovers = {
    compositorProcess: child.pid,
    application,
    project
  };
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose]() {

    // A failed session is asked to quit first and stopped by a signal only when that does not end it; either way
    // what a signal-ended compositor leaves behind is swept before the script returns.
        await (child.exitCode === null
          ? endSession({
            ask: function askValue() { return control('quit'); },
            exited,
            kill: function killSignal(signal) { child.kill(signal); },
            patienceMs: QUIT_PATIENCE_MS,
            leftovers
          })
          : sweepSessionLeftovers(leftovers));
        (await writeFile(
          logPath,
          Buffer.concat(chunks)
            .toString()
        ));
  
      }
    };

    await waitForCompositor(control);
    await body(control);
  
  }
}
/* oxlint-enable eslint/no-await-in-loop */
