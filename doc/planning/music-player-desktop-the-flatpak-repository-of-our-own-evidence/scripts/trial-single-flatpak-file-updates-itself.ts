/**
 Trial of a single Flatpak file that carries its update repository: build signed bundles with a throwaway key, serve
 the repository from this machine, publish through the release step, install the single file, update it, install it
 while the repository does not answer, and install it over an installation made from the `.flatpakref`.

 Run as root on a disposable machine:
 `node doc/planning/music-player-desktop-the-flatpak-repository-of-our-own-evidence/scripts/trial-single-flatpak-file-updates-itself.ts`

 It serves the repository with a small HTTP server that implements the Worker's GET, HEAD and PUT routes with the same
 Basic write token, so no network service or repository outside this machine is used.

 @module
 */

import { spawn, spawnSync, } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';

const ROOT = '/var/tmp/flatpak-single-file-trial';
const WWW = join(ROOT, 'www',);
const BASE_URL = 'http://127.0.0.1:8788';
const TOKEN = 'trial-write-token';
const PUBLISH_PROGRAM = 'package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts';
const PUBLIC_KEY_PATH = 'package/music-player/desktop-app/flatpak/music-player-release-signing-key.pub.asc';
const EXPECTED_REMOTE_CONFIG = 'musicplayer-origin';

type Run = { readonly status: number; readonly out: string; readonly err: string; };

function shell(command: string, env: Record<string, string> = {}, cwd = process.cwd(),): Run {
  const result = spawnSync('bash', ['--noprofile', '--norc', '-euo', 'pipefail', '-c', command,], {
    cwd,
    env: { ...process.env, ...env, },
    encoding: 'utf8',
  },);
  return { status: result.status ?? 1, out: result.stdout ?? '', err: result.stderr ?? '', };
}

function must(command: string, env: Record<string, string> = {}, cwd = process.cwd(),): string {
  const result = shell(command, env, cwd,);
  if (result.status !== 0) {
    process.stderr.write(result.out,);
    process.stderr.write(result.err,);
    throw new Error(`command failed (${String(result.status,)}): ${command}`,);
  }
  return result.out;
}

function step(text: string,): void {
  process.stdout.write(`STEP ${text}\n`,);
}

function report(text: string,): void {
  process.stdout.write(`REPORT ${text}\n`,);
}

function runAs(user: string, command: string,): Run {
  return shell(
    `sudo --non-interactive --user=${user} --set-home -- env HOME=/home/${user} XDG_RUNTIME_DIR=/home/${user}/runtime XDG_DATA_HOME=/home/${user}/.local/share XDG_CACHE_HOME=/home/${user}/.cache XDG_CONFIG_HOME=/home/${user}/.config ${command}`,
  );
}

function prepareUser(user: string,): void {
  if (shell(`id ${user}`,).status !== 0) must(`useradd --create-home --shell /bin/bash ${user}`);
  for (const folder of [`/home/${user}/runtime`, `/home/${user}/.local/share`, `/home/${user}/.cache`, `/home/${user}/.config`,]) {
    mkdirSync(folder, { recursive: true, },);
  }
  chmodSync(`/home/${user}/runtime`, 0o700,);
  must(`chown -R ${user}:${user} /home/${user}`);
}

function markerOf(user: string,): string {
  const result = runAs(user, `cat /home/${user}/.local/share/flatpak/app/dev.monochromatic.musicplayer/current/active/files/bin/marker`,);
  return result.out.trim();
}

function remoteConfigOf(user: string,): string {
  return runAs(user, `cat /home/${user}/.local/share/flatpak/repo/config`,).out;
}

function originOf(user: string,): string {
  const result = runAs(user, `flatpak info --user --show-origin dev.monochromatic.musicplayer`,);
  return result.out.trim();
}

function makeKeys(): { readonly fingerprint: string; readonly wrongFingerprint: string; } {
  const goodHome = join(ROOT, 'gnupg-a',);
  const wrongHome = join(ROOT, 'gnupg-b',);
  mkdirSync(goodHome, { recursive: true, mode: 0o700, },);
  mkdirSync(wrongHome, { recursive: true, mode: 0o700, },);
  must(`GNUPGHOME=${goodHome} gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Trial Flatpak Release A <a@example.invalid>' rsa2048 sign never`);
  const fingerprint = must(`GNUPGHOME=${goodHome} gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}'`).trim();
  must(`GNUPGHOME=${goodHome} gpg --batch --armor --export-secret-keys ${fingerprint} > ${ROOT}/key-a.asc`);
  must(`GNUPGHOME=${goodHome} gpg --batch --armor --export ${fingerprint} > ${ROOT}/pub-a.asc`);
  must(`GNUPGHOME=${wrongHome} gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Trial Flatpak Wrong B <b@example.invalid>' rsa2048 sign never`);
  const wrongFingerprint = must(`GNUPGHOME=${wrongHome} gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/{print $10; exit}'`).trim();
  must(`GNUPGHOME=${wrongHome} gpg --batch --armor --export-secret-keys ${wrongFingerprint} > ${ROOT}/key-b.asc`);
  return { fingerprint, wrongFingerprint, };
}

function makeBundle({
  version,
  fingerprint,
  signed,
  gpgHome,
}: {
  readonly version: number;
  readonly fingerprint?: string;
  readonly signed: boolean;
  readonly gpgHome?: string;
}): string {
  const dir = join(ROOT, `source-${String(version,)}`,);
  const repo = join(ROOT, `app-${String(version,)}`,);
  const bundle = join(ROOT, `v${String(version,)}.flatpak`,);
  rmSync(dir, { recursive: true, force: true, },);
  rmSync(repo, { recursive: true, force: true, },);
  mkdirSync(join(dir, 'files/bin',), { recursive: true, },);
  mkdirSync(join(dir, 'files/share/doc',), { recursive: true, },);
  writeFileSync(join(dir, 'files/bin/marker',), `${String(version,)}\n`,);
  chmodSync(join(dir, 'files/bin/marker',), 0o755,);
  writeFileSync(join(dir, 'files/share/doc/version.txt',), `version ${String(version,)}\n`,);
  writeFileSync(join(dir, 'metadata',), '[Application]\nname=dev.monochromatic.musicplayer\n',);
  must(`flatpak build-finish --command=marker --runtime=org.freedesktop.Platform/x86_64/26.08 --sdk=org.freedesktop.Sdk/x86_64/26.08 ${dir}`);
  must(`ostree --repo=${repo} init --mode=archive`);
  const signArguments = signed && fingerprint !== undefined && gpgHome !== undefined
    ? `--gpg-sign=${fingerprint} --gpg-homedir=${gpgHome}`
    : '';
  const signHome = signed && gpgHome !== undefined ? `GNUPGHOME=${gpgHome}` : '';
  must(`${signHome} flatpak build-export --arch=x86_64 --subject="Trial version ${String(version,)}" ${signArguments} ${repo} ${dir} stable`);
  must(`flatpak build-bundle --repo-url=${BASE_URL}/repo/ --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo --gpg-keys=${ROOT}/pub-a.asc ${repo} ${bundle} dev.monochromatic.musicplayer stable`);
  chmodSync(bundle, 0o644,);
  return bundle;
}

function publish(version: number, keyFile: string, token = TOKEN,): Run {
  const env = {
    RUNNER_TEMP: join(ROOT, 'work',),
    FLATPAK_BUNDLE: join(ROOT, `v${String(version,)}.flatpak`,),
    VERSION: String(version,),
    FLATPAK_REPOSITORY_URL: BASE_URL,
    FLATPAK_WRITE_TOKEN: token,
    FLATPAK_GPG_PRIVATE_KEY: readFileSync(keyFile, 'utf8',),
  };
  return shell(`node ${PUBLISH_PROGRAM}`, env,);
}

function startServer(): ReturnType<typeof spawn> {
  mkdirSync(WWW, { recursive: true, },);
  const script = `
const http = require('node:http');
const fs = require('node:fs');
const path = require('node:path');
const root = ${JSON.stringify(WWW,)};
const token = ${JSON.stringify(TOKEN,)};
const lockFile = ${JSON.stringify(join(ROOT, 'locked',),)};
const logFile = ${JSON.stringify(join(ROOT, 'http.log',),)};
function authorized(request) {
  const header = request.headers.authorization ?? '';
  if (!header.startsWith('Basic ')) return false;
  const decoded = Buffer.from(header.slice(6), 'base64').toString('utf8');
  const password = decoded.includes(':') ? decoded.slice(decoded.indexOf(':') + 1) : decoded;
  return password === token;
}
const server = http.createServer((request, response) => {
  const chunks = [];
  request.on('data', (chunk) => chunks.push(chunk));
  request.on('end', () => {
    let key = '';
    try { key = decodeURIComponent(new URL(request.url, 'http://x').pathname.slice(1)); } catch {}
    const safe = key !== '' && !key.split('/').some((part) => part === '' || part === '.' || part === '..');
    fs.appendFileSync(logFile, request.method + ' ' + key + ' ' + (safe ? 'ok' : 'bad') + '\\n');
    if (!safe) { response.writeHead(404); response.end(); return; }
    if (request.method === 'PUT') {
      if (fs.existsSync(lockFile)) { response.writeHead(503); response.end('locked'); return; }
      if (!authorized(request)) { response.writeHead(401); response.end('unauthorized'); return; }
      const body = Buffer.concat(chunks);
      if (body.length === 0) { response.writeHead(400); response.end('empty'); return; }
      const target = path.join(root, key);
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, body);
      response.writeHead(200); response.end(); return;
    }
    if (request.method === 'GET' || request.method === 'HEAD') {
      const target = path.join(root, key);
      if (!fs.existsSync(target) || !fs.statSync(target).isFile()) { response.writeHead(404); response.end(); return; }
      const size = fs.statSync(target).size;
      response.writeHead(200, { 'content-type': 'application/octet-stream', 'content-length': String(size), 'cache-control': 'no-store' });
      if (request.method === 'HEAD') { response.end(); return; }
      response.end(fs.readFileSync(target)); return;
    }
    response.writeHead(405); response.end();
  });
});
server.listen(8788, '127.0.0.1');
`;
  const log = join(ROOT, 'server.log',);
  writeFileSync(log, '',);
  return spawn(process.execPath, ['-e', script,], { detached: true, stdio: ['ignore', 'ignore', 'ignore',], },);
}

async function waitForServer(): Promise<void> {
  for (let attempt = 0; attempt < 100; attempt += 1) {
    try {
      await fetch(`${BASE_URL}/music-player.flatpakrepo`,);
      return;
    }
    catch {
      await new Promise((resolve) => setTimeout(resolve, 100,),);
    }
  }
  throw new Error('local server did not answer',);
}

function stopServer(child: ReturnType<typeof spawn> | null,): void {
  if (child?.pid !== undefined) {
    try { process.kill(-child.pid, 'SIGTERM',); } catch {}
  }
}

function installedRemoteSection(config: string, remoteName: string,): string {
  const start = config.indexOf(`[remote "${remoteName}"]`,);
  if (start < 0) return '';
  const next = config.indexOf('\n[', start + 1,);
  return (next < 0 ? config.slice(start,) : config.slice(start, next,)).trim();
}

function assertContains(text: string, needle: string, what: string,): void {
  if (!text.includes(needle,)) throw new Error(`${what} did not contain ${JSON.stringify(needle,)}:\n${text}`,);
}

async function main(): Promise<void> {
  if (process.getuid?.() !== 0) {
    const result = spawnSync('sudo', ['--non-interactive', 'env', `PATH=${process.env.PATH ?? ''}`, process.execPath, join(process.cwd(), 'doc/planning/music-player-desktop-the-flatpak-repository-of-our-own-evidence/scripts/trial-single-flatpak-file-updates-itself.ts',),], { stdio: 'inherit', },);
    process.exit(result.status ?? 1,);
  }
  rmSync(ROOT, { recursive: true, force: true, },);
  mkdirSync(ROOT, { recursive: true, },);
  chmodSync(ROOT, 0o755,);
  const server = startServer();
  let failed = false;
  process.on('exit', () => {
    stopServer(server,);
    if (failed) process.stdout.write('TRIAL-ERROR status=1\n',);
  },);
  try {
    step('install-tools');
    must('DEBIAN_FRONTEND=noninteractive apt-get update -qq');
    must('DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends flatpak ostree gnupg ca-certificates sudo');
    report(`versions flatpak=${must('flatpak --version').trim()} ostree=${must('ostree --version').split("\\n")[0]?.trim() ?? ''}`);
    step('keys');
    const { fingerprint, } = makeKeys();
    // The release step compares the secret against the committed public key file; this throwaway run puts its
    // throwaway public half there, on the disposable machine only.
    writeFileSync(PUBLIC_KEY_PATH, readFileSync(join(ROOT, 'pub-a.asc',), 'utf8',),);
    const gpgHome = join(ROOT, 'gnupg-a',);
    step('bundles');
    const bundles: Record<number, string> = {};
    for (const version of [1, 2, 3, 4, 5,]) {
      bundles[version] = makeBundle({ version, fingerprint, signed: true, gpgHome, },);
    }
    const unsignedBundle = makeBundle({ version: 0, signed: false, },);
    for (const user of ['signed', 'offline', 'existing', 'unsigned',]) prepareUser(user,);
    await waitForServer();

    step('publish-wrong-key');
    const wrongPublish = publish(1, join(ROOT, 'key-b.asc',),);
    if (wrongPublish.status === 0) throw new Error('publish with the wrong key succeeded',);
    assertContains(wrongPublish.out + wrongPublish.err, `Renew ${PUBLIC_KEY_PATH}`, 'wrong-key refusal',);
    assertContains(wrongPublish.out + wrongPublish.err, 'Nothing was uploaded.', 'wrong-key refusal',);
    const wrongKeyRepositoryDirectory = join(WWW, 'repo',);
    if (existsSync(wrongKeyRepositoryDirectory,)) throw new Error('wrong-key publish wrote repository files',);
    report(`wrong-key status=${String(wrongPublish.status,)} message=${(wrongPublish.out + wrongPublish.err).trim().split('\n').at(-1) ?? ''}`);

    step('publish-v1');
    const publish1 = publish(1, join(ROOT, 'key-a.asc',),);
    if (publish1.status !== 0) throw new Error(`publish v1 failed:\n${publish1.out}\n${publish1.err}`,);
    assertContains(readFileSync(join(WWW, 'music-player.flatpakrepo',), 'utf8',), 'GPGKey=', 'published flatpakrepo',);
    report(`publish-v1 ${publish1.out.trim().split('\n').at(-1) ?? ''}`);

    step('install-unsigned-probe');
    const unsignedInstall = runAs('unsigned', `flatpak install --user --noninteractive --no-deps ${unsignedBundle}`,);
    if (unsignedInstall.status === 0) throw new Error('unsigned bundle with embedded key was accepted',);
    report(`unsigned-bundle status=${String(unsignedInstall.status,)} says=${(unsignedInstall.out + unsignedInstall.err).trim().split('\n').slice(-2,).join(' | ')}`);

    step('install-signed-v1');
    const install1 = runAs('signed', `flatpak install --user --noninteractive --no-deps ${bundles[1]}`,);
    if (install1.status !== 0) throw new Error(`signed v1 install failed:\n${install1.out}\n${install1.err}`,);
    if (markerOf('signed',) !== '1') throw new Error('signed client is not at version 1',);
    const signedConfig = remoteConfigOf('signed',);
    const signedOrigin = originOf('signed',);
    if (!signedOrigin.includes(EXPECTED_REMOTE_CONFIG,)) throw new Error(`signed file origin is not ${EXPECTED_REMOTE_CONFIG}: ${signedOrigin}`,);
    report(`signed-install status=0 marker=1 origin=${signedOrigin.split('\n').at(-1) ?? ''}`);
    report(`signed-remote-config:\n${installedRemoteSection(signedConfig, EXPECTED_REMOTE_CONFIG,)}`);
    if (!installedRemoteSection(signedConfig, EXPECTED_REMOTE_CONFIG,).includes('gpg-verify=true')) throw new Error('signed remote does not check signatures',);
    const gpgList = runAs('signed', `ostree --repo=/home/signed/.local/share/flatpak/repo remote gpg-list-keys ${EXPECTED_REMOTE_CONFIG}`,);
    report(`signed-remote-keys ${gpgList.out.trim().replaceAll('\n', ' | ',)}`);

    step('publish-v2-update');
    const publish2 = publish(2, join(ROOT, 'key-a.asc',),);
    if (publish2.status !== 0) throw new Error(`publish v2 failed:\n${publish2.out}\n${publish2.err}`,);
    const update2 = runAs('signed', 'flatpak update --user --noninteractive --no-deps',);
    if (update2.status !== 0) throw new Error(`signed update v2 failed:\n${update2.out}\n${update2.err}`,);
    if (markerOf('signed',) !== '2') throw new Error('signed client did not update to version 2',);
    report(`signed-update-to-2 status=0 marker=2 says=${(update2.out.trim().split('\n').at(-1) ?? '')}`);

    step('offline-install');
    stopServer(server,);
    await new Promise((resolve) => setTimeout(resolve, 200,),);
    const offlineInstall = runAs('offline', `flatpak install --user --noninteractive --no-deps ${bundles[1]}`,);
    if (offlineInstall.status !== 0) throw new Error(`offline v1 install failed:\n${offlineInstall.out}\n${offlineInstall.err}`,);
    if (markerOf('offline',) !== '1') throw new Error('offline client is not at version 1',);
    const offlineOrigin = originOf('offline',);
    report(`offline-install status=0 marker=1 origin=${offlineOrigin.split('\n').at(-1) ?? ''} says=${(offlineInstall.out.trim().split('\n').slice(-2,).join(' | '))}`);
    const offlineUpdate = runAs('offline', 'flatpak update --user --noninteractive --no-deps',);
    report(`offline-update status=${String(offlineUpdate.status,)} marker=${markerOf('offline',)} says=${(offlineUpdate.out + offlineUpdate.err).trim().split('\n').slice(-2,).join(' | ')}`);

    step('restart-server-offline-update');
    const server2 = startServer();
    await waitForServer();
    const offlineUpdate2 = runAs('offline', 'flatpak update --user --noninteractive --no-deps',);
    if (offlineUpdate2.status !== 0) throw new Error(`offline update after server returned failed:\n${offlineUpdate2.out}\n${offlineUpdate2.err}`,);
    if (markerOf('offline',) !== '2') throw new Error('offline client did not update to version 2 after server returned',);
    report(`offline-update-after-server status=0 marker=2`);

    step('publish-v3');
    const publish3 = publish(3, join(ROOT, 'key-a.asc',),);
    if (publish3.status !== 0) throw new Error(`publish v3 failed:\n${publish3.out}\n${publish3.err}`,);
    step('install-from-flatpakref');
    const refInstall = runAs('existing', `flatpak install --user --noninteractive --no-deps --from ${BASE_URL}/music-player.flatpakref`,);
    if (refInstall.status !== 0) throw new Error(`flatpakref install failed:\n${refInstall.out}\n${refInstall.err}`,);
    if (markerOf('existing',) !== '3') throw new Error('existing client is not at version 3',);
    const existingOriginBefore = originOf('existing',);
    report(`ref-install status=0 marker=3 origin=${existingOriginBefore.split('\n').at(-1) ?? ''}`);

    step('publish-v4-bundle-over-existing');
    const publish4 = publish(4, join(ROOT, 'key-a.asc',),);
    if (publish4.status !== 0) throw new Error(`publish v4 failed:\n${publish4.out}\n${publish4.err}`,);
    const bundleOver = runAs('existing', `flatpak install --user --noninteractive --no-deps ${bundles[4]}`,);
    if (bundleOver.status !== 0) throw new Error(`bundle v4 over flatpakref install failed:\n${bundleOver.out}\n${bundleOver.err}`,);
    if (markerOf('existing',) !== '4') throw new Error('existing client is not at version 4',);
    const existingOriginAfter = originOf('existing',);
    report(`bundle-over-existing status=0 marker=4 origin=${existingOriginAfter.split('\n').at(-1) ?? ''}`);

    step('publish-v5-update-existing');
    const publish5 = publish(5, join(ROOT, 'key-a.asc',),);
    if (publish5.status !== 0) throw new Error(`publish v5 failed:\n${publish5.out}\n${publish5.err}`,);
    const update5 = runAs('existing', 'flatpak update --user --noninteractive --no-deps',);
    if (update5.status !== 0) throw new Error(`existing update v5 failed:\n${update5.out}\n${update5.err}`,);
    if (markerOf('existing',) !== '5') throw new Error('existing client did not update to version 5',);
    report(`existing-update-to-5 status=0 marker=5`);

    const requests = readFileSync(join(ROOT, 'http.log',), 'utf8',).split('\n',).filter((line) => line !== '');
    report(`http-requests=${String(requests.length,)} puts=${String(requests.filter((line) => line.startsWith('PUT ',)).length,)}`);
    const seconds = Math.floor(process.uptime(),);
    process.stdout.write(`TRIAL_SECONDS=${String(seconds,)}\n`,);
    step('TRIAL-DONE status=0');
    stopServer(server,);
    stopServer(server2,);
  }
  catch (error) {
    failed = true;
    process.stderr.write(`${String(error)}\n`,);
    process.exitCode = 1;
  }
  finally {
    stopServer(server,);
    try { rmSync(join(ROOT, 'locked',), { force: true, },); } catch {}
  }
}

await main();
