/**
 What:
  Measures one commit shape twice in one round: once through this repository's Git wrapper (the release build
  named by `--binary`, whose commit service this script starts itself) and once with native Git of the same state,
  alternating which side goes first, and prints each pass's two times with the paired difference and ratio.
  With `--probe-status` it also counts, after each wrapped commit, what a plain `git status` opens and reads in the
  repository the landing left, and the same again against an index whose entries carry all-zero stat data, each of the
  two with the index file's own time and with that time moved past the entries.
 Why:
  `package/git-policy/cli/README.md` ("Latency requirements") holds every wrapper commit to
  `max(5000 ms, 2 x native time)` measured as a paired, alternating difference in one repository under one condition,
  and `AGENTS.md` rule `TVC` says a timing is reported only as a ratio to a control arm run interleaved with it. A
  number per arm with no pair beside it says nothing.
  The status counts are the measurement the second gate read asked for: whether the stat data a landing records spares
  native Git's next command anything after a `git commit -a`. A count of opens is a property of the index and the
  files, so it does not move with the host's load the way a time does.
 The throwaway repositories live under `--root` with their own `HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME`, and
  the commit service is pointed at `--runtime`, a short runtime directory of this run's own, so no command reaches
  this account's commit service, settings or session bus.

 In TS you'd write (pseudocode):
 ```ts
 for (const pass of passes) for (const shape of order(pass)) report(timed(shape, prepare(shape)));
 for (const shape of shapes) probeStatusReads(after(shape.landing));
 ```
 */
import {
    chmodSync,
    copyFileSync,
    cpSync,
    existsSync,
    mkdirSync,
    openSync,
    closeSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from 'node:fs';
import { spawn, spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { parseArgs } from 'node:util';
import { setTimeout as pause } from 'node:timers/promises';

import {
    instanceOf,
    SERVICE_MODE_WORDS,
} from '../../../package/git-policy/cli/e2e/service-launch-fixture.ts';

const REAL_GIT = '/usr/bin/git';
const SOCKET_DIRECTORY = 'monochromatic-git-policy-cli';
const SOCKET_PATH_LIMIT = 107;
const START_DEADLINE_MILLISECONDS = 30_000;
const START_POLL_MILLISECONDS = 10;
/** The files under `many/` the awkward fixture adds: `MAX_CHANGES` plus a hundred, which is past the service's cap. */
const AWKWARD_MANY = 4_196;
/** The files under `many/` the plain fixture tracks: one of 33 MiB and 4,096 small ones. */
const PLAIN_MANY = 4_097;
const BIG_FILE_INDEX = 0;
const BIG_FILE_BYTES = 34_603_008;
/** The files the cap shape changes: 4,096 of 8 KiB, which is `CONTENT_LIMIT` exactly. */
const CAP_MANY = 4_096;
/** The files the half shape changes: half the cap in both paths and bytes. */
const HALF_MANY = 2_048;
/** The files the one shape changes: one written path, to tell the cap's boundary from the file's size. */
const ONE_MANY = 1;
/** The files the past shape changes: 8,192 of 8 KiB, twice what one landing may read. */
const PAST_MANY = 8_192;
/** The bytes every file of the cap and past shapes holds. */
const LARGE_FILE_BYTES = 8_192;
/** How far past the entries the index file's time is put, for the control that must show clean entries are not read. */
const INDEX_TIME_AHEAD_MILLISECONDS = 5_000;
/**
 How long the wrapper waits for a Git step that shows no sign of work.
 The wrapper's own default is ten seconds, and a native `git add --update` of a 33 MiB file under this host's load
 outlasts it, which fails the commit rather than measuring it.
 */
const CHILD_WAIT_SECONDS = 3_600;

type Side = 'direct' | 'wrapped';

/** The shapes this script can prepare; `cap` and `past` are the ones the proof's byte bound can be seen on. */
type Shape = 'a' | 'b' | 'c' | 'cap' | 'past' | 'half' | 'one';

const { values } = parseArgs({
    options: {
        binary: { type: 'string' },
        root: { type: 'string' },
        runtime: { type: 'string' },
        shape: { type: 'string' },
        passes: { type: 'string', default: '6' },
        label: { type: 'string', default: 'run' },
        trace: { type: 'string' },
        'probe-status': { type: 'boolean', default: false },
        recount: { type: 'string' },
        'recount-directory': { type: 'string' },
        'recount-shape': { type: 'string' },
    },
});

if ((values.recount !== undefined) && (values['recount-directory'] !== undefined)
    && (values['recount-shape'] !== undefined))
{
    // Recount one kept `strace` log, so a reader can check a count without running the measurement again.
    console.log(JSON.stringify(
        countTrace(
            readFileSync(values.recount, 'utf8'),
            values['recount-directory'],
            new Set(changedPaths(values['recount-shape'] as Shape)),
        ),
        undefined,
        2,
    ));
    process.exit(0);
}
if ((values.binary === undefined) || (values.root === undefined) || (values.runtime === undefined)
    || (values.shape === undefined))
{
    throw new Error('--binary, --root, --runtime and --shape are required');
}
const binary = values.binary;
const root = values.root;
const runtime = values.runtime;
const shapes: Shape[] = values.shape.split(',').map(function named(word) {
    return word.trim() as Shape;
});
const passes = Number(values.passes);
const label = values.label;
const traceDirectory = values.trace;
const probeStatus = values['probe-status'] === true;

/**
 The environment of every Git process of this run: the wrapper's own directory first for the wrapped side, and no
 variable of this account's Git settings, caches or session bus.

 @param side - the arm the process belongs to

 @returns the variables, and nothing else
 */
function environment(side: Side): Record<string, string> {
    return {
        PATH: side === 'wrapped' ? `${join(root, 'bin')}:/usr/bin:/bin` : '/usr/bin:/bin',
        HOME: join(root, 'home'),
        XDG_CACHE_HOME: join(root, 'cache'),
        XDG_STATE_HOME: join(root, 'state'),
        XDG_CONFIG_HOME: join(root, 'config'),
        ...(side === 'wrapped' ? { XDG_RUNTIME_DIR: runtime } : { XDG_RUNTIME_DIR: join(root, 'no-runtime') }),
        GIT_CONFIG_NOSYSTEM: '1',
        GIT_CONFIG_GLOBAL: '/nonexistent-global-config',
        GIT_AUTHOR_NAME: 'Measure',
        GIT_AUTHOR_EMAIL: 'measure@example.invalid',
        GIT_COMMITTER_NAME: 'Measure',
        GIT_COMMITTER_EMAIL: 'measure@example.invalid',
        GIT_EDITOR: 'true',
        GIT_PAGER: 'cat',
        // The wrapper ends a Git step that shows no sign of work after ten seconds by default, which this host's load
        // makes a real answer for a 33 MiB file: a step still running is waited for, up to an hour.
        CLI_GIT_CHILD_WAIT_SECONDS: String(CHILD_WAIT_SECONDS),
    };
}

/**
 One Git process of this run.

 @param side - the arm it belongs to
 @param directory - the repository it runs in
 @param arguments_ - its arguments

 @returns its status and its two streams
 */
function git(
    side: Side,
    directory: string,
    arguments_: readonly string[],
): { status: number | null;
    stdout: string;
    stderr: string;
    } {
    const run = spawnSync(
        side === 'wrapped' ? join(root, 'bin', 'git') : REAL_GIT,
        arguments_,
        {
            cwd: directory,
            env: environment(side),
            encoding: 'utf8',
            maxBuffer: 64 * 1024 * 1024,
        },
    );
    return {
        status: run.status,
        stdout: run.stdout ?? '',
        stderr: run.stderr ?? '',
    };
}

/**
 A Git process whose failure ends the run.

 @param directory - the repository it runs in
 @param arguments_ - its arguments
 */
function setup(directory: string, arguments_: readonly string[]): void {
    const run = git('direct', directory, arguments_);
    if (run.status !== 0)
        throw new Error(`git ${arguments_.join(' ')} failed in ${directory}: ${run.stderr}`);
}

/** One committed fixture: `a.txt`, `b.txt`, `c.txt`, and, for the plain shapes, `many/`. */
function plainFixture(directory: string): void {
    mkdirSync(directory, { recursive: true });
    setup(directory, ['init', '--quiet', '--initial-branch=main']);
    writeFileSync(join(directory, 'a.txt'), 'base a\n');
    mkdirSync(join(directory, 'many'));
    // One file past `CONTENT_LIMIT` (32 MiB for a whole landing), as the record's fixture held.
    writeFileSync(join(directory, 'many', `f${String(BIG_FILE_INDEX)}.txt`), Buffer.alloc(BIG_FILE_BYTES, 0x61));
    for (let number = 1; number < PLAIN_MANY; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), `${String(number)}\n`);
    // Asked before the base commit, because an automatic repack both costs minutes under this host's load and moves the
    // object store while a repository is copied; with it off every object of the fixture stays loose.
    setup(directory, ['config', 'gc.auto', '0']);
    setup(directory, ['config', 'maintenance.auto', 'false']);
    setup(directory, ['config', 'maintenance.autoDetach', 'false']);
    setup(directory, ['config', 'gc.autoDetach', 'false']);
    setup(directory, ['add', '--', '.']);
    setup(directory, ['commit', '--quiet', '--message=base']);
    // The state every pass starts from, so a pass's change list is the same list each time.
    setup(directory, ['tag', 'base']);
}

/**
 The awkward fixture's committed base: three files only, so every awkward path is part of the change list.

 @param directory - the repository to make
 */
function awkwardFixture(directory: string): void {
    mkdirSync(directory, { recursive: true });
    setup(directory, ['init', '--quiet', '--initial-branch=main']);
    writeFileSync(join(directory, 'a.txt'), 'base a\n');
    writeFileSync(join(directory, 'b.txt'), 'other\n');
    writeFileSync(join(directory, 'c.txt'), 'third\n');
    setup(directory, ['config', 'gc.auto', '0']);
    setup(directory, ['config', 'maintenance.auto', 'false']);
    setup(directory, ['config', 'maintenance.autoDetach', 'false']);
    setup(directory, ['config', 'gc.autoDetach', 'false']);
    setup(directory, ['add', '--', 'a.txt', 'b.txt', 'c.txt']);
    setup(directory, ['commit', '--quiet', '--message=base']);
    // The state every pass starts from, so a pass's change list is the same list each time.
    setup(directory, ['tag', 'base']);
}

/**
 The bytes one file of the cap and past shapes holds: `size` bytes that name the file and the pass, padded, so a pass
 rewrites the file without moving its size, and ending in a newline so that no formatter of the wrapper has anything
 to fix in it.
 Why:
  A file a wrapper policy reformats during the commit is staged with the fixed bytes while its worktree copy still
  holds the old ones, so the landing's proof refuses it and the entries carry zeros:
  measured on 2026-11-30 on a single 8 KiB file without a final newline,
  whose commit held 8,193 bytes and whose landed entry carried no stat data
  (`measured-2026-11-30-fix-rewrites-a-file-under-the-proof.txt`).

 @param number - which file of `many/`
 @param pass - which pass is being prepared
 @param size - how many bytes the file must hold

 @returns the file's content
 */
function largeFileContent(number: number, pass: number, size: number): Buffer {
    const named = Buffer.from(`file ${String(number)} pass ${String(pass)}\n`);
    const content = Buffer.alloc(size, 0x78);
    named.copy(content);
    content[size - 1] = 0x0a;
    return content;
}

/**
 A committed fixture whose `many/` holds `count` files of `size` bytes each.

 @param directory - the repository to make
 @param count - how many files `many/` holds
 @param size - how many bytes each of them holds
 */
function manyFixture(directory: string, count: number, size: number): void {
    mkdirSync(directory, { recursive: true });
    setup(directory, ['init', '--quiet', '--initial-branch=main']);
    writeFileSync(join(directory, 'a.txt'), 'base a\n');
    mkdirSync(join(directory, 'many'));
    for (let number = 0; number < count; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), largeFileContent(number, 0, size));
    setup(directory, ['add', '--', '.']);
    setup(directory, ['commit', '--quiet', '--message=base']);
    setup(directory, ['config', 'maintenance.autoDetach', 'false']);
    setup(directory, ['tag', 'base']);
}

/** The plain shapes' per-pass state: the working tree edited away from `HEAD`, and for the staged shape also staged. */
function preparePlain(directory: string, pass: number, staged: boolean): void {
    setup(directory, ['reset', '--quiet', '--hard', 'HEAD']);
    const first = staged ? BIG_FILE_INDEX : BIG_FILE_INDEX + 1;
    for (let number = first; number < PLAIN_MANY; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), `${String(number)} pass ${String(pass)}\n`);
    if (staged)
        setup(directory, ['add', '--all']);
}

/**
 The cap and past shapes' per-pass state: every file of `many/` edited, which is one more than `MAX_CHANGES` paths for
 the past shape and one `CONTENT_LIMIT` of bytes for the cap shape.

 @param directory - the repository to prepare
 @param pass - which pass is being prepared
 @param count - how many files `many/` holds
 @param size - how many bytes each of them holds
 */
function prepareMany(directory: string, pass: number, count: number, size: number): void {
    setup(directory, ['reset', '--quiet', '--hard', 'HEAD']);
    for (let number = 0; number < count; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), largeFileContent(number, pass + 1, size));
}

/** The record's shape, rebuilt each pass: 4,196 new files and every awkward kind of path, all staged. */
function prepareAwkward(directory: string, pass: number): void {
    setup(directory, ['reset', '--quiet', '--hard', 'base']);
    mkdirSync(join(directory, 'many'));
    for (let number = 0; number < AWKWARD_MANY; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), `${String(number)} pass ${String(pass)}\n`);
    // No name that is not UTF-8: this host's filesystem refuses to create one (`EILSEQ` on open), so the record's
    // awkward name cannot be part of the fixture here.
    // A mode bit, a symbolic link, a gitlink, and a directory where a file stood.
    writeFileSync(join(directory, 'run.sh'), '#!/bin/sh\n');
    chmodSync(join(directory, 'run.sh'), 0o755);
    symlinkSync('a.txt', join(directory, 'link'));
    const head = git('direct', directory, ['rev-parse', 'HEAD']).stdout.trim();
    setup(directory, ['update-index', '--add', '--cacheinfo', `160000,${head},sub`]);
    rmSync(join(directory, 'c.txt'), { force: true });
    mkdirSync(join(directory, 'c.txt'));
    writeFileSync(join(directory, 'c.txt', 'inner.txt'), 'inside\n');
    setup(directory, ['add', '--all']);
}

/** The wrapper's own policy opt-outs, which native Git has no words for: the same commit either way. */
function commandFor(side: Side, pass: number, shape: Shape): readonly string[] {
    const message = `--message=pass ${String(pass)}`;
    const optOuts = side === 'wrapped'
        ? [
            '--no-enforce-only',
            ...(shape === 'a' || shape === 'cap' || shape === 'past' || shape === 'half' || shape === 'one'
                ? ['--no-enforce-bulk-add']
                : []),
        ]
        : [];
    return shape === 'a' || shape === 'cap' || shape === 'past' || shape === 'half' || shape === 'one'
        ? ['commit', '--quiet', ...optOuts, message, '--all']
        : ['commit', '--quiet', ...optOuts, message];
}

function prepare(directory: string, pass: number, shape: Shape): void {
    if (shape === 'a')
        preparePlain(directory, pass, false);
    else if (shape === 'b')
        preparePlain(directory, pass, true);
    else if (shape === 'cap')
        prepareMany(directory, pass, CAP_MANY, LARGE_FILE_BYTES);
    else if (shape === 'past')
        prepareMany(directory, pass, PAST_MANY, LARGE_FILE_BYTES);
    else if (shape === 'half')
        prepareMany(directory, pass, HALF_MANY, LARGE_FILE_BYTES);
    else if (shape === 'one')
        prepareMany(directory, pass, ONE_MANY, LARGE_FILE_BYTES);
    else
        prepareAwkward(directory, pass);
}

/**
 The paths one shape's pass changes, which are the entries a landing may write and a status may read.

 @param shape - the shape whose change list is wanted

 @returns every changed path, and no directory
 */
function changedPaths(shape: Shape): readonly string[] {
    const paths: string[] = [];
    if (shape === 'a') {
        for (let number = BIG_FILE_INDEX + 1; number < PLAIN_MANY; number += 1)
            paths.push(`many/f${String(number)}.txt`);
        return paths;
    }
    if (shape === 'b') {
        for (let number = BIG_FILE_INDEX; number < PLAIN_MANY; number += 1)
            paths.push(`many/f${String(number)}.txt`);
        return paths;
    }
    if (shape === 'cap') {
        for (let number = 0; number < CAP_MANY; number += 1)
            paths.push(`many/f${String(number)}.txt`);
        return paths;
    }
    if (shape === 'past') {
        for (let number = 0; number < PAST_MANY; number += 1)
            paths.push(`many/f${String(number)}.txt`);
        return paths;
    }
    if ((shape === 'half') || (shape === 'one')) {
        const count: number = shape === 'half' ? HALF_MANY : ONE_MANY;
        for (let number = 0; number < count; number += 1)
            paths.push(`many/f${String(number)}.txt`);
        return paths;
    }
    for (let number = 0; number < AWKWARD_MANY; number += 1)
        paths.push(`many/f${String(number)}.txt`);
    // `sub` is a gitlink, which never carries stat data, so it is not counted as a path the landing could record.
    paths.push('c.txt/inner.txt', 'run.sh', 'link');
    return paths;
}

/** Milliseconds one command took, and what it answered. */
type Sample = {
    readonly elapsed: number;
    readonly status: number | null;
    readonly stderr: string;
};

function timed(
    side: Side,
    directory: string,
    arguments_: readonly string[],
    trace?: string,
): Sample {
    const start = process.hrtime.bigint();
    const program = side === 'wrapped' ? join(root, 'bin', 'git') : REAL_GIT;
    const run = trace === undefined
        ? git(side, directory, arguments_)
        : ((): { status: number | null;
            stdout: string;
            stderr: string;
            } => {
            const traced = spawnSync(
                'strace',
                [
                    '-f',
                    '-c',
                    '-o',
                    trace,
                    program,
                    ...arguments_,
                ],
                {
                    cwd: directory,
                    env: environment(side),
                    encoding: 'utf8',
                    maxBuffer: 64 * 1024 * 1024,
                },
            );
            return {
                status: traced.status,
                stdout: traced.stdout ?? '',
                stderr: traced.stderr ?? '',
            };
        })();
    const elapsed = Number(process.hrtime.bigint() - start) / 1e6;
    return {
        elapsed,
        status: run.status,
        stderr: run.stderr,
    };
}

/**
 What one plain `git status` opened and read in a repository.

 @param opens - how many of the repository's own files it opened
 @param bytes - how many bytes it read from them
 @param changedOpens - how many of those are the shape's changed paths
 @param changedBytes - how many bytes it read from the shape's changed paths
 @param elapsed - how long the whole command took
 */
type StatusReads = {
    readonly opens: number;
    readonly bytes: number;
    readonly changedOpens: number;
    readonly changedBytes: number;
    readonly elapsed: number;
};

/**
 What a plain `git status` opens and reads, traced by `strace`, counting only the repository's worktree paths and
 never Git's own files.

 @param directory - the repository to run it in
 @param trace - where `strace` writes its own log

 @returns the counts and the elapsed milliseconds
 */
function statusReads(directory: string, trace: string, wanted: ReadonlySet<string>): StatusReads {
    const start = process.hrtime.bigint();
    const run = spawnSync(
        '/usr/bin/strace',
        [
            '-f',
            '-y',
            '-e',
            'trace=openat,read',
            '-o',
            trace,
            '--',
            REAL_GIT,
            'status',
            '--short',
        ],
        {
            cwd: directory,
            env: environment('direct'),
            encoding: 'utf8',
            maxBuffer: 64 * 1024 * 1024,
        },
    );
    const elapsed = Number(process.hrtime.bigint() - start) / 1e6;
    if (run.status !== 0)
        throw new Error(`git status failed in ${directory}: ${run.stderr}`);
    const counts = countTrace(readFileSync(trace, 'utf8'), directory, wanted);
    return { ...counts, elapsed };
}

/**
 What one `strace` log of `git status` says about the repository's own files: every file it opened, every byte it read
 from one, and the same again for the shape's changed paths alone. A directory, an open that failed and Git's own
 files are not counted, and neither are the libraries, the attributes files and the configuration Git reads.

 @param text - the log `strace` wrote
 @param directory - the repository the command ran in
 @param wanted - the shape's changed paths, relative to the repository

 @returns how many files it opened and how many bytes it read
 */
function countTrace(
    text: string,
    directory: string,
    wanted: ReadonlySet<string>,
): { opens: number;
    bytes: number;
    changedOpens: number;
    changedBytes: number;
    } {
    const prefix = `${directory}/`;
    const relative = (path: string): string | undefined => {
        if (!path.startsWith(prefix))
            return undefined;
        const rest = path.slice(prefix.length);
        return rest.startsWith('.git/') ? undefined : rest;
    };
    let opens = 0;
    let bytes = 0;
    let changedOpens = 0;
    let changedBytes = 0;
    for (const line of text.split('\n')) {
        const opened = /openat\((\d+|AT_FDCWD)(?:<([^>]*)>)?, "([^"]*)", ([^)]*)\) += (.*)$/.exec(line);
        if (opened !== null) {
            const base: string = opened[2] ?? directory;
            const named: string = opened[3];
            const flags: string = opened[4];
            const answer: string = opened[5];
            // A directory is walked, not hashed, and an open that failed opened nothing.
            if (flags.includes('O_DIRECTORY') || named.endsWith('/') || answer.startsWith('-1'))
                continue;
            const resolved: string = named.startsWith('/') ? named : `${base}/${named}`;
            const path = relative(resolved);
            if (path === undefined)
                continue;
            opens += 1;
            if (wanted.has(path))
                changedOpens += 1;
            continue;
        }
        const read = /read\((\d+)<([^>]*)>, .* = (\d+)$/.exec(line);
        if (read !== null) {
            const path = relative(read[2]);
            if (path === undefined)
                continue;
            bytes += Number(read[3]);
            if (wanted.has(path))
                changedBytes += Number(read[3]);
        }
    }
    return { opens, bytes, changedOpens, changedBytes };
}

/**
 The stat data every entry of a repository's index holds, by path, read through Git's own listing.

 @param directory - the repository to look in

 @returns each path's recorded size, which is zero for an entry written without stat data
 */
function indexSizes(directory: string): Map<string, number> {
    const listing = git('direct', directory, ['ls-files', '--debug']);
    if (listing.status !== 0)
        throw new Error(`git ls-files failed in ${directory}: ${listing.stderr}`);
    const sizes: Map<string, number> = new Map();
    let current: string | undefined;
    for (const line of listing.stdout.split('\n')) {
        if (!line.startsWith('  ')) {
            if (line.length > 0)
                current = line;
            continue;
        }
        const found = /^\s+size: (\d+)/.exec(line);
        if ((found !== null) && (current !== undefined))
            sizes.set(current, Number(found[1]));
    }
    return sizes;
}

/**
 How many of a shape's changed paths carry recorded stat data and how many carry the zero value.

 @param directory - the repository to look in
 @param paths - the paths to count

 @returns the two counts
 */
function countEntries(directory: string, paths: readonly string[]): { recorded: number;
    zeroed: number;
    } {
    const sizes = indexSizes(directory);
    let recorded = 0;
    let zeroed = 0;
    for (const path of paths) {
        const size = sizes.get(path);
        if (size === undefined)
            continue;
        if (size === 0)
            zeroed += 1;
        else
            recorded += 1;
    }
    return { recorded, zeroed };
}

/**
 The same index, with every entry's stat data zeroed, written by plain Git: `git update-index --index-info` writes the
 entries it reads as a new cache entry, which carries no stat data, and the tree it names is unchanged.

 @param directory - the repository whose index is rewritten
 */
function zeroTheStatData(directory: string): void {
    const listing = git('direct', directory, ['ls-files', '--stage']);
    if (listing.status !== 0)
        throw new Error(`git ls-files --stage failed in ${directory}: ${listing.stderr}`);
    const write = spawnSync(
        REAL_GIT,
        ['update-index', '--index-info'],
        {
            cwd: directory,
            env: environment('direct'),
            input: listing.stdout,
            encoding: 'utf8',
            maxBuffer: 64 * 1024 * 1024,
        },
    );
    if (write.status !== 0)
        throw new Error(`git update-index --index-info failed in ${directory}: ${write.stderr}`);
}

/**
 What one pass's status probe found: the entries the landing left recorded and zeroed, and what a plain status opened
 and read in the four arms.

 @param recordedEntries - how many of the changed paths the landed index recorded
 @param zeroedEntries - how many of them it left at the zero value
 @param landed - the landed index at its own time
 @param landedForward - the landed index at a time past every entry, which must be read as clean
 @param zeroed - the same entries zeroed, at the index's own time
 @param zeroedForward - the same entries zeroed, at a time past them
 */
type StatusProbe = {
    readonly recordedEntries: number;
    readonly zeroedEntries: number;
    readonly zeroedAfterRebuild: number;
    readonly landed: StatusReads;
    readonly landedForward: StatusReads;
    readonly zeroed: StatusReads;
    readonly zeroedForward: StatusReads;
};

/**
 The status probe one pass runs after its wrapped commit: the landing's own repository, the same worktree and the same
 entries, measured in four arms that differ only in the index bytes and in the index file's time.

 The saved index is put back before every arm, with the time the landing installed, because a status that refreshes the
 index writes stat data back and a copy would carry the copy's own time.

 @param repository - the repository the landing left
 @param probeRoot - where this pass's saved indexes and traces go
 @param paths - the shape's changed paths
 @param pass - which pass this is, which alternates the order of the arms
 @param shape - the shape's name, for the traces

 @returns the entries' counts and the four arms
 */
function probeStatusReads(
    repository: string,
    probeRoot: string,
    paths: readonly string[],
    pass: number,
    shape: Shape,
): StatusProbe {
    mkdirSync(probeRoot, { recursive: true });
    const wanted: ReadonlySet<string> = new Set(paths);
    const indexPath = join(repository, '.git', 'index');
    const savedLanded = join(probeRoot, 'index-landed');
    const savedZeroed = join(probeRoot, 'index-zeroed');
    const landedTime: number = statSync(indexPath).mtimeMs / 1_000;
    copyFileSync(indexPath, savedLanded);
    const traceOf = (arm: string): string => {
        return join(probeRoot, `${shape}-pass${String(pass)}-${arm}.trace`);
    };
    const putBack = (saved: string, seconds: number): void => {
        copyFileSync(saved, indexPath);
        utimesSync(indexPath, seconds, seconds);
    };
    // Rounded to the second, because the file system keeps the time a file is given to a fixed precision.
    const ahead: number = Math.ceil(landedTime) + (INDEX_TIME_AHEAD_MILLISECONDS / 1_000);
    // The entries are counted before any status runs, because a status that refreshes the index writes stat data back.
    const landedCounts = countEntries(repository, paths);
    const readRecordedOwn = (): StatusReads => {
        putBack(savedLanded, landedTime);
        return statusReads(repository, traceOf('recorded-own'), wanted);
    };
    const readRecordedForward = (): StatusReads => {
        putBack(savedLanded, ahead);
        return statusReads(repository, traceOf('recorded-forward'), wanted);
    };
    const zeroAndSave = (): { recorded: number;
        zeroed: number;
        } => {
        zeroTheStatData(repository);
        copyFileSync(indexPath, savedZeroed);
        utimesSync(indexPath, landedTime, landedTime);
        return countEntries(repository, paths);
    };
    const readZeroedOwn = (): StatusReads => {
        putBack(savedZeroed, landedTime);
        return statusReads(repository, traceOf('zeroed-own'), wanted);
    };
    const readZeroedForward = (): StatusReads => {
        putBack(savedZeroed, ahead);
        return statusReads(repository, traceOf('zeroed-forward'), wanted);
    };
    let zeroedCounts: { recorded: number;
        zeroed: number;
        };
    let landed: StatusReads;
    let landedForward: StatusReads;
    let zeroed: StatusReads;
    let zeroedForward: StatusReads;
    if ((pass % 2) === 0) {
        landed = readRecordedOwn();
        landedForward = readRecordedForward();
        zeroedCounts = zeroAndSave();
        zeroed = readZeroedOwn();
        zeroedForward = readZeroedForward();
    }
    else {
        zeroedCounts = zeroAndSave();
        zeroed = readZeroedOwn();
        zeroedForward = readZeroedForward();
        landed = readRecordedOwn();
        landedForward = readRecordedForward();
    }
    putBack(savedLanded, landedTime);
    return {
        recordedEntries: landedCounts.recorded,
        zeroedEntries: landedCounts.zeroed,
        zeroedAfterRebuild: zeroedCounts.zeroed,
        landed,
        landedForward,
        zeroed,
        zeroedForward,
    };
}

/**
 The service's own line about the request it answered, read from the log the service writes: the fields the landing
 records about itself, which no build of this script can invent.

 @param logPath - the service's standard error
 @param from - how many bytes of it were there before this pass

 @returns the line, or nothing when the service has not written it yet
 */
function answeredLine(logPath: string, from: number): string | undefined {
    if (!existsSync(logPath))
        return undefined;
    const text = readFileSync(logPath, 'utf8');
    const fresh = text.slice(from);
    const lines = fresh.split('\n').filter(function isAnswered(line) {
        return line.includes('answered request=');
    });
    return lines.at(-1);
}

/**
 One field of the service's answered line.

 @param line - the answered line, or nothing
 @param name - the field's name

 @returns its value, or nothing
 */
function field(line: string | undefined, name: string): string | undefined {
    if (line === undefined)
        return undefined;
    const found = new RegExp(`(?:^|\\s)${name}=("(?:[^"\\\\]|\\\\.)*"|\\S+)`).exec(line);
    return found?.[1]?.replace(/^"|"$/g, '');
}

/**
 Whether a service is listening on a socket.

 @param socket - the socket's path

 @returns the answer
 */
async function listening(socket: string): Promise<boolean> {
    const { connect } = await import('node:net');
    const attempt = connect(socket);
    const answer = await new Promise<boolean>(function settle(resolve) {
        attempt.once('connect', function connected() {
            attempt.destroy();
            resolve(true);
        });
        attempt.once('error', function failed() {
            attempt.destroy();
            resolve(false);
        });
    });
    return answer;
}

/**
 A copy of the fixture, emptied first and tried again: a repository that repacks itself while it is copied makes the
 system's copy fail on a directory that moved under it.

 @param from - the repository to copy
 @param to - where the copy goes
 */
function copyTree(from: string, to: string): void {
    let last: string = '';
    for (let tries = 0; tries < 3; tries += 1) {
        if (existsSync(to))
            rmSync(to, { recursive: true, force: true });
        const copied = spawnSync('cp', ['--recursive', '--preserve=all', join(from, '.'), to], { encoding: 'utf8' });
        if (copied.status === 0)
            return;
        last = copied.stderr;
        // A copy that lost a file to a repack is made again from a state that has settled.
        spawnSync(REAL_GIT, ['--git-dir', join(from, '.git'), 'maintenance', 'run', '--quiet'], { encoding: 'utf8' });
    }
    throw new Error(`cp ${from} ${to} failed three times: ${last}`);
}

/** One shape's two repositories, its own service, and what its passes found. */
type ShapeRun = {
    readonly name: Shape;
    readonly fixture: string;
    readonly direct: string;
    readonly wrapped: string;
    readonly serviceLog: string;
    readonly rows: {
        pass: number;
        order: string;
        direct: number;
        wrapped: number;
        delta: number;
        ratio: number;
        landing: string | undefined;
        probe: StatusProbe | undefined;
    }[];
    stop: () => Promise<void>;
};

/**
 One shape's directories, fixture, two repositories and commit service: the service is started here, as the package's
 binary tests and `native:perf` start one, on a socket in this run's own runtime directory.

 @param name - the shape's name
 @param journal - the journal directory its service writes
 @param serviceLog - the file its standard error goes to

 @returns the shape's state, with the function that stops its service
 */
async function startShape(name: Shape, journal: string, serviceLog: string): Promise<ShapeRun> {
    const shapeRoot = join(root, name);
    const fixture = join(shapeRoot, 'fixture');
    const direct = join(shapeRoot, 'direct-repo');
    const wrapped = join(shapeRoot, 'wrapped-repo');
    if (!existsSync(join(fixture, '.git'))) {
        if (name === 'c')
            awkwardFixture(fixture);
        else if (name === 'cap')
            manyFixture(fixture, CAP_MANY, LARGE_FILE_BYTES);
        else if (name === 'past')
            manyFixture(fixture, PAST_MANY, LARGE_FILE_BYTES);
        else if (name === 'half')
            manyFixture(fixture, HALF_MANY, LARGE_FILE_BYTES);
        else if (name === 'one')
            manyFixture(fixture, ONE_MANY, LARGE_FILE_BYTES);
        else
            plainFixture(fixture);
    }
    for (const directory of [direct, wrapped])
        copyTree(fixture, directory);
    const gitDir = join(wrapped, '.git');
    const instance = await instanceOf(gitDir);
    const socket = join(runtime, SOCKET_DIRECTORY, `${instance}.sock`);
    if (Buffer.byteLength(socket) > SOCKET_PATH_LIMIT)
        throw new Error(`the socket path is ${String(Buffer.byteLength(socket))} bytes: ${socket}`);
    // A socket file a previous run left would answer `connect` while nothing listens on it.
    if (existsSync(socket) && !await listening(socket))
        rmSync(socket, { force: true });
    const logFd = openSync(serviceLog, 'a');
    const serviceProgram = traceDirectory === undefined ? binary : 'strace';
    const service = spawn(
        serviceProgram,
        [
            ...(traceDirectory === undefined
                ? []
                : [
                    '-f',
                    '-c',
                    '-o',
                    join(traceDirectory, `service-${name}.strace`),
                    binary,
                ]),
            ...SERVICE_MODE_WORDS,
            '--journal',
            journal,
            '--path',
            socket,
            '--instance',
            instance,
        ],
        {
            stdio: [
                'ignore',
                'ignore',
                logFd,
            ],
            env: {
                PATH: '/usr/bin:/bin',
                HOME: join(root, 'home'),
                XDG_CACHE_HOME: join(root, 'cache'),
                XDG_STATE_HOME: join(root, 'state'),
                GIT_CONFIG_NOSYSTEM: '1',
                GIT_CONFIG_GLOBAL: '/nonexistent-global-config',
                CLI_GIT_CHILD_WAIT_SECONDS: String(CHILD_WAIT_SECONDS),
            },
        },
    );
    closeSync(logFd);
    const stop = async (): Promise<void> => {
        if (service.exitCode !== null)
            return;
        service.kill('SIGTERM');
        const stopDeadline = Date.now() + 10_000;
        while ((service.exitCode === null) && (Date.now() < stopDeadline))
            await pause(50);
        if (service.exitCode === null)
            service.kill('SIGKILL');
    };
    // The run is registered before its service is waited for, so that a start that fails leaves no service behind.
    const run: ShapeRun = { name, fixture, direct, wrapped, serviceLog, rows: [], stop };
    started.push(run);
    try {
        const deadline = Date.now() + START_DEADLINE_MILLISECONDS;
        while (!await listening(socket)) {
            if (service.exitCode !== null) {
                throw new Error(
                    `the service of ${gitDir} ended before it listened at ${socket}: ${readFileSync(serviceLog, 'utf8')}`,
                );
            }
            if (Date.now() > deadline)
                throw new Error(`the service of ${gitDir} never listened at ${socket}`);
            await pause(START_POLL_MILLISECONDS);
        }
        const status = git('wrapped', wrapped, ['monochromatic-git-policy-cli', 'service', 'status']);
        if (status.status !== 0) {
            throw new Error(
                `the wrapped repository cannot reach its service: ${status.stdout}${status.stderr}`,
            );
        }
    }
    catch (error) {
        await stop();
        throw error;
    }
    return run;
}

/**
 One pass of one shape: prepare both arms outside the timer, time the commit of each in the pass's order, and, when
 `--probe-status` was given, count what a plain status reads in the repository the wrapped arm left.

 @param run - the shape's state
 @param pass - which pass this is
 */
async function runPass(run: ShapeRun, pass: number): Promise<void> {
    const order: Side[] = (pass % 2) === 0 ? ['direct', 'wrapped'] : ['wrapped', 'direct'];
    let directTime = Number.NaN;
    let wrappedTime = Number.NaN;
    let landing: string | undefined;
    for (const side of order) {
        const directory = side === 'direct' ? run.direct : run.wrapped;
        prepare(directory, pass, run.name);
        const before = existsSync(run.serviceLog) ? readFileSync(run.serviceLog, 'utf8').length : 0;
        const sample = timed(
            side,
            directory,
            commandFor(side, pass, run.name),
            traceDirectory === undefined
                ? undefined
                : join(traceDirectory, `client-${run.name}-${String(pass)}-${side}.strace`),
        );
        if (sample.status !== 0)
            throw new Error(`${side} pass ${String(pass)} of ${run.name} failed: ${sample.stderr}`);
        if (side === 'direct')
            directTime = sample.elapsed;
        else {
            wrappedTime = sample.elapsed;
            // The service writes its answered line once the landing is finished; wait for it before reading.
            for (let tries = 0; tries < 100; tries += 1) {
                landing = answeredLine(run.serviceLog, before);
                if (landing !== undefined)
                    break;
                await pause(20);
            }
        }
        console.log(`${label} shape=${run.name} pass=${String(pass)} side=${side} ms=${sample.elapsed.toFixed(1)}`);
    }
    const probe = probeStatus
        ? probeStatusReads(
            run.wrapped,
            join(root, run.name, 'probe', `pass-${String(pass)}`),
            changedPaths(run.name),
            pass,
            run.name,
        )
        : undefined;
    if (probe !== undefined) {
        console.log(
            `${label} shape=${run.name} pass=${String(pass)} probe`
            + ` recorded=${String(probe.recordedEntries)} zeroed=${String(probe.zeroedEntries)}`
            + ` zeroed-after-rebuild=${String(probe.zeroedAfterRebuild)}`
            + ` recorded-own-opens=${String(probe.landed.changedOpens)}/${String(probe.landed.opens)}`
            + ` recorded-own-bytes=${String(probe.landed.changedBytes)}/${String(probe.landed.bytes)}`
            + ` recorded-forward-opens=${String(probe.landedForward.changedOpens)}/${String(probe.landedForward.opens)}`
            + ` zeroed-own-opens=${String(probe.zeroed.changedOpens)}/${String(probe.zeroed.opens)}`
            + ` zeroed-own-bytes=${String(probe.zeroed.changedBytes)}/${String(probe.zeroed.bytes)}`
            + ` zeroed-forward-opens=${String(probe.zeroedForward.changedOpens)}/${String(probe.zeroedForward.opens)}`,
        );
    }
    run.rows.push({
        pass,
        order: order.join(','),
        direct: directTime,
        wrapped: wrappedTime,
        delta: wrappedTime - directTime,
        ratio: wrappedTime / directTime,
        landing,
        probe,
    });
}

/**
 What one shape's passes add up to: the raw times, the paired differences, the ratios, whether each pair is inside
 `max(5,000 ms, 2 x native time)`, the landing's own figures, and the status probe.

 @param run - the shape's state

 @returns the summary the output holds for it
 */
function summaryOf(run: ShapeRun): unknown {
    const deltas = run.rows.map(function delta(row) {
        return row.delta;
    });
    const ratios = run.rows.map(function ratio(row) {
        return row.ratio;
    });
    return {
        shape: run.name,
        passes: run.rows.length,
        binary,
        binaryVersion: git('direct', run.direct, ['--version']).stdout.trim(),
        direct: run.rows.map(function of(row) {
            return row.direct;
        }),
        wrapped: run.rows.map(function of(row) {
            return row.wrapped;
        }),
        deltas,
        ratios,
        deltaRange: [Math.min(...deltas), Math.max(...deltas)],
        ratioRange: [Math.min(...ratios), Math.max(...ratios)],
        boundPassed: run.rows.map(function judged(row) {
            return row.delta <= Math.max(5_000, 2 * row.direct);
        }),
        landing: run.rows.map(function of(row) {
            return {
                index_update_ms: field(row.landing, 'index_update_ms'),
                landing_ms: field(row.landing, 'landing_ms'),
                reads_ms: field(row.landing, 'reads_ms'),
                reads_content_ms: field(row.landing, 'reads_content_ms'),
                objects_ms: field(row.landing, 'objects_ms'),
                lock_hold_ms: field(row.landing, 'lock_hold_ms'),
                lock_wait_ms: field(row.landing, 'lock_wait_ms'),
                quiet_steps: field(row.landing, 'quiet_steps'),
                steps: field(row.landing, 'steps'),
                size: field(row.landing, 'size'),
            };
        }),
        probe: run.rows.map(function of(row) {
            return row.probe;
        }),
    };
}

/** Every shape this invocation started, so a failure anywhere still stops each one's service. */
const started: ShapeRun[] = [];

async function main(): Promise<void> {
    for (const name of ['bin', 'home', 'cache', 'state', 'config', 'tools'])
        mkdirSync(join(root, name), { recursive: true });
    // A relative `--binary` would make a relative link the wrapper cannot resolve from its own directory, and a link
    // left by an earlier run may name another binary, so it is made again on every start.
    const wrapperLink = join(root, 'bin', 'git');
    rmSync(wrapperLink, { force: true });
    symlinkSync(realpathSync(binary), wrapperLink);
    mkdirSync(join(runtime, SOCKET_DIRECTORY), { recursive: true, mode: 0o700 });
    try {
        for (const name of shapes) {
            await startShape(
                name,
                join(root, name, 'journal'),
                join(root, name, 'service.log'),
            );
        }
        for (let pass = 0; pass < passes; pass += 1) {
            // The shapes take turns, so a shape's arm is never the only thing running in its round.
            for (const run of started)
                await runPass(run, pass);
        }
        console.log(JSON.stringify(started.map(summaryOf), undefined, 2));
    }
    finally {
        for (const run of started)
            await run.stop();
    }
}

await main();
