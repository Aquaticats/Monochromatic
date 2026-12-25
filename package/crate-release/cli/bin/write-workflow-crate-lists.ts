#!/usr/bin/env node
/**
 Write the lists of crates that `.github/workflows/cargo-publish.yml` and `.github/workflows/crate-release.yml` hold as
 literal text, from this package's `releasable-crates.json`. Run it after adding a crate to the registry; a unit test fails
 while a workflow's lists differ from what this writes.
 */
import { existsSync, } from 'node:fs';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  publishWorkflowPath,
  releaseWorkflowPath,
} from '../src/constants.ts';
import { loadCrateRegistry, } from '../src/crate-registry.ts';
import { findRepositoryRoot, } from '../src/repository-root.ts';
import { workflowWithCrateLists, } from '../src/workflow-crate-lists.ts';

/**
 Directory of this package, which holds the registry.
 */
const packageDirectory = resolve(
  import.meta.dirname,
  '..',
);

/**
 The repository root.
 */
const root = findRepositoryRoot({
  startDirectory: packageDirectory,
  exists: existsSync,
});

/**
 The registry the lists are written from.
 */
const registry = await loadCrateRegistry({
  packageDirectory,
  readText: async function readText(path) {
    return await readFile(
      path,
      'utf8',
    );
  },
});

await Promise.all([
  publishWorkflowPath,
  releaseWorkflowPath,
].map(async function writeLists(path) {
  /**
   Absolute path of the workflow.
   */
  const file = join(
    root,
    path,
  );
  /**
   The file as it is.
   */
  const present = await readFile(
    file,
    'utf8',
  );
  /**
   The file as the registry makes it.
   */
  const wanted = workflowWithCrateLists({
    path,
    text: present,
    registry,
  });
  if (wanted === present) {
    console.log(`${path}: its crate lists already match the registry.`);
    return;
  }
  await writeFile(
    file,
    wanted,
  );
  console.log(`${path}: wrote the crate lists from the registry.`);
}));
