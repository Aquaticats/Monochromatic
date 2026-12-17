/**
 Scans repository files for task references and summarizes one task's references.

 @module
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  isTextFile,
  repositoryFiles,
} from './task-inventory-references-files.ts';
import {
  scanBackticks,
  scanCommandWords,
  scanLocalNames,
  scanTaskSpecs,
} from './task-inventory-references-scan.ts';
import type {
  ReferenceScan,
  TaskReference,
  TaskReferences,
} from './task-inventory-references-types.ts';

/**
 Largest file read, in bytes.
 */
const MAX_FILE_BYTES = 2_000_000;

/**
 Scans every repository text file for task names, commands, and page mentions.

 @param root - repository root
 
 @param names - known full task names
 
 @param rootByName - root local names to full names
 
 @param aliases - task aliases to full names
 
 @param localNames - local names to full names
 
 @param localDocNames - local names containing a separator to full names

 @returns reference map and file counts

 @example
 ```ts
 await scanReferences({ root, names, rootByName, aliases, localNames, localDocNames });
 ```
 */
export async function scanReferences({
  root,
  names,
  rootByName,
  aliases,
  localNames,
  localDocNames,
}: {
  readonly root: string;
  readonly names: ReadonlySet<string>;
  readonly rootByName: ReadonlyMap<string, string>;
  readonly aliases: ReadonlyMap<string, string>;
  readonly localNames: ReadonlyMap<string, readonly string[]>;
  readonly localDocNames: ReadonlyMap<string, readonly string[]>;
}): Promise<ReferenceScan> {
  /**
   The files value.
   */
  const files = await repositoryFiles({ root, },);
  /**
   The references value.
   */
  const references = new Map<string, TaskReference[]>();
  /**
   The counts value.
   */
  const counts = {
    filesRead: 0,
    filesSkipped: 0,
  };
  /* oxlint-disable eslint/no-await-in-loop -- files are read and scanned one at a time so the reference map stays bounded and deterministic. */
  for (const file of files) {
    if (!isTextFile({ file, },)) {
      counts.filesSkipped += 1;
      continue;
    }
    /**
     The metadata value.
     */
    const metadata = await stat(
      join(
        root,
        file,
      ),
      { throwIfNoEntry: false, },
    );
    if ((metadata === undefined) || (!metadata.isFile())
      || (metadata.size > MAX_FILE_BYTES)) {
      counts.filesSkipped += 1;
      continue;
    }
    /**
     The text value.
     */
    const text = await readFile(
      join(
        root,
        file,
      ),
      'utf8',
    );
    counts.filesRead += 1;
    /**
     The is markdown value.
     */
    const isMarkdown = file.endsWith('.md',) || file.endsWith('.mdx',);
    /**
     The found value.
     */
    const found = [
      ...scanTaskSpecs({
        text,
        names,
        file,
      },),
      ...scanCommandWords({
        text,
        names,
        rootByName,
        aliases,
        file,
      },),
      ...(isMarkdown ? scanBackticks({
        text,
        names: localNames,
        file,
      },) : []),
      ...(isMarkdown ? scanLocalNames({
        text,
        names: localDocNames,
        file,
      },) : []),
    ];
    for (const reference of found) {
      /**
       The list value.
       */
      const list = references.get(reference.mention,);
      if (list === undefined) {
        references.set(
          reference.mention,
          [reference,],
        );
        continue;
      }
      /**
       The duplicate value.
       */
      const duplicate = list.some(function same(other) {
        return (other.file === reference.file) && (other.kind === reference.kind)
          && (other.command === reference.command);
      },);
      if (!duplicate)
        list.push(reference,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    references,
    filesRead: counts.filesRead,
    filesSkipped: counts.filesSkipped,
  };
}

/**
 Reads one task's references into its summary sets.

 @param references - all scanned references
 
 @param name - full task name

 @returns grouped reference sets

 @example
 ```ts
 summaryOfReferences({ references, name: '//:build' }).pages;
 ```
 */
export function summaryOfReferences({
  references,
  name,
}: {
  readonly references: ReadonlyMap<string, readonly TaskReference[]>;
  readonly name: string;
}): TaskReferences {
  /**
   The own value.
   */
  const own = references.get(name,) ?? [];
  /**
   The workflow value.
   */
  const workflow = new Set<string>();
  /**
   The command value.
   */
  const command = new Set<string>();
  /**
   The code value.
   */
  const code = new Set<string>();
  /**
   The task body value.
   */
  const taskBody = new Set<string>();
  /**
   The pages value.
   */
  const pages = new Set<string>();
  for (const reference of own) {
    if (reference.kind === 'workflow')
      workflow.add(reference.file,);
    if (reference.kind === 'task-body')
      taskBody.add(reference.file,);
    if (reference.kind === 'doc')
      pages.add(reference.file,);
    if (reference.kind === 'code')
      code.add(reference.file,);
    if (reference.command)
      command.add(reference.file,);
  }
  return {
    workflow: [...workflow,].toSorted(),
    command: [...command,].toSorted(),
    code: [...code,].toSorted(),
    taskBody: [...taskBody,].toSorted(),
    pages: [...pages,].toSorted(),
  };
}
