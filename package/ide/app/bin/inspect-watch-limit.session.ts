/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// session for inspect-watch-limit.
import {
  endSession,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import {
  copyFile,
  readFile,
  realpath,
  rm,
  writeFile
} from 'node:fs/promises';
import { join } from 'node:path';
import { spawnProcess } from './async-child-process.ts';
import { setTimeout as wait } from 'node:timers/promises';
import { listedDirectoryPath } from './directory-snapshot-path.ts';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { straceLineMilliseconds } from './strace-timestamp.ts';
import {
  binary,
  artifact,
  VALUE_120_000,
  VALUE_200,
  VALUE_1_500,
  VALUE_6,
  folders,
  VALUE_9,
  VALUE_500,
  VALUE_2_000,
  VALUE_3_000,
  VALUE_3,
  seconds,
  MILLISECONDS_PER_SECOND,
  VALUE_27,
  VALUE_220,
  VALUE_70_000
} from './inspect-watch-limit.setup.ts';
import { project } from './inspect-watch-limit.project.ts';
import {
  host,
  control,
  socketPath,
  exited,
  log,
  livePath,
  live,
  own,
  key,
  stampOf,
  results,
  save
} from './inspect-watch-limit.session-helpers.ts';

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
        compositorProcess: host.pid,
        application: binary,
        project
      };
      await (host.exitCode === null
        ? endSession({
          ask: async function askValue() { return (await control({
            socketPath,
            line: 'quit'
          })); },
          exited,
          kill: function killSignal(signal) { host.kill(signal); },
          leftovers
        })
        : sweepSessionLeftovers(leftovers));
      await log.close();
      (await copyFile(
        livePath,
        join(
          artifact,
          'ide.log'
        )
      ));
      (await rm(
        live,
        {
          recursive: true,
          force: true
        }
      ));

    }
  };

/**
   The IDE is the child whose program is the IDE binary after `sh` replaced itself.
   */
  const deadline = performance.now() + VALUE_120_000;
  /**
   The pid value.
   */
  let pid: string | undefined;
  while ((pid === undefined) || (pid === '')) {
    if (host.exitCode !== null) throw new Error(`The compositor exited early; inspect ${  livePath}`);
    if (performance.now() > deadline) throw new Error('The IDE did not start in 120 s');
    /**
     The children value.
     */
    const children = (await spawnProcess(
      'pgrep',
      [
        '--parent',
        String(host.pid)
      ],
      { encoding: 'utf8' }
    ))
      .stdout
      .trim()
      .split('\n')
      .filter(Boolean);
    /**
     The matches value.
     */
    const matches = await Promise.all(children.map(async function isIdeChild(child) {
      try {
        return (await readFile(
          `/proc/${  child  }/cmdline`,
          'utf8'
        ))
          .split('\0')[0]
          === binary;
      } catch (error) {
        if (!((Error.isError(error,)) && ('code' in error)
          && ((error.code === 'ENOENT') || (error.code === 'ESRCH')))) throw error;
        return false;
      }
    }));
    pid = children[matches.indexOf(true)];
    await wait(VALUE_200);
  }
  while (!(await own())
    .some(function someLine(line) { return line.includes('started inotify file-change watching'); })) {
    if (performance.now() > deadline) throw new Error('The IDE did not start watching in 120 s');
    await wait(VALUE_200);
  }
  await wait(VALUE_1_500);
/**
   Expand every folder with real keys: Tab to the tree, Home, then Right and Down for each row.
 
 @returns The listed result.
 */
  async function listed(): Promise<number> {
    return new Set((await own())
      .filter(function filterLine(line) { return line.includes('applied tree directory snapshot') && line.includes('folder-'); })
      .map(function mapLine(line) { return listedDirectoryPath(line); })).size;
  }
  for (let attempt = 0; (attempt < VALUE_6) && ((await listed()) < folders); attempt++) {
    for (const name of [
      'tab',
      'home'
    ]) await key({
      socketPath,
      name
    });
    for (let step = 0; (step < (2
      * ((VALUE_9 * folders)
        + 2))) && ((await listed()) < folders); step++) {
      await key({
        socketPath,
        name: 'right'
      });
      await key({
        socketPath,
        name: 'down'
      });
    }
    await wait(VALUE_500);
  }
  if ((await listed()) < folders) throw new Error(`Only ${  (await listed())
     } of ${
     folders
     } folders were expanded; inspect ${
     livePath}`);
  await wait(VALUE_2_000);
  /**
   The trace path value.
   */
  const tracePath = join(
    artifact,
    'strace.txt'
  );
/**
   Every thread of the IDE, so the watch thread's calls are seen; only the watch calls are recorded.
   */
  const tracer = spawn(
    'strace',
    [
      '--follow-forks',
      '--trace=inotify_add_watch',
      `--output=${  tracePath}`,
      `--attach=${  pid}`
    ],
    { stdio: 'ignore' }
  );
  /**
   The traced value.
   */
  const traced = once(
    tracer,
    'exit'
  );
  /**
   The observed from value.
   */
  const observedFrom = Date.now();
  /**
   The start lines value.
   */
  const startLines = (await own())
    .length;
  // A file created in the last folder, which sorts last and so waits on the limit.
  await wait(VALUE_3_000);
/**
   The IDE logs canonical paths and the scratch root can be a symlink (the agent scratch lives on another drive),
   so the log is searched by the canonical folder path.
   */
  const unwatched = join(
    (await realpath(project)),
    `folder-${
       String(folders - 1)
         .padStart(
          VALUE_3,
          '0'
        )}`
  );
  /**
   The created at value.
   */
  const createdAt = Date.now();
  (await writeFile(
    join(
      unwatched,
      'created-under-limit.txt'
    ),
    'seen through the sweep\n'
  ));
  await wait((seconds * MILLISECONDS_PER_SECOND)
    - VALUE_3_000);
  tracer.kill('SIGINT');
  await traced;
  /**
   The window value.
   */
  const window = (await own())
    .slice(startLines);
  /**
   The all value.
   */
  const all = (await own());
  /**
   The listing value.
   */
  const listing = all.find(function findLine(line) {
    return line.includes('read directory snapshot') && line.includes(unwatched)
      && line.includes('entries=9')
      && (stampOf(line) >= createdAt);
  });
  /**
   The trace value.
   */
  const trace = (await readFile(
    tracePath,
    'utf8'
  ))
    .split('\n')
    .filter(function filterLine(line) { return line.includes('inotify_add_watch('); });
  results.observed_seconds = Math.round((Date.now() - observedFrom) / MILLISECONDS_PER_SECOND);
  results.limit_warnings = all.filter(function filterLine(line) {
    return line.includes(' WARN ') && line.includes('fs.inotify.max_user_watches'); 
  })
    .length;
  results.directory_failure_warnings = all.filter(function filterLine(line) {
    return line.includes('directory watch failed'); 
  })
    .length;
  results.warn_lines = all.filter(function filterLine(line) {
    return line.includes(' WARN '); 
  })
    .map(function mapLine(line) { return line.slice(
      VALUE_27,
      VALUE_220
    ); });
  results.watching_lines = all.filter(function filterLine(line) {
    return line.includes('watching directory'); 
  })
    .length;
  results.sweeps_in_window = window.filter(function filterLine(line) {
    return line.includes('started the safety reread'); 
  })
    .length;
  results.watch_calls_in_window = trace.length;
  results.failed_watch_calls_in_window = trace.filter(function filterLine(line) {
    return line.includes('ENOSPC'); 
  })
    .length;
  results.created_file_listed_after_ms = ((listing !== undefined) && (listing !== '')) ? stampOf(listing) - createdAt : null;
  (await save());
/**
   Scrolling retries the watches at once: by now the backoff waits at least 16 s, so a call within a second
   of the key comes from the scroll. The expansion left the selection on the last row, so Home scrolls.
   */
  const scrollTrace = join(
    artifact,
    'strace-scroll.txt'
  );
  /**
   The scroll tracer value.
   */
  const scrollTracer = spawn(
    'strace',
    [
      '--follow-forks',
      '--timestamps=format:unix,precision:ms',
      '--trace=inotify_add_watch',
      `--output=${  scrollTrace}`,
      `--attach=${  pid}`
    ],
    { stdio: 'ignore' }
  );
  /**
   The scroll traced value.
   */
  const scrollTraced = once(
    scrollTracer,
    'exit'
  );
  await wait(VALUE_1_500);
  /**
   The scrolled at value.
   */
  const scrolledAt = Date.now();
  await key({
    socketPath,
    name: 'home'
  });
  await wait(VALUE_1_500);
  scrollTracer.kill('SIGINT');
  await scrollTraced;
  /**
   The scroll calls value.
   */
  const scrollCalls = (await readFile(
    scrollTrace,
    'utf8'
  ))
    .split('\n')
    .filter(function filterLine(line) { return line.includes('inotify_add_watch('); })
    .map(function mapLine(line) { return straceLineMilliseconds(line); });
  results.scroll_retry_lines = (await own())
    .filter(function filterLine(line) { return line.includes('the tree scrolled while shown folders lack a watch') && (stampOf(line) >= scrolledAt); })
    .length;
  results.watch_calls_before_scroll = scrollCalls.filter(function filterAt(at) {
    return at < scrolledAt; 
  })
    .length;
  results.first_watch_call_after_scroll_ms = scrollCalls.filter(function filterAt(at) {
    return at >= scrolledAt; 
  })
    .map(function mapAt(at) { return at - scrolledAt; })[0]
    ?? null;
  (await save());
/**
   Raise the namespace's limit from inside the namespace, then wait for a retry to watch everything.
   */
  const raised = (await spawnProcess(
    'nsenter',
    [
      '--target',
      pid,
      '--user',
      '--preserve-credentials',
      'sh',
      '-c',
      'echo 1000 > /proc/sys/user/max_inotify_watches'
    ],
    { encoding: 'utf8' }
  ));
  results.raise_status = raised.status;
  results.raise_error = (raised.stderr ?? '').trim();
  /**
   The raised at value.
   */
  const raisedAt = Date.now();
/**
   What the IDE logs when a watch was really added again (update_limit in src/change_watch/reconcile.rs).
   */
  const limitEndedLine = 'inotify watch added again';
  // The longest backoff step after one minute under the limit is 64 s; an expansion change would retry at once.
  while (((Date.now() - raisedAt) < VALUE_70_000) && (!(await own())
    .some(function someLine(line) { return line.includes(limitEndedLine); }))) await wait(VALUE_500);
  /**
   The back value.
   */
  const back = (await own())
    .find(function findLine(line) { return line.includes(limitEndedLine); });
  results.available_again_after_ms = ((back !== undefined) && (back !== '')) ? stampOf(back) - raisedAt : null;
  results.available_again_lines = (await own())
    .filter(function filterLine(line) { return line.includes(limitEndedLine); })
    .length;
  (await save());

}
