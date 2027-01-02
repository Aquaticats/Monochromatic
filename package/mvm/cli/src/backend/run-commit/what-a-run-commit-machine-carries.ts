/**
 The sentence a `run-commit` says before renting a machine about what the
 machine will carry for the command and why, and how to add a missing need.

 The needs are read from the words of the command and from `--needs`. A command
 that hides its programs, such as an encoded script piped into a shell, then
 ends with status 127 on every step, which reads like a red test.

 @module
 */

import type { RunCommitNeeds, } from './run-commit-work-needs.ts';

/**
 Names and plain words of each thing the machine can carry, in the order the
 sentence lists them.
 */
const CARRIED_NEEDS = [
  [
    'rust',
    'Rust and a C compiler',
  ],
  [
    'npm',
    'the repository\'s npm packages',
  ],
  [
    'android',
    'the Android SDK and Java',
  ],
  [
    'androidNdk',
    'the Android NDK',
  ],
  [
    'java',
    'Java',
  ],
  [
    'pinnedTools',
    'the repository\'s pinned build tools',
  ],
  [
    'qml',
    'the Qt QML runtime',
  ],
  [
    'windowsTarget',
    'the Windows Rust target and its linker',
  ],
  [
    'desktop',
    'the desktop packages',
  ],
] as const;

/**
 How the sentence says to add a need.
 */
const ADD_NEED_HINT = 'Add missing needs with --needs rust, npm, android, android-ndk, pinned-tools, java, windows-target, qml, desktop or a package folder';

/**
 Lines that say what the machine will carry for the command and why.

 @param needs - what the words of the command and `--needs` asked the preparation for

 @returns one line when the repository pins tools, else no line

 @example
 ```ts
 linesOfMachineCarries({ lockRoot: '/work', needsAndroidNdk: false, needsAndroidSdk: true, needsCCompiler: false, needsDesktop: false, needsJava: false, needsQmlRuntime: false, needsToolchain: true, needsWindowsTarget: false, needsWorkspace: false, reasons: { android: ['gradlew'], androidNdk: [], desktop: [], java: [], npm: [], pinnedTools: [], qml: [], rust: [], windowsTarget: [] } });
 // ['this machine will carry the Android SDK and Java (asked for by gradlew). ...']
 ```
 */
export function linesOfMachineCarries(needs: RunCommitNeeds,): readonly string[] {
  if (needs.lockRoot === undefined)
    return [];
  /**
   One clause per thing the machine carries.
   */
  const carried: string[] = [];
  for (const [key, label,] of CARRIED_NEEDS) {
    /**
     Words, package folders or option values that asked for this thing.
     */
    const reasons = needs.reasons[key];
    if (reasons.length > 0)
      carried.push(`${label} (asked by ${reasons.join(', ',)})`,);
  }
  if (carried.length === 0) {
    return [
      `no tool name in the command was recognized, so this machine will carry only what its image has (a script hidden in base64 is not read). ${ADD_NEED_HINT}`,
    ];
  }
  return [`this machine will carry ${carried.join('; ',)}. ${ADD_NEED_HINT}`,];
}
