/**
 Controls that no ordinary unit test of this package writes a machine record
 into the account's home folder: the provider-neutral run-commit core puts the
 record it writes into the store the caller gives it, and every unit test that
 reaches a record-writing entry point gives it a store or an environment of its
 own.

 @module
 */

import {
  mkdtemp,
  mkdtempDisposable,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import type {
  CreatedMachine,
  RunCommitPort,
} from '../dist/final/node/index.mjs';
import { assertMvmFoldersInsideHome, } from './fixture.mvm-folders-inside-home.ts';
import { copyGitRepository, } from './fixture.git-repository.ts';

//region Disposable home

/**
 Home directory for this test process, set before the package loads, so the
 provider record store the package resolves by default is disposable too.
 */
const home = await mkdtempDisposable(join(
  scratchRoot(),
  'mvm-machine-record-isolation-home-',
),);
process.env.HOME = home.path;
process.env.XDG_CACHE_HOME = join(home.path, 'cache',);

const {
  createProviderRecordStore,
  runCommitWithPorts,
} = await import('../dist/final/node/index.mjs');
assertMvmFoldersInsideHome({
  home: home.path,
  mvmFolders: await import('../dist/final/node/index.mjs'),
},);

//endregion Disposable home

//region Constants

/**
 Entry points a unit test calls to write a machine record into the account's
 default record folder unless the test gives it a store or an environment of
 its own.
 */
const RECORD_WRITING_ENTRIES = [
  'runCommitWithPorts',
  'ephemeralRun',
  'ovhRun',
  'hetznerRun',
  'beamRun',
  'gcloudRun',
  'podmanRun',
  'beamContainerRun',
  'gcloudRunRun',
] as const;

/**
 Text in a unit test file showing its records stay in a folder of the test's
 own: a record-folder environment variable, a disposable home, or a record store
 it builds itself.
 */
const ISOLATION_MARKERS = [
  'PROVIDER_RECORDS_DIR_ENV',
  'MVM_PROVIDER_RECORDS_DIR',
  'process.env.HOME =',
  'createProviderRecordStore',
] as const;

/**
 This check's own file name, which names the entries without calling them.
 */
const THIS_FILE_NAME = 'machine-records-stay-out-of-home.unit.test.ts';

//endregion Constants

await describe({
  name: 'machine records stay out of the account home',
  children: [
    it({
      name: 'the run-commit core writes its run-owned record into the record store its caller gives it',
      fn: async () => {
        /**
         Folder holding this case's fixture checkout and stores.
         */
        const caseRoot = await mkdtemp(join(home.path, 'case-',),);
        /**
         Pushed checkout the run starts in.
         */
        const { work, } = await copyGitRepository({ root: join(caseRoot, 'git',), },);
        /**
         Record store the caller gives the run.
         */
        const givenStore = createProviderRecordStore({
          dir: join(caseRoot, 'given-records',),
        },);
        /**
         Record store under the account's default folder.
         */
        const defaultStore = createProviderRecordStore({
          dir: join(home.path, '.local', 'share', 'mvm', 'provider-records',),
        },);
        /**
         Providers each store held while the fake create ran.
         */
        const seen: { readonly default: readonly string[]; readonly given: readonly string[]; }[] = [];
        /**
         Stand-in port that only reports what its create sees.
         */
        const port: RunCommitPort = {
          kind: 'hyper-v',
          fullNameOf: (name) => `mvm-${name}`,
          validateName: () => {},
          listTemplates: async () => [],
          createTemplate: async () => {},
          removeTemplate: async () => {},
          createMachine: async (request) => {
            seen.push({
              default: (await defaultStore.list()).map(function providerOf(record,) {
                return record.provider;
              },),
              given: (await givenStore.list()).map(function providerOf(record,) {
                return record.provider;
              },),
            },);
            return {
              provider: 'hyper-v',
              providerName: `mvm-${request.name}`,
              sizeLine: 'stand-in size',
            } satisfies CreatedMachine;
          },
          streamCommand: async () => 0,
          pullFile: async () => Buffer.from('',),
          destroyMachine: async () => {},
          mayStillStandSentence: (name) => `may still stand: ${name}`,
          isRecoverableCreateFailure: () => false,
        };
        const outcome = await runCommitWithPorts({
          args: {
            quietReport: true,
            words: ['true',],
          },
          attemptsFor: () => [{
            create: {},
            port,
            provider: 'hyper-v',
          },],
          records: givenStore,
          root: work,
          validateName: () => {},
        },);
        expect(outcome.exitCode,).toBe(0,);
        expect(seen,).toEqual([{
          default: [],
          given: ['hyper-v',],
        },],);
        expect(await givenStore.list(),).toEqual([],);
        expect(await defaultStore.list(),).toEqual([],);
      },
      timeout: 60_000,
    },),
    it({
      name: 'every unit test that calls a record-writing entry isolates its machine records',
      fn: async () => {
        /**
         Every file under this package's source folder.
         */
        const files = await readdir(
          import.meta.dirname,
          { recursive: true, },
        );
        /**
         The ordinary unit test files among them, this one left out.
         */
        const unitTests = files.filter(function isOrdinaryUnitTest(file,) {
          return file.endsWith('.unit.test.ts',)
            && (!file.includes('.expensive.',))
            && (file !== THIS_FILE_NAME);
        },);
        /**
         Those files with their source text.
         */
        const sources = await Promise.all(unitTests.map(async function sourceOf(file,) {
          return {
            file,
            text: await readFile(join(import.meta.dirname, file,), 'utf8',),
          };
        },),);
        /**
         Files that call an entry which can write a machine record.
         */
        const writers = sources.filter(function writesRecord({ text, },) {
          return RECORD_WRITING_ENTRIES.some(function called(entry,) {
            return text.includes(`${entry}(`,);
          },);
        },);
        expect(writers.length,).toBeGreaterThan(0,);
        /**
         Those of them that keep the records nowhere of their own.
         */
        const withoutIsolation = writers
          .filter(function keepsNoRecordsApart({ text, },) {
            return !ISOLATION_MARKERS.some(function named(marker,) {
              return text.includes(marker,);
            },);
          },)
          .map(function fileOf({ file, },) {
            return file;
          },);
        expect(withoutIsolation,).toEqual([],);
      },
      timeout: 60_000,
    },),
  ],
},);
