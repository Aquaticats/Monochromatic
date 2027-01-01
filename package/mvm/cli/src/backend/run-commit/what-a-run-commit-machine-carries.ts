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
    'the workspace\'s npm packages',
  ],
  [
    'android',
    'the Android SDK and Java',
  ],
  [
    'pinnedTools',
    'the repository\'s pinned tools',
  ],
] as const;

/**
 How the sentence says to add a need.
 */
const ADD_NEED_HINT = 'Add a need with --needs and rust, npm, android, pinned-tools or a package folder such as package/music-player/android-app';

/**
 Lines that say what the machine will carry for the command and why.

 @param needs - what the words of the command and `--needs` asked the preparation for

 @returns one line when the repository pins tools, else no line

 @example
 ```ts
 linesOfMachineCarries({ lockRoot: '/work', needsAndroidSdk: true, needsCCompiler: false, needsToolchain: true, needsWorkspace: false, reasons: { android: ['gradlew'], npm: [], pinnedTools: [], rust: [] } });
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
      carried.push(`${label} (asked for by ${reasons.join(', ',)})`,);
  }
  if (carried.length === 0) {
    return [
      `nothing in the command was recognized, so this machine will carry none of the repository's pinned tools beyond what its image brings; a command hidden in an encoded script is not seen. ${ADD_NEED_HINT}`,
    ];
  }
  return [`this machine will carry ${carried.join('; ',)}. ${ADD_NEED_HINT}`,];
}
