import { caughtValueText } from '@monochromatic-dev/caught-value-core/ts';

import type {
  CrateEntry,
  CrateRegistry,
} from './crate-registry.ts';
import {
  alreadyOnCratesIoNotice,
  cratesThatStayIdleForAnIndexedVersion,
  detectionErrorSeparator,
  detectionOutputFields,
  dispatchEventName,
  manifestFileName,
  maximumShaLength,
  outputNameCrateNameReplacement,
  outputNameSeparator,
  publishStateFields,
  pushEventName,
} from './constants.ts';
import { goesToCratesIo } from './crates-io-version-label.ts';
import { CrateReleaseError } from './error.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { readPackageVersion } from './package-version.ts';

/**
 The revision GitHub reports as the pre-push head of a first push. No commit carries it, so the version a push started
 from is unknown and a crate whose manifest the push changed counts as bumped, which is how a first push publishes.
 */
const noPrePushHead = '0'.repeat(maximumShaLength);

//region The state of one crate

/**
 What one crate's publish chain gates on: the decision the single `detect` job of
 `.github/workflows/cargo-publish.yml` writes as that crate's outputs.
 */
export type CratePublishState = {
  /**
   `true` when this run publishes the crate, so its publish, build and release jobs run.
   */
  readonly shouldPublish: boolean;
  /**
   Version the crate's manifest holds in the working tree, which names the `.crate`, the tag and the archives; empty
   when the manifest holds none, and then `error` says why.
   */
  readonly version: string;
  /**
   `true` when the owner's label rule sends this version to crates.io, so the publish steps upload and the release says
   where it went.
   */
  readonly goesToCratesIo: boolean;
  /**
   Version the push started from, empty when there was none to read: a manual dispatch and a first push both leave it
   empty.
   */
  readonly beforeVersion: string;
  /**
   Why this crate's state could not be computed, absent when it was. Such a crate publishes nothing while every other
   crate's chain runs on what was computed for it, and the workflow fails the run.
   */
  readonly error?: string;
  /**
   A line the job logs as a notice, for a decision a reader would otherwise have to reconstruct: today only a push whose
   version the crates.io index already lists, which publishes nothing.
   */
  readonly note?: string;
};

/**
 What one detection run decided for the whole registry.
 */
export type PublishStateDetection = {
  /**
   One state per crate, in the order the registry lists the crates, which is the order the workflow declares the
   outputs in.
   */
  readonly crates: ReadonlyMap<string, CratePublishState>;
  /**
   Names of the crates whose state could not be computed, in registry order; empty when every crate was computed.
   */
  readonly failedCrates: readonly string[];
};

//endregion The state of one crate

//region What the decision reads

/**
 The workflow event the detection decides for.
 */
export type DetectionInputs = {
  /**
   Name of the event: `push` for a push to the default branch, `workflow_dispatch` for a manual dispatch.
   */
  readonly eventName: string;
  /**
   Commit a push started from; empty or all zeros when the push is the first one of its branch.
   */
  readonly beforeSha: string;
  /**
   The crate a manual dispatch names, which is the only crate that dispatch publishes; empty for a push.
   */
  readonly selectedCrate: string;
};

/**
 Everything the detection reads, injected so a test decides without a repository, a network or a real program.
 */
export type DetectionEffects = {
  /**
   Read a crate manifest of the working tree, the tree this run publishes.
   */
  readonly readWorkingManifest: (input: { readonly manifest: string }) => Promise<string>;
  /**
   Make the commit a push started from readable in the checkout, fetching it when a shallow checkout lacks it.

   A push can carry several generations, such as a merge whose second parent holds commits that were not on origin
   yet, so the pre-push head can lie outside a two-commit checkout (`doc/troubleshooting/cargo-publish-shallow-before-sha.md`
   records what reading that absence as a bump cost).
   */
  readonly ensureCommit: (commit: string) => Promise<void>;
  /**
   Read a crate manifest as one commit held it.

   A miss means the commit holds no such file, which is what a package move looks like, so the crate reads as bumped.
   */
  readonly readManifestAtCommit: (input: {
    readonly commit: string;
    readonly manifest: string;
  }) => Promise<Lookup<string>>;
  /**
   Ask the crates.io index whether it lists this version of this crate.

   A query that could not be made answers `false`, which publishes: a version the index does not list is the one
   crates.io accepts, so a failure to ask must never become a failure to publish.
   */
  readonly indexListsVersion: (input: {
    readonly crate: string;
    readonly version: string;
  }) => Promise<boolean>;
};

//endregion What the decision reads

//region Names the workflow and the program share

/**
 The repository-relative path of a crate's manifest.

 @param entry - the crate's registry entry

 @returns the manifest path, which is the crate directory and then `Cargo.toml`

 @example
 ```ts
 manifestOf(entry);
 ```
 */
export function manifestOf(entry: CrateEntry): string {
  return `${entry.crateDirectory}/${manifestFileName}`;
}

/**
 The name of one output of the detect job.

 A crate name holds hyphens, and a workflow expression reads `a-b` as a subtraction, so a crate's hyphens are written
 as underscores in an output name; two crate names that would collide are refused, so every name belongs to one crate.

 @param crate - crate name as crates.io spells it

 @param field - the fact the output carries

 @returns the output name

 @example
 ```ts
 outputName({ crate: 'forbidden-strings', field: publishStateFields.version });
 ```
 */
export function outputName({
  crate,
  field,
}: {
  readonly crate: string;
  readonly field: string;
}): string {
  return `${crate.split('-')
    .join(outputNameCrateNameReplacement)}${outputNameSeparator}${field}`;
}

/**
 Every output name the detect job declares: one per fact of every crate, then the two that report a crate whose state
 could not be computed.

 The workflow's `outputs:` map, the names its jobs read and the program's output file are all built from this list, and
 a unit test compares the three.

 @param registry - the registry the detect program reads

 @returns the output names, in the order the outputs are declared

 @example
 ```ts
 declaredOutputNames(registry);
 ```
 */
export function declaredOutputNames(registry: CrateRegistry): readonly string[] {
  return [
    ...[...registry.keys()].flatMap(function outputsOf(crate) {
      return fieldsOfCrate(crate);
    }),
    detectionOutputFields.failed,
    detectionOutputFields.errors,
  ];
}

/**
 The output names of one crate.

 @param crate - crate name as crates.io spells it

 @returns the output names of that crate, in declared order

 @example
 ```ts
 fieldsOfCrate('monochromatic-lint');
 ```
 */
function fieldsOfCrate(crate: string): readonly string[] {
  return [
    publishStateFields.shouldPublish,
    publishStateFields.version,
    publishStateFields.goesToCratesIo,
    publishStateFields.detected,
  ].map(function named(field) {
    return outputName({
      crate,
      field,
    });
  });
}

/**
 Whether the version a push started from is known, so the push arm can compare it with the working tree.

 @param beforeSha - commit the push started from, as the event reports it

 @returns false when there is no pre-push head, which reads as every crate the push touched being bumped

 @example
 ```ts
 hasPrePushHead('');
 ```
 */
export function hasPrePushHead(beforeSha: string): boolean {
  return (beforeSha !== '') && (beforeSha !== noPrePushHead);
}

//endregion Names the workflow and the program share

//region The crates.io index

/**
 The sparse index groups longer names by two successive pairs of leading characters.
 */
const indexFolderWidth = 2;

/**
 Three-letter names occupy a separate index tree split by initial.
 */
const shortIndexNameLength = 3;

/**
 The path of a crate inside the crates.io sparse index.

 A crate of four characters or more is filed under its first two characters and then the next two, so
 `forbidden-strings` sits at `fo/rb/forbidden-strings`; a name of three characters gets a folder named by its first
 character, and a shorter name a folder named by its length.

 @param crate - crate name, which the index records in lower case

 @returns the path below the index root

 @example
 ```ts
 indexPathOf('forbidden-strings');
 ```
 */
export function indexPathOf(crate: string): string {
  /**
   The name as the index files it.
   */
  const name = crate.toLowerCase();
  if ((name.length > 0) && (name.length < shortIndexNameLength))
    return `${String(name.length)}/${name}`;
  if (name.length === shortIndexNameLength)
    return `${String(shortIndexNameLength)}/${name.slice(
      0,
      1,
    )}/${name}`;
  return `${name.slice(
    0,
    indexFolderWidth,
  )}/${name.slice(
    indexFolderWidth,
    indexFolderWidth + indexFolderWidth,
  )}/${name}`;
}

//endregion The crates.io index

//region The decision

/**
 Decide the state of every crate of the registry, keeping one crate's failure from ending another crate's chain.

 A manual dispatch publishes the crate it names whatever changed. A push publishes a crate whose manifest version the
 push changed, and asks the crates.io index before publishing a version that goes there, because crates.io accepts a
 version once: a version the index already lists publishes nothing, so the build, publish and release jobs stay idle.

 @param registry - the registry the publish workflow's dispatch choices and push paths already match

 @param inputs - the event, its pre-push head and the crate a dispatch names

 @param effects - the readers and the index query

 @returns one state per crate, in registry order, and the crates whose state failed

 @throws CrateReleaseError when two crate names would share an output name, or when the commit a push started from
 cannot be made readable: every crate's decision rests on that one answer, so no crate's chain may run on a guess

 @example
 ```ts
 await detectPublishState({ registry, inputs, effects });
 ```
 */
export async function detectPublishState({
  registry,
  inputs,
  effects,
}: {
  readonly registry: CrateRegistry;
  readonly inputs: DetectionInputs;
  readonly effects: DetectionEffects;
}): Promise<PublishStateDetection> {
  refuseSharedOutputNames(registry);
  if ((inputs.eventName === pushEventName) && hasPrePushHead(inputs.beforeSha)) {
    try {
      await effects.ensureCommit(inputs.beforeSha);
    }
    catch (error) {
      throw new CrateReleaseError(
        `The commit this push started from, ${inputs.beforeSha}, could not be read, so no crate's version could be compared with it: ${caughtValueText(error)}`,
        { cause: error },
      );
    }
  }
  /**
   Reading each version at the pre-push head starts Git.
   Starting every read together coincided with a thread creation failure in the executable tests.
   Array.fromAsync awaits each mapping before starting the next and retains registry order.
   */
  const entries = await Array.fromAsync(
    registry,
    async function readCrate([crate, entry]: readonly [
      string,
      CrateEntry,
    ]) {
      /**
       A missing manifest records a failure for this crate alone.
       */
      const state = await detectCrateState({
        crate,
        manifest: manifestOf(entry),
        inputs,
        effects,
      });
      return [
        crate,
        state,
      ] as const;
    },
  );
  return {
    crates: new Map(entries),
    failedCrates: entries.flatMap(function failed([crate, state]) {
      return state.error === undefined ? [] : [crate];
    }),
  };
}

/**
 Decide one crate's state.

 @param crate - crate name, which is also its name on crates.io

 @param manifest - repository-relative path of the crate manifest

 @param inputs - the event, its pre-push head and the crate a dispatch names

 @param effects - the readers and the index query

 @returns the crate's state, or the reason it could not be computed

 @example
 ```ts
 await detectCrateState({ crate: 'forbidden-strings', manifest, inputs, effects });
 ```
 */
export async function detectCrateState({
  crate,
  manifest,
  inputs,
  effects,
}: {
  readonly crate: string;
  readonly manifest: string;
  readonly inputs: DetectionInputs;
  readonly effects: DetectionEffects;
}): Promise<CratePublishState> {
  /**
   The manifest as this run holds it, which is the tree its chain would publish.
   */
  const workingManifest = await readWorkingManifest({
    manifest,
    effects,
  });
  if (!workingManifest.found)
    return failedState(workingManifest.reason);
  /**
   The version the working tree holds, or the reason it holds none.
   */
  const after = crateVersion({
    manifest,
    text: workingManifest.value,
  });
  if (!after.found)
    return failedState(after.reason);
  /**
   The version the push started from, which is empty for a dispatch, for a first push, and for a crate the pre-push
   head did not hold.
   */
  const beforeVersion = await versionBeforePush({
    manifest,
    inputs,
    effects,
  });
  /**
   What this run should do about the crate, which the index can already have settled.
   */
  const decision = await decidePublish({
    crate,
    beforeVersion,
    after: after.value,
    inputs,
    effects,
  });
  return {
    shouldPublish: decision.publish,
    version: after.value,
    goesToCratesIo: goesToCratesIo(after.value),
    beforeVersion,
    ...(decision.note === undefined ? {} : { note: decision.note }),
  };
}

/**
 Read a crate manifest of the working tree, explaining a file that cannot be read.

 @param manifest - repository-relative path of the manifest

 @param effects - the readers

 @returns the manifest text, or the reason it could not be read

 @example
 ```ts
 await readWorkingManifest({ manifest: 'package/a/Cargo.toml', effects });
 ```
 */
async function readWorkingManifest({
  manifest,
  effects,
}: {
  readonly manifest: string;
  readonly effects: DetectionEffects;
}): Promise<Lookup<string>> {
  try {
    return foundValue(await effects.readWorkingManifest({ manifest }));
  }
  catch (error) {
    return missingValue(`${manifest} could not be read: ${caughtValueText(error)}`);
  }
}

/**
 Read the version a push started from out of the manifest the pre-push head held.

 @param manifest - repository-relative path of the manifest

 @param inputs - the event and its pre-push head

 @param effects - the readers

 @returns the version, empty for a dispatch, for a first push, and for a crate the pre-push head did not hold

 @example
 ```ts
 await versionBeforePush({ manifest, inputs, effects });
 ```
 */
async function versionBeforePush({
  manifest,
  inputs,
  effects,
}: {
  readonly manifest: string;
  readonly inputs: DetectionInputs;
  readonly effects: DetectionEffects;
}): Promise<string> {
  if ((inputs.eventName !== pushEventName) || (!hasPrePushHead(inputs.beforeSha)))
    return '';
  /**
   The manifest as the pre-push head held it, or a miss when that commit holds no such file.
   */
  const beforeManifest = await effects.readManifestAtCommit({
    commit: inputs.beforeSha,
    manifest,
  });
  if (!beforeManifest.found)
    return '';
  /**
   The version that manifest held, which is empty when it held none.
   */
  const before = crateVersion({
    manifest,
    text: beforeManifest.value,
  });
  return before.found ? before.value : '';
}

/**
 What this run should do about one crate.
 */
type PublishDecision = {
  /**
   `true` when the crate's publish, build and release jobs run.
   */
  readonly publish: boolean;
  /**
   A notice to log, absent unless the decision has a reason a reader would otherwise have to reconstruct.
   */
  readonly note?: string;
};

/**
 Decide whether this run publishes a crate.

 A manual dispatch publishes the crate it names, whatever version its manifest holds. A push publishes a crate whose
 manifest version it changed, and asks the crates.io index first when the version goes there, because crates.io
 accepts a version once.

 @param crate - crate name, which is also its name on crates.io

 @param beforeVersion - version the push started from, empty when there was none

 @param after - version the working tree holds

 @param inputs - the event and the crate a dispatch names

 @param effects - the index query

 @returns whether to publish, with the notice to log

 @example
 ```ts
 await decidePublish({ crate, beforeVersion: '', after: '0.2.7', inputs, effects });
 ```
 */
async function decidePublish({
  crate,
  beforeVersion,
  after,
  inputs,
  effects,
}: {
  readonly crate: string;
  readonly beforeVersion: string;
  readonly after: string;
  readonly inputs: DetectionInputs;
  readonly effects: DetectionEffects;
}): Promise<PublishDecision> {
  if ((inputs.eventName === dispatchEventName) && (inputs.selectedCrate === crate))
    return { publish: true };
  if ((inputs.eventName !== pushEventName) || (beforeVersion === after))
    return { publish: false };
  return await publishesOnPush({
    crate,
    after,
    effects,
  });
}

/**
 Whether a push publishes a version, asking the crates.io index when the version goes there and the crate is one whose
 whole chain stays idle for a version crates.io already lists.

 Every other crate publishes, so its build and release jobs run even for a version the index lists: that is how a first
 version is finished after the hand publish the runbook records.

 @param crate - crate name, which is also its name on crates.io

 @param after - version the working tree holds

 @param effects - the readers and the index query

 @returns whether the push publishes the version, and the notice to log when the index already lists it

 @example
 ```ts
 await publishesOnPush({ crate: 'forbidden-strings', after: '0.4.2', effects });
 ```
 */
async function publishesOnPush({
  crate,
  after,
  effects,
}: {
  readonly crate: string;
  readonly after: string;
  readonly effects: DetectionEffects;
}): Promise<PublishDecision> {
  if (!cratesThatStayIdleForAnIndexedVersion.has(crate))
    return { publish: true };
  if (!goesToCratesIo(after))
    return { publish: true };
  /**
   Whether the index already lists this version, which nothing could publish a second time.
   */
  const listed = await effects.indexListsVersion({
    crate,
    version: after,
  });
  return listed
    ? {
      publish: false,
      note: `${crate} ${after} ${alreadyOnCratesIoNotice}`,
    }
    : { publish: true };
}

/**
 The state of a crate whose state could not be computed: nothing publishes, and the reason travels with it.

 @param error - why the state could not be computed

 @returns a state that publishes nothing

 @example
 ```ts
 failedState('Cargo.toml holds no version');
 ```
 */
function failedState(error: string): CratePublishState {
  return {
    shouldPublish: false,
    version: '',
    goesToCratesIo: false,
    beforeVersion: '',
    error,
  };
}

/**
 Read the crate's own version out of a manifest text, explaining a manifest that holds none.

 Only the `version` key of the `[package]` table counts, as in the release edit, so a `rust-version` key or a
 dependency's version is never read.

 @param manifest - repository-relative path of the manifest, for the message

 @param text - manifest text

 @returns the version, or the reason there is none

 @example
 ```ts
 crateVersion({ manifest: 'package/a/Cargo.toml', text });
 ```
 */
function crateVersion({
  manifest,
  text,
}: {
  readonly manifest: string;
  readonly text: string;
}): Lookup<string> {
  /**
   The version the package table holds.
   */
  const found = readPackageVersion(text);
  return found.found
    ? found
    : {
      found: false,
      reason: `${manifest} holds no quoted version = "..." line in its [package] table, so nothing is published.`,
    };
}

/**
 Refuse a registry in which two crate names would write the same output name.

 @param registry - the registry the detect program reads

 @throws CrateReleaseError naming both crates when their output names collide

 @example
 ```ts
 refuseSharedOutputNames(registry);
 ```
 */
function refuseSharedOutputNames(registry: CrateRegistry): void {
  /**
   The crate that claimed each crate part of an output name so far.
   */
  const claimed = new Map<string, string>();
  for (const crate of registry.keys()) {
    /**
     The crate part of this crate's outputs.
     */
    const part = crate.split('-')
      .join(outputNameCrateNameReplacement);
    /**
     The crate that wrote that part first, if any.
     */
    const other = claimed.get(part);
    if (other !== undefined)
      throw new CrateReleaseError(
        `The crates ${JSON.stringify(other)} and ${JSON.stringify(crate)} would both write the output names of "${part}", so the workflow could not tell their states apart; rename one of them.`,
      );
    claimed.set(
      part,
      crate
    );
  }
}

//endregion The decision
