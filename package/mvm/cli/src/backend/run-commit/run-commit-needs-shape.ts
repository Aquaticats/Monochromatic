/**
 The shape of what a `run-commit` machine must carry and the empty answer
 for a command outside a repository lock, kept apart so the need reader's file
 stays under its line limit.

 @module
 */

import type { RunCommitNeedReasons, } from './run-commit-need-reasons.ts';

//region Shapes

/**
 What one command needs prepared on its Beam machine.
 */
export type RunCommitNeeds = {
  /**
   The worktree root holding the lock file, absent when the command names no
   repository this preparation serves.
   */
  readonly lockRoot?: string;
  /**
   Whether the C compiler and its headers must be installed.
   */
  readonly needsCCompiler: boolean;
  /**
   Whether the workspace's dependency install must run.
   */
  readonly needsWorkspace: boolean;
  /**
   Whether the Android SDK and JDK must be installed.
   */
  readonly needsAndroidSdk: boolean;
  /**
   Whether only the JDK must be installed.
   */
  readonly needsJava: boolean;
  /**
   Whether the Windows Rust target and its linker must be installed.
   */
  readonly needsWindowsTarget: boolean;
  /**
   Whether the Qt QML runtime must be installed.
   */
  readonly needsQmlRuntime: boolean;
  /**
   Whether the desktop, font, media and accessibility packages must be installed.
   */
  readonly needsDesktop: boolean;
  /**
   Whether any pinned toolchain is needed.
   */
  readonly needsToolchain: boolean;
  /**
   What asked for each thing the machine carries.
   */
  readonly reasons: RunCommitNeedReasons;
};

//endregion Shapes

//region Reading

/**
 The empty answer for a command outside a repository lock: no preparation and
 no reasons.

 @returns fresh empty need lists

 @example
 ```ts
 needsWithoutToolchainOf(); // { needsCCompiler: false, ... }
 ```
 */
export function needsWithoutToolchainOf(): RunCommitNeeds {
  return {
    needsAndroidSdk: false,
    needsCCompiler: false,
    needsDesktop: false,
    needsJava: false,
    needsQmlRuntime: false,
    needsToolchain: false,
    needsWindowsTarget: false,
    needsWorkspace: false,
    reasons: {
      android: [],
      desktop: [],
      java: [],
      npm: [],
      pinnedTools: [],
      qml: [],
      rust: [],
      windowsTarget: [],
    },
  };
}

//endregion Reading
