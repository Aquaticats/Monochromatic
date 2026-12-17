#!/usr/bin/env node
/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// Count the inotify watches the language servers take, confined as in production, on large disposable
// projects: a dependency-free Rust workspace of many crates with a filled `target` and `.git`, whose first
// crate also holds a `node_modules` as a package with both manifests does, and a TypeScript 7 project with a
// large `node_modules` and `.git`. Watched directories are classified by inode into source, target,
// `.git`, `node_modules`, and outside the project. Every process the headless Language module
// starts is sampled from /proc (inotify descriptors and their `wd:` lines) while the servers load.
// The IDE watches the project's source folders for the servers and forwards changes; each production case
// also changes a file the displayed file imports, outside the IDE, and waits for the displayed file's
// diagnostics to follow. The cases without forwarding are the positive control: the same change must leave
// the diagnostics stale. SERVER_WATCH_BEFORE_BINARY names an older ide-language-inspect build to measure as
// "before" (cases rust-before and typescript-before, which only open, wait SERVER_WATCH_BEFORE_SECONDS, and
// close, since older builds know fewer steps).
// No server is ever pointed at this repository; it is read only to copy the TypeScript 7 packages.
import { spawn } from 'node:child_process';
import { execFileProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  realpath,
  stat,
  writeFile
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  join,
  resolve
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  readyFromEvents,
  stepEvent,
  stepOutcome,
  type PlanStep,
  type ServerEvent
} from './server-watch-steps.ts';
import {
  inotifyWatchCount,
  inotifyWatchInodes
} from './inotify-fdinfo.ts';
import { isProcessNumberName } from './process-number-name.ts';
import { typescriptInStore } from './typescript-in-store.ts';
import { results } from './inspect-server-watches.disposable-projects.ts';
import './inspect-server-watches.project-trees.ts';
import './inspect-server-watches.process-watch-rows.ts';
import { summary } from './inspect-server-watches.cases-and-watched-inodes.ts';
import './inspect-server-watches.watch-case-runs.ts';



(await writeFile(
  join(
    results,
    'results.json'
  ),
  JSON.stringify(
    summary,
    null,
    2
  )
));
console.log(`directories: ${  JSON.stringify(summary.directories)}`);
console.log(`Server watch results: ${  join(
  results,
  'results.json'
)}`);
/* oxlint-enable eslint/no-await-in-loop */
