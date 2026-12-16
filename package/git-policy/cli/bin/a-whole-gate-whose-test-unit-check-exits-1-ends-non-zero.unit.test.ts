/**
 The bar of this round, as a whole call answers it: a whole rented gate whose one TypeScript check exits 1 ends non-zero,
 and the check is named in what the call printed.

 The call is `bin/native-rented-gate.ts`'s `main`, driven against the package's stand-in `mvm`
 (`bin/stand-in-mvm-gate-call-for-tests.ts`), and the machine's own files are this case's text: the gate's log says the
 four controls ran and the gate's program answered zero, and the checks' log says `test:unit` answered 1 while the other
 two answered 0.

 The defect it holds was met by a real call on 2026-12-06: it printed `check test:unit: exit 1` and answered zero, because
 its last statement counted the gate's own program and the four controls and never the three checks
 (`doc/the-gate-after-the-release-of-0.6.1-alpha.63-2026-12-06.md`).
 This file's own red log, with `checksPassed` taken out of that statement for one run, is named in the round's report.

 No claim about a real provider or a real machine rests on this case. What it proves is that the rule reaches the exit
 status through `main`, which the per-rule cases of `bin/native-rented-gate-verdict.unit.test.ts` cannot.

 One whole call costs this host the worktree's snapshot, about twenty seconds, which is why this rule has a file of its
 own: the control that starts every check reaching a stand-in `mvm` gives each file a minute.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  checksLogOf,
  gateLogOf,
  runARentedGateCall,
} from './stand-in-mvm-gate-call-for-tests.ts';

await describe({
  name: '',
  children: [
    describe({
      name: 'a whole rented gate whose test:unit check answered exit 1',
      children: [
        it({
          name: 'ends one and prints the check, with its status, as the reason this gate is not green',
          fn: async () => {
            const call = await runARentedGateCall({
              step: 'gate',
              gateLog: gateLogOf({
                gateStatus: 0,
                controlsRan: true,
              },),
              checksLog: checksLogOf({ statuses: [
                1,
                0,
                0,
              ], },),
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('check test:unit: exit 1, so this gate is not green',);
            // The two checks that passed are printed as they answered, so a reader sees which one is red.
            expect(call.stdout,).toContain('check lint:types: exit 0',);
            expect(call.stdout,).toContain('check lint:oxlint: exit 0',);
            // The gate's own program and its four controls are green in this fixture, so nothing else can be the reason.
            expect(call.stdout,).toContain('gate status: 0',);
            expect(call.stdout,).toContain('pid-namespace controls: 4 of 4 passed',);
          },
          // One call and this host's snapshot: a minute bounds a case the sweep control also bounds.
          timeout: 90_000,
        },),
      ],
    },),
  ],
},);
