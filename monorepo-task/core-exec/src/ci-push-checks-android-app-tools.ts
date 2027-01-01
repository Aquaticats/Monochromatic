/**
 The tools each Android app host check task needs, and the narrowed tool set of one matrix leg.

 `test.native` compiles the host tests with the Rust toolchain and runs them with nextest.
`lint.clippy` cross-compiles both Android ABIs with the NDK and Clippy, so it needs the Rust toolchain, cargo-ndk
and the Android SDK. `test.instrumented.build` depends on `build.native`, which needs the same cross-compiler and NDK,
and its Gradle build also needs the JDK and Android SDK; the two instrumented test tasks build and install that APK and
then drive the emulator, so they need the same tools. `test.unit.app` and `lint.android` run Gradle, which generates
the UniFFI Kotlin with the host Cargo, so they need the Rust toolchain, JDK and Android SDK. `lint.detekt`, the Kotlin
linter's test and `test.unit` need only the JDK or nothing. `bin` and `cargo-binstall` are the installers the cargo tools
are fetched through.

 @module
 */

/**
 The tools of `chromapm.plan.jsonc` the Android app's host checks use, in the check chooser's own order.
 */
export const ANDROID_APP_TOOLS: readonly string[] = [
  'bin',
  'rust',
  'cargo-binstall',
  'cargo:cargo-ndk',
  'cargo:cargo-nextest',
  'java',
  'android-sdk',
];

/**
 The tools the compose-from-slint Kotlin suites need: the Rust toolchain builds the generator, and Gradle needs the JDK and
 the Android SDK for the Kotlin compilation and the Robolectric tests.
 */
export const ANDROID_APP_COMPOSE_FROM_SLINT_TOOLS: readonly string[] = [
  'rust',
  'java',
  'android-sdk',
];

/**
 The tools each check task needs, by Pants task address. A task this table does not name installs the whole tool set,
 so a new task still runs before anyone measures what it can leave out.
 */
export const ANDROID_APP_TOOLS_OF_TASK: Readonly<Record<string, readonly string[]>> = {
  '//package/music-player/android-app:test:native': [
    'bin',
    'rust',
    'cargo-binstall',
    'cargo:cargo-nextest',
  ],
  '//package/music-player/android-app:lint:clippy': [
    'bin',
    'rust',
    'cargo-binstall',
    'cargo:cargo-ndk',
    'android-sdk',
  ],
  '//package/music-player/android-app:test:unit:app': [
    'rust',
    'java',
    'android-sdk',
  ],
  '//package/music-player/android-app:test:unit': [],
  '//package/music-player/android-app:lint:detekt': ['java',],
  '//package/music-player/android-app:lint:android': [
    'rust',
    'java',
    'android-sdk',
  ],
  '//package/music-player/android-app:test:instrumented:build': [
    'bin',
    'rust',
    'cargo-binstall',
    'cargo:cargo-ndk',
    'java',
    'android-sdk',
  ],
  '//package/music-player/android-app:test:instrumented': [
    'bin',
    'rust',
    'cargo-binstall',
    'cargo:cargo-ndk',
    'java',
    'android-sdk',
  ],
  '//package/music-player/android-app:test:instrumented.device': [
    'bin',
    'rust',
    'cargo-binstall',
    'cargo:cargo-ndk',
    'java',
    'android-sdk',
  ],
};

/**
 The tools one matrix leg installs: those its tasks need, and the JDK when the Kotlin linter's test runs there.

 @param tasks - the Pants task addresses of the leg

 @param linterKotlin - whether the Kotlin linter's test runs on the leg

 @returns the needed tools in {@link ANDROID_APP_TOOLS} order

 @example
 ```ts
 androidAppToolsOfTasks({ tasks: ['//package/music-player/android-app:test.unit'], linterKotlin: false }); // []
 ```
 */
export function androidAppToolsOfTasks({
  tasks,
  linterKotlin,
  composeFromSlint = false,
}: {
  readonly tasks: readonly string[];
  readonly linterKotlin: boolean;
  readonly composeFromSlint?: boolean;
},): readonly string[] {
  /**
   The tools the tasks, the linter and the compose-from-slint suites need.
   */
  const needed = new Set<string>([
    ...(linterKotlin ? ['java',] : []),
    ...(composeFromSlint ? ANDROID_APP_COMPOSE_FROM_SLINT_TOOLS : []),
  ],);
  for (const task of tasks) {
    /**
     The task's tools, or the whole set for a task a later commit adds without a row here.
     */
    const tools = ANDROID_APP_TOOLS_OF_TASK[task] ?? ANDROID_APP_TOOLS;
    for (const tool of tools) needed.add(tool,);
  }
  return ANDROID_APP_TOOLS.filter(function isNeeded(tool: string,): boolean {
    return needed.has(tool,);
  },);
}
