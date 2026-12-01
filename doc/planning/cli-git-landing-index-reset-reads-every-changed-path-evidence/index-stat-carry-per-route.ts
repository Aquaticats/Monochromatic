/**
 What:
  Measures whether the stat data a commit's own staging index records for the paths it staged equals the worktree
  files' `lstat` after the landing, on each of the routes the page's first option would carry it from: the private
  commit index of a wrapped `git commit --all`, and the index a commit real Git builds (an amend) was made from.
  With `--route control` it does the same on a staged commit and then edits one file after the landing, so the
  comparison is shown able to see a difference before any "all of them match" is believed.
 Why:
  `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md` ranks carrying the staging index's stat data
  above today's proof on the premise that the staging index's record equals the file's `lstat` in every field. The
  page calls that premise open in "What could not be measured", and whether it holds decides the ranking: carrying
  costs one `lstat` a path only for the paths whose staging entry matches the file, and writes zeros for the rest,
  which is the zero option for them.
  The count is a property of two files and the worktree, so it does not move with the host's load the way a time
  does.
 The throwaway repository lives under `--root` with its own `HOME`, `XDG_CACHE_HOME`, `XDG_STATE_HOME`,
  `XDG_CONFIG_HOME`, `GIT_CONFIG_NOSYSTEM=1` and a `GIT_CONFIG_GLOBAL` that does not exist, and the commit service
  is started on a socket under `--runtime`, a short runtime directory of this run's own, so no command reaches this
  account's commit service, settings or session bus.
  The staging indexes are removed by the service when the landing is over, so a poller copies every index file it
  finds under the repository's wrapper directories while the commit runs, and the last version of each is the one
  compared.

 In TS you'd write (pseudocode):
 ```ts
 const captured = await watchIndexesDuring(() => wrappedCommit());
 report(compareAgainstLstat(last(captured.commitIndex), changedPaths));
 editOneFileAfterTheLanding(); report(compareAgainstLstat(same, changedPaths));
 ```
 */
import {
    chmodSync,
    copyFileSync,
    existsSync,
    mkdirSync,
    openSync,
    closeSync,
    readFileSync,
    readdirSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from 'node:fs';
import { spawn, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { join, relative } from 'node:path';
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
/** How often the poller looks for an index file: five milliseconds, against a commit that runs for hundreds. */
const CAPTURE_POLL_MILLISECONDS = 5;
/** How deep the poller walks below a wrapper directory: an attempt tree holds its indexes at its root, a shadow two. */
const CAPTURE_DEPTH = 6;
/** How many differing paths one comparison prints in full, beside its count. */
const DETAIL_LIMIT = 12;
/** How long the wrapped commit is waited for before the run is stopped as hung. */
const COMMIT_DEADLINE_MILLISECONDS = 900_000;

/**
 The name of the index the wrapper stages a commit into, `capture` for the copy of the live index, and `index` for
 the file of a private copy or a shadow repository.
 */
const STAGED_INDEX_NAMES: ReadonlySet<string> = new Set(['commit.index', 'captured.index', 'index']);

/** Directories the poller does not walk into: they hold objects, references and logs, never an index of a commit. */
const PRUNED_DIRECTORY_NAMES: ReadonlySet<string> = new Set([
    'objects',
    'refs',
    'logs',
    'hooks',
    'lfs',
    'modules',
    'worktrees',
    'info',
    'branches',
    'rr-cache',
    'svn',
    'patches',
    'lost-found',
    'rebase-merge',
    'rebase-apply',
    'sequencer',
]);

type Route = 'a' | 'a-fixer' | 'amend' | 'control' | 'merge' | 'merge-commit';

type Side = 'direct' | 'wrapped';

const { values } = parseArgs({
    options: {
        binary: { type: 'string' },
        root: { type: 'string' },
        runtime: { type: 'string' },
        route: { type: 'string' },
        count: { type: 'string', default: '4096' },
    },
});

if ((values.binary === undefined) || (values.root === undefined) || (values.runtime === undefined)
    || (values.route === undefined))
{
    throw new Error('--binary, --root, --runtime and --route are required');
}
const binary: string = values.binary;
const root: string = values.root;
const runtime: string = values.runtime;
const route: Route = values.route as Route;
const fileCount: number = Number(values.count);

/**
 The environment of every Git process of this run: no variable of this account's Git settings, caches or session
 bus, and the wrapper's own directory first for the wrapped side.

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
        CLI_GIT_CHILD_WAIT_SECONDS: '3600',
    };
}

/**
 One Git process of this run, with its output.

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

/**
 The bytes one file holds: a line naming it and the pass, so a rewrite moves its content without moving its size,
  and a final newline so that no formatter of the wrapper has anything to fix in it.

 @param number - which file of `many/`
 @param pass - which preparation wrote it

 @returns the content
 */
function fileContent(number: number, pass: number): Buffer {
    const named: string = `file ${String(number)} pass ${String(pass)}\n`;
    const padded: string = named.padEnd(32, 'x');
    // The fixer route's files carry no final newline, so the wrapper's own formatter rewrites each of them during the
    // commit, which is the shape of issue 6788: the staged bytes and the worktree's are then not the same file.
    return Buffer.from(route === 'a-fixer' ? padded : `${padded}\n`);
}

/**
 The fixture: one commit holding `a.txt` and `many/f0.txt` to `many/f<count - 1>.txt`, with automatic maintenance
 off so the objects stay loose and a copy of the repository does not race a repack.

 @param directory - the repository to make
 */
function fixture(directory: string): void {
    mkdirSync(directory, { recursive: true });
    setup(directory, ['init', '--quiet', '--initial-branch=main']);
    writeFileSync(join(directory, 'a.txt'), 'base a\n');
    mkdirSync(join(directory, 'many'));
    for (let number = 0; number < fileCount; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), fileContent(number, 0));
    setup(directory, ['config', 'gc.auto', '0']);
    setup(directory, ['config', 'maintenance.auto', 'false']);
    setup(directory, ['config', 'maintenance.autoDetach', 'false']);
    setup(directory, ['config', 'gc.autoDetach', 'false']);
    setup(directory, ['add', '--', '.']);
    setup(directory, ['commit', '--quiet', '--message=base']);
    setup(directory, ['tag', 'base']);
    // The merge route's other side: one branch that rewrote every file of `many/`, so a merge of it changes all of
    // them and the person staged none of them in `main`'s index.
    if ((route === 'merge') || (route === 'merge-commit'))
    {
        setup(directory, ['switch', '--quiet', '--create', 'side']);
        for (let number = 0; number < fileCount; number += 1)
            writeFileSync(join(directory, 'many', `f${String(number)}.txt`), fileContent(number, 1));
        setup(directory, ['add', '--all']);
        setup(directory, ['commit', '--quiet', '--message=side']);
        setup(directory, ['switch', '--quiet', 'main']);
    }
}

/**
 The state every route starts from: every file of `many/` rewritten, and, for the two staged routes, staged with
  native Git as a person's own `git add --all` stages them.

 @param directory - the repository to prepare
 @param staged - whether the rewrite is staged before the commit
 */
function prepare(directory: string, staged: boolean): void {
    setup(directory, ['reset', '--quiet', '--hard', 'base']);
    if ((route === 'merge') || (route === 'merge-commit'))
        return;
    for (let number = 0; number < fileCount; number += 1)
        writeFileSync(join(directory, 'many', `f${String(number)}.txt`), fileContent(number, 1));
    if (staged)
        setup(directory, ['add', '--all']);
}

/** Every path the route's commit changes: the whole of `many/`. */
function changedPaths(): readonly string[] {
    const paths: string[] = [];
    for (let number = 0; number < fileCount; number += 1)
        paths.push(`many/f${String(number)}.txt`);
    return paths;
}

/**
 The wrapper's command for one route. The two policy opt-outs are the wrapper's own words, which native Git has no
  equivalent of, and the commit either way is the same commit.

 @returns the arguments
 */
function wrappedCommand(): readonly string[] {
    if (route === 'merge')
        return ['merge', '--no-ff', '--message=route merge', 'side'];
    if (route === 'merge-commit')
        return ['commit', '--quiet', '--no-enforce-only', '--message=concluded merge'];
    if (route === 'amend')
        return ['commit', '--quiet', '--no-enforce-only', '--message=route amend', '--amend'];
    if (route === 'control')
        return ['commit', '--quiet', '--no-enforce-only', '--message=route control'];
    if (route === 'a-fixer')
        return ['commit', '--quiet', '--no-enforce-only', '--no-enforce-bulk-add', '--message=route a fixer', '--all'];
    return ['commit', '--quiet', '--no-enforce-only', '--no-enforce-bulk-add', '--message=route a', '--all'];
}

/**
 One entry of an index file, as the file holds it: the ten fields Git records beside the object name.
 */
type Entry = {
    readonly path: string;
    readonly ctimeSeconds: number;
    readonly ctimeNanoseconds: number;
    readonly mtimeSeconds: number;
    readonly mtimeNanoseconds: number;
    readonly device: number;
    readonly inode: number;
    readonly mode: number;
    readonly user: number;
    readonly group: number;
    readonly size: number;
    readonly objectName: string;
};

/**
 The entries of an index file, read from its own bytes: version 2 and 3 only, which is what this Git writes here,
  and a version this reader does not know is reported rather than read as an empty index.

 @param bytes - the index file's content

 @returns its version, its entry count and its entries
 */
function parseIndex(bytes: Buffer): { version: number;
    count: number;
    entries: Entry[];
    } {
    if ((bytes.length < 32) || (bytes.toString('latin1', 0, 4) !== 'DIRC'))
        throw new Error('the file is not an index');
    const version: number = bytes.readUInt32BE(4);
    const count: number = bytes.readUInt32BE(8);
    if ((version !== 2) && (version !== 3))
        throw new Error(`index version ${String(version)} is not read here`);
    const entries: Entry[] = [];
    let offset = 12;
    for (let number = 0; number < count; number += 1)
    {
        const start: number = offset;
        const flags: number = bytes.readUInt16BE(60);
        const extended: number = ((version >= 3) && ((flags & 0x4000) !== 0)) ? 2 : 0;
        const nameStart: number = start + 62 + extended;
        const nameEnd: number = bytes.indexOf(0, nameStart);
        if (nameEnd < 0)
            throw new Error(`entry ${String(number)} has no end of name`);
        const entry: Entry = {
            path: bytes.toString('latin1', nameStart, nameEnd),
            ctimeSeconds: bytes.readUInt32BE(start + 0),
            ctimeNanoseconds: bytes.readUInt32BE(start + 4),
            mtimeSeconds: bytes.readUInt32BE(start + 8),
            mtimeNanoseconds: bytes.readUInt32BE(start + 12),
            device: bytes.readUInt32BE(start + 16),
            inode: bytes.readUInt32BE(start + 20),
            mode: bytes.readUInt32BE(start + 24),
            user: bytes.readUInt32BE(start + 28),
            group: bytes.readUInt32BE(start + 32),
            size: bytes.readUInt32BE(start + 36),
            objectName: bytes.toString('hex', start + 40, start + 60),
        };
        entries.push(entry);
        // An entry is padded to a multiple of eight bytes, counted from its own first byte.
        offset = start + (((nameEnd + 1) - start + 8) & ~7);
    }
    return { version, count, entries };
}

/**
 What one entry records beside what the worktree file reports now, field by field.

 @param entry - the index entry
 @param held - the file's `lstat`

 @returns which fields differ, and whether the entry carries no stat data at all
 */
function differences(
    entry: Entry,
    held: { ctimeNs: bigint;
        mtimeNs: bigint;
        dev: bigint;
        ino: bigint;
        mode: bigint;
        uid: bigint;
        gid: bigint;
        size: bigint;
    },
): { fields: string[];
    zeroed: boolean;
    } {
    // Git canonicalises a regular file's mode to 100644 or 100755 and stores its device and inode in 32 bits.
    const canonical: number = (held.mode & 0o111n) === 0n ? 0o100644 : 0o100755;
    const recorded: Record<string, [number | string, number | string]> = {
        'ctime seconds': [entry.ctimeSeconds, Number(held.ctimeNs / 1_000_000_000n)],
        'ctime nanoseconds': [entry.ctimeNanoseconds, Number(held.ctimeNs % 1_000_000_000n)],
        'mtime seconds': [entry.mtimeSeconds, Number(held.mtimeNs / 1_000_000_000n)],
        'mtime nanoseconds': [entry.mtimeNanoseconds, Number(held.mtimeNs % 1_000_000_000n)],
        device: [entry.device, Number(held.dev & 0xffff_ffffn)],
        inode: [entry.inode, Number(held.ino & 0xffff_ffffn)],
        mode: [entry.mode, canonical],
        user: [entry.user, Number(held.uid)],
        group: [entry.group, Number(held.gid)],
        size: [entry.size, Number(held.size)],
    };
    const fields: string[] = [];
    for (const [name, [theirs, ours]] of Object.entries(recorded))
    {
        if (theirs !== ours)
            fields.push(`${name}: index=${String(theirs)} lstat=${String(ours)}`);
    }
    const zeroed: boolean = entry.size === 0 && entry.mtimeSeconds === 0 && entry.ctimeSeconds === 0
        && entry.device === 0 && entry.inode === 0;
    return { fields, zeroed };
}

/**
 What one comparison found over one set of paths.

 @param compared - how many paths had an entry and a file
 @param matched - how many entries equal the file in all ten fields
 @param differing - how many do not
 @param zeroed - how many entries carry no stat data at all
 @param missing - how many paths of the change list the index holds no entry for
 @param absent - how many paths have no file to compare with
 @param details - the first few differing paths, with the fields that differ
 */
type Comparison = {
    readonly compared: number;
    readonly matched: number;
    readonly differing: number;
    readonly zeroed: number;
    readonly missing: number;
    readonly absent: number;
    readonly details: readonly string[];
};

/**
 The comparison itself: every entry of `entries` whose path is in `paths`, against the file's `lstat` now.

 @param directory - the worktree the files are read from
 @param entries - the index's entries, by path
 @param paths - the paths the comparison covers

 @returns the counts and the first differences
 */
function compare(
    directory: string,
    entries: ReadonlyMap<string, Entry>,
    paths: readonly string[],
): Comparison {
    let compared = 0;
    let matched = 0;
    let differing = 0;
    let zeroed = 0;
    let missing = 0;
    let absent = 0;
    const details: string[] = [];
    for (const path of paths)
    {
        const entry: Entry | undefined = entries.get(path);
        if (entry === undefined)
        {
            missing += 1;
            continue;
        }
        let held;
        try
        {
            held = statSync(join(directory, path), { bigint: true });
        }
        catch
        {
            absent += 1;
            continue;
        }
        compared += 1;
        const found = differences(entry, held);
        if (found.zeroed)
            zeroed += 1;
        if (found.fields.length === 0)
            matched += 1;
        else
        {
            differing += 1;
            if (details.length < DETAIL_LIMIT)
                details.push(`${path}: ${found.fields.join(', ')}`);
        }
    }
    return { compared, matched, differing, zeroed, missing, absent, details };
}

/**
 One index file the poller copied out of a repository, and when.

 @param sequence - the order the copy was made in
 @param at - the clock's reading when it was copied
 @param source - the file it was copied from
 @param relativePath - that file's path relative to the repository's Git directory
 @param bytes - how many bytes it held
 @param digest - its SHA-256, so two copies of one content are one version
 @param saved - the copy's own path
 */
type Captured = {
    readonly sequence: number;
    readonly at: string;
    readonly source: string;
    readonly relativePath: string;
    readonly bytes: number;
    readonly digest: string;
    readonly saved: string;
};

/**
 Every index file of a repository's wrapper directories, at one moment: the file, its size and its modification
  time. The wrapper's own directories are the only places it keeps a staging index, so the walk is bounded to them.

 @param gitDirectory - the repository's Git directory

 @returns each index file's path
 */
function indexFilesUnder(gitDirectory: string): string[] {
    const found: string[] = [];
    const roots: string[] = [gitDirectory];
    const walk = (directory: string, depth: number): void => {
        if (depth > CAPTURE_DEPTH)
            return;
        let entries;
        try
        {
            entries = readdirSync(directory, { withFileTypes: true });
        }
        catch
        {
            return;
        }
        for (const entry of entries)
        {
            if (entry.isDirectory())
            {
                if (PRUNED_DIRECTORY_NAMES.has(entry.name))
                    continue;
                // Only the wrapper's own directories and the Git directory's own top level hold a staging index here.
                if ((depth === 0) && !entry.name.startsWith('cli-git-')
                    && !entry.name.startsWith('monochromatic-git-policy-cli'))
                    continue;
                walk(join(directory, entry.name), depth + 1);
                continue;
            }
            if (entry.isFile() && STAGED_INDEX_NAMES.has(entry.name))
                found.push(join(directory, entry.name));
        }
    };
    for (const directory of roots)
        walk(directory, 0);
    return found;
}

/**
 The poller: copies every version of every index file it finds under the repository's wrapper directories, so a
  staging index the service removes when its landing is over is a file this run still holds.

 @param gitDirectory - the repository's Git directory
 @param destination - where the copies go

 @returns the copies it made, and the function that ends it
 */
async function captureDuring(
    gitDirectory: string,
    destination: string,
): Promise<{ captures: Captured[];
    stop: () => Promise<void>;
    }> {
    mkdirSync(destination, { recursive: true });
    const captures: Captured[] = [];
    const seen: Map<string, string> = new Map();
    let running = true;
    let sequence = 0;
    const once = (): void => {
        for (const source of indexFilesUnder(gitDirectory))
        {
            let bytes: Buffer;
            try
            {
                bytes = readFileSync(source);
            }
            catch
            {
                continue;
            }
            const digest: string = createHash('sha256').update(bytes).digest('hex');
            if (seen.get(source) === digest)
                continue;
            seen.set(source, digest);
            sequence += 1;
            const relativePath: string = relative(gitDirectory, source);
            const saved: string = join(destination, `${String(sequence).padStart(4, '0')}-${relativePath.replaceAll('/', '__')}`);
            writeFileSync(saved, bytes);
            captures.push({
                sequence,
                at: new Date().toISOString(),
                source,
                relativePath,
                bytes: bytes.length,
                digest,
                saved,
            });
        }
    };
    const loop = async (): Promise<void> => {
        while (running)
        {
            once();
            await pause(CAPTURE_POLL_MILLISECONDS);
        }
    };
    const finished: Promise<void> = loop();
    return {
        captures,
        stop: async (): Promise<void> => {
            running = false;
            await finished;
            // One last look, so a version written between the last poll and the commit's answer is kept.
            once();
        },
    };
}

/**
 The service's own line about the request it answered: the fields the landing records about itself.

 @param logPath - the service's standard error

 @returns the last answered line, or nothing
 */
function answeredLine(logPath: string): string | undefined {
    if (!existsSync(logPath))
        return undefined;
    const lines: string[] = readFileSync(logPath, 'utf8')
        .split('\n')
        .filter(function isAnswered(line) {
            return line.includes('answered request=');
        });
    return lines.at(-1);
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
 A copy of the fixture, emptied first: a repository that repacks itself while it is copied makes the copy fail on a
 directory that moved under it, and this fixture's automatic maintenance is off, so one try is the measure.

 @param from - the repository to copy
 @param to - where the copy goes
 */
function copyTree(from: string, to: string): void {
    if (existsSync(to))
        rmSync(to, { recursive: true, force: true });
    const copied = spawnSync('cp', ['--recursive', '--preserve=all', join(from, '.'), to], { encoding: 'utf8' });
    if (copied.status !== 0)
        throw new Error(`cp ${from} ${to} failed: ${copied.stderr}`);
}

/**
 One wrapped commit, timed around the process, with the poller running beside it.

 @param directory - the repository to commit in
 @param arguments_ - the wrapper's arguments
 @param gitDirectory - the repository's Git directory
 @param destination - where the captured indexes go

 @returns the elapsed milliseconds, the status, the service's line and the captures
 */
async function wrappedCommit(
    directory: string,
    arguments_: readonly string[],
    gitDirectory: string,
    destination: string,
    serviceLog: string,
): Promise<{ elapsed: number;
    status: number | null;
    stderr: string;
    landing: string | undefined;
    captures: Captured[];
    }> {
    const capture = await captureDuring(gitDirectory, destination);
    const before: number = existsSync(serviceLog) ? readFileSync(serviceLog, 'utf8').length : 0;
    const began: bigint = process.hrtime.bigint();
    const child = spawn(join(root, 'bin', 'git'), arguments_, {
        cwd: directory,
        env: environment('wrapped'),
        stdio: ['ignore', 'pipe', 'pipe'],
    });
    let stderr: string = '';
    child.stderr.setEncoding('utf8');
    child.stderr.on('data', function collect(chunk: string) {
        stderr += chunk;
    });
    const status = await new Promise<number | null>(function settled(resolve) {
        const deadline = setTimeout(function stop() {
            child.kill('SIGKILL');
        }, COMMIT_DEADLINE_MILLISECONDS);
        child.once('exit', function exited(code) {
            clearTimeout(deadline);
            resolve(code);
        });
    });
    const elapsed: number = Number(process.hrtime.bigint() - began) / 1e6;
    await capture.stop();
    let landing: string | undefined;
    for (let tries = 0; tries < 200; tries += 1)
    {
        const text: string = existsSync(serviceLog) ? readFileSync(serviceLog, 'utf8').slice(before) : '';
        const answered: string = text.split('\n').filter(function isAnswered(line) {
            return line.includes('answered request=');
        }).at(-1) ?? '';
        if (answered.length > 0)
        {
            landing = answered;
            break;
        }
        await pause(20);
    }
    return { elapsed, status, stderr, landing, captures: capture.captures };
}

/**
 The last captured version of one index file, by its path relative to the Git directory.

 @param captures - every copy the poller made
 @param relativePath - the file's path relative to the Git directory

 @returns the newest copy, or nothing
 */
function lastOf(captures: readonly Captured[], relativePath: string): Captured | undefined {
    return captures.filter(function of(capture) {
        return capture.relativePath === relativePath;
    }).at(-1);
}

/**
 The staging index one route compares: the file the wrapper staged the commit into, which the poller's records show
  beside the copy of the live index and the landing's own private copy.

 @param captures - every copy the poller made

 @returns the file's path relative to the Git directory, or nothing when no such file was seen
 */
function stagingIndexPath(captures: readonly Captured[]): string | undefined {
    const staged: Captured | undefined = captures.filter(function of(capture) {
        return capture.relativePath.endsWith('commit.index');
    }).at(-1);
    return staged?.relativePath;
}

/**
 The landed live index's entries, for the contrast the page draws: what the landing wrote for the same paths.

 @param gitDirectory - the repository's Git directory
 @param paths - the paths the commit changed

 @returns how many carry stat data and how many are zeroed
 */
function landedCounts(
    gitDirectory: string,
    paths: readonly string[],
): { recorded: number;
    zeroed: number;
    } {
    const indexPath: string = join(gitDirectory, 'index');
    if (!existsSync(indexPath))
        return { recorded: 0, zeroed: 0 };
    const { entries } = parseIndex(readFileSync(indexPath));
    const byPath: Map<string, Entry> = new Map();
    for (const entry of entries)
        byPath.set(entry.path, entry);
    let recorded = 0;
    let zeroed = 0;
    for (const path of paths)
    {
        const entry: Entry | undefined = byPath.get(path);
        if (entry === undefined)
            continue;
        if (entry.size === 0)
            zeroed += 1;
        else
            recorded += 1;
    }
    return { recorded, zeroed };
}

const started: { stop: () => Promise<void> }[] = [];

async function main(): Promise<void> {
    for (const name of ['bin', 'home', 'cache', 'state', 'config'])
        mkdirSync(join(root, name), { recursive: true });
    const wrapperLink: string = join(root, 'bin', 'git');
    rmSync(wrapperLink, { force: true });
    symlinkSync(realpathSync(binary), wrapperLink);
    mkdirSync(join(runtime, SOCKET_DIRECTORY), { recursive: true, mode: 0o700 });

    const shapeRoot: string = join(root, route);
    const fixtureRoot: string = join(shapeRoot, 'fixture');
    const wrapped: string = join(shapeRoot, 'wrapped-repo');
    const serviceLog: string = join(shapeRoot, 'service.log');
    const journal: string = join(shapeRoot, 'journal');
    if (!existsSync(join(fixtureRoot, '.git')))
        fixture(fixtureRoot);
    copyTree(fixtureRoot, wrapped);
    const gitDirectory: string = join(wrapped, '.git');
    const instance: string = await instanceOf(gitDirectory);
    const socket: string = join(runtime, SOCKET_DIRECTORY, `${instance}.sock`);
    if (Buffer.byteLength(socket) > SOCKET_PATH_LIMIT)
        throw new Error(`the socket path is ${String(Buffer.byteLength(socket))} bytes: ${socket}`);
    if (existsSync(socket) && !await listening(socket))
        rmSync(socket, { force: true });
    const logFd: number = openSync(serviceLog, 'a');
    const service = spawn(
        binary,
        [...SERVICE_MODE_WORDS, '--journal', journal, '--path', socket, '--instance', instance],
        {
            stdio: ['ignore', 'ignore', logFd],
            env: {
                PATH: '/usr/bin:/bin',
                HOME: join(root, 'home'),
                XDG_CACHE_HOME: join(root, 'cache'),
                XDG_STATE_HOME: join(root, 'state'),
                GIT_CONFIG_NOSYSTEM: '1',
                GIT_CONFIG_GLOBAL: '/nonexistent-global-config',
                CLI_GIT_CHILD_WAIT_SECONDS: '3600',
            },
        },
    );
    closeSync(logFd);
    const stop = async (): Promise<void> => {
        if (service.exitCode !== null)
            return;
        service.kill('SIGTERM');
        const stopDeadline: number = Date.now() + 10_000;
        while ((service.exitCode === null) && (Date.now() < stopDeadline))
            await pause(50);
        if (service.exitCode === null)
            service.kill('SIGKILL');
    };
    started.push({ stop });
    try
    {
        const deadline: number = Date.now() + START_DEADLINE_MILLISECONDS;
        while (!await listening(socket))
        {
            if (service.exitCode !== null)
            {
                throw new Error(
                    `the service ended before it listened at ${socket}: ${readFileSync(serviceLog, 'utf8')}`,
                );
            }
            if (Date.now() > deadline)
                throw new Error(`the service never listened at ${socket}`);
            await pause(START_POLL_MILLISECONDS);
        }
        const status = git('wrapped', wrapped, ['monochromatic-git-policy-cli', 'service', 'status']);
        if (status.status !== 0)
            throw new Error(`the wrapped repository cannot reach its service: ${status.stdout}${status.stderr}`);

        prepare(wrapped, (route !== 'a') && (route !== 'a-fixer'));
        if (route === 'merge-commit')
        {
            // The merge stopped before its commit, as a person stops it to look at the result, so that the commit
            // this run captures is the one that concludes the merge and has no change list of its own.
            const merged = git('wrapped', wrapped, ['merge', '--no-commit', '--no-ff', '--message=route merge', 'side']);
            console.log(`route=${route} merge-no-commit status=${String(merged.status)}`);
            if (merged.stderr.trim().length > 0)
                console.log(`route=${route} merge-no-commit stderr=${merged.stderr.trim()}`);
            const staged = git('direct', wrapped, ['diff', '--cached', '--name-only']);
            console.log(`route=${route} queued-paths=${String(staged.stdout.split('\n').filter(function named(line) {
                return line.length > 0;
            }).length)}`);
        }
        const paths: readonly string[] = changedPaths();
        const capturesDirectory: string = join(shapeRoot, 'captured-indexes');
        const run = await wrappedCommit(wrapped, wrappedCommand(), gitDirectory, capturesDirectory, serviceLog);
        console.log(`route=${route} count=${String(fileCount)} commit-ms=${run.elapsed.toFixed(1)} status=${String(run.status)}`);
        if (run.stderr.trim().length > 0)
            console.log(`route=${route} stderr=${run.stderr.trim()}`);
        if (run.landing !== undefined)
            console.log(`route=${route} landing=${run.landing}`);

        console.log(`route=${route} captured-versions=${String(run.captures.length)}`);
        for (const capture of run.captures)
        {
            console.log(
                `route=${route} capture seq=${String(capture.sequence)} at=${capture.at}`
                + ` bytes=${String(capture.bytes)} file=${capture.relativePath} digest=${capture.digest.slice(0, 16)}`,
            );
        }

        const stagedPath: string | undefined = stagingIndexPath(run.captures);
        if (stagedPath === undefined)
        {
            console.log(`route=${route} staging-index=none the commit made no index this poller saw`);
            const landedNone = landedCounts(gitDirectory, paths);
            console.log(
                `route=${route} landed-live-index recorded=${String(landedNone.recorded)}`
                + ` zeroed=${String(landedNone.zeroed)}`,
            );
            return;
        }
        const staged: Captured | undefined = lastOf(run.captures, stagedPath);
        if (staged === undefined)
            throw new Error(`no capture of ${stagedPath}`);
        const parsed = parseIndex(readFileSync(staged.saved));
        const byPath: Map<string, Entry> = new Map();
        for (const entry of parsed.entries)
            byPath.set(entry.path, entry);
        console.log(
            `route=${route} staging-index=${stagedPath} index-version=${String(parsed.version)}`
            + ` index-entries=${String(parsed.count)} changed-paths=${String(paths.length)}`,
        );
        const before = compare(wrapped, byPath, paths);
        console.log(
            `route=${route} stage=after-landing compared=${String(before.compared)}`
            + ` matched=${String(before.matched)} differing=${String(before.differing)}`
            + ` zeroed=${String(before.zeroed)} missing=${String(before.missing)} absent=${String(before.absent)}`,
        );
        for (const detail of before.details)
            console.log(`route=${route} stage=after-landing differs ${detail}`);

        const landed = landedCounts(gitDirectory, paths);
        console.log(`route=${route} landed-live-index recorded=${String(landed.recorded)} zeroed=${String(landed.zeroed)}`);

        // The positive control: one file edited after it was staged, which its entry cannot describe.
        writeFileSync(join(wrapped, 'many', 'f0.txt'), `${fileContent(0, 2).toString()}edited\n`);
        const after = compare(wrapped, byPath, paths);
        console.log(
            `route=${route} stage=one-file-edited-after-staging compared=${String(after.compared)}`
            + ` matched=${String(after.matched)} differing=${String(after.differing)}`
            + ` zeroed=${String(after.zeroed)} missing=${String(after.missing)} absent=${String(after.absent)}`,
        );
        for (const detail of after.details)
            console.log(`route=${route} stage=one-file-edited-after-staging differs ${detail}`);
    }
    finally
    {
        for (const run of started)
            await run.stop();
    }
}

await main();
