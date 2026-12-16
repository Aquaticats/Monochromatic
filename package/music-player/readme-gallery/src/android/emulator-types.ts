/**
 What a launch needs and what a running emulator offers: the request, the adb target, and the way to end it.

 Kept apart from both halves of the launcher so neither imports the other.

 @example
 ```ts
 import type { EmulatorRequest, } from './emulator-types.ts';
 ```

 @packageDocumentation
 */

import type { AdbTarget, } from './driver.ts';
import type { AndroidDevice, } from './setups.ts';

/**
 What a launch needs: where its scratch lives and where its log goes.
 */
export type EmulatorRequest = {
  /**
   Directory the private AVD home and the private `HOME` of this run go below.
   */
  readonly androidRoot: string;
  /**
   Directory the emulator unit's output is written into.
   */
  readonly logDirectory: string;
};

/**
 A running emulator: where to send commands, and how to end it.

 It is an async disposable, so a caller ends it with `await using` and the shutdown runs even when a step throws.
 */
export type Emulator = {
  readonly adb: AdbTarget;
  readonly device: AndroidDevice;
  readonly stop: () => Promise<void>;
  readonly unitName: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The SDK that holds the emulator and the system images.

 The repository's toolchain provisions an Android SDK for building, and this machine also has the SDK Android Studio
 installs, which holds `/emulator` and `/system-images`; the AVDs on this machine name their image relative to that
 one. The toolchain's is preferred when it holds an emulator, and the machine's own is used otherwise.

 @returns the SDK root

 @throws CheckFailureError when neither SDK holds an emulator binary

 @example
 ```ts
 emulatorSdkRoot(); // '/home/user/Android/Sdk'
 ```
 */
