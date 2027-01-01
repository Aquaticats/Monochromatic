/**
 Checks that the regex-necessity harness's mirror script writes its mirror and manifest under `REGEX_AUDIT_WORK` and
 mirrors the repository the script lives in.

 The script computes its repository root from its own committed location and its scratch folder from `REGEX_AUDIT_WORK`
 (or the home directory). Its mirror and manifest paths were single-quoted strings holding the literal text
 `${AUDIT}`, so the documented step mirrored into a directory literally named `${AUDIT}` under the working directory
 and wrote no `$WORK/mirror` the scan step reads.

 The fixture copies the committed script to the same depth inside a disposable repository, so the script's own derived
 repository root is the fixture and the case never mirrors the real worktree.
 */

import {
  existsSync,
} from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { spawnSync, } from 'node:child_process';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Paths and fixture content

/**
 The repository root, which the task runner does not leave as the working directory: a test file runs from its package
 folder, so a relative path would name no file at all.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The committed mirror script under test.
 */
const buildMirrorPath = join(repositoryRoot, 'doc/audit/regex-necessity/build-mirror.mjs',);

/**
 Bound of the child script, which mirrors only the fixture's few files.
 */
const CHILD_TIMEOUT_MS = 20_000;

/**
 Path of the one source file the fixture repository holds, relative to that repository.
 */
const samplePath = 'src/sample.ts';

/**
 Source of the fixture's one file, carrying a suppression directive the script neutralizes.
 */
const sampleSource = '// oxlint-disable-next-line no-console\nconsole.log(1);\n';

/**
 The literal directory name the single-quoted paths sent the mirror to.
 */
const literalAuditDirectoryName = ['$', '{AUDIT}',].join('',);

//endregion Paths and fixture content

await describe({
  name: 'regex-necessity build-mirror harness',
  children: [
    it({
      name: 'mirrors the repository into REGEX_AUDIT_WORK and writes the manifest there, not into a folder literally named after the audit variable',
      timeout: CHILD_TIMEOUT_MS,
      fn: async function mirrorsIntoTheAuditFolder() {
        await using fixture = await mkdtempDisposable(join(
          scratchRoot(),
          'audit-build-mirror-',
        ),);
        /**
         The fixture repository the copied script treats as its root.
         */
        const repository = join(
          fixture.path,
          'repo',
        );
        /**
         Folder the script lives in, which is also the documented step's working directory.
         */
        const scriptDirectory = join(
          repository,
          'doc/audit/regex-necessity',
        );
        /**
         Path of the copied script.
         */
        const scriptPath = join(
          scriptDirectory,
          'build-mirror.mjs',
        );
        /**
         The scratch audit folder the script is told to write into.
         */
        const audit = join(
          fixture.path,
          'audit',
        );
        await Promise.all([
          mkdir(
            scriptDirectory,
            { recursive: true, },
          ),
          mkdir(
            join(
              repository,
              'src',
            ),
            { recursive: true, },
          ),
          mkdir(
            audit,
            { recursive: true, },
          ),
        ],);
        await writeFile(
          scriptPath,
          await readFile(
            buildMirrorPath,
            'utf8',
          ),
        );
        await writeFile(
          join(
            repository,
            samplePath,
          ),
          sampleSource,
        );
        /**
         The script run from its own folder, as the README documents.
         */
        const run = spawnSync(
          process.execPath,
          [scriptPath,],
          {
            cwd: scriptDirectory,
            encoding: 'utf8',
            env: {
              ...process.env,
              REGEX_AUDIT_WORK: audit,
            },
            timeout: CHILD_TIMEOUT_MS,
          },
        );
        expect(run.error,).toBeUndefined();
        expect(run.status,).toBe(0,);
        expect(
          await readFile(
            join(
              audit,
              'mirror',
              samplePath,
            ),
            'utf8',
          ),
        ).toContain('oxlint-xisable',);
        /**
         The manifest the script writes beside its mirror.
         */
        const manifest = JSON.parse(await readFile(
          join(
            audit,
            'manifest.json',
          ),
          'utf8',
        ),) as { readonly neutralizedFiles: readonly string[]; };
        expect(manifest.neutralizedFiles,).toContain(samplePath,);
        /**
         Path the old single-quoted mirror path would have created under the working directory.
         */
        const literalFolder = join(
          scriptDirectory,
          literalAuditDirectoryName,
        );
        expect(existsSync(literalFolder,),).toBe(false,);
      },
    },),
  ],
},);
