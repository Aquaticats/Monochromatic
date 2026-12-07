/**
 A `checks` call whose own read of a mark is not a zero ends non-zero, even when the machine's script read its marks back
 as a pass.

 A `checks` call's status used to be its script's read-back and nothing else (`bin/native-rented-gate.ts`, its `main`),
 which is the shape of the defect this round mended one step up: a script that answered zero while a mark the call read was
 red would have printed `check lint:types: exit 1, so this gate is not green` and returned zero. So the call counts the
 three marks it reads as it counts its script's answer, and this case holds that: the fixture's script ends with `DONE=0`
 and its checks' log holds no mark for `lint:types` at all.

 The call is `main`, driven against the package's stand-in `mvm` (`bin/stand-in-mvm-gate-call-for-tests.ts`). One whole
 call costs this host the worktree's snapshot, about twenty seconds, which is why this rule has a file of its own: the
 control that starts every check reaching a stand-in `mvm` gives each file a minute.

 This file's own red log, with `checksPassed` taken out of the call for one run, is named in the round's report.

 No claim about a real provider or a real machine rests on this case.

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
  NO_ANSWER,
  runARentedGateCall,
} from './stand-in-mvm-gate-call-for-tests.ts';

await describe({
  name: '',
  children: [
    describe({
      name: 'a checks call whose script answered zero and whose checks\' log holds no answer for lint:types',
      children: [
        it({
          name: 'ends one and names the check that left no answer',
          fn: async () => {
            const call = await runARentedGateCall({
              step: 'checks',
              gateLog: '',
              checksLog: checksLogOf({ statuses: [
                0,
                NO_ANSWER,
                0,
              ], },),
            },);
            expect(call.status,).toBe(1,);
            expect(call.stdout,).toContain('check lint:types: left no answer in the checks\' log, so this gate is not green',);
            // The two checks that answered zero are printed as they answered, so the one that did not is the reason.
            expect(call.stdout,).toContain('check test:unit: exit 0',);
            expect(call.stdout,).toContain('check lint:oxlint: exit 0',);
          },
          // One call and this host's snapshot: a minute bounds a case the sweep control also bounds.
          timeout: 90_000,
        },),
      ],
    },),
  ],
},);
