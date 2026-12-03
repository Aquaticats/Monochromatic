/**
 Drives agent-browser over a list of pages of the built site at one viewport width and one colour scheme,
 and appends one JSON line of measurements per page to the output file.

 Usage: node sweep2.ts <session> <width> <light|dark> <deep 0|1> <out.jsonl> <pages.txt>
 */
import { spawnSync } from 'node:child_process';
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs';

const [session, width, scheme, deepFlag, outPath, pagesPath] = process.argv.slice(2);
const BASE = 'http://127.0.0.1:4477';
const deep = deepFlag === '1';
const PROBE_SRC = readFileSync(new URL('./page-metrics.ts', import.meta.url), 'utf8');
const probe = PROBE_SRC.replace('/*__DEEP__*/false', deep ? 'true' : 'false');

/** Runs one agent-browser command; returns its exit status and output. */
function ab(args: string[], stdin?: string) {
  const r = spawnSync('agent-browser', ['--session', session, ...args], {
    input: stdin,
    encoding: 'utf8',
    maxBuffer: 128 * 1024 * 1024,
    timeout: 90000,
  });
  return { status: r.status, out: (r.stdout ?? '').trim(), err: (r.stderr ?? '').trim() };
}

const urlStatus = new Map<string, unknown>();
/** Fetches one URL of the local Caddy once and remembers its status. */
async function checkUrl(u: string) {
  const abs = new URL(u, BASE + '/').href;
  if (urlStatus.has(abs)) return urlStatus.get(abs);
  let result;
  try {
    const res = await fetch(abs, { method: 'GET', redirect: 'follow', signal: AbortSignal.timeout(15000) });
    result = { status: res.status, type: res.headers.get('content-type') ?? '', len: res.headers.get('content-length') ?? '' };
    if (res.body) await res.body.cancel();
  } catch (error) {
    result = { status: 'ERR ' + (error as Error).message };
  }
  urlStatus.set(abs, result);
  return result;
}

const pages = readFileSync(pagesPath, 'utf8').split('\n').map((s) => s.trim()).filter(Boolean);
writeFileSync(outPath, '');
ab(['set', 'viewport', width, '900']);
ab(['set', 'media', scheme]);

let i = 0;
for (const page of pages) {
  i += 1;
  const started = Date.now();
  ab(['console', '--clear']);
  ab(['errors', '--clear']);
  ab(['network', 'requests', '--clear']);
  const nav = ab(['open', BASE + page]);
  const ev = ab(['eval', '--stdin'], probe);
  const cons = ab(['console']);
  const errs = ab(['errors']);
  const net = ab(['network', 'requests']);
  // A request line is "[id] GET url (Type) status"; a missing status is a request that never completed.
  const netProblems = net.out
    .split('\n')
    .filter((l) => l.includes(' (') && !l.includes('data:'))
    .filter((l) => !/\) [123]\d\d$/.test(l));
  let metrics: any = null;
  try {
    metrics = JSON.parse(ev.out);
  } catch {
    metrics = { parseError: ev.out.slice(0, 500), evErr: ev.err.slice(0, 300) };
  }
  const rec: any = {
    page,
    width: Number(width),
    scheme,
    navStatus: nav.status,
    navOut: nav.out.slice(0, 300),
    navErr: nav.err.slice(0, 300),
    metrics,
    console: cons.out,
    errors: errs.out,
    netProblems,
    netCount: net.out.split('\n').filter((l) => l.includes(' (')).length,
    ms: Date.now() - started,
    checks: null,
  };
  if (deep && metrics && Array.isArray(metrics.links)) {
    const targets = [...new Set([...(metrics.links as string[]), ...(metrics.resources ?? []).map((r: any) => r.name)])].filter(
      (u) => u.startsWith('/') || u.startsWith('./') || u.startsWith('../'),
    );
    const statuses: Record<string, unknown> = {};
    for (const t of targets) statuses[t] = await checkUrl(t.split('#')[0] || '/');
    rec.checks = statuses;
  }
  appendFileSync(outPath, JSON.stringify(rec) + '\n');
  if (i % 10 === 0) process.stderr.write(`${i}/${pages.length} ${width} ${scheme}\n`);
}
process.stderr.write(`done ${pages.length} pages -> ${outPath}\n`);
