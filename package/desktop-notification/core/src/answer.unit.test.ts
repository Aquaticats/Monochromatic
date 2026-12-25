import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { DesktopNotificationError, } from '../dist/final/node/index.mjs';
import {
  numberOfShown,
  throwUnlessShown,
  throwUnlessWithdrawn,
} from '../dist/final/node/testing.mjs';

/**
 What an answer makes the package throw.

 @param answer - lines as the library writes them

 @param read - reader of the answer

 @returns name, reason and message of the thrown value

 @throws when nothing was thrown
 */
function thrownFor(
  answer: string,
  read: (answer: string,) => unknown = throwUnlessShown,
): readonly string[] {
  try {
    read(answer,);
  }
  catch (error: unknown) {
    if (!(error instanceof DesktopNotificationError))
      throw error;
    return [
      error.name,
      error.reason,
      error.message,
    ];
  }
  throw new Error(`nothing was thrown for ${JSON.stringify(answer,)}`,);
}

await describe({
  name: throwUnlessShown.name,
  children: [
    it({
      name: 'returns for a shown notification',
      fn: async () => {
        expect(() => throwUnlessShown('shown',),).not.toThrow();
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
          expect(thrownFor(answer,)[1],).toBe('unreadable-answer',);
        },
      },)
    ),
  ],
},);

await describe({
  name: numberOfShown.name,
  children: [
    it({
      name: 'gives the number of a shown notification',
      fn: async () => {
        expect(numberOfShown('shown\n17',),).toBe(17,);
      },
    },),
    it({
      name: 'throws the reason of a failure',
      fn: async () => {
        expect(thrownFor(
          'failed\nno-service\nwords',
          numberOfShown,
        ),).toEqual([
          DesktopNotificationError.name,
          'no-service',
          'the desktop notification was not shown: words',
        ],);
      },
    },),
    ...[
      'shown',
      'shown\n',
      'shown\none',
      'shown\n1\n2',
    ].map((answer,) =>
      it({
        name: `refuses the unreadable answer ${JSON.stringify(answer,)}`,
        fn: async () => {
          expect(thrownFor(
            answer,
            numberOfShown,
          )[1],).toBe('unreadable-answer',);
        },
      },)
    ),
  ],
},);

await describe({
  name: throwUnlessWithdrawn.name,
  children: [
    it({
      name: 'returns for a withdrawn notification',
      fn: async () => {
        expect(() => throwUnlessWithdrawn('withdrawn',),).not.toThrow();
      },
    },),
    it({
      name: 'throws the reason of a failure, saying the notification was not withdrawn',
      fn: async () => {
        expect(thrownFor(
          'failed\nno-answer\nwords',
          throwUnlessWithdrawn,
        ),).toEqual([
          DesktopNotificationError.name,
          'no-answer',
          'the desktop notification was not withdrawn: words',
        ],);
      },
    },),
    it({
      name: 'refuses the answer to a post',
      fn: async () => {
        expect(thrownFor(
          'shown',
          throwUnlessWithdrawn,
        )[1],).toBe('unreadable-answer',);
      },
    },),
  ],
},);
