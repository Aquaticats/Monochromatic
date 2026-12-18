// Session preparation for inspect-log-stall.
import { join } from 'node:path';
import {
  mkdir,
  mkdtemp,
  open,
  type FileHandle
} from 'node:fs/promises';
import { spawnProcess } from './async-child-process.ts';
import {
  artifact,
  liveRoot
} from './inspect-log-stall.setup.ts';
import {
  file,
  fontConfig,
  project,
  runtime,
  NO_RUNTIME
} from './inspect-log-stall.session-helpers.ts';

/**
 The paths, handles, environment and launcher a log-stall session needs.
 */
export type SessionPreparation = {
  readonly directory: string;
  readonly live: string;
  readonly fifo: string;
  readonly unread: FileHandle;
  readonly socketPath: string;
  readonly compositorLogPath: string;
  readonly compositorLog: FileHandle;
  readonly environment: NodeJS.ProcessEnv;
  readonly launcher: readonly string[];
};

/**
 Create the session directory, live FIFO, compositor log and launcher.
 
 @param variant - The variant whose session directory is prepared.
 
 @returns The prepared session resources.

 @internal
 */
export async function prepareSession({
  variant
}: {
  readonly variant: {
    readonly name: string;
    readonly binary: string
  };
}): Promise<SessionPreparation> {
  /**
   The session artifact directory.
   */
  const directory = join(
    artifact,
    variant.name
  );
  (await mkdir(directory));
/**
   Live files go to memory-backed storage: an append to a busy disk can block for many seconds, which
   would stall the compositor's own logging and blur what is measured. They are copied to the artifact after.
   */
  const live = (await mkdtemp(join(
    liveRoot,
    `ide-log-stall-${  variant.name
       }-`
  )));
  /**
   The FIFO the IDE writes its log to.
   */
  const fifo = join(
    live,
    'stdout.fifo'
  );
  if ((await spawnProcess({
    program: 'mkfifo',
    args: [
      '--mode=600',
      fifo
    ]
  }))
    .status
    !== 0) throw new Error(`mkfifo failed for ${  fifo}`);
/**
   Opened for reading and writing so the open does not wait for a writer; nothing is read until the drain.
   */
  const unread = await open(
    fifo,
    'r+'
  );
  /**
   The control socket path.
   */
  const socketPath = join(
    live,
    'control.sock'
  );
  /**
   The compositor log file path.
   */
  const compositorLogPath = join(
    live,
    'compositor.log'
  );
  /**
   The open compositor log handle.
   */
  const compositorLog = await open(
    compositorLogPath,
    'w'
  );
  /**
   The session environment handed to the compositor.
   */
  const environment: NodeJS.ProcessEnv = {
    ...process.env,
    SLINT_BACKEND: 'winit',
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
    IDE_STALL_FIFO: fifo,
    IDE_STALL_RUST_LOG: 'ide_app=debug,monochromatic_ide=debug'
  };
  if (runtime !== NO_RUNTIME) environment.HELIX_RUNTIME = runtime;
  delete environment.RUST_LOG;
/**
   Only the IDE's standard output goes to the FIFO, and only the IDE gets RUST_LOG; the compositor logs to a file.
   The compositor hands its own standard streams to the program it hosts, so the redirection happens in a shell
   that then becomes the IDE (`exec`); redirecting the compositor itself would stall the compositor too.
   */
  const launcher = [
    '/bin/sh',
    '-c',
    'RUST_LOG="$IDE_STALL_RUST_LOG" exec "$0" "$@" >"$IDE_STALL_FIFO"',
    variant.binary,
    project,
    '--file',
    file
  ];
  return {
    directory,
    live,
    fifo,
    unread,
    socketPath,
    compositorLogPath,
    compositorLog,
    environment,
    launcher
  };
}
