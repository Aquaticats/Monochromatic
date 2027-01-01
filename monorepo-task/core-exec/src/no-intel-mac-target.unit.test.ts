/**
 Refuses Intel Macs: this repository builds, ships and installs nothing for Apple's x86 processors
 (`doc/decision/no-intel-mac.md`).

 Two places can bring them back without anyone deciding to. A workflow can copy a target list that still names one, and
 the daily update of `pnpm-lock.yaml` can record the Intel Mac binary of a new native package whose name escapes the
 `*darwin-x64*` override of `pnpm-workspace.yaml`.

 Both are read as text, because a workflow is checked exactly as the runner reads it, and the lock's one-line `os` and
 `cpu` lists are what pnpm writes.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';

//region Reading the repository

/**
 Root of the checkout this test runs in.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Reads one file of the repository.

 @param path - path from the repository root

 @returns the file's text
 */
async function readRepositoryFile(path: string,): Promise<string> {
  return await readFile(`${REPOSITORY_ROOT}${path}`, 'utf8',);
}

//endregion

//region Workflows and actions

/**
 Spellings of an Intel Mac in a workflow, in lower case: Rust target triples (simulators included), the platform ids of
 Node, pnpm and this repository's releases, and pnpm's install flags.
 */
const INTEL_MAC_SPELLINGS: readonly string[] = [
  'x86_64-apple-',
  'x86_64h-apple-',
  'i686-apple-',
  'i386-apple-',
  'macos-x64',
  'darwin-x64',
  '--os=darwin --cpu=x64',
];

/**
 Endings of GitHub's runner labels for Intel Macs. Its `-xlarge` labels are Apple silicon and hold neither.
 */
const INTEL_MAC_RUNNER_ENDINGS: readonly string[] = ['-intel', '-large',];

/**
 Whether a line of a workflow names an Intel Mac.

 @param line - one line of a workflow or action

 @returns true for a target, platform id, install flag or runner label of an Intel Mac
 */
function namesIntelMac(line: string,): boolean {
  const lower = line.toLowerCase();
  /**
   Whether the line holds one spelling.
   */
  function holds(spelling: string,): boolean {
    return lower.includes(spelling,);
  }
  return INTEL_MAC_SPELLINGS.some(holds,) || (lower.includes('macos-',) && INTEL_MAC_RUNNER_ENDINGS.some(holds,));
}

/**
 Every workflow and composite action of the repository, as paths from its root, and the crate registry, whose targets the
 publish workflow builds.
 */
const CI_FILES: readonly string[] = await Array.fromAsync(glob(
  [
    '.github/workflows/*.{yml,yaml}',
    '.github/actions/**/*.{yml,yaml}',
    'package/crate-release/cli/releasable-crates.json',
  ],
  { cwd: REPOSITORY_ROOT, },
),);

/**
 Lines of one workflow or action that name an Intel Mac.

 @param path - path from the repository root

 @returns each line as `path:line: text`
 */
async function intelMacLines(path: string,): Promise<readonly string[]> {
  const text = await readRepositoryFile(path,);
  return text.split('\n',)
    .flatMap(function offence(line, index,) {
      return namesIntelMac(line,) ? [`${path}:${index + 1}: ${line.trim()}`,] : [];
    },);
}

//endregion

//region The pnpm lock

/**
 Whether a lock entry is a binary package for macOS on one processor alone.

 @param options - the entry's text and the processor as npm names it

 @returns true when the entry installs on that kind of Mac and nowhere else
 */
function isMacBinary({ entry, cpu, }: {
  readonly entry: string;
  readonly cpu: 'arm64' | 'x64';
},): boolean {
  const lines = entry.split('\n',);
  return lines.includes('    os: [darwin]',) && lines.includes(`    cpu: [${cpu}]`,);
}

/**
 Entries of `pnpm-lock.yaml`, which pnpm separates with blank lines.
 */
const LOCK_ENTRIES: readonly string[] = (await readRepositoryFile('pnpm-lock.yaml',)).split('\n\n',);

//endregion

await describe({
  name: 'Intel Mac ban',
  children: [
    it({
      name: 'recognises every spelling of an Intel Mac a workflow can use',
      fn: async function recognisesSpellings() {
        const missed = [
          '- target: x86_64-apple-darwin',
          '- target: i686-apple-darwin',
          'rustup target add x86_64-apple-ios',
          'runs-on: macos-26-intel',
          'runs-on: macos-latest-large',
          'macOS-X64) platform=linux-x64 ;;',
          'platform=darwin-x64',
          'pnpm install --os=darwin --cpu=x64',
        ].filter(function passes(line,) {
          return !namesIntelMac(line,);
        },);
        expect(missed,).toEqual([],);
      },
    },),
    it({
      name: 'leaves Apple silicon and other x64 platforms alone',
      fn: async function leavesOthers() {
        const refused = [
          '- target: aarch64-apple-darwin',
          'runs-on: macos-latest',
          'runs-on: macos-15',
          'runs-on: macos-latest-xlarge',
          'pnpm install --os=darwin --cpu=arm64',
          '- target: x86_64-unknown-linux-gnu',
          '- target: x86_64-pc-windows-msvc',
        ].filter(function isRefused(line,) {
          return namesIntelMac(line,);
        },);
        expect(refused,).toEqual([],);
      },
    },),
    it({
      name: 'holds in every workflow and composite action',
      fn: async function holdsInWorkflows() {
        expect(CI_FILES,).toContain('.github/workflows/cargo-publish.yml',);
        expect(CI_FILES,).toContain('.github/actions/pants-setup/action.yml',);
        expect(CI_FILES,).toContain('package/crate-release/cli/releasable-crates.json',);
        expect((await Promise.all(CI_FILES.map(intelMacLines,),)).flat(),).toEqual([],);
      },
    },),
    it({
      name: 'holds in the pnpm lock, which still records Apple silicon binaries',
      fn: async function holdsInLock() {
        expect(LOCK_ENTRIES.some(function isAppleSilicon(entry,) {
          return isMacBinary({ entry, cpu: 'arm64', },);
        },),).toBe(true,);
        const recorded = LOCK_ENTRIES.filter(function isIntelMac(entry,) {
          return isMacBinary({ entry, cpu: 'x64', },);
        },)
          .map(function nameOf(entry,) {
            return entry.trim()
              .split('\n',)[0];
          },);
        expect(recorded,).toEqual([],);
      },
    },),
  ],
},);
