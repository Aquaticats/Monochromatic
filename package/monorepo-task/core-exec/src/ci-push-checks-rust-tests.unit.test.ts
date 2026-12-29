/**
 Cases for which crates the Rust tests check tests: from fixture `BUILD` files and from the repository's own, what a changed
 file selects, what stays red, and what the check's catalogue entry and its data name.

 @module
 */

import {
  readdirSync,
  readFileSync,
} from 'node:fs';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  CRATE_TEST_EXEMPTIONS,
  CRATE_TEST_RUNNER_NEEDS,
  decideRustTestsCheck,
  foldersTestedByOtherChecks,
  manifestGraphOf,
  RUST_TESTS_CHECK_ID,
  rustTestsShardFoldersOf,
  rustTestsShardMatrixOf,
  selectTestedCrates,
  stepsNeededBy,
  targetsReaderOf,
  targetsRunBy,
  testedCratesOf,
  type TestableCrates,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 A commit the stand-in ranges start at.
 */
const BASE = 'a'.repeat(40,);
/**
 A commit the stand-in ranges end at.
 */
const HEAD = 'b'.repeat(40,);

//region Fixture crates

/**
 One target of a generated `BUILD` file.

 @param name - the target's name

 @param dependencies - its execution dependencies

 @param kind - the target type

 @returns the target's lines

 @example
 ```ts
 target({ name: 'test' });
 ```
 */
function target({
  name,
  dependencies = [],
  kind = 'adhoc_tool',
}: {
  readonly name: string;
  readonly dependencies?: readonly string[];
  readonly kind?: string;
},): string {
  return [
    `${kind}(`,
    `    name="${name}",`,
    `    execution_dependencies=[${dependencies.map(function quoted(dependency,) {
      return `"${dependency}"`;
    },)
      .join(', ',)}],`,
    ')',
    '',
  ].join('\n',);
}

/**
 A crate manifest that depends on other crates by path.

 @param paths - the dependencies' paths from the crate

 @returns the manifest's text

 @example
 ```ts
 manifest(['../core-rust']);
 ```
 */
function manifest(paths: readonly string[],): string {
  return [
    '[dependencies]',
    ...paths.map(function dependencyLine(path, at,) {
      return `dependency${String(at,)} = { path = "${path}" }`;
    },),
  ].join('\n',);
}

/**
 The fixture tree's `BUILD` files: a library crate, a program that depends on it, a crate another check's task reaches
 through a dependency, one no check's folders hold, one without a test target, and a package that is no crate.
 */
const FIXTURE_BUILDS: ReadonlyMap<string, string> = new Map([
  [
    'package/a/core-rust',
    target({ name: 'test', },),
  ],
  [
    'package/a/cli',
    target({
      name: 'test',
      dependencies: ['//package/e/core:build',],
      kind: 'run_shell_command',
    },),
  ],
  [
    'package/b/core-rust',
    target({ name: 'test', },),
  ],
  [
    'package/b/runner',
    target({
      name: 'test.unit',
      dependencies: [
        ':_step',
        '//package/b/core-rust:test',
      ],
    },) + target({
      name: '_step',
      dependencies: ['//package/c/core-rust:test',],
    },),
  ],
  [
    'package/c/core-rust',
    target({ name: 'test', },),
  ],
  [
    'package/d/core-rust',
    target({ name: 'lint', },),
  ],
  [
    'package/e/core',
    target({ name: 'test', },) + target({ name: 'build', },),
  ],
],);

/**
 The fixture tree's crate manifests.
 */
const FIXTURE_MANIFESTS = [
  {
    path: 'package/a/core-rust/Cargo.toml',
    text: manifest([],),
  },
  {
    path: 'package/a/cli/Cargo.toml',
    text: manifest(['../core-rust',],),
  },
  {
    path: 'package/b/core-rust/Cargo.toml',
    text: manifest([],),
  },
  {
    path: 'package/c/core-rust/Cargo.toml',
    text: manifest([],),
  },
  {
    path: 'package/d/core-rust/Cargo.toml',
    text: manifest([],),
  },
];

/**
 The fixture tree's other check: it runs the runner's unit tests and is started by folders `b` alone.
 */
const RUNNER_CHECK = {
  id: 'unit-runner',
  title: 'run the runner',
  tier: 'heavy',
  platform: 'linux',
  job: 'heavy-linux',
  marker: 'm',
  reads: [
    'package/b/runner/',
    'package/b/core-rust/',
  ],
  wholeTree: false,
  alwaysRun: false,
  task: '//package/b/runner:test:unit',
} as const;

/**
 What the fixture tree lets the check test.
 */
const FIXTURE = testedCratesOf({
  buildFiles: FIXTURE_BUILDS,
  rootBuildText: '',
  cargoFolders: new Set([
    'package/a/core-rust',
    'package/a/cli',
    'package/b/core-rust',
    'package/c/core-rust',
    'package/d/core-rust',
    'package/a/cli/tests/nested',
  ],),
  cargoGraph: manifestGraphOf(FIXTURE_MANIFESTS,),
  graph: manifestGraphOf(FIXTURE_MANIFESTS,),
  otherChecks: [RUNNER_CHECK,],
  exemptions: [],
},);

/**
 A tool lock naming the compiler and the two tools the runner needs of the fixtures.

 @param rust - the compiler's version

 @param zig - zig's version

 @param other - a tool no crate names

 @returns the lock's text

 @example
 ```ts
 toolLock({ rust: 'nightly-1', zig: '1', other: '1' });
 ```
 */
function toolLock({
  rust,
  zig,
  other,
}: {
  readonly rust: string;
  readonly zig: string;
  readonly other: string;
},): string {
  return JSON.stringify({
    tools: {
      rust: { version: rust, },
      'cargo:cargo-nextest': { version: '1', },
      pants: { version: '1', },
      zig: { version: zig, },
      hyperfine: { version: other, },
    },
  },);
}

/**
 The crates one set of changed paths selects in the fixture tree.

 @param paths - the changed paths

 @param redPackages - the red crates of the record

 @param before - the tool lock at the range's start

 @param after - the tool lock at its head

 @returns the selection

 @example
 ```ts
 await selectionOf({ paths: ['package/a/core-rust/src/lib.rs'] });
 ```
 */
async function selectionOf({
  paths,
  redPackages = [],
  before = '',
  after = '',
}: {
  readonly paths: readonly string[];
  readonly redPackages?: readonly string[];
  readonly before?: string;
  readonly after?: string;
},) {
  return await selectTestedCrates({
    changed: {
      start: BASE,
      paths: new Set(paths,),
    },
    redPackages,
    testable: FIXTURE,
    headCommit: HEAD,
    textAt: async function textAt({ commit, },) {
      return commit === BASE ? before : after;
    },
    needs: [
      {
        folder: 'package/a/cli',
        needs: ['tool:zig',],
        reason: 'fixture',
      },
    ],
  },);
}

//endregion Fixture crates

//region This checkout

/**
 The repository root, which a test file does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 One tracked file's text, or an empty string when the checkout holds no such file.

 @param path - repository-relative path

 @returns the text

 @example
 ```ts
 textOf('BUILD');
 ```
 */
function textOf(path: string,): string {
  try {
    return readFileSync(
      join(
        REPOSITORY_ROOT,
        path,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') return '';
    throw error;
  }
}

/**
 Every package folder of the checkout.
 */
const PACKAGE_FOLDERS: readonly string[] = readdirSync(join(
  REPOSITORY_ROOT,
  'package',
),).flatMap(function foldersOfCategory(category: string,): readonly string[] {
  return readdirSync(
    join(
      REPOSITORY_ROOT,
      'package',
      category,
    ),
    { withFileTypes: true, },
  )
    .filter(function isFolder(entry,): boolean {
      return entry.isDirectory();
    },)
    .map(function folderOfEntry(entry,): string {
      return `package/${category}/${entry.name}`;
    },);
},);

/**
 Each package's `BUILD` text, as the plan reads it.
 */
const BUILD_FILES: ReadonlyMap<string, string> = new Map(PACKAGE_FOLDERS
  .map(function entryOf(folder: string,) {
    return [
      folder,
      textOf(`${folder}/BUILD`,),
    ] as const;
  },)
  .filter(function holdsOne(entry,): boolean {
    return entry[1] !== '';
  },),);

/**
 The crate manifests of the checkout's package folders.
 */
const CARGO_MANIFESTS = PACKAGE_FOLDERS
  .map(function manifestOfFolder(folder: string,) {
    return {
      path: `${folder}/Cargo.toml`,
      text: textOf(`${folder}/Cargo.toml`,),
    };
  },)
  .filter(function holdsText(file,): boolean {
    return file.text !== '';
  },);

/**
 Every manifest of the checkout's package folders.
 */
const ALL_MANIFESTS = [
  ...CARGO_MANIFESTS,
  ...PACKAGE_FOLDERS
    .map(function manifestOfFolder(folder: string,) {
      return {
        path: `${folder}/package.json`,
        text: textOf(`${folder}/package.json`,),
      };
    },)
    .filter(function holdsText(file,): boolean {
      return file.text !== '';
    },),
];

/**
 What can be tested in this checkout.
 */
const TESTABLE: TestableCrates = testedCratesOf({
  buildFiles: BUILD_FILES,
  rootBuildText: textOf('BUILD',),
  cargoFolders: new Set(CARGO_MANIFESTS.map(function folderOfManifest(file,) {
    return file.path
      .slice(
      0,
      -'/Cargo.toml'.length,
      );
  },),),
  cargoGraph: manifestGraphOf(CARGO_MANIFESTS,),
  graph: manifestGraphOf(ALL_MANIFESTS,),
  otherChecks: CHECK_CATALOGUE,
  exemptions: CRATE_TEST_EXEMPTIONS,
},);

/**
 The files commit `e496b86106e` added or changed, from `git show --name-only --format= e496b86106e`.
 */
const E496B86106E_CHANGED_PATHS: readonly string[] = [
  'package/game/gold-inside-out/.gitignore',
  'package/game/gold-inside-out/BUILD',
  'package/game/gold-inside-out/Cargo.lock',
  'package/game/gold-inside-out/Cargo.toml',
  'package/game/gold-inside-out/LICENSES/GPL-3.0-or-later.txt',
  'package/game/gold-inside-out/LICENSES/LGPL-3.0-or-later.txt',
  'package/game/gold-inside-out/README.md',
  'package/game/gold-inside-out/assets/fonts/gold-inside-out.ttf',
  'package/game/gold-inside-out/assets/pictures/colour_0.webp',
  'package/game/gold-inside-out/assets/pictures/colour_1.webp',
  'package/game/gold-inside-out/assets/pictures/colour_10.webp',
  'package/game/gold-inside-out/assets/pictures/colour_11.webp',
  'package/game/gold-inside-out/assets/pictures/colour_12.webp',
  'package/game/gold-inside-out/assets/pictures/colour_13.webp',
  'package/game/gold-inside-out/assets/pictures/colour_14.webp',
  'package/game/gold-inside-out/assets/pictures/colour_2.webp',
  'package/game/gold-inside-out/assets/pictures/colour_3.webp',
  'package/game/gold-inside-out/assets/pictures/colour_4.webp',
  'package/game/gold-inside-out/assets/pictures/colour_5.webp',
  'package/game/gold-inside-out/assets/pictures/colour_6.webp',
  'package/game/gold-inside-out/assets/pictures/colour_7.webp',
  'package/game/gold-inside-out/assets/pictures/colour_8.webp',
  'package/game/gold-inside-out/assets/pictures/colour_9.webp',
  'package/game/gold-inside-out/assets/pictures/surface_0.webp',
  'package/game/gold-inside-out/assets/pictures/surface_1.webp',
  'package/game/gold-inside-out/assets/pictures/surface_10.webp',
  'package/game/gold-inside-out/assets/pictures/surface_11.webp',
  'package/game/gold-inside-out/assets/pictures/surface_12.webp',
  'package/game/gold-inside-out/assets/pictures/surface_13.webp',
  'package/game/gold-inside-out/assets/pictures/surface_14.webp',
  'package/game/gold-inside-out/assets/pictures/surface_2.webp',
  'package/game/gold-inside-out/assets/pictures/surface_3.webp',
  'package/game/gold-inside-out/assets/pictures/surface_4.webp',
  'package/game/gold-inside-out/assets/pictures/surface_5.webp',
  'package/game/gold-inside-out/assets/pictures/surface_6.webp',
  'package/game/gold-inside-out/assets/pictures/surface_7.webp',
  'package/game/gold-inside-out/assets/pictures/surface_8.webp',
  'package/game/gold-inside-out/assets/pictures/surface_9.webp',
  'package/game/gold-inside-out/bake/Cargo.lock',
  'package/game/gold-inside-out/bake/Cargo.toml',
  'package/game/gold-inside-out/bake/LICENSES/GPL-3.0-or-later.txt',
  'package/game/gold-inside-out/bake/LICENSES/LGPL-3.0-or-later.txt',
  'package/game/gold-inside-out/bake/examples/leaves/main.rs',
  'package/game/gold-inside-out/bake/examples/leaves/meet.rs',
  'package/game/gold-inside-out/bake/examples/speed.rs',
  'package/game/gold-inside-out/bake/src/lib.rs',
  'package/game/gold-inside-out/bake/src/main.rs',
  'package/game/gold-inside-out/bake/src/models.rs',
  'package/game/gold-inside-out/bake/src/sdf.rs',
  'package/game/gold-inside-out/bake/src/squadron.rs',
  'package/game/gold-inside-out/flight.png',
  'package/game/gold-inside-out/phone/AndroidManifest.xml',
  'package/game/gold-inside-out/phone/Cargo.lock',
  'package/game/gold-inside-out/phone/Cargo.toml',
  'package/game/gold-inside-out/phone/LICENSES/GPL-3.0-or-later.txt',
  'package/game/gold-inside-out/phone/LICENSES/LGPL-3.0-or-later.txt',
  'package/game/gold-inside-out/phone/icon.py',
  'package/game/gold-inside-out/phone/java/game/goldinsideout/Main.java',
  'package/game/gold-inside-out/phone/res/mipmap-anydpi-v26/icon.xml',
  'package/game/gold-inside-out/phone/res/mipmap-xxxhdpi/icon_back.png',
  'package/game/gold-inside-out/phone/res/mipmap-xxxhdpi/icon_front.png',
  'package/game/gold-inside-out/phone/res/values/styles.xml',
  'package/game/gold-inside-out/phone/src/lib.rs',
  'package/game/gold-inside-out/phone/src/trouble.rs',
  'package/game/gold-inside-out/src/bin/autoplay.rs',
  'package/game/gold-inside-out/src/bin/hitches.rs',
  'package/game/gold-inside-out/src/bin/mapview.rs',
  'package/game/gold-inside-out/src/bin/raycount.rs',
  'package/game/gold-inside-out/src/bin/trials.rs',
  'package/game/gold-inside-out/src/bin/tune.rs',
  'package/game/gold-inside-out/src/cards.rs',
  'package/game/gold-inside-out/src/frames.rs',
  'package/game/gold-inside-out/src/game/ahead.rs',
  'package/game/gold-inside-out/src/game/arms.rs',
  'package/game/gold-inside-out/src/game/arms/blade.rs',
  'package/game/gold-inside-out/src/game/arms/bombs.rs',
  'package/game/gold-inside-out/src/game/arms/cannon.rs',
  'package/game/gold-inside-out/src/game/arms/gunship.rs',
  'package/game/gold-inside-out/src/game/arms/missiles.rs',
  'package/game/gold-inside-out/src/game/blaze.rs',
  'package/game/gold-inside-out/src/game/bot.rs',
  'package/game/gold-inside-out/src/game/flight.rs',
  'package/game/gold-inside-out/src/game/foes.rs',
  'package/game/gold-inside-out/src/game/mod.rs',
  'package/game/gold-inside-out/src/game/nav.rs',
  'package/game/gold-inside-out/src/game/pilot.rs',
  'package/game/gold-inside-out/src/game/plan.rs',
  'package/game/gold-inside-out/src/game/planes.rs',
  'package/game/gold-inside-out/src/game/scars.rs',
  'package/game/gold-inside-out/src/game/shop.rs',
  'package/game/gold-inside-out/src/game/sights.rs',
  'package/game/gold-inside-out/src/game/sites.rs',
  'package/game/gold-inside-out/src/game/tape.rs',
  'package/game/gold-inside-out/src/game/think.rs',
  'package/game/gold-inside-out/src/game/weapons.rs',
  'package/game/gold-inside-out/src/game/wing.rs',
  'package/game/gold-inside-out/src/game/works.rs',
  'package/game/gold-inside-out/src/game/wrecks.rs',
  'package/game/gold-inside-out/src/input.rs',
  'package/game/gold-inside-out/src/lib.rs',
  'package/game/gold-inside-out/src/main.rs',
  'package/game/gold-inside-out/src/maths.rs',
  'package/game/gold-inside-out/src/realtime.rs',
  'package/game/gold-inside-out/src/render/astc.rs',
  'package/game/gold-inside-out/src/render/closeups.rs',
  'package/game/gold-inside-out/src/render/common.wgsl',
  'package/game/gold-inside-out/src/render/daylight.rs',
  'package/game/gold-inside-out/src/render/finish.rs',
  'package/game/gold-inside-out/src/render/finish.wgsl',
  'package/game/gold-inside-out/src/render/grain.rs',
  'package/game/gold-inside-out/src/render/ground.wgsl',
  'package/game/gold-inside-out/src/render/land.rs',
  'package/game/gold-inside-out/src/render/land.wgsl',
  'package/game/gold-inside-out/src/render/light.wgsl',
  'package/game/gold-inside-out/src/render/marks.rs',
  'package/game/gold-inside-out/src/render/marks.wgsl',
  'package/game/gold-inside-out/src/render/mod.rs',
  'package/game/gold-inside-out/src/render/pictures.rs',
  'package/game/gold-inside-out/src/render/pictures.wgsl',
  'package/game/gold-inside-out/src/render/sprites.rs',
  'package/game/gold-inside-out/src/render/sprites.wgsl',
  'package/game/gold-inside-out/src/render/squeeze.rs',
  'package/game/gold-inside-out/src/render/steady.wgsl',
  'package/game/gold-inside-out/src/render/stream.rs',
  'package/game/gold-inside-out/src/render/view.rs',
  'package/game/gold-inside-out/src/settings.rs',
  'package/game/gold-inside-out/src/show.rs',
  'package/game/gold-inside-out/src/show/arms.rs',
  'package/game/gold-inside-out/src/show/harm.rs',
  'package/game/gold-inside-out/src/start.rs',
  'package/game/gold-inside-out/src/touch.rs',
  'package/game/gold-inside-out/src/trial.rs',
  'package/game/gold-inside-out/src/tuning.rs',
  'package/game/gold-inside-out/src/ui/hud.rs',
  'package/game/gold-inside-out/src/ui/menu.rs',
  'package/game/gold-inside-out/src/ui/mod.rs',
  'package/game/gold-inside-out/src/ui/pads.rs',
  'package/game/gold-inside-out/src/world/buildings.rs',
  'package/game/gold-inside-out/src/world/level.rs',
  'package/game/gold-inside-out/src/world/mod.rs',
  'package/game/gold-inside-out/src/world/noise.rs',
  'package/game/gold-inside-out/src/world/scars.rs',
  'package/game/gold-inside-out/src/world/shadows.rs',
  'package/game/gold-inside-out/src/world/terrain.rs',
  'package/game/gold-inside-out/tests/aim.rs',
  'package/game/gold-inside-out/tests/balance.rs',
  'package/game/gold-inside-out/tests/bars.rs',
  'package/game/gold-inside-out/tests/cards.rs',
  'package/game/gold-inside-out/tests/common/mod.rs',
  'package/game/gold-inside-out/tests/fire.rs',
  'package/game/gold-inside-out/tests/fuel.rs',
  'package/game/gold-inside-out/tests/gold.rs',
  'package/game/gold-inside-out/tests/hands.rs',
  'package/game/gold-inside-out/tests/harm.rs',
  'package/game/gold-inside-out/tests/pads.rs',
  'package/game/gold-inside-out/tests/prices.rs',
  'package/game/gold-inside-out/tests/repeat.rs',
  'package/game/gold-inside-out/tests/rivals.rs',
  'package/game/gold-inside-out/tests/rules.rs',
  'package/game/gold-inside-out/tests/squadron.rs',
  'package/game/gold-inside-out/tests/weapons.rs',
  'package/game/gold-inside-out/tools/make_font.py',
  'package/game/gold-inside-out/tools/pack.py',
];

/**
 What a change of some paths selects among the tested crates of this checkout.

 @param paths - the changed paths

 @returns the selection

 @example
 ```ts
 await checkoutSelectionOf({ paths: ['rust-catalog.toml'] });
 ```
 */
async function checkoutSelectionOf({ paths, }: { readonly paths: readonly string[]; },) {
  return await selectTestedCrates({
    changed: {
      start: BASE,
      paths: new Set(paths,),
    },
    redPackages: [],
    testable: TESTABLE,
    headCommit: HEAD,
    textAt: async function noText(): Promise<string> {
      return '';
    },
  },);
}

/**
 Whether a `BUILD` text declares a window test.

 @param text - the file's text

 @returns whether it does

 @example
 ```ts
 declaresWindowTest('adhoc_tool(\n    name="test.wayland",\n)');
 ```
 */
function declaresWindowTest(text: string,): boolean {
  return text.includes('\n    name="test.wayland",\n',);
}

//endregion This checkout

await describe({
  name: '',
  children: [
    describe({
      name: testedCratesOf.name,
      children: [
        it({
          name: 'tests every crate with a test target of its own, whatever kind of target it is, and no folder without one',
          fn: async () => {
            /**
             The folders the fixture tree lets the check test.
             */
            const folders = [...FIXTURE.tested
              .keys(),];
            expect(folders,).toEqual([
              'package/a/cli',
              'package/a/core-rust',
              'package/c/core-rust',
            ],);
          },
        },),
        it({
          name: 'leaves a crate to the check whose task runs its test target through dependencies, only when that check is started by the crate folder',
          fn: async () => {
            /**
             The fixture tree's targets.
             */
            const targetsOf = targetsReaderOf({
              buildFiles: FIXTURE_BUILDS,
              rootBuildText: '',
            },);
            expect([...targetsRunBy({
              task: '//package/b/runner:test:unit',
              targetsOf,
            },),],).toContain('package/c/core-rust:test',);
            expect([...foldersTestedByOtherChecks({
              targetsOf,
              otherChecks: [RUNNER_CHECK,],
            },),],).toEqual(['package/b/core-rust',],);
            expect(FIXTURE.leftOut,).toEqual(new Set(['package/b/core-rust',],),);
          },
        },),
        it({
          name: 'tests the crates the removed scanner, linter, Git wrapper and rust-cli-fy checks ran, and leaves only the cargo-shadow crate and the exemptions',
          fn: async () => {
            for (const folder of [
              'package/git-policy/cli.container-tests',
              'package/git-policy/cli.e2e',
              'package/git-policy/cli.mutation',
              'package/forbidden-strings/cli',
              'package/fy/cli-rust',
              'package/linter/monochromatic-lint',
            ]) {
              expect(TESTABLE.tested
                .has(folder,),).toBe(true,);
              expect(TESTABLE.leftOut,).not.toContain(folder,);
            }
            for (const folder of [
              'package/cargo-shadow/cli',
              'package/windows-firewall/windows-access-rust',
            ]) {
              expect(TESTABLE.leftOut,).toContain(folder,);
              expect(TESTABLE.tested
                .has(folder,),).toBe(false,);
            }
            expect([...TESTABLE.leftOut,].toSorted(),).toStrictEqual([
              'package/cargo-shadow/cli',
              'package/windows-firewall/windows-access-rust',
            ],);
            // Their speed tests are compiled only for systems other than Windows, so no other check reaches them.
            for (const folder of [
              'package/windows-firewall/rule-core-rust',
              'package/windows-firewall/service-messages-rust',
            ])
              expect(TESTABLE.tested
                .has(folder,),).toBe(true,);
          },
        },),
        it({
          name: 'follows no declared read of a package that holds no crate and only the manifests reach, for a test that runs Cargo alone',
          fn: async () => {
            /**
             What a crate whose test declares its whole tooling closure is selected by.
             */
            const reads = TESTABLE.tested
              .get('package/forbidden-strings/core',)
              ?.outsideReads
              ?? [];
            expect(reads.some(function isHarness(pattern,): boolean {
              return pattern.startsWith('package/test-harness/core/',);
            },),).toBe(false,);
            expect(reads.some(function isCrate(pattern,): boolean {
              return pattern.startsWith('package/mutation-test/cli-cargo-mutants/',);
            },),).toBe(true,);
          },
        },),
        it({
          name: 'tests the crates of this checkout that no other check runs, the git-policy fuzz sidecar among them, and the firewall crates with tests of their own for other systems',
          fn: async () => {
            for (const folder of [
              'package/jsonc-edit/core-rust',
              'package/git-policy/cli.fuzz',
              'package/music-player/desktop-app',
              'package/linter/monochromatic-lint-closure',
              'package/media-controls/core-rust',
              'package/wg/cli-quicker-exempt',
              'package/windows-firewall/command-app',
              'package/windows-firewall/pop-up-app',
              'package/windows-firewall/service-app',
            ]) expect(TESTABLE.tested
              .has(folder,),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the left-out entries and runner needs',
      children: [
        it({
          name: 'name a crate test target that exists, and a check of the catalogue when another one runs the tests',
          fn: async () => {
            for (const entry of CRATE_TEST_EXEMPTIONS) {
              /**
               The folder the entry's task names.
               */
              const folder = entry.task
                .slice(
                '//'.length,
                -':test'.length,
                );
              expect(BUILD_FILES.get(folder,),).toContain('\n    name="test",\n',);
              if (entry.coveredBy !== undefined) expect(CHECK_CATALOGUE.map(function idOf(check,) {
                return check.id;
              },),).toContain(entry.coveredBy,);
            }
          },
        },),
        it({
          name: 'give every crate with a window test what the nested compositor needs',
          fn: async () => {
            for (const [folder, text,] of BUILD_FILES) {
              if (!declaresWindowTest(text,)) continue;
              if (!TESTABLE.tested
                .has(folder,)) continue;
              /**
               What the crate's tests need of the runner.
               */
              const needs = new Set(CRATE_TEST_RUNNER_NEEDS
                .filter(function isOfCrate(need,): boolean {
                  return need.folder === folder;
                },)
                .flatMap(function wordsOf(need,): readonly string[] {
                  return need.needs;
                },),);
              expect({
                folder,
                missing: [
                  'apt:dbus',
                  'apt:libegl-mesa0',
                  'apt:libgl1-mesa-dri',
                  'apt:libwayland-dev',
                ].filter(function isNotNamed(word: string,): boolean {
                  return !needs.has(word,);
                },),
              },).toEqual({
                folder,
                missing: [],
              },);
            }
          },
        },),
        it({
          name: 'name crates the check tests, or another check tests for it, and tasks that exist',
          fn: async () => {
            /**
             The crates another check tests, which the publish workflow's test job tests through that check's task.
             */
            const coveredFolders = new Set(CRATE_TEST_EXEMPTIONS.filter(function isCovered(entry,) {
              return entry.coveredBy !== undefined;
            },)
              .map(function folderOfEntry(entry,) {
                return entry.task
                  .slice(
                  '//'.length,
                  -':test'.length,
                  );
              },),);
            for (const need of CRATE_TEST_RUNNER_NEEDS) {
              expect(TESTABLE.tested
                .has(need.folder,) || coveredFolders.has(need.folder,),).toBe(true,);
              for (const step of stepsNeededBy({
                folder: need.folder,
                needs: [need,],
              },)) {
                // An image or a file a crate needs stands in no `BUILD` file.
                if (step.kind !== 'task') continue;
                /**
                 The task's folder and target name.
                 */
                const [folder, targetName,] = step.target
                  .slice('//'.length,)
                  .split(':',);
                expect(BUILD_FILES.get(folder ?? '',),).toContain(`\n    name="${targetName ?? ''}",\n`,);
              }
            }
          },
        },),
      ],
    },),
    describe({
      name: selectTestedCrates.name,
      children: [
        it({
          name: 'selects the moved crates when a file their tests read outside their folders changes',
          fn: async () => {
            /**
             The moved crates by the extra read that starts their tests.
             */
            const expected = new Map<string, readonly string[]>([
              ['monochromatic-lint.config.jsonc', [
                'package/git-policy/cli.container-tests',
                'package/git-policy/cli.e2e',
                'package/git-policy/cli.mutation',
                'package/linter/monochromatic-lint',
              ],],
              ['package/crate-release/cli/releasable-crates.json', [
                'package/git-policy/cli.container-tests',
                'package/git-policy/cli.e2e',
                'package/git-policy/cli.mutation',
              ],],
              ['doc/planning/cli-git-source-layout-groups.json', [
                'package/git-policy/cli.container-tests',
                'package/git-policy/cli.e2e',
                'package/git-policy/cli.mutation',
              ],],
              ['doc/planning/cli-git-zfs-account-companion-cost.md', [
                'package/git-policy/cli.container-tests',
                'package/git-policy/cli.e2e',
                'package/git-policy/cli.mutation',
              ],],
              ['package/linter/monochromatic-lint.fuzz/bin/build-image.ts', [
                'package/git-policy/cli.container-tests',
                'package/git-policy/cli.e2e',
                'package/git-policy/cli.mutation',
              ],],
            ],);
            /**
             Each path with the crates its change selects.
             */
            const selectedEntries = await Promise.all([...expected.keys(),].map(async function selectedOf(path: string,) {
              /**
               What the change selects.
               */
              const selection = await selectTestedCrates({
                changed: {
                  start: BASE,
                  paths: new Set([path,],),
                },
                redPackages: [],
                testable: TESTABLE,
                headCommit: HEAD,
                textAt: async function noText(): Promise<string> {
                  return '';
                },
              },);
              return [
                path,
                selection.packages,
              ] as const;
            },),);
            /**
             The crates each change selects, by path.
             */
            const selectedByPath = new Map(selectedEntries);
            for (const [path, folders,] of expected) {
              for (const folder of folders) expect(selectedByPath.get(path,),).toContain(folder,);
            }
          },
        },),
        it({
          name: 'selects the dependency catalog crate for the manifests commit e496b86106e changed and not every crate',
          fn: async () => {
            /**
             The selection for the files commit e496b86106e added or changed.
             */
            const manifests = await checkoutSelectionOf({ paths: E496B86106E_CHANGED_PATHS, });
            expect(manifests.all,).toBe(false,);
            expect(manifests.packages,).toContain('package/dependency-catalog/core-native',);
            /**
             Each file the catalog tests read outside their package, alone.
             */
            await Promise.all([
              'file-enforcer.config.jsonc',
              'package/chromapm/cli/Cargo.toml',
              'rust-catalog.toml',
            ].map(async function selectsCatalogTest(path: string,) {
              /**
               What a change of that file alone selects.
               */
              const selection = await checkoutSelectionOf({ paths: [path,], });
              expect(selection.all,).toBe(false,);
              expect(selection.packages,).toContain('package/dependency-catalog/core-native',);
            },),);
          },
        },),
        it({
          name: 'does not select the dependency catalog crate for a push that changes one source file only',
          fn: async () => {
            /**
             What a push changing one source file alone selects.
             */
            const selection = await checkoutSelectionOf({ paths: ['package/chromapm/cli/src/main.rs',], });
            expect(selection.all,).toBe(false,);
            expect(selection.packages,).not.toContain('package/dependency-catalog/core-native',);
          },
        },),
        it({
          name: 'selects a changed crate and the crates that depend on it by path, and no other',
          fn: async () => {
            expect((await selectionOf({ paths: ['package/a/core-rust/src/lib.rs',], },)).packages,).toEqual([
              'package/a/cli',
              'package/a/core-rust',
            ],);
          },
        },),
        it({
          name: 'selects every crate with a window test when the nested compositor it starts changes',
          fn: async () => {
            /**
             The crates of this checkout that declare a window test.
             */
            const windowed = [...TESTABLE.tested
              .keys(),]
              .filter(function declaresOne(folder: string,): boolean {
                return declaresWindowTest(BUILD_FILES.get(folder,) ?? '',);
              },);
            expect(windowed,).toContain('package/browser-selector/desktop-app',);
            expect(windowed,).toContain('package/ide/app',);
            expect(windowed,).toContain('package/system-monitor/app',);
            /**
             What a change of the compositor's sources selects.
             */
            const selected = await selectTestedCrates({
              changed: {
                start: BASE,
                paths: new Set(['package/nested-wayland-session/cli/src/main.rs',],),
              },
              redPackages: [],
              testable: TESTABLE,
              headCommit: HEAD,
              textAt: async function noText(): Promise<string> {
                return '';
              },
            },);
            expect(windowed.filter(function isLeftOut(folder: string,): boolean {
              return !selected.packages
                .includes(folder,);
            },),).toEqual([],);
          },
        },),
        it({
          name: 'selects a crate whose test runs a changed package\'s task first',
          fn: async () => {
            expect((await selectionOf({ paths: ['package/e/core/src/index.ts',], },)).packages,)
              .toEqual(['package/a/cli',],);
          },
        },),
        it({
          name: 'selects nothing for a change outside every crate and what crates read',
          fn: async () => {
            expect(await selectionOf({ paths: [
              'README.md',
              'clippy.toml',
              'package/d/core-rust/src/lib.rs',
            ], },),).toEqual({
              all: false,
              packages: [],
            },);
          },
        },),
        it({
          name: 'selects every crate for Cargo\'s repository settings and the settings of the program that starts the tests',
          fn: async () => {
            expect((await selectionOf({ paths: ['.cargo/config.toml',], },)).all,).toBe(true,);
            expect((await selectionOf({ paths: ['pants.toml',], },)).all,).toBe(true,);
          },
        },),
        it({
          name: 'selects every crate when the tool lock moves the compiler, the crates that name a moved tool when it moves that, and none for another tool',
          fn: async () => {
            /**
             The lock the range starts at.
             */
            const before = toolLock({
              rust: 'nightly-1',
              zig: '1',
              other: '1',
            },);
            expect((await selectionOf({
              paths: ['chromapm.lock.json',],
              before,
              after: toolLock({
                rust: 'nightly-2',
                zig: '1',
                other: '1',
              },),
            },)).all,).toBe(true,);
            expect((await selectionOf({
              paths: ['chromapm.lock.json',],
              before,
              after: toolLock({
                rust: 'nightly-1',
                zig: '2',
                other: '1',
              },),
            },)).packages,).toEqual(['package/a/cli',],);
            expect(await selectionOf({
              paths: ['chromapm.lock.json',],
              before,
              after: toolLock({
                rust: 'nightly-1',
                zig: '1',
                other: '2',
              },),
            },),).toEqual({
              all: false,
              packages: [],
            },);
          },
        },),
        it({
          name: 'keeps a red crate selected, also one that lost its test target, and lets go one another check now runs',
          fn: async () => {
            expect((await selectionOf({
              paths: ['README.md',],
              redPackages: [
                'package/c/core-rust',
                'package/d/core-rust',
                'package/b/core-rust',
                'package/gone/core-rust',
              ],
            },)).packages,).toEqual([
              'package/c/core-rust',
              'package/d/core-rust',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: decideRustTestsCheck.name,
      children: [
        it({
          name: 'says in a request that nothing the Rust crates\' tests read changed, and starts nothing',
          fn: async () => {
            /**
             The decision for a request that changed one document.
             */
            const decision = await decideRustTestsCheck({
              record: { kind: 'absent', },
              kind: 'request',
              requestChanged: {
                start: BASE,
                paths: new Set(['README.md',],),
              },
              changedPathsFrom: async function unused(start,) {
                return {
                  start,
                  paths: new Set<string>(),
                };
              },
              testable: FIXTURE,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.reason,).toBe('nothing the Rust crates\' tests read changed in the request',);
          },
        },),
        it({
          name: 'fails without running anything when the record store cannot be read, as a heavy check does',
          fn: async () => {
            /**
             The decision of a push whose record could not be read.
             */
            const decision = await decideRustTestsCheck({
              record: {
                kind: 'unreadable',
                message: 'boom',
              },
              kind: 'push-main',
              requestChanged: {
                start: BASE,
                paths: new Set<string>(),
              },
              changedPathsFrom: async function unused(start,) {
                return {
                  start,
                  paths: new Set<string>(),
                };
              },
              testable: FIXTURE,
              headCommit: HEAD,
              textAt: async function nothing() {
                return '';
              },
            },);
            expect(decision.run,).toBe(false,);
            expect(decision.fail,).toBe(true,);
          },
        },),
        it({
          name: 'is the check of the catalogue that the rust-tests job runs',
          fn: async () => {
            expect(CHECK_CATALOGUE.find(function isRustTests(check,) {
              return check.id === RUST_TESTS_CHECK_ID;
            },)
              ?.job,).toBe('rust-tests',);
          },
        },),
      ],
    },),
    describe({
      name: rustTestsShardMatrixOf.name,
      children: [
        it({
          name: 'starts no more legs than there are crates, and gives every crate to exactly one leg',
          fn: async () => {
            /**
             The crates of one plan.
             */
            const folders = [...TESTABLE.tested
              .keys(),];
            /**
             The legs of their matrix.
             */
            const legs = JSON.parse(rustTestsShardMatrixOf({ packages: folders.join(' ',), },),) as readonly {
              readonly shard: number;
              readonly shards: number;
            }[];
            expect(legs.length,).toBeLessThanOrEqual(folders.length,);
            expect(legs.flatMap(function cratesOfLeg(leg,) {
              return rustTestsShardFoldersOf({
                packages: folders.join(' ',),
                shard: {
                  index: leg.shard,
                  total: leg.shards,
                },
              },);
            },)
              .toSorted(),).toEqual(folders.toSorted(),);
            /**
             The matrix of a plan that holds one crate.
             */
            const single: unknown = JSON.parse(rustTestsShardMatrixOf({ packages: folders[0] ?? '', },),);
            expect(single,).toEqual([
              {
                shard: 1,
                shards: 1,
              },
            ],);
          },
        },),
      ],
    },),
  ],
},);
