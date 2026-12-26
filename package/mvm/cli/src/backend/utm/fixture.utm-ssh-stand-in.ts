/**
 Stand-in for `ssh` and for the Mac's programs used by the UTM backend tests: a
 kept connection named by `ControlPath`, `sh -c` scripts run against a throwaway
 home with stand-in `utmctl`, `open`, `plutil`, `hdiutil` and `launchctl` on
 `PATH`. Nothing here is a capture of OpenSSH or of UTM; no claim about real
 behaviour rests on it.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  appendFile,
  mkdir,
  readFile,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_DIR
  ?? '';

/**
 Milliseconds a silent host never answers.
 */
const SILENT_HOLD_MS = 86_400_000;

/**
 Options taking the following word.
 */
const OPTIONS_WITH_VALUE = new Set([
  '-E',
  '-F',
  '-i',
  '-l',
  '-o',
  '-O',
  '-p',
  '-W',
],);

/**
 Writes one client message.
 */
async function writeMessage({
  message,
  messagesFile,
}: {
  readonly message: string;
  readonly messagesFile: string;
},): Promise<void> {
  if (messagesFile !== '')
    await appendFile(
      messagesFile,
      `${message}\n`,
    );
}

/**
 Whether a path stands there.
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch {
    return false;
  }
}

//region Stand-in programs

/**
 Writes the fake Mac programs into a folder.
 */
async function ensureStandInBin(): Promise<string> {
  /**
   Folder holding stand-in programs.
   */
  const bin = join(
    state,
    'bin',
  );
  await mkdir(bin, { recursive: true, },);
  /**
   The utmctl stand-in: reads state/utm.json, logs calls, honours silent mode.
   */
  const utmctl = `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const state = process.env.MVM_FAKE_SSH_STATE
const args = process.argv.slice(2)
fs.appendFileSync(path.join(state, 'utmctl-calls.jsonl'), JSON.stringify({ alias: process.env.MVM_FAKE_HOST_ALIAS, args }) + '\\n')
const file = path.join(state, 'utm.json')
const world = JSON.parse(fs.readFileSync(file, 'utf8'))
if (world.silent) { setTimeout(() => {}, 300000) } else {
  const rows = world.rows ?? []
  const cmd = args[0]
  if (cmd === 'list') {
    let text = 'UUID                                 Status   Name\\n'
    for (const row of rows) text += row.uuid + ' ' + row.status + ' ' + row.name + '\\n'
    process.stdout.write(text)
  } else if (cmd === 'stop') {
    const row = rows.find((r) => r.uuid === args[1])
    if (!row) { process.stderr.write('no such machine\\n'); process.exitCode = 1 } else {
      row.status = 'stopped'
      fs.writeFileSync(file, JSON.stringify(world))
    }
  } else if (cmd === 'delete') {
    const at = rows.findIndex((r) => r.uuid === args[1])
    if (world.failDelete) { process.stderr.write('delete refused by stand-in\\n'); process.exitCode = 1 } else if (at === -1) { process.stderr.write('no such machine\\n'); process.exitCode = 1 } else {
      rows.splice(at, 1)
      fs.writeFileSync(file, JSON.stringify(world))
    }
  } else if (cmd === 'ip-address') {
    process.stdout.write('started, 192.0.2.10\\n')
  }
}
`;
  await writeFile(
    join(bin, 'utmctl',),
    utmctl,
    { mode: 0o755, },
  );
  await writeFile(
    join(bin, 'open',),
    '#!/bin/sh\nexit 0\n',
    { mode: 0o755, },
  );
  await writeFile(
    join(bin, 'plutil',),
    '#!/bin/sh\nexit 0\n',
    { mode: 0o755, },
  );
  await writeFile(
    join(bin, 'hdiutil',),
    '#!/bin/sh\nexit 0\n',
    { mode: 0o755, },
  );
  // launchctl logs each invocation and exits 0.
  await writeFile(
    join(bin, 'launchctl',),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'launchctl-calls.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n')
`,
    { mode: 0o755, },
  );
  // ps prints one fixed start time; liveness is checked with ps and kill -0
  // in the scripts that record and end processes.
  await writeFile(
    join(bin, 'ps',),
    "#!/bin/sh\necho 'Thu Dec 25 21:00:00 2026'\n",
    { mode: 0o755, },
  );
  // vm_stat prints a Mac's page counters with plenty of memory programs could have.
  await writeFile(
    join(bin, 'vm_stat',),
    "#!/bin/sh\nprintf 'Mach Virtual Memory Statistics: (page size of 16384 bytes)\\nPages free: 1000000.\\nPages inactive: 1000000.\\nPages speculative: 100000.\\nPages wired down: 1000.\\n'\n",
    { mode: 0o755, },
  );
  // cp drops macOS's -c flag and copies the rest with the system cp.
  await writeFile(
    join(bin, 'cp',),
    `#!/usr/bin/env node
const { spawnSync } = require('node:child_process')
const args = process.argv.slice(2).filter((arg) => arg !== '-c')
const result = spawnSync('/bin/cp', args, { stdio: 'inherit' })
process.exitCode = result.status ?? 1
`,
    { mode: 0o755, },
  );
  // swiftc writes an executable stand-in helper that logs its calls, reids a
  // bundle and appends a lease for the machine's hardware address.
  await writeFile(
    join(bin, 'swiftc',),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
const out = args[args.indexOf('-o') + 1]
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'swiftc-calls.jsonl'), JSON.stringify(args) + '\\n')
const helper = \`#!/bin/sh
state="$MVM_FAKE_SSH_STATE"
printf '%s\\\\n' "$*" >> "$state/helper-calls.jsonl"
case "$1" in
  reid)
    echo "UUID $3"
    printf 'reid\\n' >> "$2/config.plist"
    mac="$5"
    short=""
    oldIFS=$IFS
    IFS=:
    for o in $mac; do v=$((0x$o)); short="$short$(printf '%x' "$v"):"; done
    IFS=$oldIFS
    short=\\${short%:}
    printf '{\\\\n\\\\tname=%s\\\\n\\\\tip_address=192.0.2.20\\\\n\\\\thw_address=1,%s\\\\n\\\\tidentifier=1,%s\\\\n\\\\tlease=0x1\\\\n}\\\\n' "$4" "$short" "$short" >> "$state/leases"
    ;;
  run)
    echo STARTED
    trap 'echo STOPPED; exit 0' TERM
    i=0
    while [ "$i" -lt 200 ]; do sleep 0.1; i=$((i + 1)); done
    exit 0
    ;;
  *) echo unknown >&2; exit 1;;
esac
\`
fs.writeFileSync(out, helper, { mode: 0o755 })
`,
    { mode: 0o755, },
  );
  // codesign logs its call and checks the virtualization entitlement was named.
  await writeFile(
    join(bin, 'codesign',),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'codesign-calls.jsonl'), JSON.stringify(args) + '\\n')
if (!args.includes('--entitlements')) { process.stderr.write('no entitlements named\\n'); process.exitCode = 1 }
`,
    { mode: 0o755, },
  );
  return bin;
}

//endregion Stand-in programs

//region One invocation

/**
 Runs one ssh invocation.

 @returns exit status
 */
async function main(): Promise<number> {
  const argv = process.argv.slice(2,);
  /**
   Collected arguments.
   */
  const collected = {
    controlMaster: '',
    controlPath: '',
    messagesFile: '',
    operation: '',
    remoteWords: [] as string[],
  };
  for (let index = 0; index < argv.length; index += 1) {
    /**
     Current word.
     */
    const word = argv[index] ?? '';
    if (word === '-O') {
      index += 1;
      collected.operation = argv[index] ?? '';
      continue;
    }
    if (word === '-E') {
      index += 1;
      collected.messagesFile = argv[index] ?? '';
      continue;
    }
    if (OPTIONS_WITH_VALUE.has(word,)) {
      index += 1;
      if (word === '-o') {
        /**
         Option value.
         */
        const option = argv[index] ?? '';
        if (option.startsWith('ControlMaster=',))
          collected.controlMaster = option.slice('ControlMaster='.length,);
        if (option.startsWith('ControlPath=',))
          collected.controlPath = option.slice('ControlPath='.length,);
      }
      continue;
    }
    if (word.startsWith('-',)) {
      // Options such as -T and -J take no handled value here.
      if (word === '-J')
        index += 1;
      continue;
    }
    collected.remoteWords =
      argv.slice(index,);
    break;
  }
  /**
   Destination alias.
   */
  const alias = collected.remoteWords[0] ?? '';
  if (collected.operation !== '') {
    if (collected.operation === 'check') {
      if ((collected.controlPath !== '') && await pathStands(collected.controlPath,))
        return 0;
      await writeMessage({
        message: `Control socket connect(${collected.controlPath}): No such file or directory`,
        messagesFile: collected.messagesFile,
      },);
      return 255;
    }
    if ((collected.operation === 'exit') || (collected.operation === 'stop')) {
      if ((collected.controlPath !== '') && await pathStands(collected.controlPath,)) {
        try {
          await unlink(collected.controlPath,);
        }
        catch {
          // The socket was already gone.
        }
      }
      return 0;
    }
    return 255;
  }
  /**
   Whether this call travels a kept connection that must already stand.
   */
  const keptOnly = (collected.controlPath !== '') && (collected.controlPath !== 'none')
    && (collected.controlMaster === 'no');
  if (keptOnly && (!await pathStands(collected.controlPath,))) {
    await writeMessage({
      message: `Control socket connect(${collected.controlPath}): No such file or directory`,
      messagesFile: collected.messagesFile,
    },);
    return 255;
  }
  if ((collected.controlPath !== '') && (collected.controlPath !== 'none')
    && (collected.controlMaster === 'auto') && (!await pathStands(collected.controlPath,))) {
    await writeFile(
      collected.controlPath,
      alias,
    );
  }
  await appendFile(
    join(state, 'calls.jsonl',),
    `${JSON.stringify({
      alias,
      remoteWords: collected.remoteWords.slice(1,),
    },)}\n`,
  );
  /**
   Alias world's mode.
   */
  const world = await (async function readWorld(): Promise<{ mode?: string; }> {
    try {
      const parsed: unknown = JSON.parse(await readFile(
        join(
          state,
          `${alias}.json`,
        ),
        'utf8',
      ),);
      return ((typeof parsed) === 'object') && (parsed !== null) ? parsed as { mode?: string; } : {};
    }
    catch {
      return {};
    }
  })();
  if (world.mode === 'silent') {
    await delay(SILENT_HOLD_MS,);
    return 0;
  }
  /**
   Alias's throwaway home.
   */
  const home = join(
    state,
    alias,
    'home',
  );
  await mkdir(home, { recursive: true, },);
  /**
   Join of the remote words after the alias.
   */
  const remote = collected.remoteWords.slice(1,);
  if ((remote[0] === 'sh') && (remote[1] === '-c')) {
    /**
     Joined script words.
     */
    const joined = remote.slice(2,)
      .join(' ',);
    /**
     Unquoted script.
     */
    const script = (joined.startsWith("'") && joined.endsWith("'"))
      ? joined.slice(1, -1,)
        .replaceAll(
          String.raw`'\''`,
          "'",
        )
      : joined;
    /**
     Stand-in programs folder.
     */
    const bin = await ensureStandInBin();
    const child = spawn(
      '/bin/sh',
      [
        '-c',
        script,
      ],
      {
        env: {
          HOME: home,
          MVM_FAKE_HOST_ALIAS: alias,
          MVM_FAKE_SSH_STATE: state,
          PATH: `${bin}:${dirname(process.execPath,)}:/usr/bin:/bin`,
        },
        stdio: [
          'ignore',
          'pipe',
          'pipe',
        ],
      },
    );
    /**
     Output pieces.
     */
    const out: Buffer[] = [];
    /**
     Error pieces.
     */
    const err: Buffer[] = [];
    child.stdout.on('data', (piece: Buffer,) => out.push(piece,),);
    child.stderr.on('data', (piece: Buffer,) => err.push(piece,),);
    /**
     Process completion.
     */
    const ended = Promise.withResolvers<number>();
    child.once('close', (code: unknown,) => ended.resolve((typeof code) === 'number' ? code : 1,),);
    const status = await ended.promise;
    process.stdout.write(Buffer.concat(out,),);
    process.stderr.write(Buffer.concat(err,),);
    return status;
  }
  return 0;
}

process.exitCode = await main();

//endregion One invocation
