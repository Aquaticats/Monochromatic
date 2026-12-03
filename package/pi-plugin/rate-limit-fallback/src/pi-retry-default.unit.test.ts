/**
 The count of tries Pi's own retry makes, which the pool's budget for a request's waits rests on: the
 shipped constant copies the count the installed release states, because that release does not export
 it.
 @module
 */

import { expect, it, describe, } from '@monochromatic-dev/test-harness-core/ts';
import { PI_DEFAULT_RETRY_MAX_RETRIES, } from '../dist/final/node/index.mjs';

await describe({
  name: 'PI_DEFAULT_RETRY_MAX_RETRIES',
  children: [
    it({
      name: 'is the count of tries the installed release states for a request',
      fn: async function installedCount() {
        /**
         Entry the installed release exports, from which its defaults module is reached.
         */
        const entry = new URL(import.meta.resolve('@earendil-works/pi-coding-agent',),);
        /**
         Pi's own defaults module: `SETTINGS_DEFAULTS.retry.maxRetries` lives there, and the release's
         exports map reaches its root entry alone.
         */
        const defaults: unknown = await import(new URL('core/settings-defaults.js', entry,).href,);
        /**
         The default policy that module states, absent when its shape moved.
         */
        const retry = (defaults as { SETTINGS_DEFAULTS?: { retry?: { maxRetries?: number } } }).SETTINGS_DEFAULTS
          ?.retry;
        /**
         Count of tries the installed release states, which the constant must copy exactly.
         */
        const stated = retry?.maxRetries;
        // This case's own control: the installed release states a count, so the read can report one and
        // a release that stops stating it fails here instead of leaving the copy unread.
        expect(Number.isInteger(stated,),).toBe(true,);
        expect(PI_DEFAULT_RETRY_MAX_RETRIES,).toBe(stated,);
      },
    },),
  ],
},);
