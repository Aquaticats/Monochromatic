//! What:
//!     The JavaScript Podman stand-in both programs start in the comparison tests.
//! Why:
//!     The script answers `ps`,
//!     `create`,
//!     `start` and `rm` over one written state and call log.

/// The stand-in's JavaScript source,
/// written into each sandbox.
pub(super) fn stand_in_source() -> &'static str {
    return r#"const fs = require('node:fs');
const path = require('node:path');
const dir = process.env.MVM_FAKE_PODMAN_DIR;
const mode = process.env.MVM_FAKE_PODMAN_MODE || 'ok';
const args = process.argv.slice(2);
fs.appendFileSync(path.join(dir, 'calls.jsonl'), JSON.stringify(args) + '\n');
const stateFile = path.join(dir, 'state.json');
let state = { containers: [] };
try { state = JSON.parse(fs.readFileSync(stateFile, 'utf8')); } catch {}
function save() { fs.writeFileSync(stateFile, JSON.stringify(state)); }
function sleep(ms) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms); }
function hold(name) {
  fs.writeFileSync(path.join(dir, name), '');
  while (true) { sleep(50); }
}
function listed() {
  const filters = [];
  for (let i = 0; i < args.length - 1; i += 1) if (args[i] === '--filter') filters.push(args[i + 1]);
  return state.containers.filter((c) => filters.every((f) => {
    if (f === 'label=mvm=true') return c.Labels && c.Labels.mvm === 'true';
    if (f.startsWith('ancestor=')) return c.Image === f.slice('ancestor='.length);
    return true;
  }));
}
if (args[0] === 'ps') {
  if (mode === 'ps-fail') { process.stderr.write('Error: ps broken\n'); process.exit(125); }
  if (mode === 'concurrent') {
    const until = Date.now() + 10000;
    while (Date.now() < until) {
      const text = fs.readFileSync(path.join(dir, 'calls.jsonl'), 'utf8');
      if (text.split('\n').filter((l) => l.startsWith('["ps"')).length >= 2) break;
      sleep(5);
    }
  }
  if (mode === 'hold-ps') hold('holding-ps');
  process.stdout.write(JSON.stringify(listed()) + '\n');
  process.exit(0);
}
if (args[0] === 'create') {
  const name = args[args.indexOf('--name') + 1];
  if (mode === 'create-fail') { process.stderr.write('Error: no space left on device\n'); process.exit(125); }
  if (mode === 'create-kill') { process.stdout.write('partial answer\n'); process.kill(process.pid, 'SIGKILL'); }
  if (mode === 'hold-create') hold('holding-create');
  let lock = null;
  if (mode === 'concurrent') {
    const lockFile = path.join(dir, 'create.lock');
    const until = Date.now() + 10000;
    while (lock === null && Date.now() < until) {
      try { lock = fs.openSync(lockFile, 'wx'); }
      catch { sleep(5); }
    }
    try { state = JSON.parse(fs.readFileSync(stateFile, 'utf8')); } catch {}
  }
  if (state.containers.some((c) => c.Names.includes(name))) {
    if (lock !== null) { fs.closeSync(lock); fs.unlinkSync(path.join(dir, 'create.lock')); }
    process.stderr.write('Error: container name "' + name + '" already exists\n');
    process.exit(125);
  }
  const labels = {};
  for (let i = 0; i < args.length - 1; i += 1) if (args[i] === '--label') {
    const word = args[i + 1];
    const eq = word.indexOf('=');
    if (eq > 0) labels[word.slice(0, eq)] = word.slice(eq + 1);
  }
  const image = args[args.length - 2];
  state.containers.push({ Image: image, Labels: labels, Names: [name], State: 'created' });
  save();
  if (lock !== null) { fs.closeSync(lock); fs.unlinkSync(path.join(dir, 'create.lock')); }
  process.stdout.write('container-id\n');
  process.exit(0);
}
if (args[0] === 'start') {
  const name = args[1];
  if (mode === 'start-fail') { process.stderr.write('Error: start broke\n'); process.exit(125); }
  if (mode === 'hold-start') hold('holding-start');
  const found = state.containers.find((c) => c.Names.includes(name));
  if (found) found.State = 'running';
  save();
  if (mode === 'hold-start-after') hold('holding-start');
  process.exit(0);
}
if (args[0] === 'rm') {
  const name = args[args.length - 1];
  state.containers = state.containers.filter((c) => !c.Names.includes(name));
  save();
  process.exit(0);
}
process.exit(0);
"#;
}
