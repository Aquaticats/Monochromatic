/**
 The budget one request may spend waiting out provider windows, held against the count of tries and the
 delay cap the installed Pi resolves from its own defaults: the pool reads both from Pi at run time, so
 a release whose defaults move, or a copy of one typed into this package, fails here.
 @module
 */

import { expect, it, describe, } from '@monochromatic-dev/test-harness-core/ts';
import { SettingsManager, } from '@earendil-works/pi-coding-agent';
import { requestWaitBudget, } from '../dist/final/node/index.mjs';

await describe({
  name: requestWaitBudget.name,
  children: [
    it({
      name: 'is the count of tries and the delay cap the installed release resolves from its defaults',
      fn: async function installedDefaults() {
        /**
         Pi's own retry policy with every field its own defaults fill in, resolved by the release the
         pool runs against rather than by a value read out of one of its files.
         */
        const pi = SettingsManager.inMemory()
          .getRetrySettings();
        // This case's own control: the installed release resolves a whole count of tries and a positive
        // delay cap, so a release that stops resolving them fails here instead of leaving the comparison
        // below to pass on two undefined values.
        expect(Number.isInteger(pi.maxRetries,),).toBe(true,);
        expect(pi.maxRetries,).toBeGreaterThan(0,);
        expect(pi.maxAgentDelayMs,).toBeGreaterThan(0,);
        /**
         What the pool allows a request whose host names no retry policy.
         */
        const budget = requestWaitBudget({},);
        expect(budget.waits,).toBe(pi.maxRetries,);
        expect(budget.totalMs,).toBe(pi.maxRetries * pi.maxAgentDelayMs,);
      },
    },),
  ],
},);
