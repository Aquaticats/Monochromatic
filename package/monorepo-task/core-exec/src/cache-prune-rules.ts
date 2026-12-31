/**
 Which GitHub Actions cache entries `.github/workflows/cache-prune.yml` deletes, by the rules of
 `doc/decision/ci-caching.md`: every entry of a branch GitHub no longer has, whatever its family, and, for each family
 of `FAMILIES` on each ref, every entry but the newest, which is the only one a restore can reach.

 This module only decides; `cache-prune.ts` lists the entries, asks about the branches and deletes. It imports nothing,
 because the workflow runs the program on the runner's own Node with no dependency installed.

 @module
 */

//region Cache families

/* oxlint-disable no-restricted-syntax/no-regex -- why regex: a family is a key shape (a fixed prefix, then runner names, a toolchain date or a hash), and these patterns decide what gets deleted, so they are the ones the workflow has run, unchanged; input-bound: GitHub refuses a cache key over 512 characters; backtracking-safety: each pattern is anchored at the start and no quantifier sits inside another. */
/**
 Each pattern's `family` group captures the part of a key that identifies a family: the workflow, the crate and the operating system,
 without the toolchain id and the lock hash, so an entry of an older toolchain is superseded by a newer one as well.
 A cache family of another workflow matches none of them and is never touched.
 */
export const FAMILIES: readonly RegExp[] = [
  /^(?<family>cargo-v2-publish-(?:fs|nws|ml|gpc)-[A-Za-z0-9]+)-/u,
  // The music player workflows: the key is the family, then the toolchain date, then a hash.
  /^(?<family>music-player-desktop-v1-.+?)-nightly-/u,
  // The notices job's cargo registry cache: the runner OS and architecture are the family, then the lock hash.
  /^(?<family>music-player-notices-v1-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}$/u,
  /^(?<family>music-player-android-native-v1-.+?)-nightly-/u,
  /^(?<family>mp-win-v1-.+?)-nightly-/u,
  // The macOS test cache of a tests-only player run: the machine, target, runner label and toolchain are the family.
  /^(?<family>mp-mac-v1-.+?)-nightly-/u,
  // The Alpine guard: the runner architecture is the family; the toolchain (Alpine rustc) then the hashes follow.
  /^(?<family>music-player-alpine-[A-Za-z0-9]+)-rustc_/u,
  // The Gradle key has no toolchain date: the family is the runner, then a 64-digit hash.
  /^(?<family>music-player-gradle-v[12]-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}$/u,
  // The Gradle results each leg of the Android app's job keeps: the leg's work and the runner are the family, and the digest
  // of the entry names follows them.
  /^(?<family>music-player-gradle-(?:build|lint|device-tests)-v1-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}$/u,
  // The Android app's Rust part caches: the role, the runner's operating system and architecture are the family, and the
  // digest of the lock rows the tasks use and the digest hashFiles makes of the other inputs follow it.
  /^(?<family>music-player-android-rust-v1-[A-Za-z0-9]+-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}(?:-[0-9a-f]{64})?$/u,
  // The MSYS2 package cache of the Windows GNU jobs: operating system, architecture and MSYS2 environment are the
  // family; the month is the superseded tail.
  /^(?<family>msys2-pkg-v1-[A-Za-z0-9]+-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9]{4}-[0-9]{2}$/u,
  // The Rust trust cache of push-checks.yml: one family, the hash of every package's Cargo.lock being the superseded
  // tail.
  /^(?<family>rust-catalog-trust)-[0-9a-f]{64}$/u,
  // The wrapper fuzz sidecar's build folder, restored and saved by push-checks.yml: the file, the crate and the
  // operating system are the family, and the toolchain lock's hash and the two lock hashes follow it.
  /^(?<family>cargo-v2-cli-git-fuzz-[A-Za-z0-9]+)-/u,
  // The nested compositor the Rust tests check's window tests start, restored and saved by push-checks.yml: the
  // operating system and architecture are the family, and the digest GitHub's `hashFiles` makes of its source, lock
  // files and build follows.
  /^(?<family>nested-compositor-v1-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}$/u,
  // The closure rule's tools, restored and saved by push-checks.yml: the operating system and architecture are the
  // family, and the digest of the tool lock rows and the one `hashFiles` makes of the rule's source follow it.
  /^(?<family>closure-rule-tools-v2-[A-Za-z0-9]+-[A-Za-z0-9]+)-[0-9a-f]{64}-[0-9a-f]{64}$/u,
  // The Git Ubuntu packages the Rust tests check's prepare-runner keeps, restored and saved by push-checks.yml: the
  // family, then the Git release, the Ubuntu release and the runner image's package digest follow it.
  /^(?<family>git-apt-packages-v1)-[0-9]+\.[0-9]+\.[0-9]+-[a-z]+-[0-9a-f]{64}$/u,
  // The copy of this repository every job starts from, saved by store-the-repository-for-the-next-jobs.yml: one family, and
  // the run that stored it follows it.
  /^(?<family>stored-repository-v1)-[0-9]+-[0-9]+$/u,
  // The build folder of the Git wrapper's ZFS tests that restart a guest, saved by git-wrapper-zfs-worktree-tests.yml: the
  // operating system is the family, and the hash of the wrapper's Cargo.lock follows it. Three copies held 2.2 GB on
  // 2026-12-31, of which a restore could reach one.
  /^(?<family>zfs-restart-cargo-[A-Za-z0-9]+)-[0-9a-f]{64}$/u,
  // What the lint rule prefer-readonly-parameter-types worked out, restored and saved by push-checks.yml: one family, and the
  // digest `hashFiles` makes of all its results follows it.
  /^(?<family>readonly-parameter-evidence-v1)-[0-9a-f]{64}$/u,
  // The Rust library of desktop-notification/core, restored and saved by the action desktop-notification-library: the runner
  // and the compiler's release are the family, because the jobs of one run use two compilers, and the digest of what the
  // library is built from follows them.
  /^(?<family>desktop-notification-library-v1-[A-Za-z0-9]+-[A-Za-z0-9]+-[0-9A-Za-z.-]+)-[0-9a-f]{64}$/u,
];
/* oxlint-enable no-restricted-syntax/no-regex */

//endregion Cache families

//region Entries and refs

/**
 One entry of the repository's Actions cache, as the fields of GitHub's listing this program reads.
 */
export type CacheEntry = {
  /**
   Number a deletion names.
   */
  readonly id: number;
  /**
   Cache key the workflow wrote.
   */
  readonly key: string;
  /**
   Ref the entry belongs to, such as `refs/heads/main` or `refs/pull/1/merge`.
   */
  readonly ref: string;
  /**
   Size the deletion frees.
   */
  readonly size_in_bytes: number;
  /**
   When the entry was saved, which orders the entries of a family.
   */
  readonly created_at: string;
};

/**
 What a branch's ref starts with.
 */
const BRANCH_PREFIX = 'refs/heads/';

/**
 Answer of {@link branchNameOf} for a ref that is no branch, such as a pull request's or a tag's.
 */
export const NOT_A_BRANCH: unique symbol = Symbol('the ref names no branch',);

/**
 The branch a ref names. Only a branch can be judged gone by looking it up, so every other ref keeps its entries.

 @param ref - Ref of a cache entry

 @returns The branch name, or {@link NOT_A_BRANCH}

 @example
 ```ts
 branchNameOf('refs/heads/feat/a'); // 'feat/a'
 ```
 */
export function branchNameOf(ref: string,): string | typeof NOT_A_BRANCH {
  return ref.startsWith(BRANCH_PREFIX,) ? ref.slice(BRANCH_PREFIX.length,) : NOT_A_BRANCH;
}

//endregion Entries and refs

//region What gets deleted

/**
 One family on one ref: the entry that stays and the entries it supersedes.
 */
export type FamilyOnRef = {
  /**
   Family and ref, as the log names them.
   */
  readonly id: string;
  /**
   The newest entry, which stays.
   */
  readonly kept: CacheEntry;
  /**
   Every older entry, newest first.
   */
  readonly superseded: readonly CacheEntry[];
};

/**
 What one run deletes.
 */
export type PrunePlan = {
  /**
   Every entry of a branch that is gone, in listing order.
   */
  readonly ofGoneBranches: readonly CacheEntry[];
  /**
   Each family on each remaining ref, in the order the listing first names it.
   */
  readonly families: readonly FamilyOnRef[];
};

/**
 The family a key belongs to, or the empty string for a key of no family.

 @param key - Cache key

 @returns What the first matching pattern captured

 @example
 ```ts
 familyOfKey('mp-win-v1-x64-nightly-2026-12-01-abc'); // 'mp-win-v1-x64'
 ```
 */
export function familyOfKey(key: string,): string {
  for (const pattern of FAMILIES) {
    /**
     The family this pattern captures, when it matches.
     */
    const captured = pattern.exec(key,)
      ?.groups
      ?.family;
    if (captured !== undefined)
      return captured;
  }
  return '';
}

/**
 Decides what to delete.

 @param entries - Every entry of the listing

 @param goneRefs - Refs of the branches GitHub no longer has

 @returns The entries of the gone branches, and each remaining family with the entry it keeps

 @example
 ```ts
 const plan = prunePlanOf({ entries, goneRefs: new Set(['refs/heads/old']), });
 ```
 */
export function prunePlanOf(
  {
    entries,
    goneRefs,
  }: {
    readonly entries: readonly CacheEntry[];
    readonly goneRefs: ReadonlySet<string>;
  },
): PrunePlan {
  /**
   Entries of each family on each ref, in listing order.
   */
  const groups = new Map<string, CacheEntry[]>();
  for (const entry of entries) {
    /**
     The entry's family, empty for a key of no family.
     */
    const family = familyOfKey(entry.key,);
    if (goneRefs.has(entry.ref,) || (family === ''))
      continue;
    /**
     How the log names the family on this ref.
     */
    const id = `${family} on ${entry.ref}`;
    /**
     The group, made when this is its first entry.
     */
    const group = groups.get(id,) ?? [];
    group.push(entry,);
    groups.set(
      id,
      group,
    );
  }
  return {
    ofGoneBranches: entries.filter(function isOfGoneBranch(entry: CacheEntry,): boolean {
      return goneRefs.has(entry.ref,);
    },),
    families: [...groups,].flatMap(function familyOf([id, group,]: readonly [
      string,
      readonly CacheEntry[],
    ],): readonly FamilyOnRef[] {
      /**
       The newest entry and the ones it supersedes.
       */
      const [kept, ...superseded] = group.toSorted(function newestFirst(
        first: CacheEntry,
        second: CacheEntry,
      ): number {
        return Date.parse(second.created_at,) - Date.parse(first.created_at,);
      },);
      return kept === undefined ? [] : [{
        id,
        kept,
        superseded,
      },];
    },),
  };
}

//endregion What gets deleted
