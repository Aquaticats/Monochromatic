/**
 Controls for the root's own lintable files: which paths are the root's, how Git's listing becomes their set, the mark
 that names them in the selection and record, and the files a root run hands the wrapper.

 @module
 */

import {
  chmod,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  isOxlintRecordedFolder,
  isRootLintFilePath,
  OXLINT_ROOT_FOLDER,
  rootFolderLabelOf,
  rootLintFilesOf,
  runOxlintTask,
} from '../dist/final/node/ci-push-checks-testing.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: isRootLintFilePath.name,
      children: [
        it({
          name: 'reads source files outside the package trees and doc as the root\'s own',
          fn: async () => {
            expect(isRootLintFilePath('.changeset/changelog.ts',),).toBe(true,);
            expect(isRootLintFilePath('.pnpmfile.mjs',),).toBe(true,);
            expect(isRootLintFilePath('oxlint.config.ts',),).toBe(true,);
            expect(isRootLintFilePath('playwright/serve.ts',),).toBe(true,);
            expect(isRootLintFilePath('package/a/b/src/index.ts',),).toBe(false,);
            expect(isRootLintFilePath('package-paused/a/b/src/index.ts',),).toBe(false,);
            expect(isRootLintFilePath('package-deprecated/a/b/src/index.ts',),).toBe(false,);
            expect(isRootLintFilePath('doc/tool.ts',),).toBe(false,);
            expect(isRootLintFilePath('README.md',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: rootLintFilesOf.name,
      children: [
        it({
          name: 'keeps only the root\'s own files from Git\'s listing, ordered and once each',
          fn: async () => {
            /**
             The Git requests the listing made.
             */
            const requests: { readonly file: string; readonly args: readonly string[]; }[] = [];
            expect(await rootLintFilesOf({
              cwd: '/checkout',
              run: async function answer(request,) {
                requests.push({ file: request.file, args: request.args, },);
                return {
                  status: 0,
                  stdout: 'playwright/serve.ts\0package/a/b/src/index.ts\0.changeset/changelog.ts\0playwright/serve.ts\0',
                };
              },
            },),).toStrictEqual(['.changeset/changelog.ts', 'playwright/serve.ts',],);
            expect(requests,).toHaveLength(1,);
            expect(requests[0]?.file,).toBe('git',);
            expect(requests[0]?.args.slice(0, 3,),).toStrictEqual(['ls-files', '-z', '--',],);
          },
        },),
        it({
          name: 'throws when Git cannot list the files, so an empty run never lints the whole tree',
          fn: async () => {
            let caught: unknown;
            try {
              await rootLintFilesOf({
                cwd: '/checkout',
                run: async function failed() {
                  return { status: 128, stdout: '', };
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('git ls-files ended with status 128',);
          },
        },),
      ],
    },),
    describe({
      name: 'the root mark',
      children: [
        it({
          name: 'names the root mark in words and accepts it beside package folders in the record',
          fn: async () => {
            expect(OXLINT_ROOT_FOLDER,).toBe('.',);
            expect(rootFolderLabelOf('.',),).toBe('the root\'s own files',);
            expect(rootFolderLabelOf('package/a/core',),).toBe('package/a/core',);
            expect(isOxlintRecordedFolder('.',),).toBe(true,);
            expect(isOxlintRecordedFolder('package/a/core',),).toBe(true,);
            expect(isOxlintRecordedFolder('not-a-package',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: runOxlintTask.name,
      children: [
        it({
          name: 'names the format, which keeps the summary for an agent too, and passes the given paths, so a root run lints only its own files',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'root-files-oxlint-', },);
            /**
             Where the check looks for the repository's oxlint shim.
             */
            const oxlint = join(
              folder.path,
              'node_modules',
              '.bin',
              'oxlint',
            );
            await mkdir(
              dirname(oxlint,),
              { recursive: true, },
            );
            await writeFile(
              oxlint,
              '#!/usr/bin/env node\nconsole.log(JSON.stringify(process.argv.slice(2)));\nconsole.log("Found 0 warnings and 0 errors.");\n',
            );
            await chmod(
              oxlint,
              0o755,
            );
            const answer = await runOxlintTask({
              folder: OXLINT_ROOT_FOLDER,
              cwd: folder.path,
              paths: ['.changeset/changelog.ts', 'oxlint.config.ts',],
            },);
            expect(answer.status,).toBe(0,);
            expect(answer.stdout.split('\n',)[0],).toBe('["--format=default",".changeset/changelog.ts","oxlint.config.ts"]',);
          },
        },),
      ],
    },),
  ],
},);
