// session helpers for inspect-watch-limit.
import { createConnection } from 'node:net';
import { once } from 'node:events';
import { setTimeout as wait } from 'node:timers/promises';
import {
  mkdtemp,
  open,
  readFile,
  writeFile
} from 'node:fs/promises';
import type { FileHandle } from 'node:fs/promises';
import { join } from 'node:path';
import { withoutColourSequences } from './language-log-records.ts';
import { spawn } from 'node:child_process';
import type { ChildProcess } from 'node:child_process';
import { compositor } from './nested-compositor.ts';
import {
  VALUE_8,
  liveRoot,
  VALUE_23,
  artifact,
  limit,
  binary,
  folders,
  seconds
} from './inspect-watch-limit.setup.ts';
import {
  project,
  displayed,
  environment
} from './inspect-watch-limit.project.ts';
/**
 The control function.

 @returns The control result.

 @internal
 */
export async function control({
  socketPath,
  line
}: {
  readonly socketPath: string;
  readonly line: string
}): Promise<string> {
  /**
   The socket value.
   */
  const socket = createConnection(socketPath);
  await once(
    socket,
    'connect'
  );
  socket.write(`${line  }\n`);
  /**
   The anonymous value.
   */
  const [response] = await once(
    socket,
    'data'
  );
  socket.end();
  return String(response)
    .trim();
}
/**
 Keys are paced: a burst faster than the IDE reads its events overflows the compositor's 4096-byte
 buffer for the client, and libwayland then disconnects the IDE (measured: 'Data too big for buffer').

 @internal
 */
export async function key({
  socketPath,
  name
}: {
  readonly socketPath: string;
  readonly name: string
}): Promise<void> {
  /**
   The response value.
   */
  const response = await control({
    socketPath,
    line: `key ${  name}`
  });
  if (!response.startsWith('ok')) throw new Error(`Key ${  name
     } was refused: ${
     response}`);
  await wait(VALUE_8);
}
/**
 The live value.
 */
export const live: string = (await mkdtemp(join(
  liveRoot,
  'ide-watch-limit-'
)));
/**
 The live path value.
 */
export const livePath: string = join(
  live,
  'ide.log'
);
/**
 The lines function.

 @returns The lines result.
 */
async function lines(): Promise< string[] > {
  return withoutColourSequences((await readFile(
    livePath,
    'utf8'
  )))
    .split('\n')
    .filter(Boolean);
}
/**
 The own function.

 @returns The own result.

 @internal
 */
export async function own(): Promise<string[]> {
  return (await lines())
    .filter(function filterLine(line) { return line.includes('ide_app::') || line.includes('monochromatic_ide::'); });
}
/**
 The stampOf function.

 @param line - The line argument.

 @returns The stampOf result.

 @internal
 */
export function stampOf(line: string): number {
  return Date.parse(`${line.slice(
  0,
  VALUE_23
)  }Z`);
}
/**
 The socket path value.
 */
export const socketPath: string = join(
  artifact,
  'control.sock'
);
/**
 The log value.
 */
export const log: FileHandle = await open(
  livePath,
  'w'
);
/**
 The namespace's root writes the namespace's own limit, then becomes the IDE; the host limit is not touched.
 */
const inner = `echo ${  limit
   } > /proc/sys/user/max_inotify_watches && exec "$0" "$@"`;
/**
 The host value.
 */
export const host: ChildProcess = spawn(
  compositor,
  [
    '--socket',
    socketPath,
    '--size',
    '1100x660',
    '--color-scheme',
    'dark',
    '--',
    'unshare',
    '--user',
    '--map-root-user',
    'sh',
    '-c',
    inner,
    binary,
    project,
    '--file',
    displayed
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
export const exited: Promise<any[]> = once(
  host,
  'exit'
);
/**
 The numbers the control collects; each is set once its measurement has run, and the verdict reads them at the end.
 */
type WatchLimitResults = {
  readonly folders: number;
  readonly limit: number;
  readonly seconds: number;
  observed_seconds?: number;
  limit_warnings?: number;
  directory_failure_warnings?: number;
  warn_lines?: readonly string[];
  watching_lines?: number;
  sweeps_in_window?: number;
  watch_calls_in_window?: number;
  failed_watch_calls_in_window?: number;
  created_file_listed_after_ms?: number | null;
  scroll_retry_lines?: number;
  watch_calls_before_scroll?: number;
  first_watch_call_after_scroll_ms?: number | null;
  raise_status?: number | null;
  raise_error?: string;
  available_again_after_ms?: number | null;
  available_again_lines?: number;
};
/**
 The results value.
 */
export const results: WatchLimitResults = {
  folders,
  limit,
  seconds
};
/**
 The save function.

 @returns The save result.

 @internal
 */
export async function save(): Promise<void> {
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      results,
      null,
      2
    )
  ));
}
