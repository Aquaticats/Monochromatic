/**
 A stand-in for today's `mvm` program, written into a disposable checkout by the Rust tests of
 `package/mvm/cli-rust`.

 It is a stand-in, not a real `mvm`: it reports the raw command line, standard input, working
 folder, selected environment variables and process number, or waits for one SIGINT and logs it.
 */

const fs = require('node:fs');

const mode = process.env.MVM_FIXTURE_MODE ?? 'report';

if (mode === 'signal') {
  const log = process.env.MVM_FIXTURE_LOG;
  fs.appendFileSync(log, 'started\n');
  let count = 0;
  process.on('SIGINT', () => {
    count += 1;
    fs.appendFileSync(log, `signal ${String(count)}\n`);
    setTimeout(() => process.exit(0), 100);
  });
  process.stdout.write(`ready ${String(process.pid)}\n`);
  setInterval(() => {}, 1000);
}
else {
  const raw = fs.readFileSync('/proc/self/cmdline');
  const parts = raw.toString('latin1').split('\0');
  const argumentsList = parts.slice(2, -1);
  const lines = [];
  for (const argument of argumentsList) {
    lines.push(`arg=${Buffer.from(argument, 'latin1').toString('hex')}`);
  }
  const input = fs.readFileSync(0);
  lines.push(`stdin=${input.toString('hex')}`);
  lines.push(`cwd=${process.cwd()}`);
  lines.push(`marker=${process.env.MVM_FIXTURE_MARKER ?? ''}`);
  lines.push(`path=${process.env.MVM_CAPTURE_PATH === '1' ? (process.env.PATH ?? '') : ''}`);
  lines.push(`pid=${String(process.pid)}`);
  process.stdout.write(`${lines.join('\n')}\n`);
  const errorHex = process.env.MVM_FIXTURE_STDERR_HEX ?? '';
  if (errorHex !== '') {
    process.stderr.write(Buffer.from(errorHex, 'hex'));
  }
  const code = process.env.MVM_FIXTURE_EXIT_CODE;
  if (code !== undefined) {
    process.exitCode = Number(code);
  }
}
