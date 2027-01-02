/**
 No source, skill or README outside the records of the past names the retired
 backend word, except the one module that refuses it.

 The records of the past keep the old name: the audit, decision and planning
 pages, finished handovers, troubleshooting pages that quote an output, and the writer
 note that records the rename itself.

 @module
 */

import { execFile, } from 'node:child_process';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import { RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND, } from '../dist/final/node/index.mjs';

/**
 A promisified `execFile` typed through Node's own adapter contract, so the
 generic `promisify(execFile)` form does not trip `strict-void-return`.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs one Git query in the repository root.
 */
const runGit = promisifyExecFile(execFile,);

/**
 The repository root this checkout stands in.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Folders whose pages record the past and keep the old name.
 */
const PAST_RECORD_PREFIXES: readonly string[] = [
  'doc/audit/',
  'doc/decision/',
  'doc/handover/',
  'doc/planning/',
  'doc/troubleshooting/',
];

/**
 One historical page outside those folders that quotes the old name.
 */
const PAST_RECORD_PAGES: ReadonlySet<string> = new Set([
  'doc/agent/how-sonnet-5-6-does-as-a-writer.md',
],);

/**
 The source place of today's program that refuses the old word and names auto.
 */
const REFUSAL_PLACE = 'package/mvm/cli/src/backend/registry.ts';

/**
 The same refusal in the Rust program in front of it, and the test that pins its words.
 */
const RUST_REFUSAL_PLACES: ReadonlySet<string> = new Set([
  'package/mvm/cli-rust/src/answering_commands/backend_refusal.rs',
  'package/mvm/cli-rust/tests/refusal_answering.rs',
],);

await describe({
  name: 'the old name of the combined provider',
  children: [
    it({
      name: 'only the refusal and the records of the past keep the old word',
      fn: async () => {
        // git grep ends with 1 when no file matches, which throws here: the refusal itself always names the old word.
        /**
         The Git answer listing every tracked file that holds the old word.
         */
        const { stdout, } = await runGit(
          'git',
          ['grep', '--files-with-matches', '--fixed-strings', RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND,],
          { cwd: REPO_ROOT, },
        );
        /**
         Paths the search found, relative to the repository root.
         */
        const paths = stdout
          .split('\n',)
          .filter(function notEmpty(line,) {
            return line !== '';
          },)
          .toSorted();
        expect(paths,).toContain(REFUSAL_PLACE,);
        /**
         Places outside the refusal and the past records.
         */
        const unexpected = paths.filter(function notAllowed(path,) {
          if ((path === REFUSAL_PLACE) || PAST_RECORD_PAGES.has(path,))
            return false;
          if (RUST_REFUSAL_PLACES.has(path,))
            return false;
          return !PAST_RECORD_PREFIXES.some(function hasPrefix(prefix,) {
            return path.startsWith(prefix,);
          },);
        },);
        expect(unexpected,).toEqual([],);
      },
    },),
  ],
},);
