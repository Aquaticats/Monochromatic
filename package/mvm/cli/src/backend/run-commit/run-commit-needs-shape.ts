/**
 The shape of what a `run-commit` machine must carry and the empty answer
 for a command outside a repository lock, kept apart so the need reader's file
 stays under its line limit.

 @module
 */

import type {
  MutableNeedReasons,
  RunCommitNeedReasons,
} from './run-commit-need-reasons.ts';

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
   Whether the highest Android NDK must be installed.
   */
  readonly needsAndroidNdk: boolean;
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
 Reads the flags and reason lists of one machine from the reasons collected
 for each thing it carries.

 @param lockRoot - worktree root holding the lock

 @param reasons - reasons collected for each thing, each once in order

 @returns the flags and lists the plan reads

 @example
 ```ts
 runCommitNeedsOfReasons({ lockRoot: '/work', reasons });
 ```
 */
export function runCommitNeedsOfReasons({
  lockRoot,
  reasons,
}: {
  readonly lockRoot: string;
  readonly reasons: MutableNeedReasons;
},): RunCommitNeeds {
  /**
   Reasons collected for each thing the machine carries.
   */
  const {
    android: androidReasons,
    androidNdk: androidNdkReasons,
    desktop: desktopReasons,
    java: javaReasons,
    npm: npmReasons,
    pinnedTools: pinnedToolReasons,
    qml: qmlReasons,
    rust: rustReasons,
    windowsTarget: windowsTargetReasons,
  } = reasons;
  return {
    lockRoot,
    needsAndroidNdk: androidNdkReasons.size > 0,
    needsAndroidSdk: (androidReasons.size > 0) || (androidNdkReasons.size > 0),
    needsCCompiler: rustReasons.size > 0,
    needsDesktop: desktopReasons.size > 0,
    needsJava: javaReasons.size > 0,
    needsQmlRuntime: qmlReasons.size > 0,
    needsToolchain: (androidReasons.size > 0)
      || (androidNdkReasons.size > 0)
      || (desktopReasons.size > 0)
      || (javaReasons.size > 0)
      || (npmReasons.size > 0)
      || (pinnedToolReasons.size > 0)
      || (qmlReasons.size > 0)
      || (rustReasons.size > 0)
      || (windowsTargetReasons.size > 0),
    needsWindowsTarget: windowsTargetReasons.size > 0,
    needsWorkspace: npmReasons.size > 0,
    reasons: {
      android: [...androidReasons,],
      androidNdk: [...androidNdkReasons,],
      desktop: [...desktopReasons,],
      java: [...javaReasons,],
      npm: [...npmReasons,],
      pinnedTools: [...pinnedToolReasons,],
      qml: [...qmlReasons,],
      rust: [...rustReasons,],
      windowsTarget: [...windowsTargetReasons,],
    },
  };
}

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
    needsAndroidNdk: false,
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
      androidNdk: [],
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
