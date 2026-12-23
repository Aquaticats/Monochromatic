/**
 A host that sets the session daemon timeout above the default also gives each
 one probe the same longer bound, while a shorter timeout leaves the probe bound
 at its default.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  PROBE_DEADLINE_MS,
  probeDeadlineMs,
  SESSION_DAEMON_ANSWER_DEADLINE_ENV,
} from '../dist/final/node/index.mjs';

await describe({
  name: probeDeadlineMs.name,
  children: [
    it({
      name: 'uses the configured longer timeout and keeps the default for a shorter or unusable one',
      fn: async () => {
        /**
         Value the variable held before this case set it.
         */
        const previous = process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV];
        try {
          Reflect.deleteProperty(process.env, SESSION_DAEMON_ANSWER_DEADLINE_ENV,);
          expect(probeDeadlineMs(),).toBe(PROBE_DEADLINE_MS,);

          process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV] = String(PROBE_DEADLINE_MS / 2,);
          expect(probeDeadlineMs(),).toBe(PROBE_DEADLINE_MS,);

          process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV] = 'not a number';
          expect(probeDeadlineMs(),).toBe(PROBE_DEADLINE_MS,);

          process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV] = String(PROBE_DEADLINE_MS * 2,);
          expect(probeDeadlineMs(),).toBe(PROBE_DEADLINE_MS * 2,);
        }
        finally {
          if (previous === undefined)
            Reflect.deleteProperty(process.env, SESSION_DAEMON_ANSWER_DEADLINE_ENV,);
          else
            process.env[SESSION_DAEMON_ANSWER_DEADLINE_ENV] = previous;
        }
      },
    },),
  ],
},);
