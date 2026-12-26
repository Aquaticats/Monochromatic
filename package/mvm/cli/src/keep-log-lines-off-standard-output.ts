/**
 Redirects this program's own log lines to standard error, kept apart from the
 run command so the command line can call it without loading a run's report
 modules.

 @module
 */

//region The switch

/**
 Sends this program's own log lines to standard error for the rest of its life,
 unless the caller already chose where they go.

 A command that hands on another program's output shares its standard output with
 it. A caller that reads that output cannot tell a line of mvm's from one of the
 guest's: on 2026-12-22 a whole gate's follower counted the line about a retried
 connection as a line of the guest's log, read on past the log's last line and
 never saw that the gate had ended.

 @example
 ```ts
 keepLogLinesOffStandardOutput(); // before the first line is logged
 ```
 */
export function keepLogLinesOffStandardOutput(): void {
  /**
   This process's environment, where the logger looks before each line.
   */
  const { env, } = process;
  env.MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';
}

//endregion The switch
