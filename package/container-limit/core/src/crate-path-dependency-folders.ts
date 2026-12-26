/**
 The crate folders a Rust crate depends on by path, read from its manifest and from Rust files it reaches outside its
 own folder, and followed transitively.
 */

import {
  dirname,
  posix,
} from 'node:path';

import {
  folderCovers,
  repositoryPathOf,
  type CrateRepository,
} from './crate-path-dependency-repository.ts';
import { rustPathSpecifiersOf, } from './rust-path-specifiers-in-source-text.ts';
import { stripSourceComments, } from './source-text-without-comments.ts';

/**
 Read one double-quoted manifest value starting at a quote index.

 @param text - the comment-blanked manifest text

 @param at - index of the opening quote

 @returns the quoted value and the index after it, or nothing when no string opens here
 */
function quotedManifestValueAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly value: string;
  readonly end: number;
} | undefined {
  if (text[at] !== '"') return undefined;
  /**
   Value collected so far.
   */
  const state = { value: '', };
  for (let index = at + 1; index < text.length; index += 1) {
    const character = text[index] ?? '';
    if (character === '"')
      return {
        value: state.value,
        end: index + 1,
      };
    if (character === '\\') {
      state.value += text[index + 1] ?? '';
      index += 1;
      continue;
    }
    state.value += character;
  }
  return {
    value: state.value,
    end: text.length,
  };
}

/**
 Skip spaces and newlines in TOML text.

 @param text - manifest text

 @param at - index to start from

 @returns index of the next non-space character
 */
function afterManifestSpaces({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  const state = { index: at, };
  while ((text[state.index] === ' ') || (text[state.index] === '\t')
    || (text[state.index] === '\n') || (text[state.index] === '\r'))
    state.index += 1;
  return state.index;
}

/**
 Path dependencies named by one crate's Cargo.toml.

 @param crate - repository-relative crate folder

 @param repository - repository files

 @returns dependency folders outside the crate, each once, in manifest order
 */
function manifestPathDependencies({
  crate,
  repository,
}: {
  readonly crate: string;
  readonly repository: CrateRepository;
},): readonly string[] {
  /**
   The manifest's text.
   */
  const manifest = repository.readText(`${crate}/Cargo.toml`,);
  if (manifest === undefined) return [];
  /**
   The manifest with TOML comments blanked.
   */
  const text = stripSourceComments({
    text: manifest,
    language: 'toml',
  },);
  /**
   Dependency folders found.
   */
  const dependencies: string[] = [];
  for (let index = 0; index < text.length;) {
    const character = text[index] ?? '';
    if (character !== 'p') {
      index += 1;
      continue;
    }
    if (!text.startsWith('path', index,)) {
      index += 1;
      continue;
    }
    /**
     Index after the `path` key.
     */
    const keyEnd = index + 'path'.length;
    const afterKey = text[keyEnd] ?? '';
    if (((afterKey >= 'a') && (afterKey <= 'z'))
      || ((afterKey >= 'A') && (afterKey <= 'Z'))
      || ((afterKey >= '0') && (afterKey <= '9'))
      || (afterKey === '_')) {
      index = keyEnd;
      continue;
    }
    /**
     Index of `=`.
     */
    const equalsAt = afterManifestSpaces({
      text,
      at: keyEnd,
    },);
    if (text[equalsAt] !== '=') {
      index = keyEnd;
      continue;
    }
    /**
     Index of the opening quote.
     */
    const valueAt = afterManifestSpaces({
      text,
      at: equalsAt + 1,
    },);
    /**
     The quoted path.
     */
    const literal = quotedManifestValueAt({
      text,
      at: valueAt,
    },);
    if (literal === undefined) {
      index = keyEnd;
      continue;
    }
    /**
     Repository-relative dependency folder.
     */
    const dependency = repositoryPathOf(posix.join(
      crate,
      literal.value,
    ),);
    if (!folderCovers({
      ancestor: crate,
      path: dependency,
    },)
      && repository.hasFile(`${dependency}/Cargo.toml`,)
      && !dependencies.includes(dependency,))
      dependencies.push(dependency,);
    index = literal.end;
  }
  return dependencies;
}

/**
 The repository folder that owns a file, found by the nearest Cargo.toml above it.

 @param file - repository-relative file path

 @param repository - repository files

 @returns the owning crate folder, or nothing when no manifest is above the file
 */
function owningCrateOf({
  file,
  repository,
}: {
  readonly file: string;
  readonly repository: CrateRepository;
},): string | undefined {
  /**
   Folder to test next.
   */
  const state = { folder: dirname(file,), };
  if (state.folder === '.') state.folder = '';
  while (true) {
    /**
     The manifest path of the candidate folder.
     */
    const manifest = state.folder === ''
      ? 'Cargo.toml'
      : `${state.folder}/Cargo.toml`;
    if (repository.hasFile(manifest,)) return state.folder;
    if (state.folder === '') return undefined;
    state.folder = dirname(state.folder,);
    if (state.folder === '.') state.folder = '';
  }
}

/**
 Direct path dependencies of one crate: manifest paths and Rust files it reaches outside its own folder.

 @param crate - repository-relative crate folder

 @param repository - repository files

 @returns dependency folders outside the crate, each once
 */
export function pathDependencyFoldersOfCrate({
  crate: crateInput,
  repository,
}: {
  readonly crate: string;
  readonly repository: CrateRepository;
},): readonly string[] {
  /**
   Normalized crate folder.
   */
  const crate = repositoryPathOf(crateInput,);
  /**
   Dependencies found.
   */
  const dependencies: string[] = [];
  for (const dependency of manifestPathDependencies({
    crate,
    repository,
  },)) {
    if (!dependencies.includes(dependency,)) dependencies.push(dependency,);
  }
  for (const file of repository.filesUnder(crate,)) {
    if (!file.endsWith('.rs',)) continue;
    /**
     The Rust source text.
     */
    const source = repository.readText(file,);
    if (source === undefined) continue;
    for (const specifier of rustPathSpecifiersOf(source,)) {
      /**
       The target file the specifier names.
       */
      const target = repositoryPathOf(posix.join(
        dirname(file,),
        specifier,
      ),);
      if (folderCovers({
        ancestor: crate,
        path: target,
      },))
        continue;
      /**
       Folder that must be reachable for the target.
       */
      const dependency = owningCrateOf({
        file: target,
        repository,
      },) ?? dirname(target,);
      /**
       Normalized dependency folder.
       */
      const normalized = repositoryPathOf(
        dependency === '.'
          ? ''
          : dependency,
      );
      if ((normalized === crate) || folderCovers({
        ancestor: crate,
        path: normalized,
      },))
        continue;
      if (!dependencies.includes(normalized,)) dependencies.push(normalized,);
    }
  }
  return dependencies;
}

/**
 Every path dependency of a crate, following path dependencies of path dependencies.

 @param crate - repository-relative crate folder

 @param repository - repository files

 @returns every dependency folder outside the crate, each once, in visit order
 */
export function pathDependencyClosureOfCrate({
  crate: crateInput,
  repository,
}: {
  readonly crate: string;
  readonly repository: CrateRepository;
},): readonly string[] {
  /**
   Normalized root crate folder.
   */
  const crate = repositoryPathOf(crateInput,);
  /**
   Dependencies found.
   */
  const dependencies: string[] = [];
  /**
   Crates already expanded.
   */
  const visited = new Set<string>([crate,],);
  /**
   Crates still to expand.
   */
  const pending: string[] = [crate,];
  while (pending.length > 0) {
    /**
     Next crate to expand.
     */
    const current = pending.shift();
    if (current === undefined) break;
    for (const dependency of pathDependencyFoldersOfCrate({
      crate: current,
      repository,
    },)) {
      if (!dependencies.includes(dependency,)) dependencies.push(dependency,);
      if (visited.has(dependency,)) continue;
      visited.add(dependency,);
      if (repository.hasFile(`${dependency}/Cargo.toml`,))
        pending.push(dependency,);
    }
  }
  return dependencies;
}
