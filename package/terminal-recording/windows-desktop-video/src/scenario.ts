/**
 The committed TypeScript scenario shape.
 */

/**
 Default pause between typed characters in milliseconds.
 */
export const DEFAULT_TYPE_INTERVAL_MS = 40;

/**
 Default pause before a type step presses Enter in milliseconds.
 */
export const DEFAULT_ENTER_PAUSE_MS = 180;

/**
 Default wait deadline for a guest command or a stable screen in milliseconds.
 */
export const DEFAULT_WAIT_TIMEOUT_MS = 30_000;

/**
 Default time a screen must stay unchanged before it counts as stable.
 */
export const DEFAULT_STABLE_SCREEN_MS = 700;

/**
 A file copied into the guest before recording starts.

 `hostPath` is relative to the scenario file's folder, or absolute.
 */
export type ScenarioPushFile = {
  readonly hostPath: string;
  readonly guestPath: string;
};

/**
 One step of a Windows desktop video scenario.
 */
export type ScenarioStep =
  | {
    readonly kind: 'type';
    readonly text: string;
    readonly enter?: boolean;
  }
    | {
      readonly kind: 'key';
      readonly key: string;
      readonly repeat?: number;
    }
    | {
      readonly kind: 'wait';
      readonly ms: number;
    }
    | {
      readonly kind: 'waitUntilCommand';
      readonly command: string;
      readonly contains?: string;
      readonly timeoutMs?: number;
    }
    | {
      readonly kind: 'waitUntilScreenStable';
      readonly stableMs?: number;
      readonly timeoutMs?: number;
    };

/**
 A committed scenario for one Windows desktop video.
 */
export type Scenario = {
  readonly name: string;
  readonly sentences: readonly string[];
  readonly sourceFolder: string;
  readonly pushFiles?: readonly ScenarioPushFile[];
  readonly commands?: readonly string[];
  readonly typeIntervalMs?: number;
  readonly steps: readonly ScenarioStep[];
};
