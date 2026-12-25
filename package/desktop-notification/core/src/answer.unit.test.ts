import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { DesktopNotificationError, } from '../dist/final/node/index.mjs';
import { throwUnlessShown, } from '../dist/final/node/testing.mjs';

/**
 What an answer makes the package throw.

 @param answer - lines as the library writes them

 @returns name, reason and message of the thrown value, or nothing when nothing was thrown
 */
function thrownFor(answer: string,): readonly string[] | undefined {
  try {
    throwUnlessShown(answer,);
  }
  catch (error) {
    /**
     The thrown value, which every test expects to be the package's error.
     */
    const thrown = error as { readonly name: string; readonly reason: string; readonly message: string; };
    return [
      thrown.name,
      thrown.reason,
      thrown.message,
    ];
  }
  return undefined;
}

await describe({
  name: throwUnlessShown.name,
  children: [
    it({
      name: 'returns for a shown notification',
      fn: async () => {
        expect(thrownFor('shown',),).toBeUndefined();
      },
    },),
    ...[
      'no-service',
      'refused',
      'not-asked-yet',
      'no-answer',
      'not-built',
      'other',
      'bad-request',
      'panic',
    ].map((reason,) =>
      it({
        name: `throws the reason ${reason} with the words of the library`,
        fn: async () => {
          expect(thrownFor(`failed\n${reason}\nfirst line\nsecond line`,),).toEqual([
            DesktopNotificationError.name,
            reason,
            'the desktop notification was not shown: first line\nsecond line',
          ],);
        },
      },)
    ),
    ...[
      '',
      'done',
      'failed\nunheard-of\nwords',
      'shown\n1',
    ].map((answer,) =>
      it({
        name: `refuses the unreadable answer ${JSON.stringify(answer,)}`,
        fn: async () => {
          expect(thrownFor(answer,)?.[1],).toBe('unreadable-answer',);
        },
      },)
    ),
  ],
},);
