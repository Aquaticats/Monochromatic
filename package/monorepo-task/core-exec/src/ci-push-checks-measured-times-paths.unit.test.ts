/**
 Controls that a change of any list of measured times chooses no package for any per-package check, while a change of
 another file of the same package still chooses the package it belongs to.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  MEASURED_TIMES_PATHS,
  selectTestedPackages,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  CHECK_CATALOGUE,
  coverageOf,
  selectOxlintPackages,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  selectClosurePackages,
} from '../dist/final/node/ci-push-checks-closure-testing.mjs';
import { selectTestedCrates, } from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';
import { selectRustLintCrates, } from '../dist/final/node/ci-push-checks-rust-lint-testing.mjs';
import { selectContainerTests, } from '../dist/final/node/ci-push-checks-container-tests-testing.mjs';
import { selectFuzzTasks, } from '../dist/final/node/ci-push-checks-fuzz-testing.mjs';

//region Fixtures

/**
 The package folder the measured-time lists sit in.
 */
const FOLDER = 'package/monorepo-task/core-exec';

/**
 A repository commit.
 */
const BASE = 'a'.repeat(40,);

/**
 The commit under test.
 */
const HEAD = 'b'.repeat(40,);

/**
 A graph with no manifests.
 */
const EMPTY_GRAPH = {
  folderOfName: new Map<string, string>(),
  declares: new Map<string, ReadonlySet<string>>(),
};

/**
 The package test target of the folder.
 */
const PACKAGE_TARGET = {
  folder: FOLDER,
  unitTestTask: `//${FOLDER}:test:unit`,
  typeCheckTask: `//${FOLDER}:lint:types`,
  testTasks: [],
  tsconfigFolders: [],
  taskDependencyFolders: [],
  outsideReads: [],
};

/**
 The testable package set holding the folder, with every measured-time path as a job file.
 */
const TESTABLE_PACKAGES = {
  tested: new Map([[
    FOLDER,
    PACKAGE_TARGET,
  ],],),
  leftOut: new Set<string>(),
  present: new Set([FOLDER,],),
  sharedInputs: [],
  jobFiles: MEASURED_TIMES_PATHS,
};

/**
 A range that changes one path.
 */
function rangeOf(path: string,): {
  readonly start: string;
  readonly paths: ReadonlySet<string>;
} {
  return {
    start: BASE,
    paths: new Set([path,],),
  };
}

/**
 A reader that answers no commit text.
 */
const NO_TEXT = async function noText() {
  return '';
};

//endregion Fixtures

await describe({
  name: '',
  children: [
    it({
      name: 'selects no package, crate or task for a changed measured-time list, and still selects a changed source file',
      fn: async () => {
        /**
         The container task address.
         */
        const containerAddress = `//${FOLDER}:test.container`;
        /**
         The fuzz task address and its package folder.
         */
        const fuzzFolder = `${FOLDER}.fuzz`;
        const fuzzAddress = `//${fuzzFolder}:fuzz`;
        /**
         The graph in which the fuzz package reads the package folder.
         */
        const fuzzGraph = {
          folderOfName: new Map<string, string>(),
          declares: new Map([[
            fuzzFolder,
            new Set([FOLDER,],),
          ],],),
        };
        for (const path of MEASURED_TIMES_PATHS) {
          const changed = rangeOf(path,);
          expect({
            path,
            packages: await selectTestedPackages({
              changed,
              redPackages: [],
              graph: EMPTY_GRAPH,
              testable: TESTABLE_PACKAGES,
              headCommit: HEAD,
              textAt: NO_TEXT,
            },),
          },).toStrictEqual({
            path,
            packages: {
              all: false,
              packages: [],
            },
          },);
          expect({
            path,
            lint: selectOxlintPackages({
              changed,
              graph: EMPTY_GRAPH,
              redPackages: [],
              lintable: {
                linted: new Set([FOLDER,],),
                present: new Set([FOLDER,],),
              },
              jobFiles: MEASURED_TIMES_PATHS,
            },),
          },).toStrictEqual({
            path,
            lint: {
              all: false,
              packages: [],
            },
          },);
          expect({
            path,
            closure: selectClosurePackages({
              changed,
              graph: EMPTY_GRAPH,
              cargoFolders: new Set([FOLDER,],),
              redPackages: [],
              jobFiles: MEASURED_TIMES_PATHS,
            },),
          },).toStrictEqual({
            path,
            closure: {
              all: false,
              packages: [],
            },
          },);
          expect({
            path,
            rustTests: await selectTestedCrates({
              changed,
              redPackages: [],
              testable: {
                tested: new Map([[
                  FOLDER,
                  PACKAGE_TARGET,
                ],],),
                leftOut: new Set<string>(),
                present: new Set([FOLDER,],),
                sharedInputs: [],
                jobFiles: [],
                cargoGraph: EMPTY_GRAPH,
              },
              headCommit: HEAD,
              textAt: NO_TEXT,
            },),
          },).toStrictEqual({
            path,
            rustTests: {
              all: false,
              packages: [],
            },
          },);
          expect({
            path,
            rustLint: await selectRustLintCrates({
              changed,
              redPackages: [],
              graph: EMPTY_GRAPH,
              cargoFolders: new Set([FOLDER,],),
              headCommit: HEAD,
              textAt: NO_TEXT,
            },),
          },).toStrictEqual({
            path,
            rustLint: {
              all: false,
              packages: [],
            },
          },);
          expect({
            path,
            container: await selectContainerTests({
              changed,
              redTasks: [],
              graph: EMPTY_GRAPH,
              testable: {
                tested: new Map([[
                  containerAddress,
                  {
                    folder: FOLDER,
                    address: containerAddress,
                    outsideReads: [],
                    taskDependencyFolders: [],
                  },
                ],],),
              },
              headCommit: HEAD,
              textAt: NO_TEXT,
            },),
          },).toStrictEqual({
            path,
            container: {
              all: false,
              packages: [],
            },
          },);
          expect({
            path,
            fuzz: await selectFuzzTasks({
              changed,
              redTasks: [],
              graph: fuzzGraph,
              testable: {
                tested: new Map([[
                  fuzzAddress,
                  {
                    folder: fuzzFolder,
                    address: fuzzAddress,
                    outsideReads: [],
                    taskDependencyFolders: [],
                  },
                ],],),
              },
              headCommit: HEAD,
              textAt: NO_TEXT,
              needs: [],
            },),
          },).toStrictEqual({
            path,
            fuzz: {
              all: false,
              packages: [],
            },
          },);
        }
        /**
         A source file of the same package that is not a measured-time list.
         */
        const other = `${FOLDER}/src/other.ts`;
        expect(await selectTestedPackages({
          changed: rangeOf(other,),
          redPackages: [],
          graph: EMPTY_GRAPH,
          testable: TESTABLE_PACKAGES,
          headCommit: HEAD,
          textAt: NO_TEXT,
        },),).toStrictEqual({
          all: false,
          packages: [FOLDER,],
        },);
        expect(selectOxlintPackages({
          changed: rangeOf(other,),
          graph: EMPTY_GRAPH,
          redPackages: [],
          lintable: {
            linted: new Set([FOLDER,],),
            present: new Set([FOLDER,],),
          },
          jobFiles: MEASURED_TIMES_PATHS,
        },),).toStrictEqual({
          all: false,
          packages: [FOLDER,],
        },);
      },
    },),
    it({
      name: 'starts neither the Android app check nor the Kotlin linter check on their measured-time list, while another app file still starts them',
      fn: async () => {
        /**
         The Android app check.
         */
        const android = CHECK_CATALOGUE.find(function isAndroid(check,) {
          return check.id === 'music-player-android-app';
        },);
        /**
         The Kotlin linter check.
         */
        const linter = CHECK_CATALOGUE.find(function isLinter(check,) {
          return check.id === 'linter-kotlin';
        },);
        if ((android === undefined) || (linter === undefined)) throw new Error('the catalogue holds no Android check',);
        /**
         The measured Android app times path.
         */
        const timesPath = `${FOLDER}/src/ci-push-checks-android-app-times.data.ts`;
        /**
         Another program of the Android job.
         */
        const otherPath = `${FOLDER}/src/ci-push-checks-android-app-checks.ts`;
        expect(coverageOf({
          check: android,
          changed: rangeOf(timesPath,),
          graph: EMPTY_GRAPH,
        },).changeCount,).toBe(0,);
        expect(coverageOf({
          check: linter,
          changed: rangeOf(timesPath,),
          graph: EMPTY_GRAPH,
        },).changeCount,).toBe(0,);
        expect(coverageOf({
          check: android,
          changed: rangeOf(otherPath,),
          graph: EMPTY_GRAPH,
        },).changeCount,).toBeGreaterThan(0,);
      },
    },),
  ],
},);
