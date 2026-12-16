/**
 What a Claude Code session can pass a limit in, and the name each kind carries in an alert line.

 @module
 */

/**
 Every kind a session is judged by, in the order an alert line lists them.
 */
export const SESSION_KINDS = [
  'processes',
  'resident-memory',
  'hook-run-age',
] as const;

/**
 One thing a session can pass a limit in.
 */
export type SessionKind = (typeof SESSION_KINDS)[number];

/**
 Name each kind carries in an alert line, in the shape the package's other metrics are named.
 */
export const METRIC_OF_KIND: Readonly<Record<SessionKind, string>> = {
  processes: 'session-processes',
  'resident-memory': 'session-resident-mib',
  'hook-run-age': 'session-hook-run-age-s',
};
