/** Build the Linux archive, then re-open it for the offline client tests. */
import { strict as assert } from 'node:assert';
import { execFileSync } from 'node:child_process';
import { copyFileSync, cpSync, mkdirSync, mkdtempSync, readFileSync, symlinkSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

//region Put only the installed files into the release

const archive = '/build/agent-wall-linux-x86_64.tar.gz';
const adapters = 'lib/agent-wall/hosts';

function pack(env: NodeJS.ProcessEnv) {
  const stage = mkdtempSync('/build/package-');
  const root = join(stage, 'agent-wall');
  const hosts = join(root, adapters);
  mkdirSync(join(root, 'bin'), { recursive: true });
  copyFileSync('/build/release/aw', join(root, 'bin/aw'));
  for (const source of ['LICENSES', 'asset/readme'])
    cpSync(source, join(root, source), { recursive: true });
  const readme = readFileSync('README.md', 'utf8').split('## Isolated verification')[0];
  writeFileSync(join(root, 'README.md'), readme);
  for (const source of [
    'README.md', 'claude/README.md', 'claude/.claude-plugin/plugin.json', 'claude/hooks/hooks.json',
    'agy/plugin.json', 'agy/hooks.json', 'pi/index.ts', 'codex/hooks.json', 'codex/app-server.ts', 'codex/wake.ts',
  ])
    cpSync(join('hosts', source), join(hosts, source));
  cpSync('/opt/wall/node_modules/ws', join(hosts, 'codex/node_modules/ws'), { recursive: true });
  symlinkSync(adapters, join(root, 'hosts'));
  symlinkSync('../../README.md', join(root, 'lib/agent-wall/README.md'));
  execFileSync('tar', ['--create', '--gzip', '--file', archive, '--directory', stage, 'agent-wall'], { env });
}

//endregion

//region Run the client fixtures beside the actual unpacked adapters

export function unpackRelease(env: NodeJS.ProcessEnv) {
  pack(env);
  const destination = mkdtempSync('/build/verify-');
  execFileSync('tar', ['--extract', '--gzip', '--file', archive, '--directory', destination], { env });
  const root = join(destination, 'agent-wall');
  const hosts = join(root, adapters);
  const bin = join(root, 'bin');
  const version = execFileSync(join(bin, 'aw'), ['--version'], { encoding: 'utf8', env }).trim();
  for (const manifest of ['claude/.claude-plugin/plugin.json', 'agy/plugin.json']) {
    const plugin = JSON.parse(readFileSync(join(hosts, manifest), 'utf8'));
    assert.equal(version, 'aw ' + plugin.version);
  }
  // Test drivers join the extracted tree only after the archive has been closed.
  for (const source of ['claude/test.ts', 'agy/test.ts', 'agy/local-gemini-responses.ts', 'pi/test.ts', 'codex/test.ts'])
    copyFileSync(join('hosts', source), join(hosts, source));
  return { bin, hosts };
}

//endregion
