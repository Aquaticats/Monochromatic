import {
  lstat,
  mkdir,
  mkdtempDisposable,
  readFile,
  rm,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { sourceTreeFiles, } from '../bin/source-tree-files.ts';
import {
  ageAbandonedScratchTrees,
  classifyLeftovers,
  SCRATCH_TREE_ABANDONED_AFTER_MS,
  waitForScratchTreesCollected,
} from './leftover-fixture.ts';

//region Age declaration

/**
 Milliseconds in a second, for the age the crate spells in seconds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 How the crate's source starts the line declaring the abandoned scratch tree age.
 */
const AGE_DECLARATION_HEAD = 'pub const SCRATCH_TREE_ABANDONED_AFTER: Duration = Duration::from_secs(';

/**
 How that declaration line ends.
 */
const AGE_DECLARATION_TAIL = ');';

/**
 The crate's source tree, where a Rust file stands whatever folder a split moves it into.
 */
const CRATE_SOURCES = join(
  import.meta.dirname,
  '..',
  'src',
);

/**
 The abandoned scratch tree age the crate's Rust sources declare, in milliseconds.

 @returns the seconds in the one declaration, times a thousand

 @throws Error when the crate declares it zero times or more than once, or in another shape
 */
async function declaredScratchTreeAbandonedAge(): Promise<number> {
  /**
   Every Rust file of the crate's source tree.
   */
  const files = (await sourceTreeFiles({ root: CRATE_SOURCES, },))
    .filter(function isRust(file,) {
      return file.endsWith('.rs',);
    },);
  /**
   Declaring lines in every Rust file.
   */
  const declarations = (await Promise.all(files.map(async function linesOf(file,) {
    return (await readFile(file, 'utf8',))
      .split('\n',)
      .map(function trimmed(line,) {
        return line.trim();
      },)
      .filter(function declares(line,) {
        return line.startsWith(AGE_DECLARATION_HEAD,) && line.endsWith(AGE_DECLARATION_TAIL,);
      },);
  },),)).flat();
  /**
   The one declaring line, absent where the search found none.
   */
  const [declaration,] = declarations;
  if ((declarations.length !== 1) || (declaration === undefined))
    throw new Error(`searched the crate's Rust sources for ${AGE_DECLARATION_HEAD}<expression>${AGE_DECLARATION_TAIL} and found ${String(declarations.length,)} declaring line(s)`,);
  /**
   The declared expression between the head and the tail.
   */
  const expression = declaration.slice(
    AGE_DECLARATION_HEAD.length,
    -AGE_DECLARATION_TAIL.length,
  );
  /**
   The expression's factors.
   */
  const factors = expression.split('*',)
    .map(function trimmed(part,) {
      return part.trim();
    },);
  if (factors.some(function notNumber(factor,) {
    return (factor === '') || (String(Number(factor,),) !== factor);
  },))
    throw new Error(`the abandoned scratch tree age declaration holds an expression this test cannot read: ${expression}`,);
  return factors.reduce(function multiply(product, factor,) {
    return product * Number(factor,);
  }, 1,) * MILLISECONDS_PER_SECOND;
}

//endregion Age declaration

await describe({
  name: classifyLeftovers.name,
  children: [
    it({
      name: 'keeps persistent roots and ignores objects',
      fn: async () => {
        expect(classifyLeftovers([
          'HEAD',
          'cli-git-transactions',
          'monochromatic-git-policy-cli',
          'cli-git/shadow',
          'cli-git-captures',
          'cli-git-captures/worktree-id',
          'cli-git-captures/sequence',
          'cli-git-captures/landed',
          'worktrees/linked/cli-git-captures/sequence',
          'objects/pack/tmp.lock',
          'refs/heads/main',
        ],),).toEqual([],);
      },
    },),
    it({
      name: 'reports a commit client scratch directory once, in the common directory, in the repository scratch directory and in a linked worktree directory',
      fn: async () => {
        expect(classifyLeftovers([
          'cli-git-service-7321ec41',
          'cli-git-service-7321ec41/captured.index',
          'worktrees/linked/cli-git-service-0f0f',
          'worktrees/linked/cli-git-service-0f0f/commit.index',
          'monochromatic-git-policy-cli-service-aa11',
          'monochromatic-git-policy-cli-service-aa11/captured.index',
          'monochromatic-git-policy-cli-scratch',
          'monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-0',
          'monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-0/commit.index',
          'monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-0/shadow/HEAD',
          'cli-git-scratch',
          'cli-git-scratch/cli-git-service-4e5f6a7b-0',
          'cli-git-scratch/cli-git-service-4e5f6a7b-0/commit.index',
          'monochromatic-git-policy-cli/work/done/push-abc',
        ],),).toEqual([
          'cli-git-scratch/cli-git-service-4e5f6a7b-0',
          'cli-git-service-7321ec41',
          'monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-0',
          'monochromatic-git-policy-cli-service-aa11',
          'worktrees/linked/cli-git-service-0f0f',
        ],);
      },
    },),
    it({
      name: 'does not report after-commit work records or a staging file as Git leftovers, and still reports a lock in the same folder',
      fn: async () => {
        expect(classifyLeftovers([
          'monochromatic-git-policy-cli',
          'monochromatic-git-policy-cli/work',
          'monochromatic-git-policy-cli/work/pending',
          'monochromatic-git-policy-cli/work/pending/maintenance-0a1b2c3d',
          'monochromatic-git-policy-cli/work/pending/.maintenance-0a1b2c3d.83T9Ia.partial',
          'monochromatic-git-policy-cli/work/pending/push-4e5f6a7b-11223344',
          'monochromatic-git-policy-cli/work/claimed/maintenance-0a1b2c3d~holder~stamp',
          'monochromatic-git-policy-cli/work/pending/index.lock',
        ],),).toEqual(['monochromatic-git-policy-cli/work/pending/index.lock',],);
        expect(classifyLeftovers([
          'monochromatic-git-policy-cli-scratch',
          'monochromatic-git-policy-cli-scratch/not-a-service-tree',
          'not-monochromatic-git-policy-cli-service-0a1b',
          'monochromatic-git-policy-cli-service',
        ],),).toEqual([],);
      },
    },),
    it({
      name: 'reports a shadow repository under the data folder of either spelling and keeps the folder itself',
      fn: async () => {
        expect(classifyLeftovers([
          'monochromatic-git-policy-cli',
          'monochromatic-git-policy-cli/shadow',
          'monochromatic-git-policy-cli/shadow/0a1b',
          'monochromatic-git-policy-cli/shadow/0a1b/HEAD',
          'cli-git/shadow/0c2d',
        ],),).toEqual([
          'cli-git/shadow/0c2d',
          'monochromatic-git-policy-cli/shadow/0a1b',
        ],);
      },
    },),
    it({
      name: 'ages every commit scratch tree in both scratch folders past the abandonment age and leaves other entries alone',
      fn: async () => {
        await using root = await mkdtempDisposable(join(scratchRoot(), 'scratch-age-',),);
        /**
         The repository's common Git directory.
         */
        const commonDir = join(
          root.path,
          '.git',
        );
        /**
         Current and earlier repository scratch directories.
         */
        const currentRoot = join(
          commonDir,
          'monochromatic-git-policy-cli-scratch',
        );
        /**
         Earlier release's repository scratch directory.
         */
        const earlierRoot = join(
          commonDir,
          'cli-git-scratch',
        );
        /**
         Current release's commit scratch tree.
         */
        const currentTree = join(
          currentRoot,
          'monochromatic-git-policy-cli-service-0a1b-0',
        );
        /**
         Earlier release's commit scratch tree.
         */
        const earlierTree = join(
          earlierRoot,
          'cli-git-service-0c2d-0',
        );
        /**
         An unrelated entry that must keep its own time.
         */
        const other = join(
          currentRoot,
          'other-entry',
        );
        /**
         The time the unrelated entry keeps.
         */
        const keptTime = new Date('2026-01-01T00:00:00.000Z',);
        await mkdir(currentTree, { recursive: true, },);
        await mkdir(earlierTree, { recursive: true, },);
        await writeFile(other, 'keep',);
        await utimes(other, keptTime, keptTime,);
        await ageAbandonedScratchTrees({ commonDir, },);
        /**
         The time a tree must be dated before to count as abandoned.
         */
        const cutoff = Date.now() - SCRATCH_TREE_ABANDONED_AFTER_MS;
        const treeTimes = await Promise.all([currentTree, earlierTree,].map(async function mtimeOf(tree,) {
          return (await lstat(tree,)).mtimeMs;
        },),);
        expect(treeTimes.every(function abandoned(time,) {
          return time <= cutoff;
        },),).toBe(true,);
        expect((await stat(other,)).mtimeMs,).toBe(keptTime.getTime(),);
        await rm(currentTree, { recursive: true, },);
        await rm(earlierTree, { recursive: true, },);
        expect(await waitForScratchTreesCollected({ commonDir, },),).toEqual([],);
      },
    },),
    it({
      name: 'matches the abandonment age the crate declares',
      fn: async () => {
        expect(SCRATCH_TREE_ABANDONED_AFTER_MS,).toBe(await declaredScratchTreeAbandonedAge(),);
      },
    },),
    it({
      name: 'reports locks, lock directories, transactions, staging directories, legacy directories, shadow repositories, and transient capture-store entries once each',
      fn: async () => {
        expect(classifyLeftovers([
          'index.lock',
          'next-index-12.lock',
          'refs/heads/main.lock',
          'cli-git-transactions/landing.lock',
          'cli-git-transactions/landing.lock/owner.json',
          'cli-git-transactions/0a1b',
          'cli-git-transactions/0a1b/owner.json',
          'cli-git-transactions/.staging-3',
          'cli-git-transaction',
          'cli-git-transaction/journal.json',
          'cli-git/shadow/0a1b',
          'cli-git/shadow/0a1b/HEAD',
          'worktrees/linked/index.lock',
          'worktrees/linked/cli-git-transactions/9f/owner.json',
          'cli-git-captures/capture.lock',
          'cli-git-captures/capture.lock/owner.json',
          'cli-git-captures/sequence.0c.tmp',
          'cli-git-captures/landed/abc.json',
          'worktrees/linked/cli-git-captures/landed/def.json',
        ],),).toEqual([
          'cli-git-captures/capture.lock',
          'cli-git-captures/landed/abc.json',
          'cli-git-captures/sequence.0c.tmp',
          'cli-git-transaction',
          'cli-git-transactions/.staging-3',
          'cli-git-transactions/0a1b',
          'cli-git-transactions/landing.lock',
          'cli-git/shadow/0a1b',
          'index.lock',
          'next-index-12.lock',
          'refs/heads/main.lock',
          'worktrees/linked/cli-git-captures/landed/def.json',
          'worktrees/linked/cli-git-transactions/9f',
          'worktrees/linked/index.lock',
        ],);
      },
    },),
  ],
},);
