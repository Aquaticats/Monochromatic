/**
 The terminal is opened again when its keys were lost, a click gives it the keyboard, and lost keys end the recording.
 */
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { LIMITS, } from './host.ts';
import { makeSureKeysReachTheTerminal, openTheTerminal, } from './keys-reach-the-terminal.ts';

/**
 Guest whose terminal gets the keyboard with a given click, and a record of what was done to it.
 */
function guestThatListensAfter(clicksNeeded: number,) {
  const done = { clicks: 0, keys: 0, pauses: 0, };
  const guest = { gotAKey: false, };
  return {
    done,
    clickIntoTheTerminal: async () => { done.clicks += 1; },
    environment: {
      sendKey: async () => {
        done.keys += 1;
        guest.gotAKey ||= done.clicks >= clicksNeeded;
      },
      exec: async () => ({ exitCode: guest.gotAKey ? 0 : 1, stdout: '', stderr: '', }),
    },
    pause: async () => { done.pauses += 1; },
  };
}

/**
 Guest whose desktop takes the opening keys from a given try on, and a record of the tries.
 */
function guestThatOpensAt(tryThatWorks: number,) {
  const done = { tries: 0, };
  const guest = { open: false, };
  return {
    done,
    environment: {
      sendKey: async (key: string,) => {
        done.tries += Number(key === 'meta_l-r',);
        guest.open ||= (key === 'ret') && (done.tries >= tryThatWorks);
      },
      exec: async () => ({ exitCode: guest.open ? 0 : 1, stdout: '', stderr: '', }),
    },
    pause: async () => {},
  };
}

await describe({
  name: '',
  children: [
    it({
      name: 'opens the terminal once when the desktop takes the keys',
      fn: async () => {
        const guest = guestThatOpensAt(1,);
        await openTheTerminal(guest,);
        expect(guest.done.tries,).toBe(1,);
      },
    },),
    it({
      name: 'sends the opening keys again when the desktop swallowed them, and ends the recording after the last try',
      fn: async () => {
        const late = guestThatOpensAt(LIMITS.triesToOpen,);
        await openTheTerminal(late,);
        expect(late.done.tries,).toBe(LIMITS.triesToOpen,);
        const never = guestThatOpensAt(LIMITS.triesToOpen + 1,);
        await expect(openTheTerminal(never,),).rejects.toThrow('Windows Terminal did not open in the guest',);
      },
    },),
    it({
      name: 'does not click when the first key arrives',
      fn: async () => {
        const guest = guestThatListensAfter(0,);
        await makeSureKeysReachTheTerminal(guest,);
        expect(guest.done,).toEqual({ clicks: 0, keys: 1, pauses: 0, },);
      },
    },),
    it({
      name: 'clicks into a terminal without the keyboard and goes on when the next key arrives',
      fn: async () => {
        const guest = guestThatListensAfter(1,);
        await makeSureKeysReachTheTerminal(guest,);
        expect(guest.done,).toEqual({ clicks: 1, keys: 2, pauses: LIMITS.keyQuestions, },);
      },
    },),
    it({
      name: 'ends the recording when no key arrives after the last click',
      fn: async () => {
        const guest = guestThatListensAfter(Number.POSITIVE_INFINITY,);
        await expect(makeSureKeysReachTheTerminal(guest,),).rejects.toThrow('no key reached the terminal in the guest',);
        expect(guest.done.clicks,).toBe(LIMITS.clicksForTheKeyboard,);
      },
    },),
  ],
},);
