/**
 Local Cloudflare Worker trial for the desktop player's Flatpak repository:
 publishes four synthetic versions through a logging HTTP proxy, installs and
 updates with Flatpak as unprivileged users, cuts an upload, repairs it, and
 checks wrong-key and wrong-token refusals. Prints FIGURE, SUMMARY-MOMENT and
 TRIAL_SECONDS lines for the planning page.

 Run as root on a disposable machine, through Pants:
 `pants --no-pantsd run //:music-player-flatpak-repository-trial`.

 @module
 */

import { spawn, spawnSync, } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { fileURLToPath, } from 'node:url';
import { join, } from 'node:path';

const ROOT = '/root/flatpak-trial';
const BASE_URL = 'http://127.0.0.1:8788';
const TOKEN = 'trial-write-token';
const NODE_MODULES_BIN = 'node_modules/.bin';
const CHROMAPM = '.cache/chromapm-bin';

type Run = { readonly status: number; readonly out: string; readonly err: string; };

/**
 Run one shell command and return its status and streams.
 */
function shell(command: string, extraEnv: Record<string, string> = {},): Run {
  const result = spawnSync('bash', ['--noprofile', '--norc', '-euo', 'pipefail', '-c', command,], {
    env: { ...process.env, ...extraEnv, },
    encoding: 'utf8',
  },);
  return { status: result.status ?? 1, out: result.stdout ?? '', err: result.stderr ?? '', };
}

/** Run one shell command, showing its output, and stop on failure. */
function must(command: string, extraEnv: Record<string, string> = {},): string {
  const result = shell(command, extraEnv,);
  process.stdout.write(result.out,);
  process.stderr.write(result.err,);
  if (result.status !== 0) throw new Error(`command failed (${String(result.status,)}): ${command}`,);
  return result.out;
}

/** Print a step marker. */
function step(text: string,): void {
  process.stdout.write(`STEP ${text}\n`,);
}

/** Run a command as one unprivileged client user with its own XDG dirs. */
function runAs(user: string, command: string,): Run {
  return shell(
    `sudo --non-interactive --user=${user} --set-home -- env HOME=/home/${user} XDG_RUNTIME_DIR=/home/${user}/runtime XDG_DATA_HOME=/home/${user}/.local/share XDG_CACHE_HOME=/home/${user}/.cache XDG_CONFIG_HOME=/home/${user}/.config ${command}`,
  );
}

/** Create key A (publishing) and key B (wrong) and export their public keys. */
function prepareKeys(): { readonly fingerprint: string; } {
  mkdirSync(join(ROOT, 'pub-gnupg',), { mode: 0o700, recursive: true, },);
  mkdirSync(join(ROOT, 'wrong-gnupg',), { mode: 0o700, recursive: true, },);
  const pubHome = join(ROOT, 'pub-gnupg',);
  const wrongHome = join(ROOT, 'wrong-gnupg',);
  must(`GNUPGHOME=${pubHome} gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Trial Flatpak A <a@example.invalid>' rsa2048 sign never`);
  const fingerprint = must(`GNUPGHOME=${pubHome} gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}'`).trim();
  must(`GNUPGHOME=${pubHome} gpg --batch --armor --export-secret-keys ${fingerprint} > ${ROOT}/key-a.asc`);
  must(`GNUPGHOME=${pubHome} gpg --batch --export ${fingerprint} > ${ROOT}/pubkey-a.gpg`);
  must(`GNUPGHOME=${wrongHome} gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Trial Flatpak B <b@example.invalid>' rsa2048 sign never`);
  const wrongFingerprint = must(`GNUPGHOME=${wrongHome} gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}'`).trim();
  must(`GNUPGHOME=${wrongHome} gpg --batch --export ${wrongFingerprint} > ${ROOT}/pubkey-b.gpg`);
  return { fingerprint, };
}

/** Build a tiny synthetic Flatpak bundle for one version. */
function makeBundle(version: number, fingerprint: string,): void {
  const dir = join(ROOT, `source-${String(version,)}`,);
  const repo = join(ROOT, `app-${String(version,)}`,);
  const bundle = join(ROOT, `v${String(version,)}.flatpak`,);
  mkdirSync(join(dir, 'files/bin',), { recursive: true, },);
  mkdirSync(join(dir, 'files/share/doc',), { recursive: true, },);
  writeFileSync(join(dir, 'files/bin/marker',), `${String(version,)}\n`,);
  chmodSync(join(dir, 'files/bin/marker',), 0o755,);
  writeFileSync(join(dir, 'files/share/doc/version.txt',), `version ${String(version,)}\n`,);
  writeFileSync(join(dir, 'metadata',), '[Application]\nname=dev.monochromatic.musicplayer\n',);
  must(`flatpak build-finish --command=marker --runtime=org.freedesktop.Platform/x86_64/26.08 --sdk=org.freedesktop.Sdk/x86_64/26.08 ${dir}`);
  must(`ostree --repo=${repo} init --mode=archive`);
  must(`GNUPGHOME=${join(ROOT, 'pub-gnupg',)} flatpak build-export --arch=x86_64 --subject="Trial version ${String(version,)}" --gpg-sign=${fingerprint} --gpg-homedir=${join(ROOT, 'pub-gnupg',)} ${repo} ${dir} stable`);
  must(`GNUPGHOME=${join(ROOT, 'pub-gnupg',)} flatpak build-bundle ${repo} ${bundle} dev.monochromatic.musicplayer stable`);
}

/** Start the local Worker and wait for its first answer. */
function startWorker(stateName = 'wrangler-state',): ReturnType<typeof spawn> {
  if (!existsSync('package/config/flatpak-r2-worker/dist/final/neutral/worker.mjs',)) {
    must(`PATH=${process.cwd()}/${NODE_MODULES_BIN}:${process.cwd()}/${CHROMAPM}:$PATH pants --no-pantsd export-codegen //package/config/flatpak-r2-worker:build >/dev/null`);
  }
  writeFileSync('package/config/flatpak-r2-worker/.dev.vars', `FLATPAK_WRITE_TOKEN=${TOKEN}\n`, { mode: 0o600, },);
  rmSync('package/config/flatpak-r2-worker/.wrangler', { recursive: true, force: true, },);
  const probe = shell(`PATH=${process.cwd()}/${NODE_MODULES_BIN}:$PATH ./node_modules/.bin/launcher exec -- wrangler --version`);
  let wrangler: readonly string[];
  if (probe.status === 0) {
    wrangler = ['./node_modules/.bin/launcher', 'exec', '--', 'wrangler',];
  }
  else {
    mkdirSync(join(ROOT, 'wrangler-tool',), { recursive: true, },);
    must(`cd ${ROOT}/wrangler-tool && printf '{"name":"trial-wrangler","private":true}\\n' > package.json && pnpm add wrangler@4.177.0 --ignore-scripts >/dev/null`);
    wrangler = [join(ROOT, 'wrangler-tool/node_modules/.bin/wrangler',),];
  }
  const log = join(ROOT, 'wrangler.log',);
  const child = spawn('bash', ['-c', `exec ${wrangler.join(' ',)} dev --cwd package/config/flatpak-r2-worker --local --port 8787 --ip 127.0.0.1 --persist-to ${ROOT}/${stateName} --var FLATPAK_WRITE_TOKEN:${TOKEN} >> ${log} 2>&1`,], { detached: true, stdio: 'ignore', },);
  return child;
}

/** Start the logging proxy that can cut PUTs after a configured count. */
function startProxy(): ReturnType<typeof spawn> {
  writeFileSync(join(ROOT, 'cut-after',), '-1\n',);
  writeFileSync(join(ROOT, 'http.log',), '',);
  const script = `
import { createServer } from "node:http";
import { appendFileSync, readFileSync } from "node:fs";
const root = ${JSON.stringify(ROOT,)};
process.on("uncaughtException", (error) => {
  appendFileSync(root + "/proxy.log", "UNCAUGHT " + String(error) + "\\n" + error.stack + "\\n");
  process.exit(1);
});
let puts = 0;
createServer((request, response) => {
  const chunks = [];
  request.on("data", (chunk) => chunks.push(chunk));
  request.on("end", () => {
    const body = Buffer.concat(chunks);
    let cut = -1;
    try { cut = Number(readFileSync(root + "/cut-after", "utf8").trim()); } catch {}
    if (request.method === "PUT") {
      puts += 1;
      if (cut >= 0 && puts > cut) {
        appendFileSync(root + "/http.log", Date.now() + " PUT " + request.url + " 503 " + body.length + " 0\\n");
        response.writeHead(503, { "Content-Type": "text/plain" });
        response.end("cut");
        return;
      }
    }
    const headers = {};
    for (const name of ["authorization", "content-type", "accept"]) {
      if (request.headers[name]) headers[name] = request.headers[name];
    }
    fetch("http://127.0.0.1:8787" + request.url, {
      method: request.method,
      headers,
      body: request.method === "PUT" ? body : undefined,
    }).then(async (answer) => {
      const bytes = Buffer.from(await answer.arrayBuffer());
      appendFileSync(root + "/http.log", Date.now() + " " + request.method + " " + request.url + " " + answer.status + " " + body.length + " " + bytes.length + "\\n");
      const out = {};
      for (const name of ["content-type", "content-length", "cache-control", "etag", "last-modified"]) {
        const value = answer.headers.get(name);
        if (value !== null) out[name] = value;
      }
      response.writeHead(answer.status, out);
      response.end(bytes);
    }).catch((error) => {
      appendFileSync(root + "/http.log", Date.now() + " " + request.method + " " + request.url + " 502 " + body.length + " 0\\n");
      response.writeHead(502);
      response.end(String(error));
    });
  });
}).listen(8788, "127.0.0.1");
`;
  return spawn(process.execPath, ['--input-type=module', '-e', script,], { detached: true, stdio: 'ignore', },);
}

/** Wait for one local URL to answer. */
async function waitFor(url: string, logFile: string,): Promise<void> {
  for (let attempt = 0; attempt < 90; attempt += 1) {
    try {
      await fetch(url,);
      return;
    }
    catch {
      await new Promise((resolve) => setTimeout(resolve, 1000,),);
    }
  }
  throw new Error(`not ready: ${url}\n${readFileSync(logFile, 'utf8',)}`,);
}

/** Count lines of the proxy log. */
function lineCount(): number {
  return readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).filter((line) => line !== '').length;
}

/** Print one step's request and byte figures. */
function figure(name: string, startLine: number, startSeconds: number,): void {
  let puts = 0;
  let putBytes = 0;
  let putFailed = 0;
  let gets = 0;
  let getBytes = 0;
  const lines = readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).slice(startLine,);
  for (const line of lines) {
    const fields = line.split(' ',);
    if (fields.length < 6) continue;
    if (fields[1] === 'PUT') {
      puts += 1;
      putBytes += Number(fields[4],);
      if (fields[3] !== '200') putFailed += 1;
    }
    else {
      gets += 1;
      getBytes += Number(fields[5],);
    }
  }
  const seconds = Math.max(0, Math.floor((Date.now() / 1000) - startSeconds),);
  const text = `FIGURE ${name} seconds=${String(seconds,)} puts=${String(puts,)} put_bytes=${String(putBytes,)} put_failed=${String(putFailed,)} gets=${String(gets,)} get_bytes=${String(getBytes,)}\n`;
  process.stdout.write(text,);
  writeFileSync(join(ROOT, 'figures.txt',), text, { flag: 'a', },);
}

/** Print milliseconds between the signature and index uploads of one publish. */
function summaryMoment(name: string, startLine: number,): void {
  let signature = 0;
  let index = 0;
  const lines = readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).slice(startLine,);
  for (const line of lines) {
    const fields = line.split(' ',);
    if (fields.length < 4) continue;
    if (fields[1] === 'PUT' && fields[2] === '/repo/summary.idx.sig') signature = Number(fields[0],);
    if (fields[1] === 'PUT' && fields[2] === '/repo/summary.idx') index = Number(fields[0],);
  }
  if (signature > 0 && index >= signature) {
    const text = `SUMMARY-MOMENT ${name} ms=${String(index - signature,)}\n`;
    process.stdout.write(text,);
    writeFileSync(join(ROOT, 'figures.txt',), text, { flag: 'a', },);
  }
}

/** Publish one built version through the local Worker. */
function publish(version: number, url: string, token: string,): Run {
  return shell(
    `RUNNER_TEMP=${ROOT}/work FLATPAK_BUNDLE=${ROOT}/v${String(version,)}.flatpak VERSION=${String(version,)} FLATPAK_REPOSITORY_URL=${url} FLATPAK_WRITE_TOKEN=${token} FLATPAK_GPG_PRIVATE_KEY="$(cat ${ROOT}/key-a.asc)" node package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts`,
  );
}

/** Install from the `.flatpakref` as one user. */
function install(user: string, outFile: string,): Run {
  return runAsTo(user, `flatpak install --user --noninteractive --no-deps --from ${BASE_URL}/music-player.flatpakref`, outFile,);
}

/** Run one user command and write its output to a root-owned file. */
function runAsTo(user: string, command: string, outFile: string,): Run {
  const result = runAs(user, command,);
  writeFileSync(outFile, result.out + result.err,);
  return result;
}

/** Read the current marker installed for one user. */
function markerOf(user: string,): string {
  const result = runAs(user, `cat /home/${user}/.local/share/flatpak/app/dev.monochromatic.musicplayer/current/active/files/bin/marker`);
  return result.out.trim();
}

/** Stop one detached process group. */
function killGroup(child: ReturnType<typeof spawn> | null,): void {
  if (child?.pid !== undefined) {
    try { process.kill(-child.pid, 'SIGTERM',); } catch {}
  }
}

/** Count PUT requests recorded in the proxy log. */
function putCount(): number {
  return readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).filter((line) => line.split(' ',)[1] === 'PUT').length;
}

/** Paths of PUT requests recorded in the proxy log after one line. */
function putPaths(startLine: number,): readonly string[] {
  return readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).slice(startLine,)
    .map((line) => line.split(' ',))
    .filter((fields) => fields.length >= 3 && fields[1] === 'PUT')
    .map((fields) => fields[2] ?? '',);
}

/** Whether one PUT path is content-addressed. */
function isImmutablePath(path: string,): boolean {
  return [
    '/repo/objects/',
    '/repo/deltas/',
    '/repo/delta-indexes/',
    '/repo/summaries/',
  ].some((prefix) => path.startsWith(prefix,));
}

/** Count immutable and mutable PUTs in one publish range. */
function mutableSplit(startLine: number,): { readonly immutable: number; readonly mutable: number; } {
  const paths = putPaths(startLine,);
  const firstMutable = paths.findIndex((path) => !isImmutablePath(path,));
  if (firstMutable < 0) return { immutable: paths.length, mutable: 0, };
  return { immutable: firstMutable, mutable: paths.length - firstMutable, };
}

/** Clear one client user's installed Flatpak state. */
function resetClient(user: string,): void {
  for (const path of [`/home/${user}/.local/share/flatpak`, `/home/${user}/.cache/flatpak`,]) {
    rmSync(path, { recursive: true, force: true, },);
  }
}

/**
 Whole trial.
 */
async function main(): Promise<void> {
  if (process.getuid?.() !== 0) {
    const result = spawnSync('sudo', ['--non-interactive', 'env', 'HOME=/root', `PATH=${process.env.PATH ?? ''}`, process.execPath, fileURLToPath(import.meta.url,),], { stdio: 'inherit', },);
    process.exit(result.status ?? 1,);
  }
  rmSync(ROOT, { recursive: true, force: true, },);
  mkdirSync(ROOT, { recursive: true, },);
  let worker = startWorker();
  const proxy = startProxy();
  let failed = false;
  const cleanup = (): void => {
    if (failed) {
      for (const name of ['consumer-install-v1.out', 'publish-v1.out', 'wrangler.log', 'proxy.log', 'http.log',]) {
        const path = join(ROOT, name,);
        if (existsSync(path,)) process.stdout.write(`===== ${path}\n${readFileSync(path, 'utf8',).slice(-3000,)}\n`,);
      }
      process.stdout.write('TRIAL-ERROR status=1\n',);
    }
    killGroup(proxy,);
    killGroup(worker,);
    try { rmSync('package/config/flatpak-r2-worker/.dev.vars', { force: true, },); } catch {}
  };
  process.on('exit', cleanup,);
  try {
    const trialStart = Math.floor(Date.now() / 1000,);
    step(`trial-start ${String(trialStart,)}`);
    const { fingerprint, } = prepareKeys();
    for (const version of [1, 2, 3, 4,]) makeBundle(version, fingerprint,);
    await waitFor('http://127.0.0.1:8787/music-player.flatpakrepo', join(ROOT, 'wrangler.log',),);
    step('worker-ready');
    await waitFor(`${BASE_URL}/music-player.flatpakrepo`, join(ROOT, 'proxy.log',),);
    step('proxy-ready');
    for (const user of ['consumer', 'oldclient', 'wrongclient', 'cutclient',]) {
      if (shell(`id ${user}`,).status !== 0) must(`useradd --create-home --shell /bin/bash ${user}`);
      for (const path of [`/home/${user}/.local/share/flatpak`, `/home/${user}/.cache/flatpak`,]) rmSync(path, { recursive: true, force: true, },);
      for (const path of [`/home/${user}/runtime`, `/home/${user}/.local/share`, `/home/${user}/.cache`, `/home/${user}/.config`,]) mkdirSync(path, { recursive: true, },);
      chmodSync(`/home/${user}/runtime`, 0o700,);
      must(`chown -R ${user}:${user} /home/${user}`);
    }
    let startLine = lineCount();
    let startTime = Date.now() / 1000;
    const first = publish(1, BASE_URL, TOKEN,);
    writeFileSync(join(ROOT, 'publish-v1.out',), first.out + first.err,);
    if (first.status !== 0) throw new Error('publish v1 failed',);
    figure('publish-v1', startLine, startTime,);
    const firstSplit = mutableSplit(startLine,);
    if (first.out.includes('already holds',)) throw new Error('unexpected already holds',);
    must(`curl --silent --show-error ${BASE_URL}/music-player.flatpakrepo | grep -q GPGKey=`);
    startLine = lineCount(); startTime = Date.now() / 1000;
    if (install('consumer', join(ROOT, 'consumer-install-v1.out',),).status !== 0) throw new Error('consumer install failed',);
    figure('consumer-install-v1', startLine, startTime,);
    if (markerOf('consumer',) !== '1') throw new Error('consumer not at version 1',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    if (install('oldclient', join(ROOT, 'oldclient-install-v1.out',),).status !== 0) throw new Error('oldclient install failed',);
    figure('oldclient-install-v1', startLine, startTime,);
    if (markerOf('oldclient',) !== '1') throw new Error('oldclient not at version 1',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    const second = publish(2, BASE_URL, TOKEN,);
    writeFileSync(join(ROOT, 'publish-v2.out',), second.out + second.err,);
    if (second.status !== 0) throw new Error('publish v2 failed',);
    figure('publish-v2', startLine, startTime,);
    const secondSplit = mutableSplit(startLine,);
    summaryMoment('publish-v2', startLine,);
    must(`ostree --repo=${ROOT}/pull-test init --mode=archive && ostree --repo=${ROOT}/pull-test remote add --no-gpg-verify trial ${BASE_URL}/repo && ostree --repo=${ROOT}/pull-test pull --mirror --depth=-1 trial app/dev.monochromatic.musicplayer/x86_64/stable`);
    startLine = lineCount(); startTime = Date.now() / 1000;
    const update2 = runAsTo('consumer', 'flatpak update --user --noninteractive --no-deps --verbose', '/root/flatpak-trial/consumer-update-v2.out',);
    if (update2.status !== 0) throw new Error('consumer update v2 failed',);
    figure('consumer-update-v2', startLine, startTime,);
    if (markerOf('consumer',) !== '2') throw new Error('consumer not at version 2',);
    const putSoFar = readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).filter((line) => line.split(' ',)[1] === 'PUT').length;
    writeFileSync(join(ROOT, 'cut-after',), `${String(putSoFar + 5,)}\n`,);
    startLine = lineCount(); startTime = Date.now() / 1000;
    const cut = publish(3, BASE_URL, TOKEN,);
    writeFileSync(join(ROOT, 'publish-v3-cut.out',), cut.out + cut.err,);
    figure('publish-v3-cut', startLine, startTime,);
    step(`cut-status=${String(cut.status,)}`);
    if (cut.status === 0) throw new Error('cut publish unexpectedly succeeded',);
    writeFileSync(join(ROOT, 'cut-after',), '-1\n',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    if (runAsTo('consumer', 'flatpak update --user --noninteractive --no-deps --verbose', '/root/flatpak-trial/consumer-update-after-cut.out',).status !== 0) throw new Error('consumer update after cut failed',);
    figure('consumer-update-after-cut', startLine, startTime,);
    if (markerOf('consumer',) !== '2') throw new Error('consumer left version 2 after cut',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    if (install('cutclient', join(ROOT, 'cutclient-install.out',),).status !== 0) throw new Error('cutclient install failed',);
    figure('cutclient-install-during-cut', startLine, startTime,);
    if (markerOf('cutclient',) !== '2') throw new Error('cutclient not at version 2',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    const repair = publish(3, BASE_URL, TOKEN,);
    writeFileSync(join(ROOT, 'publish-v3-rerun.out',), repair.out + repair.err,);
    if (repair.status !== 0) throw new Error('repair publish failed',);
    figure('publish-v3-repair', startLine, startTime,);
    summaryMoment('publish-v3-repair', startLine,);
    startLine = lineCount(); startTime = Date.now() / 1000;
    if (runAsTo('consumer', 'flatpak update --user --noninteractive --no-deps --verbose', '/root/flatpak-trial/consumer-update-v3.out',).status !== 0) throw new Error('consumer update v3 failed',);
    figure('consumer-update-v3', startLine, startTime,);
    if (markerOf('consumer',) !== '3') throw new Error('consumer not at version 3',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    if (runAsTo('oldclient', 'flatpak update --user --noninteractive --no-deps --verbose', '/root/flatpak-trial/oldclient-update-v3.out',).status !== 0) throw new Error('oldclient update v3 failed',);
    figure('oldclient-update-v3', startLine, startTime,);
    if (markerOf('oldclient',) !== '3') throw new Error('oldclient not at version 3',);
    must(`ostree --repo=${ROOT}/pull-test pull --mirror --depth=-1 trial app/dev.monochromatic.musicplayer/x86_64/stable`);
    startLine = lineCount(); startTime = Date.now() / 1000;
    const again = publish(3, BASE_URL, TOKEN,);
    writeFileSync(join(ROOT, 'publish-v3-again.out',), again.out + again.err,);
    if (again.status !== 0 || !again.out.includes('already holds',)) throw new Error('republish did not report already holds',);
    figure('publish-v3-again', startLine, startTime,);
    const restartWorker = async (stateName: string,): Promise<void> => {
      killGroup(worker,);
      rmSync(join(ROOT, stateName,), { recursive: true, force: true, },);
      worker = startWorker(stateName,);
      await waitFor('http://127.0.0.1:8787/music-player.flatpakrepo', join(ROOT, 'wrangler.log',),);
    };
    for (const user of ['freshclient', 'oldclient',]) {
      if (shell(`id ${user}`,).status !== 0) must(`useradd --create-home --shell /bin/bash ${user}`);
      for (const path of [`/home/${user}/runtime`, `/home/${user}/.local/share`, `/home/${user}/.cache`, `/home/${user}/.config`,]) mkdirSync(path, { recursive: true, },);
      chmodSync(`/home/${user}/runtime`, 0o700,);
      must(`chown -R ${user}:${user} /home/${user}`);
    }
    for (let cutAt = 1; cutAt <= firstSplit.mutable; cutAt += 1) {
      await restartWorker(`sweep-first-${String(cutAt,)}`,);
      resetClient('freshclient',);
      resetClient('oldclient',);
      writeFileSync(join(ROOT, 'cut-after',), `${String(putCount() + firstSplit.immutable + cutAt - 1,)}
`,);
      const cutFirst = publish(1, BASE_URL, TOKEN,);
      writeFileSync(join(ROOT, 'cut-after',), '-1\n',);
      if (cutFirst.status === 0) throw new Error(`first-publication cut ${String(cutAt,)} did not fail`,);
      const preFresh = install('freshclient', join(ROOT, `sweep-first-${String(cutAt,)}-fresh.out`,),);
      const preOld = install('oldclient', join(ROOT, `sweep-first-${String(cutAt,)}-old.out`,),);
      const repaired = publish(1, BASE_URL, TOKEN,);
      if (repaired.status !== 0) throw new Error(`first-publication repair ${String(cutAt,)} failed`,);
      for (const user of ['freshclient', 'oldclient',]) {
        if (markerOf(user,) !== '1') {
          const finish = install(user, join(ROOT, `sweep-first-${String(cutAt,)}-${user}-after.out`,),);
          if (finish.status !== 0) throw new Error(`first-publication client ${user} failed after repair`,);
        }
        if (markerOf(user,) !== '1') throw new Error(`first-publication client ${user} misses version 1`,);
      }
      step(`CUT-SWEEP first-publication k=${String(cutAt,)} of ${String(firstSplit.mutable,)} pre-fresh=${String(preFresh.status,)} pre-old=${String(preOld.status,)}`);
    }
    for (let cutAt = 1; cutAt <= secondSplit.mutable; cutAt += 1) {
      await restartWorker(`sweep-second-${String(cutAt,)}`,);
      resetClient('freshclient',);
      resetClient('oldclient',);
      if (publish(1, BASE_URL, TOKEN,).status !== 0) throw new Error(`sweep baseline 1 failed ${String(cutAt,)}`,);
      if (install('oldclient', join(ROOT, `sweep-second-${String(cutAt,)}-old-v1.out`,),).status !== 0) throw new Error(`sweep old version 1 install failed ${String(cutAt,)}`,);
      writeFileSync(join(ROOT, 'cut-after',), `${String(putCount() + secondSplit.immutable + cutAt - 1,)}
`,);
      const cutSecond = publish(2, BASE_URL, TOKEN,);
      writeFileSync(join(ROOT, 'cut-after',), '-1\n',);
      if (cutSecond.status === 0) throw new Error(`second-publication cut ${String(cutAt,)} did not fail`,);
      const preFresh = install('freshclient', join(ROOT, `sweep-second-${String(cutAt,)}-fresh.out`,),);
      const preOld = runAsTo('oldclient', 'flatpak update --user --noninteractive --no-deps', join(ROOT, `sweep-second-${String(cutAt,)}-old.out`,),);
      const repaired = publish(2, BASE_URL, TOKEN,);
      if (repaired.status !== 0) throw new Error(`second-publication repair ${String(cutAt,)} failed`,);
      for (const user of ['freshclient', 'oldclient',]) {
        if (markerOf(user,) !== '2') {
          const finish = markerOf(user,) === ''
            ? install(user, join(ROOT, `sweep-second-${String(cutAt,)}-${user}-after.out`,),)
            : runAsTo(user, 'flatpak update --user --noninteractive --no-deps', join(ROOT, `sweep-second-${String(cutAt,)}-${user}-after.out`,),);
          if (finish.status !== 0) throw new Error(`second-publication client ${user} failed after repair`,);
        }
        if (markerOf(user,) !== '2') throw new Error(`second-publication client ${user} misses version 2`,);
      }
      step(`CUT-SWEEP second k=${String(cutAt,)} of ${String(secondSplit.mutable,)} pre-fresh=${String(preFresh.status,)} pre-old=${String(preOld.status,)}`);
    }
    const base64B = must(`base64 --wrap=0 ${ROOT}/pubkey-b.gpg`).trim();
    writeFileSync('/home/wrongclient/wrongkey.flatpakrepo', `[Flatpak Repo]\nTitle=Wrong key trial\nUrl=${BASE_URL}/repo/\nDefaultBranch=stable\nGPGKey=${base64B}\n`,);
    must('chown wrongclient:wrongclient /home/wrongclient/wrongkey.flatpakrepo');
    startLine = lineCount(); startTime = Date.now() / 1000;
    const wrong = runAsTo('wrongclient', 'flatpak remote-add --user --if-not-exists wrongrepo /home/wrongclient/wrongkey.flatpakrepo', '/root/flatpak-trial/wrongkey-remote-add.out',);
    let wrongStatus = wrong.status;
    if (wrongStatus === 0) {
      wrongStatus = runAsTo('wrongclient', 'flatpak install --user --noninteractive --no-deps wrongrepo dev.monochromatic.musicplayer', '/root/flatpak-trial/wrongkey-install.out',).status;
    }
    figure('wrongkey-install', startLine, startTime,);
    step(`wrongkey-status=${String(wrongStatus,)}`);
    if (wrongStatus === 0) throw new Error('wrong key was accepted',);
    startLine = lineCount(); startTime = Date.now() / 1000;
    const wrongToken = publish(4, BASE_URL, 'wrong',);
    writeFileSync(join(ROOT, 'wrong-token.out',), wrongToken.out + wrongToken.err,);
    figure('wrong-token-publish', startLine, startTime,);
    step(`wrong-token-status=${String(wrongToken.status,)}`);
    if (wrongToken.status === 0) throw new Error('wrong token was accepted',);
    const seconds = Math.floor((Date.now() / 1000) - trialStart,);
    process.stdout.write(`TRIAL_SECONDS=${String(seconds,)}\n`,);
    step('TRIAL-DONE status=0');
  }
  catch (error) {
    failed = true;
    process.stderr.write(`${String(error,)}\n`,);
    process.exitCode = 1;
  }
  finally {
    killGroup(proxy,);
    killGroup(worker,);
    try { rmSync('package/config/flatpak-r2-worker/.dev.vars', { force: true, },); } catch {}
  }
}

await main();
