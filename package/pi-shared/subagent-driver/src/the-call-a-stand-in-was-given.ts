/**
 Which program one stand-in answers, which link named it, and which words the call gave it: read from what this process was started
 with, so that every way a run's guard folder reaches its entry is read the same way.

 A run reaches a stand-in through a link named for the program, and a guard's folder holds that link in one of two shapes:

 - the kernel starts this program through the link: `argv[1]` is the link's own path, and the call's words follow it. A guard folder
   armed before 2026-11-30 holds links of this shape, pointing straight at an entry file;
 - a shell of the guard's stands between the link and this program: `argv[1]` is this program's own path, and the shell names the link
   it was reached by as the first word after it, with the call's words after that (`the-call-a-stand-in-passes-on.ts`).

 Which shape it is cannot be counted out of `argv`: the first word of a call belongs to the call and may be anything, and a
 `systemctl` verb can be `reboot`, which is one of the guard's own link names. It is read from `argv[1]`, which is a link's path in
 the first shape and this program's own name in the second, and a link's name is never a name this program's entry file carries.

 That reading is what keeps a call's first word from being taken for a word about the call. An offset fixed for one shape drops it in
 the other, which is what happened on 2026-11-30: an entry reading `argv[2]` and `argv.slice(3)` answered every call of the rounds
 whose links pointed straight at it as `systemd-run --scope -- true` for `systemd-run --user --scope -- true`, and refused it for
 lacking the `--user` it had been given (`git log` of `9741f787ee` and `21b7a11d62`).

 @module
 */

import {
  type AProgramTheGuardStandsInFor,
  isAProgramTheGuardStandsInFor,
} from './names-of-the-stand-ins.ts';
import { programOfThisStandIn, } from './the-call-a-stand-in-runs.ts';

//region Constants

/**
 The words a program was started with before a call's own, when a link of the guard's started it: the interpreter's own path, then
 the link's, which is the name the call was made through.
 */
const WORDS_BEFORE_A_CALLS_OWN_AFTER_A_LINK = 2;

/**
 The words a program was started with before a call's own, when a shell of the guard's stood in front: the interpreter's path, this
 entry's own path, and the link the shell named.
 */
const WORDS_BEFORE_A_CALLS_OWN_BEHIND_A_SHELL = 3;

//endregion Constants

//region Types

/**
 What one stand-in was started with, read as the call it is to answer.
 */
export type TheCallAStandInWasGiven = {
  /**
   The program the guard stands in for, read from the link rather than from the words of the call.
   */
  readonly program: AProgramTheGuardStandsInFor;

  /**
   The path the call was made through: the link's own path, which the program's name is read from.
   */
  readonly invokedAs: string;

  /**
   The words after the program's own name, exactly as the caller gave them.
   */
  readonly words: readonly string[];

  /**
   Whether a shell of the guard's named the link, which is what says a shell stands ready to run what this program answers. A link
   that starts this program directly leaves nothing to run a call with.
   */
  readonly namedByAShell: boolean;
};

//endregion Types

//region Reading it

/**
 Reads the last segment of a path, which is a link's own name when the path is a link of the guard's.

 @param path - a path this process was started with, or was handed as a word

 @returns its last segment, which is the whole path when it names no folder

 @example
 ```ts
 const name = nameAtTheEndOf('/runs/4/stand-ins-for-the-system-manager/systemd-run');
 ```
 */
function nameAtTheEndOf(path: string,): string {
  return path.slice(path.lastIndexOf('/',) + 1,);
}

/**
 Reads which program this stand-in answers, which link named it, whether a shell stood in front of it, and which words the call
gave it.

 @param argv - the words this program was started with, the interpreter's own path first

 @returns the program, the link's path, whether a shell named it, and the call's own words

 @example
 ```ts
 const given = theCallAStandInWasGiven({ argv: ['/usr/bin/node', '/runs/4/stand-ins-for-the-system-manager/systemd-run', '--user'], });
 ```
 */
export function theCallAStandInWasGiven({ argv, }: { readonly argv: readonly string[] },): TheCallAStandInWasGiven {
  /**
   The path this program was started as, which is the link's when a link started it.
   */
  const startedAs = argv[1] ?? '';
  /**
   The word after that path, which a shell of the guard's fills with the link it was reached by.
   */
  const theWordAfterIt = argv[2] ?? '';
  /**
   Whether a link of the guard's started this program, which its own name answers.
   */
  const startedThroughALink = isAProgramTheGuardStandsInFor(nameAtTheEndOf(startedAs,),);
  /**
   Whether a shell of the guard's named the link first, which is what its first word answers.
   */
  const namedByAShell = (!startedThroughALink) && isAProgramTheGuardStandsInFor(nameAtTheEndOf(theWordAfterIt,),);
  /**
   The path the call was made through: the link itself when one started this program, and the link the shell named otherwise. A
   program started by neither, as a hand-run entry is, keeps its own path, which names no program of the guard's.
   */
  const invokedAs = namedByAShell ? theWordAfterIt : startedAs;
  return {
    program: programOfThisStandIn({ argv: [
      argv[0] ?? '',
      invokedAs,
    ], },),
    invokedAs,
    namedByAShell,
    words: argv.slice(
      namedByAShell ? WORDS_BEFORE_A_CALLS_OWN_BEHIND_A_SHELL : WORDS_BEFORE_A_CALLS_OWN_AFTER_A_LINK,
    ),
  };
}

//endregion Reading it
