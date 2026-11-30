/**
 What:
  Measures one commit shape twice in one round: once through this repository's Git wrapper (the release build
  named by `--binary`, whose commit service this script starts itself) and once with native Git of the same state,
  alternating which side goes first, and prints each pass's two times with the paired difference and ratio.
 Why:
  `package/git-policy/cli/README.md` ("Latency requirements") holds every wrapper commit to
  `max(5000 ms, 2 x native time)` measured as a paired, alternating difference in one repository under one
  condition, and `AGENTS.md` rule `TVC` says a timing is reported only as a ratio to a control arm run
  interleaved with it. A number per arm with no pair beside it says nothing.
 The throwaway repositories live under `--root` with their own `HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME`, and
  the commit service is pointed at `--runtime`, a short runtime directory of this run's own, so no command reaches
  this account's commit service, settings or session bus.

 In TS you'd write (pseudocode):
 ```ts
 for (const pass of passes) for (const side of order(pass)) report(timed(side, prepare(side)));
 ```
 */
import {
    chmodSync,
    cpSync,
    existsSync,
    mkdirSync,
    openSync,
    closeSync,
    readFileSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from 'node:fs';
import { spawn, spawnSync } from 'node:child_process';
import { join } from 'node:path';
import { parseArgs } from 'node:util';
import { setTimeout as pause } from 'node:timers/promises';

import {
    instanceOf,
    SERVICE_MODE_WORDS,
} from '~/Monochromatic/.claude/worktrees/pi-git-policy-cli-the-landings-cost-is-measured-beside-native-git-its-cause-found-and-the-pages-questions-rebuilt-on-it/package/git-policy/cli/e2e/service-launch-fixture.ts';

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

type Side = 'direct' | 'wrapped';

const { values } = parseArgs({
    options: {
        binary: { type: 'string' },
        root: { type: 'string' },
        runtime: { type: 'string' },
        shape: { type: 'string' },
        passes: { type: 'string', default: '6' },
        label: { type: 'string', default: 'run' },
        trace: { type: 'string' },
    },
});

if ((values.binary === undefined) || (values.root === undefined) || (values.runtime === undefined)
    || (values.shape === undefined))
{
    throw new Error('--binary, --root, --runtime and --shape are required');
}
const binary = values.binary;
const root = values.root;
const runtime = values.runtime;
const shape = values.shape;
const passes = Number(values.passes);
const label = values.label;
const traceDirectory = values.trace;

/**
 The environment of every Git process of this run: the wrapper's own directory first for the wrapped side, and no
 variable of this account's Git settings, caches or session bus.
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
    };
}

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
    setup(directory, ['add', '--', '.']);
    setup(directory, ['commit', '--quiet', '--message=base']);
    setup(directory, ['config', 'maintenance.autoDetach', 'false']);
    // The state every pass starts from, so a pass's change list is the same list each time.
    setup(directory, ['tag', 'base']);
}

/** The awkward fixture's committed base: three files only, so every awkward path is part of the change list. */
function awkwardFixture(directory: string): void {
    mkdirSync(directory, { recursive: true });
    setup(directory, ['init', '--quiet', '--initial-branch=main']);
    writeFileSync(join(directory, 'a.txt'), 'base a\n');
    writeFileSync(join(directory, 'b.txt'), 'other\n');
    writeFileSync(join(directory, 'c.txt'), 'third\n');
    setup(directory, ['add', '--', 'a.txt', 'b.txt', 'c.txt']);
    setup(directory, ['commit', '--quiet', '--message=base']);
    setup(directory, ['config', 'maintenance.autoDetach', 'false']);
    // The state every pass starts from, so a pass's change list is the same list each time.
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
function commandFor(side: Side, pass: number): readonly string[] {
    const message = `--message=pass ${String(pass)}`;
    const optOuts = side === 'wrapped'
        ? ['--no-enforce-only', ...(shape === 'a' ? ['--no-enforce-bulk-add'] : [])]
        : [];
    return shape === 'a'
        ? ['commit', '--quiet', ...optOuts, message, '--all']
        : ['commit', '--quiet', ...optOuts, message];
}

function prepare(directory: string, pass: number): void {
    if (shape === 'a')
        preparePlain(directory, pass, false);
    else if (shape === 'b')
        preparePlain(directory, pass, true);
    else
        prepareAwkward(directory, pass);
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
 The service's own line about the request it answered, read from the log the service writes: the fields the landing
 records about itself, which no build of this script can invent.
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

function field(line: string | undefined, name: string): string | undefined {
    if (line === undefined)
        return undefined;
    const found = new RegExp(`(?:^|\\s)${name}=("(?:[^"\\\\]|\\\\.)*"|\\S+)`).exec(line);
    return found?.[1]?.replace(/^"|"$/g, '');
}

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

async function main(): Promise<void> {
    for (const name of ['bin', 'home', 'cache', 'state', 'config', 'tools'])
        mkdirSync(join(root, name), { recursive: true });
    if (!existsSync(join(root, 'bin', 'git')))
        symlinkSync(binary, join(root, 'bin', 'git'));
    mkdirSync(join(runtime, SOCKET_DIRECTORY), { recursive: true, mode: 0o700 });
    const serviceLog = join(root, 'service.log');
    const journal = join(root, 'journal');

    const fixture = join(root, 'fixture');
    if (!existsSync(join(fixture, '.git'))) {
        if (shape === 'c')
            awkwardFixture(fixture);
        else
            plainFixture(fixture);
    }
    const direct = join(root, 'direct-repo');
    const wrapped = join(root, 'wrapped-repo');
    for (const directory of [direct, wrapped]) {
        if (existsSync(directory))
            rmSync(directory, { recursive: true, force: true });
        cpSync(fixture, directory, { recursive: true });
    }

    // The service of the wrapped repository, started here as the binary tests and `native:perf` start one: no service
    // manager, no bus, a socket in this run's own runtime directory.
    const gitDir = join(wrapped, '.git');
    const instance = await instanceOf(gitDir);
    const socket = join(runtime, SOCKET_DIRECTORY, `${instance}.sock`);
    if (Buffer.byteLength(socket) > SOCKET_PATH_LIMIT)
        throw new Error(`the socket path is ${String(Buffer.byteLength(socket))} bytes: ${socket}`);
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
                    join(traceDirectory, 'service.strace'),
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
            },
        },
    );
    closeSync(logFd);
    const deadline = Date.now() + START_DEADLINE_MILLISECONDS;
    while (!await listening(socket)) {
        if ((Date.now() > deadline) || (service.exitCode !== null))
            throw new Error(`the service of ${gitDir} never listened at ${socket}`);
        await pause(START_POLL_MILLISECONDS);
    }
    const status = git('wrapped', wrapped, ['monochromatic-git-policy-cli', 'service', 'status']);
    if (status.status !== 0)
        throw new Error(`the wrapped repository cannot reach its service: ${status.stderr}`);

    const stopService = async (): Promise<void> => {
        if (service.exitCode !== null)
            return;
        service.kill('SIGTERM');
        const deadline = Date.now() + 10_000;
        while ((service.exitCode === null) && (Date.now() < deadline))
            await pause(50);
        if (service.exitCode === null)
            service.kill('SIGKILL');
    };
    try {
    const rows: {
        pass: number;
        order: string;
        direct: number;
        wrapped: number;
        delta: number;
        ratio: number;
        landing: string | undefined;
    }[] = [];
    for (let pass = 0; pass < passes; pass += 1) {
        const order: Side[] = (pass % 2) === 0 ? ['direct', 'wrapped'] : ['wrapped', 'direct'];
        let directTime = Number.NaN;
        let wrappedTime = Number.NaN;
        let landing: string | undefined;
        for (const side of order) {
            const directory = side === 'direct' ? direct : wrapped;
            prepare(directory, pass);
            const before = existsSync(serviceLog) ? readFileSync(serviceLog, 'utf8').length : 0;
            const sample = timed(
                side,
                directory,
                commandFor(side, pass),
                traceDirectory === undefined
                    ? undefined
                    : join(traceDirectory, `client-${String(pass)}-${side}.strace`),
            );
            if (sample.status !== 0)
                throw new Error(`${side} pass ${String(pass)} failed: ${sample.stderr}`);
            if (side === 'direct')
                directTime = sample.elapsed;
            else {
                wrappedTime = sample.elapsed;
                // The service writes its answered line once the landing is finished; wait for it before reading.
                for (let tries = 0; tries < 100; tries += 1) {
                    landing = answeredLine(serviceLog, before);
                    if (landing !== undefined)
                        break;
                    await pause(20);
                }
            }
            console.log(`${label} pass=${String(pass)} side=${side} ms=${sample.elapsed.toFixed(1)}`);
        }
        rows.push({
            pass,
            order: order.join(','),
            direct: directTime,
            wrapped: wrappedTime,
            delta: wrappedTime - directTime,
            ratio: wrappedTime / directTime,
            landing,
        });
    }
    const deltas = rows.map(function delta(row) {
        return row.delta;
    });
    const ratios = rows.map(function ratio(row) {
        return row.ratio;
    });
    const summary = {
        label,
        shape,
        passes,
        binary,
        binaryVersion: git('direct', direct, ['--version']).stdout.trim(),
        socket,
        direct: rows.map(function of(row) {
            return row.direct;
        }),
        wrapped: rows.map(function of(row) {
            return row.wrapped;
        }),
        deltas,
        ratios,
        deltaRange: [Math.min(...deltas), Math.max(...deltas)],
        ratioRange: [Math.min(...ratios), Math.max(...ratios)],
        boundPassed: rows.map(function judged(row) {
            return row.delta <= Math.max(5_000, 2 * row.direct);
        }),
        landing: rows.map(function of(row) {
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
    };
    console.log(JSON.stringify(summary, undefined, 2));
    }
    finally {
        await stopService();
    }
}

await main();
