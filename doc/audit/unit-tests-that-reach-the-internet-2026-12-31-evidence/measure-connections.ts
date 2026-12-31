/**
 Measures which TypeScript unit test files of a repository open connections off
 this machine, which programs make them, and whether the test still passes when
 those connections are refused.

 Discovery pass: every test file runs normally under strace, with the harness's
 own empty home. A second pass reruns only files that showed connections inside
 a network namespace with no route off the machine, loopback up.

 @module
 */

import {
  spawn,
} from 'node:child_process';
import {
  appendFileSync,
  closeSync,
  existsSync,
  mkdirSync,
  openSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import {
  basename,
  dirname,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';
import process from 'node:process';

type ArgValue = Record<string, string>;

type Connection = {
  readonly program: string;
  readonly destination: string;
  readonly addressClass: string;
  readonly port?: number;
};

type RunResult = {
  readonly file: string;
  readonly status: 'passed' | 'failed' | 'timed-out';
  readonly exitCode: number | null;
  readonly signal: string | null;
  readonly seconds: number;
  readonly connections: readonly Connection[];
  readonly failureTail?: string;
};

function argumentsOf(argv: readonly string[]): ArgValue {
  const values: ArgValue = {};
  for (let index = 0; index < argv.length; index += 1) {
    const word = argv[index] ?? '';
    if (!word.startsWith('--'))
      continue;
    const equals = word.indexOf('=', 2);
    if (equals === -1) {
      values[word.slice(2)] = argv[index + 1] ?? '';
      index += 1;
    }
    else {
      values[word.slice(2, equals)] = word.slice(equals + 1);
    }
  }
  return values;
}

function decodeStraceString(escaped: string): string {
  const bytes: number[] = [];
  for (let index = 0; index < escaped.length;) {
    const character = escaped[index] ?? '';
    if (character !== '\\') {
      bytes.push(character.charCodeAt(0));
      index += 1;
      continue;
    }
    const next = escaped[index + 1] ?? '';
    if (next === 'x') {
      bytes.push(Number.parseInt(escaped.slice(index + 2, index + 4), 16));
      index += 4;
    }
    else if ((next >= '0') && (next <= '7')) {
      let digits = next;
      let at = index + 2;
      while ((digits.length < 3) && (escaped[at] !== undefined) && (escaped[at] >= '0') && (escaped[at] <= '7')) {
        digits += escaped[at];
        at += 1;
      }
      bytes.push(Number.parseInt(digits, 8));
      index = at;
    }
    else {
      const escapes: Record<string, number> = { a: 7, b: 8, t: 9, n: 10, v: 11, f: 12, r: 13, '\\': 92, '"': 34 };
      bytes.push(escapes[next] ?? next.charCodeAt(0));
      index += 2;
    }
  }
  return Buffer.from(bytes).toString('latin1');
}

function quotedStringsOf(text: string): string[] {
  const strings: string[] = [];
  for (let index = 0; index < text.length; index += 1) {
    if (text[index] !== '"')
      continue;
    let end = index + 1;
    while (end < text.length) {
      if ((text[end] === '\\') && (text[end + 1] === 'x'))
        end += 4;
      else if (text[end] === '\\')
        end += 2;
      else if (text[end] === '"')
        break;
      else
        end += 1;
    }
    strings.push(text.slice(index + 1, end));
    index = end;
  }
  return strings;
}

function dnsNameOf(packet: Buffer): string | undefined {
  if (packet.length < 13)
    return undefined;
  const labels: string[] = [];
  let at = 12;
  for (let turns = 0; turns < 128; turns += 1) {
    const length = packet[at];
    if (length === undefined)
      return undefined;
    at += 1;
    if (length === 0)
      break;
    if (length > 63 || (at + length) > packet.length)
      return undefined;
    labels.push(packet.subarray(at, at + length).toString('ascii'));
    at += length;
  }
  if (labels.length === 0)
    return undefined;
  const name = labels.join('.').toLowerCase();
  return /^[a-z0-9._-]+$/.test(name) ? name : undefined;
}

function notIpv4OrIpv6(ip: string): 'public' | 'private' | 'documentation' | 'multicast' | 'reserved' | 'ignore' {
  const lower = ip.toLowerCase();
  if (lower.includes(':')) {
    const mapped = lower.match(/^::ffff:(\d+\.\d+\.\d+\.\d+)$/);
    if (mapped !== null)
      return notIpv4OrIpv6(mapped[1] ?? '');
    if ((lower === '::1') || (lower === '::') || lower.startsWith('::'))
      return 'ignore';
    const first = Number.parseInt(lower.split(':')[0] || '0', 16);
    if ((first >= 0xfe80) && (first <= 0xfebf))
      return 'ignore';
    if ((first >= 0xfc00) && (first <= 0xfdff))
      return 'private';
    if ((first >= 0xff00) && (first <= 0xffff))
      return 'multicast';
    if ((first === 0x2001) && lower.startsWith('2001:db8:'))
      return 'documentation';
    return 'public';
  }
  const octets = lower.split('.').map(function toNumber(part) { return Number(part); });
  const [a, b, c] = octets;
  if ((octets.length !== 4) || octets.some(function notFinite(part) { return Number.isNaN(part); }))
    return 'ignore';
  if ((a === 0) || (a === 127))
    return 'ignore';
  if ((a === 169) && (b === 254))
    return 'ignore';
  if ((a === 10) || ((a === 172) && (b >= 16) && (b <= 31)) || ((a === 192) && (b === 168)) || ((a === 100) && (b >= 64) && (b <= 127)))
    return 'private';
  if (((a === 192) && (b === 0) && (c === 2)) || ((a === 198) && (b === 51) && (c === 100)) || ((a === 203) && (b === 0) && (c === 113)))
    return 'documentation';
  if ((a >= 224) && (a <= 239))
    return 'multicast';
  if (a >= 240)
    return 'reserved';
  return 'public';
}

function addressClassOf(ip: string): string | undefined {
  const kind = notIpv4OrIpv6(ip);
  if (kind === 'ignore')
    return undefined;
  const family = ip.includes(':') ? 'IPv6' : 'IPv4';
  return `${kind} ${family}`;
}

function parsedAddressOf(sockaddr: string): { ip: string; port: number; } | undefined {
  const portMatch = sockaddr.match(/sin6?_port=htons\((\d+)\)/);
  const port = portMatch === null ? 0 : Number(portMatch[1]);
  const v4 = sockaddr.match(/sin_addr=inet_addr\("((?:[^"\\]|\\.)*)"\)/);
  if (v4 !== null)
    return { ip: decodeStraceString(v4[1] ?? ''), port };
  const v6 = sockaddr.match(/inet_pton\(AF_INET6, "((?:[^"\\]|\\.)*)"/);
  if (v6 !== null)
    return { ip: decodeStraceString(v6[1] ?? ''), port };
  return undefined;
}

type TraceEvent = { readonly time: number; readonly tid: string; readonly text: string; };

function traceRowsOf(traceDirectory: string, tracePrefix: string): Connection[] {
  if (!existsSync(traceDirectory))
    return [];
  const events: TraceEvent[] = [];
  for (const name of readdirSync(traceDirectory)) {
    if (!name.startsWith(`${tracePrefix}.`))
      continue;
    const tid = name.slice(tracePrefix.length + 1);
    for (const line of readFileSync(join(traceDirectory, name), 'utf8').split('\n')) {
      const head = line.match(/^(\d+(?:\.\d+)?)\s+(.*)$/);
      if (head !== null)
        events.push({ time: Number(head[1]), tid, text: head[2] ?? '' });
      else if (line !== '')
        events.push({ time: 0, tid, text: line });
    }
  }
  events.sort(function byTime(left, right) { return left.time - right.time; });
  const programs = new Map<string, string>();
  const roots = new Map<string, string>();
  const childOf = new Map<string, { parent: string; thread: boolean; }>();
  for (const event of events) {
    const head = event.text.match(/^(\w+)\((.*)$/);
    if (head === null)
      continue;
    const syscall = head[1] ?? '';
    const rest = head[2] ?? '';
    if (syscall === 'execve') {
      if (/=\s*0\s*$/.test(event.text) || / <unfinished \.\.\.>$/.test(event.text)) {
        const path = quotedStringsOf(rest)[0];
        if (path !== undefined)
          programs.set(event.tid, basename(decodeStraceString(path)));
      }
      continue;
    }
    if ((syscall === 'clone') || (syscall === 'clone3') || (syscall === 'fork') || (syscall === 'vfork')) {
      const child = event.text.match(/=\s*(\d+)\s*$/);
      if (child === null)
        continue;
      const thread = /\bCLONE_THREAD\b/.test(rest);
      childOf.set(child[1] ?? '', { parent: event.tid, thread });
    }
  }
  function rootOf(tid: string): string {
    const known = roots.get(tid);
    if (known !== undefined)
      return known;
    const parent = childOf.get(tid);
    const root = (parent === undefined || !parent.thread) ? tid : rootOf(parent.parent);
    roots.set(tid, root);
    return root;
  }
  function programOf(tid: string): string {
    const own = programs.get(tid);
    if (own !== undefined)
      return own;
    const parent = childOf.get(tid);
    if (parent !== undefined)
      return programOf(parent.parent);
    return 'unknown';
  }
  const lastNameByRoot = new Map<string, string>();
  const rows: Connection[] = [];
  const dnsRows: Connection[] = [];
  for (const event of events) {
    const head = event.text.match(/^(\w+)\((.*)$/);
    if (head === null)
      continue;
    const syscall = head[1] ?? '';
    const rest = head[2] ?? '';
    if ((syscall !== 'sendto') && (syscall !== 'sendmsg') && (syscall !== 'connect'))
      continue;
    const root = rootOf(event.tid);
    const program = programOf(root);
    if ((syscall === 'sendto') || (syscall === 'sendmsg')) {
      const bufferEscaped = quotedStringsOf(rest)[0];
      const packet = bufferEscaped === undefined
        ? Buffer.alloc(0)
        : Buffer.from(decodeStraceString(bufferEscaped), 'latin1');
      const packetText = packet.toString('latin1');
      if (packetText.includes('io.systemd.Resolve')) {
        const name = packetText.match(/"name"\s*:\s*"([a-z0-9._-]+)"/i);
        if (name !== null)
          lastNameByRoot.set(root, name[1]?.toLowerCase() ?? '');
      }
      const family = rest.match(/sa_family=([A-Z_0-9]+)/);
      if ((family === null) || ((family[1] !== 'AF_INET') && (family[1] !== 'AF_INET6')))
        continue;
      const sockaddrAt = rest.indexOf('sa_family=');
      const address = parsedAddressOf(rest.slice(sockaddrAt));
      if (address === undefined)
        continue;
      const addressClass = addressClassOf(address.ip);
      if (address.port === 53) {
        const qname = dnsNameOf(packet);
        if (qname !== undefined) {
          lastNameByRoot.set(root, qname);
          if ((addressClass !== undefined) && (addressClass.startsWith('public') || addressClass.startsWith('private'))) {
            dnsRows.push({
              program,
              destination: qname,
              addressClass: `DNS to ${addressClass}`,
              port: 53,
            });
          }
        }
      }
      continue;
    }
    const family = rest.match(/sa_family=([A-Z_0-9]+)/);
    if ((family === null) || ((family[1] !== 'AF_INET') && (family[1] !== 'AF_INET6')))
      continue;
    const sockaddrAt = rest.indexOf('sa_family=');
    const address = parsedAddressOf(rest.slice(sockaddrAt));
    if (address === undefined)
      continue;
    const addressClass = addressClassOf(address.ip);
    if (addressClass === undefined)
      continue;
    const named = lastNameByRoot.get(root);
    rows.push({
      program,
      destination: named ?? addressClass,
      addressClass,
      ...((address.port === 0) ? {} : { port: address.port }),
    });
  }
  const kept = rows.filter(function notDuplicate(row, index) {
    return rows.findIndex(function same(other) {
      return other.program === row.program && other.destination === row.destination && other.addressClass === row.addressClass && other.port === row.port;
    }) === index;
  });
  const namedConnections = new Set(kept.map(function key(row) { return `${row.program}|${row.destination}`; }));
  for (const dnsRow of dnsRows) {
    if (namedConnections.has(`${dnsRow.program}|${dnsRow.destination}`))
      continue;
    if (!kept.some(function same(target) { return target.program === dnsRow.program && target.destination === dnsRow.destination; }))
      kept.push(dnsRow);
  }
  return kept;
}

function nearestPackageRoot(root: string, file: string): string {
  let current = dirname(resolve(root, file));
  for (;;) {
    if (existsSync(join(current, 'BUILD')))
      return current;
    const parent = dirname(current);
    if (parent === current)
      return root;
    current = parent;
  }
}

function listTestFiles(root: string, packages: readonly string[]): string[] {
  const files: string[] = [];
  function walk(directory: string): void {
    for (const entry of readdirSync(directory, { withFileTypes: true })) {
      if ((entry.name === 'node_modules') || (entry.name === 'dist') || (entry.name === 'target') || (entry.name === '.git') || (entry.name === '.pants.d'))
        continue;
      const full = join(directory, entry.name);
      if (entry.isDirectory())
        walk(full);
      else if (entry.name.endsWith('.unit.test.ts') && !entry.name.includes('.expensive.'))
        files.push(relative(root, full).split(sep).join('/'));
    }
  }
  for (const packagePath of packages) {
    const directory = resolve(root, packagePath);
    if (existsSync(directory))
      walk(directory);
  }
  return files.toSorted();
}

async function runOne({
  file,
  root,
  workDirectory,
  preload,
  timeoutMs,
  offline,
  environment,
  keepRuns,
}: {
  readonly file: string;
  readonly root: string;
  readonly workDirectory: string;
  readonly preload: string;
  readonly timeoutMs: number;
  readonly offline: boolean;
  readonly environment: NodeJS.ProcessEnv;
  readonly keepRuns: boolean;
}): Promise<RunResult> {
  const runDirectory = join(workDirectory, 'runs', file.replaceAll('/', '__'));
  rmSync(runDirectory, { force: true, recursive: true });
  mkdirSync(runDirectory, { recursive: true });
  const tracePrefix = 'trace.log';
  const stdoutPath = join(runDirectory, 'stdout.log');
  const stderrPath = join(runDirectory, 'stderr.log');
  const straceArguments = [
    '-ff',
    '-q',
    '-ttt',
    '-s',
    '512',
    '-xx',
    '-e',
    'trace=execve,clone,clone3,fork,vfork,connect,sendto,sendmsg',
    '-o',
    join(runDirectory, tracePrefix),
    'node',
    `--import=${preload}`,
    resolve(root, file),
  ];
  const command = offline ? 'unshare' : 'strace';
  const commandArguments = offline
    ? [
      ...(process.getuid?.() === 0 ? [] : ['--user', '--map-root-user']),
      '--net',
      '--',
      'sh',
      '-c',
      `if command -v ip >/dev/null 2>&1; then ip link set lo up; else python3 -c "import socket,fcntl,struct; s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); b=struct.pack('16sh',b'lo',0); f=struct.unpack('16sh',fcntl.ioctl(s.fileno(),0x8913,b))[1]; fcntl.ioctl(s.fileno(),0x8914,struct.pack('16sh',b'lo',f|1))"; fi; exec "$@"`,
      'sh',
      'strace',
      ...straceArguments,
    ]
    : straceArguments;
  const started = performance.now();
  let timedOut = false;
  const stdoutFd = openSync(stdoutPath, 'w');
  const stderrFd = openSync(stderrPath, 'w');
  const child = spawn(command, commandArguments, {
    cwd: nearestPackageRoot(root, file),
    detached: true,
    env: environment,
    stdio: ['ignore', stdoutFd, stderrFd],
  });
  closeSync(stdoutFd);
  closeSync(stderrFd);
  let exitCode: number | null = null;
  let signal: string | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const closed = new Promise<void>(function waitForClose(resolveClose) {
    child.once('close', function onClose(code, closingSignal) {
      exitCode = code;
      signal = closingSignal;
      resolveClose();
    });
  });
  const deadline = new Promise<void>(function waitForDeadline(resolveDeadline) {
    timer = setTimeout(function onTimeout() {
      timedOut = true;
      const pid = child.pid;
      if (pid !== undefined) {
        try { process.kill(-pid, 'SIGKILL'); }
        catch {}
      }
      try { child.kill('SIGKILL'); }
      catch {}
      setTimeout(function endAnyway() { resolveDeadline(); }, 5_000).unref();
    }, timeoutMs);
  });
  await Promise.race([closed, deadline]);
  if (timer !== undefined)
    clearTimeout(timer);
  if (exitCode === null) {
    await Promise.race([closed, new Promise(function after(resolveAfter) { setTimeout(resolveAfter, 5_000).unref(); })]);
  }
  const seconds = Math.round((performance.now() - started) / 10) / 100;
  const connections = traceRowsOf(runDirectory, tracePrefix);
  const status = timedOut ? 'timed-out' : ((exitCode === 0) ? 'passed' : 'failed');
  let failureTail: string | undefined;
  if (status !== 'passed') {
    const stderrText = existsSync(stderrPath) ? readFileSync(stderrPath, 'utf8') : '';
    const stdoutText = existsSync(stdoutPath) ? readFileSync(stdoutPath, 'utf8') : '';
    failureTail = `${stdoutText}\n${stderrText}`.slice(-1500);
  }
  if (!keepRuns && connections.length === 0)
    rmSync(runDirectory, { force: true, recursive: true });
  return {
    file,
    status,
    exitCode,
    signal,
    seconds,
    connections,
    ...((failureTail === undefined) ? {} : { failureTail }),
  };
}

async function runPool<T, R>(items: readonly T[], workers: number, run: (item: T, index: number) => Promise<R>): Promise<R[]> {
  const results: R[] = Array.from({ length: items.length });
  let next = 0;
  async function worker(): Promise<void> {
    for (;;) {
      const index = next;
      next += 1;
      if (index >= items.length)
        return;
      const item = items[index] as T;
      results[index] = await run(item, index);
    }
  }
  await Promise.all(Array.from({ length: Math.max(1, workers) }, worker));
  return results;
}

async function main(): Promise<void> {
  const args = argumentsOf(process.argv.slice(2));
  const root = resolve(args.root ?? process.cwd());
  const workDirectory = resolve(args.work ?? join(root, '.unit-tests-internet-work'));
  mkdirSync(workDirectory, { recursive: true });
  const packages = (args.packages ?? '').split(',').map(function trim(part) { return part.trim(); }).filter(Boolean);
  const files = listTestFiles(root, packages);
  const positiveControl = args['positive-control'];
  const testFiles = [...files];
  let temporaryControl: string | undefined;
  if (positiveControl !== undefined) {
    temporaryControl = 'package/monorepo-task/core-exec/src/zz-internet-audit-positive-control.unit.test.ts';
    const destination = resolve(root, temporaryControl);
    mkdirSync(dirname(destination), { recursive: true });
    writeFileSync(destination, readFileSync(resolve(root, positiveControl)));
    testFiles.unshift(temporaryControl);
  }
  const hostsFile = join(workDirectory, 'empty-hosts.jsonc');
  writeFileSync(hostsFile, '{ "hosts": {} }\n');
  const preload = resolve(root, 'package/test-harness/core/src/refuse-a-test-file-that-ran-no-test.ts');
  const timeoutMs = Number(args['timeout-ms'] ?? '450000');
  const workers = Number(args.workers ?? '2');
  const keepRuns = args['keep-runs'] === '1';
  const outPath = resolve(args.out ?? join(workDirectory, 'results.jsonl'));
  writeFileSync(outPath, '');
  const environmentBase: NodeJS.ProcessEnv = {
    ...process.env,
    NODE_COMPILE_CACHE: join(workDirectory, 'node-compile-cache'),
  };
  let finished = 0;
  const discovery = await runPool(testFiles, workers, async function discover(file) {
    const result = await runOne({
      file,
      root,
      workDirectory,
      preload,
      timeoutMs,
      offline: false,
      environment: (file.startsWith('package/mvm/cli/') ? { ...environmentBase, MVM_HOSTS_FILE: hostsFile } : environmentBase),
      keepRuns,
    });
    finished += 1;
    console.error(`discover ${finished}/${testFiles.length} ${result.status} ${result.connections.length} ${result.seconds}s ${file}`);
    return result;
  });
  const display = (entry: RunResult): RunResult => (temporaryControl !== undefined && entry.file === temporaryControl && positiveControl !== undefined ? { ...entry, file: positiveControl } : entry);
  const mappedDiscovery = discovery.map(display);
  const needing = mappedDiscovery.filter(function hasConnections(result) { return result.connections.length > 0; });
  const needPass = await runPool(needing, Math.min(workers, needing.length), async function offlinePass(entry) {
    const actualFile = (temporaryControl !== undefined && entry.file === positiveControl) ? temporaryControl : entry.file;
    const ran = await runOne({
      file: actualFile,
      root,
      workDirectory,
      preload,
      timeoutMs,
      offline: true,
      environment: (actualFile.startsWith('package/mvm/cli/') ? { ...environmentBase, MVM_HOSTS_FILE: hostsFile } : environmentBase),
      keepRuns,
    });
    const result = display(ran);
    console.error(`offline ${result.status} ${result.seconds}s ${result.file}`);
    return result;
  });
  for (const offline of needPass) {
    appendFileSync(outPath, `${JSON.stringify({ pass: 'offline', ...offline })}\n`);
  }
  for (const entry of mappedDiscovery) {
    const offline = needPass.find(function matching(item) { return item.file === entry.file; });
    appendFileSync(outPath, `${JSON.stringify({
      pass: 'result',
      file: entry.file,
      status: entry.status,
      exitCode: entry.exitCode,
      signal: entry.signal,
      seconds: entry.seconds,
      connections: entry.connections,
      ...((entry.failureTail === undefined) ? {} : { failureTail: entry.failureTail }),
      ...((offline === undefined) ? {} : { offlineStatus: offline.status, offlineExitCode: offline.exitCode, offlineTimedOut: offline.status === 'timed-out' }),
    })}\n`);
  }
  appendFileSync(outPath, `${JSON.stringify({
    pass: 'summary',
    files: testFiles.length,
    filesWithConnections: needing.length,
    packages,
  })}\n`);
  const rows = mappedDiscovery.flatMap(function rowsOf(result) {
    return result.connections.map(function row(connection) {
      const offline = needPass.find(function matching(item) { return item.file === result.file; });
      const needed = offline === undefined
        ? 'unknown'
        : ((offline.status === 'passed') ? 'no' : ((result.status === 'passed') ? 'yes' : 'fails with network too'));
      return `${result.file}\t${connection.program}\t${connection.destination}\t${connection.addressClass}\t${needed}`;
    });
  });
  for (const row of rows)
    console.log(row);
  if (temporaryControl !== undefined)
    rmSync(resolve(root, temporaryControl), { force: true });
}

await main();
