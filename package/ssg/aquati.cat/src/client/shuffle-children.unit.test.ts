/**
 Regression coverage for issue 3480: the shuffle fallback runs on browsers
 without CSS `random()`, which predate `Array.prototype.toSorted`, so the
 built client bundle must shuffle with a supported array method and not abort
 module evaluation.

 The bundle is read as the tree holds it: `build.js.client` writes it as `index.js`, and the site build renames it to
 `index.<hash>.js`, which is the file the site publishes.
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  createContext,
  runInContext,
} from 'node:vm';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Folder the client bundle, which imports the shuffle fallback before its own body, is built into.
 */
const CLIENT_FOLDER = new URL('../../dist/client/', import.meta.url,);

/**
 Random ranks returned in call order for one deterministic shuffle.
 */
const RANKS: readonly number[] = [
  0.8,
  0.1,
  0.5,
  0.2,
];

/**
 Child labels in source order before shuffling.
 */
const CHILDREN: readonly string[] = [
  'a',
  'b',
  'c',
  'd',
];

/**
 Expected order after sorting by {@link RANKS}: b (0.1), d (0.2), c (0.5),
 a (0.8).
 */
const EXPECTED_ORDER: readonly string[] = [
  'b',
  'd',
  'c',
  'a',
];

/**
 The bundles the folder holds: the one entry, under its plain or its hashed name.
 */
const clientBundles = (await readdir(CLIENT_FOLDER,)).filter(function isEntryBundle(name,) {
  return name.startsWith('index.',) && name.endsWith('.js',);
},);

// Two would leave it open which one the site publishes, and none means nothing was built.
if (clientBundles.length !== 1)
  throw new Error(`dist/client/ must hold exactly one index*.js bundle to test, and holds: ${clientBundles.join(', ',)}`,);

/**
 Built browser bundle text.
 */
const clientScript = await readFile(new URL(clientBundles.join('',), CLIENT_FOLDER,), 'utf8',);

/**
 Element stand-in offering the children and replaceChildren the fallback uses.
 */
type FakeWrapper = {
  readonly children: readonly string[];
  readonly replaceChildren: (
    first?: string,
    second?: string,
    third?: string,
    fourth?: string,
  ) => void;
};

/**
 Builds a document stand-in with one `<shuffle-children>` wrapper.
 
 @param replaced - receives the argument list of each replaceChildren call
 
 @returns document stand-in for the bundle
 */
function makeDocument(replaced: string[][],): {
  readonly document: unknown;
} {
  /**
   Wrapper the bundle shuffles.
   */
  const wrapper: FakeWrapper = {
    children: CHILDREN,
    replaceChildren: function replaceChildren(
      first = '',
      second = '',
      third = '',
      fourth = '',
    ): void {
      replaced.push([
        first,
        second,
        third,
        fourth,
      ].filter(function present(node,) {
        return node !== '';
      },),);
    },
  };
  return {
    document: {
      querySelector: function querySelector() {
        return null;
      },
      querySelectorAll: function querySelectorAll(selector: string,) {
        return selector === 'shuffle-children' ? [wrapper,] : [];
      },
      documentElement: {
        querySelector: function querySelector() {
          return null;
        },
      },
      addEventListener: function addEventListener() {
        // The bundle registers click handling only when the search widget exists.
      },
    },
  };
}

/**
 Returns the error an action threw, or undefined when it did not throw.

 @param action - callback whose throw is captured

 @returns thrown value, or undefined
 */
function errorOf(action: () => void,): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: 'shuffle-children fallback',
  children: [
    it({
      name: 'shuffles on an old browser without CSS random() or Array.prototype.toSorted',
      fn: async () => {
        /**
         Argument lists every replaceChildren call received, in call order.
         */
        const replaced: string[][] = [];
        /**
         Index of the next deterministic rank handed out to Math.random.
         */
        const rankState = { next: 0, };
        /**
         Math stand-in preserving real methods while returning deterministic ranks.
         */
        const MathStub: Pick<Math, 'max' | 'min' | 'random'> = {
          max: Math.max,
          min: Math.min,
          random: function random(): number {
            /**
             Rank drawn for the current child.
             */
            const rank = RANKS[rankState.next];
            rankState.next += 1;
            return rank ?? 0;
          },
        };
        /**
         Browser-like context whose realm lacks the ES2023 array method.
         */
        const context = createContext({
          CSS: {
            supports: function supports() {
              return false;
            },
          },
          ...makeDocument(replaced,),
          Math: MathStub,
        },);
        runInContext('delete Array.prototype.toSorted;', context,);
        expect(runInContext('Array.prototype.toSorted === undefined;', context,),).toBe(true,);
        expect(errorOf(function runBundle() {
          runInContext(clientScript, context,);
        },),).toBeUndefined();
        expect(replaced,).toEqual([EXPECTED_ORDER,],);
      },
    },),
  ],
},);
