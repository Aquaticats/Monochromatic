/**
 The recording stand-in for the daily update's notification program: its source, and the reader for the records it
 appends.

 The stand-in is made up for this fixture; no claim about the real `notify-send` rests on it. The update runs it
 through the program named by `MONOCHROMATIC_DAILY_UPDATE_NOTIFIER`.

 @module
 */

import type { RecordedNotification, } from './daily-update-whole-path-fixture-types.ts';

/**
 The stand-in notifier: it records the application name, title and body the notification step would have shown, one
 JSON object per line, and exits zero.
 */
export const FAKE_NOTIFY_SEND: string = `#!/usr/bin/env node
const { appendFileSync } = require('node:fs');
const args = process.argv.slice(2);
const valueAfter = (flag) => {
  const index = args.indexOf(flag);
  return index === -1 ? '' : (args[index + 1] ?? '');
};
const flagged = new Set(['--app-name', '--icon']);
const positional = args.filter((word, index) => !word.startsWith('--') && !flagged.has(args[index - 1]));
appendFileSync(process.env.FIXTURE_NOTIFY_LOG, JSON.stringify({
  app: valueAfter('--app-name'),
  summary: positional[0] ?? '',
  body: positional[1] ?? '',
}) + '\\n');
`;

/**
 Reads the notification records the stand-in notifier appended.

 @param log - the stand-in's log text, one JSON object per line

 @returns the notifications in the order they were recorded

 @throws Error when a line is not a recorded notification

 @example
 ```ts
 parseNotificationRecords('{"app":"a","summary":"s","body":"b"}\\n',);
 ```
 */
export function parseNotificationRecords(log: string,): readonly RecordedNotification[] {
  return log.split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parseNotification(line,) {
      /**
       The parsed line.
       */
      const parsed: unknown = JSON.parse(line,);
      if (
        ((typeof parsed) !== 'object') || (parsed === null)
          || (!('app' in parsed))
          || ((typeof parsed.app) !== 'string')
          || (!('summary' in parsed))
          || ((typeof parsed.summary) !== 'string')
          || (!('body' in parsed))
          || ((typeof parsed.body) !== 'string')
      ) {
        throw new Error(`the stand-in notifier recorded a line that is not a notification: ${line}`,);
      }
      return {
        app: parsed.app,
        summary: parsed.summary,
        body: parsed.body,
      };
    },);
}
