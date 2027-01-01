/**
 Tests for the folder-list page keys check: PageUp must land on the first folder and PageDown on the last, even when
 the app moves the ring somewhere else.
 
 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CheckFailureError, } from './errors.ts';
import type { Session, } from './session.ts';
import type { UiState, } from './ui-state.ts';
import { pageKeysMoveFolderRing, } from './folder-ring-page-keys.ts';

/**
 A state of the stand-in app, with the folder ring in place.
 
 @param ring - folder name under the ring
 
 @param seq - state sequence number
 
 @returns the state
 */
function state(ring: string, seq: number,): UiState {
  return {
    seq,
    ring_folder: ring,
    folder: 'Aaa Tones',
  } as UiState;
}

/**
 What the stand-in app does when a key arrives.
 */
type KeyBehaviour = {
  /**
   Ring folder after End.
   */
  readonly end: string;
  /**
   Ring folder after Home.
   */
  readonly home: string;
  /**
   Ring folder after PageDown, or the previous ring when it does not move.
   */
  readonly pageDown: string;
  /**
   Ring folder after PageUp, or the previous ring when it does not move.
   */
  readonly pageUp: string;
};

/**
 Builds a stand-in session whose folder list starts on the last folder, as the check before leaves it.
 
 @param behaviour - where each key leaves the ring
 
 @returns a session fake the check drives
 
 @example
 ```ts
 const session = folderStandIn({ home: 'Aaa Tones', end: 'Zzz Tones', pageUp: 'Mmm Tones', pageDown: 'Zzz Tones', },);
 ```
 */
function folderStandIn(behaviour: KeyBehaviour,): Session {
  /**
   Every state the app wrote, oldest first.
   */
  const states: UiState[] = [state(behaviour.end, 1,),];

  /**
   The latest state.
   */
  function current(): UiState {
    return states.at(-1) as UiState;
  }

  /**
   Writes one new state at the next sequence number.
   */
  function log(ring: string,): void {
    states.push(state(ring, states.length + 1,),);
  }

  return {
    last: async () => current(),
    seq: async () => current().seq,
    tap: async (key: string,) => {
      if (key === 'home')
        log(behaviour.home,);
      else if (key === 'end')
        log(behaviour.end,);
      else if (key === 'pageup')
        log(behaviour.pageUp,);
      else if (key === 'pagedown')
        log(behaviour.pageDown,);
    },
    waitState: async ({ after, predicate, what, }: { after?: number; predicate: (candidate: UiState,) => boolean; what: string; },) => {
      const match = states.find((candidate,) => ((after ?? 0) < candidate.seq) && predicate(candidate,),);
      if (match !== undefined)
        return match;
      throw new CheckFailureError(`timed out waiting for ${what}`,);
    },
  } as unknown as Session;
}

await describe({
  name: pageKeysMoveFolderRing.name,
  children: [
    it({
      name: 'accepts PageUp on the first folder and PageDown on the last',
      fn: async ({ expect, }) => {
        const detail = await pageKeysMoveFolderRing(folderStandIn({
          home: 'Aaa Tones',
          end: 'Zzz Tones',
          pageUp: 'Aaa Tones',
          pageDown: 'Zzz Tones',
        },),);
        expect(detail,).toContain('PageUp Aaa Tones',);
        expect(detail,).toContain('PageDown Zzz Tones',);
      },
    },),
    it({
      name: 'rejects PageUp that stops on a middle folder even when PageDown then moves to the last',
      fn: async ({ expect, }) => {
        let caught: unknown;
        try {
          await pageKeysMoveFolderRing(folderStandIn({
            home: 'Aaa Tones',
            end: 'Zzz Tones',
            pageUp: 'Mmm Tones',
            pageDown: 'Zzz Tones',
          },),);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('Aaa Tones',);
      },
    },),
    it({
      name: 'rejects PageDown that stops on a middle folder even when PageUp reached the first',
      fn: async ({ expect, }) => {
        let caught: unknown;
        try {
          await pageKeysMoveFolderRing(folderStandIn({
            home: 'Aaa Tones',
            end: 'Zzz Tones',
            pageUp: 'Aaa Tones',
            pageDown: 'Mmm Tones',
          },),);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(CheckFailureError,);
        expect((caught as Error).message,).toContain('Zzz Tones',);
      },
    },),
  ],
},);
