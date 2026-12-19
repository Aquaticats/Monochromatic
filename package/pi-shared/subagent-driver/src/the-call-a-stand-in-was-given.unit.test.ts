/**
 Which program one stand-in answers, which link named it, and which words the call gave it, read from what the process was started
 with: the two shapes a run's guard folder reaches its entry by, and the call whose first word is itself one of the guard's link names.

 The names are the guard's own, read from `LINK_NAMES_OF_THE_GUARD`, so a name the guard learns is measured here without an edit.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  LINK_NAMES_OF_THE_GUARD,
  theCallAStandInWasGiven,
} from '../dist/final/node/index.mjs';

/**
 The path every one of these calls was started through, as a shell and a kernel both write it: the interpreter's own path first.
 */
const THE_INTERPRETER = '/usr/bin/node';

/**
 The path of this run's own copy of the entry, which is what a shell of the guard's names as a program's own path.
 */
const THE_RUNS_OWN_ENTRY = '/fixture/homedir/temp/agent/pi-runs/4/stand-ins-for-the-system-manager/the-guards-source/system-manager-guard-of-a-run.ts';

/**
 A call's own words, which every shape below must read whole: a `--user` call of the scope this run works in.
 */
const A_CALL = ['--user', '--scope', '--', 'true',];

/**
 The link a call of one of these tests was made through, inside a run's guard folder.

 @param name - one name the guard's folder holds a link for

 @returns the link's own path, which a kernel gives a program as `argv[1]` and a shell names as its first word

 @example
 ```ts
 const link = linkOf('systemd-run');
 ```
 */
function linkOf(name: string,): string {
  return `/fixture/homedir/temp/agent/pi-runs/4/stand-ins-for-the-system-manager/${name}`;
}

await describe({
  name: '',
  children: [
    describe({
      name: theCallAStandInWasGiven.name,
      children: [
        ...LINK_NAMES_OF_THE_GUARD.map(function oneName(name,) {
          return it({
            name: `reads ${name} and every word of the call when the kernel started the entry through the link itself`,
            fn: async () => {
              /**
               What the entry was started with: the interpreter, the link, and the call's own words.
               */
              const given = theCallAStandInWasGiven({ argv: [
                THE_INTERPRETER,
                linkOf(name,),
                ...A_CALL,
              ], },);
              expect(given.program,).toBe(name,);
              expect(given.invokedAs,).toBe(linkOf(name,),);
              expect(given.words,).toStrictEqual(A_CALL,);
            },
          },);
        },),
        ...LINK_NAMES_OF_THE_GUARD.map(function oneName(name,) {
          return it({
            name: `reads ${name} and every word of the call when a shell of the guard's named the link first`,
            fn: async () => {
              /**
               What the entry was started with: the interpreter, the entry's own path, the link the shell named, and the words.
               */
              const given = theCallAStandInWasGiven({ argv: [
                THE_INTERPRETER,
                THE_RUNS_OWN_ENTRY,
                linkOf(name,),
                ...A_CALL,
              ], },);
              expect(given.program,).toBe(name,);
              expect(given.invokedAs,).toBe(linkOf(name,),);
              expect(given.words,).toStrictEqual(A_CALL,);
            },
          },);
        },),
        it({
          name: 'keeps every word when a call\'s own first word is one of the guard\'s link names, which is a systemctl verb',
          fn: async () => {
            /**
             A call of `systemctl` whose verb is `reboot`: the call's own word, and one of the guard's link names too.
             */
            const call = ['reboot',];
            /**
             What the entry was started with.
             */
            const given = theCallAStandInWasGiven({ argv: [
              THE_INTERPRETER,
              linkOf('systemctl',),
              ...call,
            ], },);
            expect(given.program,).toBe('systemctl',);
            expect(given.words,).toStrictEqual(call,);
          },
        },),
        it({
          name: 'keeps a word holding a line feed and a word that is empty, which are a call\'s own words too',
          fn: async () => {
            /**
             The words of a call a program of a run's wrote: one holds a line feed, one holds a dollar sign, and one is empty.
             */
            const call = ['--user', '--scope', '--', 'printf', 'a line\nfeed', '$HOME $$', '',];
            /**
             What the entry was started with.
             */
            const given = theCallAStandInWasGiven({ argv: [
              THE_INTERPRETER,
              THE_RUNS_OWN_ENTRY,
              linkOf('systemd-run',),
              ...call,
            ], },);
            expect(given.words,).toStrictEqual(call,);
          },
        },),
      ],
    },),
  ],
},);
