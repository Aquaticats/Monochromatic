/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// session and wait for inspect-idle-cost.
import {
  copyFile,
  mkdtemp,
  open,
  readFile,
  rm
} from 'node:fs/promises';
import { join } from 'node:path';
import { spawn } from 'node:child_process';
import {
  compositor,
  endSession,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import { once } from 'node:events';
import { spawnProcess } from './async-child-process.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { setTimeout as wait } from 'node:timers/promises';
import {
  liveRoot,
  type Variant,
  artifact,
  VALUE_120_000,
  VALUE_200,
  MILLISECONDS_PER_SECOND,
  VALUE_5_000
} from './inspect-idle-cost.setup.ts';
import {
  fixture,
  environment,
  control,
  expandAll
} from './inspect-idle-cost.fixtures-and-probes.ts';

/**
 Ask the compositor control socket to quit.

 @param socketPath - The compositor control socket path.

 @returns The control reply.

 @internal
 */
async function askQuit(socketPath: string): Promise<string> {
  return (await control({
    socketPath,
    line: 'quit'
  }));
}
/**
 Run the IDE once, wait until every folder is watched and startup has settled, then call `measure(pid, log)`.
 The result also says whether the compositor had to force the IDE closed, which a stalled IDE causes.
 */
export const live: string = (await mkdtemp(join(
  liveRoot,
  'ide-idle-cost-'
)));
/**
 The session function.

 @returns The session result.

 @internal
 */
export async function session<Value>({
  variant,
  count,
  tag,
  measure
}: {
  readonly variant: Variant;
  readonly count: number;
  readonly tag: string;
  readonly measure: (
    pid: string,
    logPath: string
  ) => Promise<Value>;
}): Promise<{
  readonly value: Value;
  readonly forced_close: boolean
}> {
  /**
   The anonymous value.
   */
  const {
    project,
    file
  } = (await fixture(count));
  /**
   The socket path value.
   */
  const socketPath = join(
    artifact,
    `control-${  tag
       }.sock`
  );
  /**
   The live path value.
   */
  const livePath = join(
    live,
    `ide-${  tag
       }.log`
  );
  /**
   The log path value.
   */
  const logPath = join(
    artifact,
    `ide-${  tag
       }.log`
  );
  /**
   The log value.
   */
  const log = await open(
    livePath,
    'w'
  );
  /**
   The host value.
   */
  const host = spawn(
    compositor,
    [
      '--socket',
      socketPath,
      '--size',
      '1100x660',
      '--color-scheme',
      'dark',
      '--',
      variant.binary,
      project,
      '--file',
      file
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
  const exited = once(
    host,
    'exit'
  );
  /**
   The measured value holder.
   */
  const measured: { current?: Value } = {};
  {
    /**
     The  finally cleanup value.
     */
    await using _finallyCleanup = {
      async [Symbol.asyncDispose](): Promise<void> {

    /**
     The leftovers value.
     */
        const leftovers = {
          ...(host.pid === undefined ? {} : { compositorProcess: host.pid }),
          application: variant.binary,
          project
        };
        await (host.exitCode === null
          ? endSession({
            ask: askQuit.bind(
              undefined,
              socketPath
            ),
            exited,
            kill: function killSignal(signal) { host.kill(signal); },
            leftovers
          })
          : sweepSessionLeftovers(leftovers));
        await log.close();
        (await copyFile(
          livePath,
          logPath
        ));
        (await rm(livePath));
  
      }
    };

    /**
     The deadline value.
     */
    const deadline = performance.now() + VALUE_120_000;
    /**
     The pid value.
     */
    const foundPid: { value?: string } = {};
    for (;;) {
      if (host.exitCode !== null) throw new Error(`The compositor exited early; inspect ${  logPath}`);
      if (performance.now() > deadline) throw new Error(`The IDE did not start watching its root in 120 s; inspect ${  logPath}`);
/**
       The compositor also starts helpers, and a child that has not replaced itself yet still carries the
       compositor's own command line, so only a child whose program is exactly the IDE binary counts.
       */
      const candidates = (await spawnProcess({
        program: 'pgrep',
        args: [
          '--parent',
          String(host.pid)
        ],
        options: { encoding: 'utf8' }
      }))
        .stdout
        .trim()
        .split('\n')
        .filter(Boolean);
      /**
       The matches value.
       */
      const matches = await Promise.all(candidates.map(async function isIdeChild(child) {
        try {
          return (await readFile(
            `/proc/${  child  }/cmdline`,
            'utf8'
          )).split('\0')[0] === variant.binary;
        } catch (error) {
          // A helper can exit between the listing and this read; anything else is a real failure.
          if (!((Error.isError(error,)) && ('code' in error)
            && ((error.code === 'ENOENT') || (error.code === 'ESRCH')))) throw error;
          return false;
        }
      }));
      /**
       The candidate process value.
       */
      const candidate = candidates[matches.indexOf(true)];
      if ((foundPid.value === undefined) && (candidate !== undefined)) foundPid.value = candidate;
      /**
       The watching value.
       */
      const watching = withoutColourSequences((await readFile(
        livePath,
        'utf8'
      )))
        .split('\n')
        .filter(function filterLine(line) { return line.includes('watching directory'); })
        .length;
      if (((foundPid.value !== undefined) && (foundPid.value !== '')) && (watching >= 1)) break;
      await wait(VALUE_200);
    }
    /**
     The IDE process number.
     */
    const pid = foundPid.value;
    if (pid === undefined) throw new Error('The IDE process did not start');
    await wait(MILLISECONDS_PER_SECOND);
    await expandAll({
      socketPath,
      logPath: livePath,
      count
    });
    await wait(VALUE_5_000);
    measured.current = await measure(
      pid,
      livePath
    );
  
  }
  /**
   The measured value.
   */
  const value = measured.current;
  if (value === undefined) throw new Error('The session measurement did not run');
  return {
    value,
    forced_close: withoutColourSequences((await readFile(
      logPath,
      'utf8'
    )))
      .includes('ignored close request')
  };
}
