/**
 One step an Android capture session runs, split from the label helpers to keep each file inside its line bound.

 @packageDocumentation
 */

import type {
  CardSurface,
  AndroidViewName,
  LabelMatch
} from './steps.ts';

/**
 One step of an Android session: a wait, an action on the app, or a shot.
 */
export type AndroidStep =
  | {
    readonly does: 'wait';
    /**
     Milliseconds to wait, for a state the app does not report in its accessibility tree.
     */
    readonly ms: number;
  }
    | {
      readonly does: 'key';
    /**
     Key name, as Android's `input keyevent` spells it.
     */
      readonly key: string;
    }
    | {
      readonly does: 'chord';
      readonly key: string;
      readonly mods: readonly string[];
    }
    | {
      /**
       Types a query into the Search field, clearing what it held first, and proves the field reads exactly the query.
       */
      readonly does: 'typeIntoSearch';
      readonly text: string;
    }
    | {
      /**
       Closes the on-screen keyboard and proves the platform hid it, so no system surface sits in the frame.
       */
      readonly does: 'closeKeyboard';
    }
    | {
      /**
       Presses and holds one control, which is how a person opens a row's menu.
       */
      readonly does: 'longPress';
      readonly label: LabelMatch;
    }
    | {
      readonly does: 'tap';
      readonly label: LabelMatch;
    }
    | {
      readonly does: 'tapFraction';
      readonly label: LabelMatch;
    /**
     Where along the control the tap lands, as a fraction of its width from the left edge.
     */
      readonly fraction: number;
    }
    | {
      /**
       Taps a control when the current screen shows it, and does nothing when it does not, which is how one step set
       works on a tall window with the deck docked and on a short window where the deck is a round button.
       */
      readonly does: 'tapIfPresent';
      readonly label: LabelMatch;
    }
    | {
      /**
       Swipes upwards across the page, which scrolls a list taller than the window, such as the Settings list on the
       inner display after the Permissions row arrived.
       */
      readonly does: 'swipeUp';
      readonly fromYFraction: number;
      readonly toYFraction: number;
    }
    | {
      /**
       Drags the track list to its top with downward swipes, so light and dark pictures of one view show the same
       rows and no row is cut under the top bar.
       */
      readonly does: 'scrollListToTop';
      readonly swipes: number;
    }
    | {
      /**
       A press that starts playback when the deck shows its Play control, so a session whose track stopped keeps going.
       */
      readonly does: 'ensurePlaying';
    }
    | {
      /**
       A press that refuses the system's music-permission dialog when the app asks again at launch.
       */
      readonly does: 'refusePermissionDialog';
    }
    | {
      /**
       Waits for a line in the app's log, such as the line a dialog writes once all its facts are there.
       */
      readonly does: 'waitForLog';
      readonly marker: string;
      readonly timeoutMs: number;
    }
    | {
      readonly does: 'waitFor';
      readonly label: LabelMatch;
      readonly timeoutMs: number;
    }
    | {
      readonly does: 'shot';
      readonly view: AndroidViewName;
    }
    | {
      /**
       Opens one platform surface, crops the display to the media card the platform draws for the app's session, shoots
       it, and puts the platform back the way it was.
       */
      readonly does: 'shootCard';
      readonly surface: CardSurface;
      readonly view: AndroidViewName;
    };
