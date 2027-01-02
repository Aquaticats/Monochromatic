/**
 Stand-in for `ssh` and for the Mac's programs used by the UTM backend tests: a
 kept connection named by `ControlPath`, `sh -c` scripts run against a throwaway
 home with stand-in `utmctl`, `open`, `plutil`, `hdiutil`, `cp` and `launchctl`
 on `PATH`, and the Mac's external drive path mapped to the state folder so the
 drive check passes. Nothing here is a capture of OpenSSH or of UTM; no claim
 about real behaviour rests on it.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  appendFile,
  mkdir,
  mkdtemp,
  readFile,
  rename,
  rm,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { CHANGE_THE_MACHINE_LIST, } from './fixture.one-change-at-a-time-of-the-utm-machine-list.ts';
import {
  nodeProgram,
  STAND_IN_RUNTIME,
} from '../../fixture.stand-in-runtime.ts';

/**
 State directory the stand-in reads its world from.
 */
const state = process.env
  .MVM_FAKE_SSH_DIR
  ?? '';

/**
 Stand-in for the built macOS guest helper, run by the swiftc stand-in's output.
 */
const HELPER_STAND_IN = join(
  import.meta.dirname,
  'fixture.macos-helper-stand-in.ts',
);

/**
 Stand-in for the built Windows guest starter, run by the clang stand-in's output.
 */
const WINDOWS_STARTER_STAND_IN = join(
  import.meta.dirname,
  'fixture.windows-guest-starter-stand-in.ts',
);

/**
 Milliseconds a silent host never answers.
 */
const SILENT_HOLD_MS = 86_400_000;

/**
 Longest a paused call waits for its release file, in milliseconds.
 */
const PAUSE_RELEASE_TIMEOUT_MS = 30_000;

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

 @param path - path to look for

 @returns whether reading it answered
 */
async function pathStands(path: string,): Promise<boolean> {
  try {
    await readFile(path,);
    return true;
  }
  catch (error: unknown) {
    if (!Error.isError(error,))
      throw error;
    return false;
  }
}

//region Stand-in programs

/**
 Writes the fake Mac programs into a folder.

 @param bin - folder that receives the stand-in programs
 */
async function writeStandInPrograms(bin: string,): Promise<void> {
  /**
   The utmctl stand-in: reads state/utm.json, logs calls, honours silent mode,
   world-level failDelete and a row's own failDelete.
   */
  const utmctl = `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
${CHANGE_THE_MACHINE_LIST}
const state = process.env.MVM_FAKE_SSH_STATE
const args = process.argv.slice(2)
fs.appendFileSync(path.join(state, 'utmctl-calls.jsonl'), JSON.stringify({ alias: process.env.MVM_FAKE_HOST_ALIAS, args }) + '\\n')
const file = path.join(state, 'utm.json')
const world = JSON.parse(fs.readFileSync(file, 'utf8'))
if (world.silent) { setTimeout(() => {}, 300000) } else {
  const rows = world.rows ?? []
  const cmd = args[0]
  const uuid = args[1]
  const noSuchMachine = () => { process.stderr.write('no such machine\\n'); process.exitCode = 1 }
  const setStatus = (status) => changeTheMachineList((now) => {
    const row = now.rows.find((r) => r.uuid === uuid)
    if (row) row.status = status
    return row !== undefined
  })
  if (cmd === 'list') {
    let text = 'UUID                                 Status   Name\\n'
    for (const row of rows) text += row.uuid + ' ' + row.status + ' ' + row.name + '\\n'
    process.stdout.write(text)
  } else if (cmd === 'start') {
    if (world.failStart) { process.stderr.write('start refused by stand-in\\n'); process.exitCode = 1 } else if (!setStatus('started')) noSuchMachine()
  } else if (cmd === 'status') {
    const row = rows.find((r) => r.uuid === uuid)
    if (!row) { process.stderr.write('no such machine\\n'); process.exitCode = 1 } else {
      process.stdout.write(row.status + '\\n')
    }
  } else if (cmd === 'stop') {
    if (!setStatus('stopped')) noSuchMachine()
  } else if (cmd === 'delete') {
    const failingRow = rows.find((r) => (r.uuid === uuid) && r.failDelete)
    if (world.failDelete || failingRow) { process.stderr.write('delete refused by stand-in\\n'); process.exitCode = 1 } else if (!changeTheMachineList((now) => {
      const at = now.rows.findIndex((r) => r.uuid === uuid)
      if (at !== -1) now.rows.splice(at, 1)
      return at !== -1
    })) noSuchMachine()
  } else if (cmd === 'ip-address') {
    process.stdout.write((world.address ?? '192.0.2.10') + '\\n')
  }
}
`;
  await writeFile(
    join(
      bin,
      'utmctl',
    ),
    utmctl,
    { mode: 0o755, },
  );
  // open registers the bundle's plist identity in the stand-in list, as UTM does.
  await writeFile(
    join(
      bin,
      'open',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
${CHANGE_THE_MACHINE_LIST}
const args = process.argv.slice(2)
const bundle = args[args.length - 1]
try {
  const plist = fs.readFileSync(path.join(bundle, 'config.plist'), 'utf8')
  const uuid = (plist.match(/<key>UUID<\\/key><string>([^<]+)<\\/string>/) || [])[1]
  const name = (plist.match(/<key>Name<\\/key><string>([^<]+)<\\/string>/) || [])[1]
  if (uuid) {
    changeTheMachineList((now) => {
      if (now.rows.some((r) => r.uuid === uuid)) return false
      now.rows.push({ uuid, status: 'stopped', name: name || 'mvm-base' })
      return true
    })
  }
} catch {}
`,
    { mode: 0o755, },
  );
  await writeFile(
    join(
      bin,
      'plutil',
    ),
    '#!/bin/sh\nexit 0\n',
    { mode: 0o755, },
  );
  // hdiutil makes the requested output file, as makehybrid -o writes its ISO.
  await writeFile(
    join(
      bin,
      'hdiutil',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
const at = args.indexOf('-o')
if (at !== -1 && args[at + 1]) {
  const out = args[at + 1]
  fs.mkdirSync(path.dirname(out), { recursive: true })
  fs.writeFileSync(out, 'iso')
}
`,
    { mode: 0o755, },
  );
  // shasum prints the sha256 the image file holds, as shasum -a 256 does.
  await writeFile(
    join(
      bin,
      'shasum',
    ),
    `#!/usr/bin/env node
const crypto = require('node:crypto')
const fs = require('node:fs')
const args = process.argv.slice(2)
const file = args[args.length - 1]
const hash = crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex')
process.stdout.write(hash + '  ' + file + '\\n')
`,
    { mode: 0o755, },
  );
  // clang builds the qemu-img helper stand-in, which writes the converted disk image.
  await writeFile(
    join(
      bin,
      'clang',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const args = process.argv.slice(2)
const at = args.indexOf('-o')
if (at === -1) process.exit(2)
fs.writeFileSync(args[at + 1], "#!/bin/sh\\nfor last; do :; done\\nmkdir -p \\"$(dirname \\"$last\\")\\"\\nprintf disk > \\"$last\\"\\n", { mode: 0o755 })
`,
    { mode: 0o755, },
  );
  // curl answers Canonical's image and checksum files so the build script runs offline.
  await writeFile(
    join(
      bin,
      'curl',
    ),
    `#!/usr/bin/env node
const crypto = require('node:crypto')
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
const out = args[args.indexOf('-o') + 1]
const url = args[args.length - 1]
fs.mkdirSync(path.dirname(out), { recursive: true })
if (url.endsWith('SHA256SUMS')) {
  const image = path.join(path.dirname(out), 'resolute-server-cloudimg-arm64.img')
  const bytes = fs.existsSync(image) ? fs.readFileSync(image) : Buffer.from('fake-image')
  const hash = crypto.createHash('sha256').update(bytes).digest('hex')
  fs.writeFileSync(out, hash + '  resolute-server-cloudimg-arm64.img\\n')
} else {
  fs.writeFileSync(out, 'fake-image')
}
`,
    { mode: 0o755, },
  );
  // cp ignores macOS's -c clone flag and copies recursively, so a maker script
  // runs on this computer.
  await writeFile(
    join(
      bin,
      'cp',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const args = process.argv.slice(2).filter((word) => (word !== '-c') && (word !== '-R'))
if (args.length >= 2) fs.cpSync(args[args.length - 2], args[args.length - 1], { recursive: true })
`,
    { mode: 0o755, },
  );
  // vm_stat reports 8 GiB of free and inactive pages, so the half-memory check
  // accepts a machine of a couple of gibibytes.
  await writeFile(
    join(
      bin,
      'vm_stat',
    ),
    `#!/usr/bin/env node
process.stdout.write('Mach Virtual Memory Statistics: (page size of 16384 bytes)\\nPages free: 262144.\\nPages inactive: 262144.\\nPages speculative: 0.\\n')
`,
    { mode: 0o755, },
  );
  // stat answers the Mac's BSD `stat -f %z <file>` with the file's byte size.
  await writeFile(
    join(
      bin,
      'stat',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const args = process.argv.slice(2)
const file = args[args.length - 1]
if (args[0] === '-f' && args[1] === '%z' && file) {
  process.stdout.write(String(fs.statSync(file).size) + '\\n')
} else {
  process.exit(2)
}
`,
    { mode: 0o755, },
  );
  // date answers the Mac clock and the Mac time zone from state/date.json.
  await writeFile(
    join(
      bin,
      'date',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const state = process.env.MVM_FAKE_SSH_STATE
let world = {}
try { world = JSON.parse(fs.readFileSync(path.join(state, 'date.json'), 'utf8')) } catch {}
const args = process.argv.slice(2)
if (args[0] === '+%s') {
  const seconds = world.epochSeconds ?? Math.floor(Date.now() / 1000)
  process.stdout.write(String(seconds) + '\\n')
  process.exit(0)
}
if (args[0] === '-r') {
  const epoch = Number(args[1])
  const offset = world.offsetSeconds ?? 0
  const at = new Date((epoch + offset) * 1000)
  const pad = (n) => String(n).padStart(2, '0')
  process.stdout.write(pad(at.getUTCMonth() + 1) + ' ' + pad(at.getUTCDate()) + ' ' + pad(at.getUTCHours()) + ' ' + pad(at.getUTCMinutes()) + '\\n')
  process.exit(0)
}
process.exit(1)
`,
    { mode: 0o755, },
  );
  // launchctl logs each invocation and exits 0.
  await writeFile(
    join(
      bin,
      'launchctl',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'launchctl-calls.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n')
`,
    { mode: 0o755, },
  );
  // ps answers a live process's start time from /proc, so a recorded maker reads
  // alive while it runs and gone once its pid leaves.
  await writeFile(
    join(
      bin,
      'ps',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const args = process.argv.slice(2)
const at = args.indexOf('-p')
if (at === -1) process.exit(0)
const pid = args[at + 1]
try {
  const stat = fs.readFileSync('/proc/' + pid + '/stat', 'utf8')
  const fields = stat.slice(stat.lastIndexOf(')') + 2).split(' ')
  const starttime = fields[19]
  if (args.includes('lstart=')) process.stdout.write('start-' + starttime + '\\n')
} catch {}
`,
    { mode: 0o755, },
  );
  // swiftc writes an executable stand-in helper that runs the helper fixture,
  // or the EFI variable store helper stand-in when its source is efi-store.swift.
  await writeFile(
    join(
      bin,
      'swiftc',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
const out = args[args.indexOf('-o') + 1]
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'swiftc-calls.jsonl'), JSON.stringify(args) + '\\n')
const newline = String.fromCharCode(10)
const script = args.includes('efi-store.swift')
  ? ['#!/bin/sh', 'mkdir -p "$(dirname "$1")"', 'printf efi > "$1"'].join(newline) + newline
  : ['#!/bin/sh', 'exec ' + JSON.stringify(${JSON.stringify(STAND_IN_RUNTIME)}) + ' ' + JSON.stringify(${JSON.stringify(HELPER_STAND_IN)}) + ' "$@"'].join(newline) + newline
fs.writeFileSync(out, script, { mode: 0o755 })
`,
    { mode: 0o755, },
  );
  // clang writes the qemu-img helper stand-in for the base build, or the Windows starter stand-in otherwise.
  await writeFile(
    join(
      bin,
      'clang',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
const out = args[args.indexOf('-o') + 1]
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'clang-calls.jsonl'), JSON.stringify(args) + '\\n')
const newline = String.fromCharCode(10)
const script = args.includes('qemu-img-helper.c')
  ? ['#!/bin/sh', 'for last; do :; done', 'mkdir -p "$(dirname "$last")"', 'printf disk > "$last"'].join(newline) + newline
  : ['#!/bin/sh', 'exec ' + JSON.stringify(${JSON.stringify(STAND_IN_RUNTIME)}) + ' ' + JSON.stringify(${JSON.stringify(WINDOWS_STARTER_STAND_IN)}) + ' "$@"'].join(newline) + newline
fs.writeFileSync(out, script, { mode: 0o755 })
`,
    { mode: 0o755, },
  );
  // codesign logs its call and the entitlements file it was handed.
  await writeFile(
    join(
      bin,
      'codesign',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const args = process.argv.slice(2)
fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'codesign-calls.jsonl'), JSON.stringify(args) + '\\n')
if (!args.includes('--entitlements')) { process.stderr.write('no entitlements named\\n'); process.exitCode = 1 } else { const file = args[args.indexOf('--entitlements') + 1]; if (file && fs.existsSync(file)) fs.appendFileSync(path.join(process.env.MVM_FAKE_SSH_STATE, 'codesign-entitlements.jsonl'), fs.readFileSync(file, 'utf8') + '\\n') }
`,
    { mode: 0o755, },
  );
  // nc stands in for the monitor connection: reading a screendump command it
  // writes the PPM the state's screen.json asks for.
  await writeFile(
    join(
      bin,
      'nc',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const state = process.env.MVM_FAKE_SSH_STATE
const input = fs.readFileSync(0, 'utf8')
const m = input.split('\\n')[0].match(/^screendump (.+)$/)
if (!m) process.exit(0)
let world = {}
try { world = JSON.parse(fs.readFileSync(path.join(state, 'screen.json'), 'utf8')) } catch {}
if (world.mode === 'inactive') { process.stdout.write('Error: Display output is not active.\\n'); process.exit(0) }
if (world.mode === 'nofile') process.exit(0)
const header = 'P6\\n2 2\\n255\\n'
const pixels = world.mode === 'black' ? Buffer.alloc(12) : Buffer.from([255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255])
fs.writeFileSync(m[1], Buffer.concat([Buffer.from(header, 'ascii'), pixels]))
process.stdout.write('(qemu) ')
`,
    { mode: 0o755, },
  );
  // sips stands in for the Mac's image converter: it writes a whole PNG from
  // the state's sips-mode, or fails with sips's words, or writes a cut tail.
  await writeFile(
    join(
      bin,
      'sips',
    ),
    `#!/usr/bin/env node
const fs = require('node:fs')
const path = require('node:path')
const state = process.env.MVM_FAKE_SSH_STATE
const args = process.argv.slice(2)
let mode = ''
try { mode = fs.readFileSync(path.join(state, 'sips-mode'), 'utf8').trim() } catch {}
const out = args[args.indexOf('--out') + 1]
if (mode === 'fail') {
  process.stderr.write('Error: sips refused the picture\\n')
  process.exit(1)
}
const png = Buffer.from('iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==', 'base64')
fs.writeFileSync(out, mode === 'cut' ? png.subarray(0, 20) : png)
`,
    { mode: 0o755, },
  );
}

/**
 Puts the fake Mac programs in place, once for a state folder.

 Several stand-in calls run at once, and a program that one of them is writing
 cannot be started by another one ("Text file busy"). So a call writes all of
 them into a folder of its own and puts that in place by a rename; the first one
 wins, and nobody writes a program that stands.

 @returns folder holding the stand-in programs
 */
async function ensureStandInBin(): Promise<string> {
  /**
   Folder holding stand-in programs.
   */
  const bin = join(
    state,
    'bin',
  );
  if (
    await pathStands(join(
      bin,
      'utmctl',
    ),)
  )
    return bin;
  /**
   Folder this call writes the programs into.
   */
  const own = await mkdtemp(join(
    state,
    'bin-of-one-call-',
  ),);
  await writeStandInPrograms(own,);
  try {
    await rename(
      own,
      bin,
    );
  }
  catch (error: unknown) {
    if (
      (!Error.isError(error,))
        || (!('code' in error))
        || ((error.code !== 'ENOTEMPTY') && (error.code !== 'EEXIST'))
    )
      throw error;
    await rm(
      own,
      { recursive: true, },
    );
  }
  return bin;
}

//endregion Stand-in programs

//region One invocation

/**
 Runs one ssh invocation.

 @returns exit status
 */
async function main(): Promise<number> {
  /**
   Words after the stand-in program's own name.
   */
  const argv = process.argv
    .slice(2,);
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
        catch (error: unknown) {
          if (!Error.isError(error,))
            throw error;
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
    && (collected.controlMaster === 'auto')
    && (!await pathStands(collected.controlPath,))) {
    await writeFile(
      collected.controlPath,
      alias,
    );
  }
  await appendFile(
    join(
      state,
      'calls.jsonl',
    ),
    `${JSON.stringify({
      alias,
      remoteWords: collected.remoteWords
        .slice(1,),
    },)}\n`,
  );
  /**
   Alias world's mode.
   */
  const world = await (async function readWorld(): Promise<{
    mode?: string;
    pauseContains?: string;
    pauseReached?: string;
    pauseRelease?: string;
  }> {
    try {
      /**
       Parsed JSON of the alias world file.
       */
      const parsed: unknown = JSON.parse(await readFile(
        join(
          state,
          `${alias}.json`,
        ),
        'utf8',
      ),);
      return ((typeof parsed) === 'object') && (parsed !== null)
        ? parsed as {
          mode?: string;
          pauseContains?: string;
          pauseReached?: string;
          pauseRelease?: string;
        }
        : {};
    }
    catch (error: unknown) {
      if (!Error.isError(error,))
        throw error;
      return {};
    }
  })();
  if (world.mode === 'silent') {
    await delay(SILENT_HOLD_MS,);
    return 0;
  }
  /**
   Pause marker when the world names one, empty text otherwise.
   */
  const pauseContains = world.pauseContains ?? '';
  /**
   Remote words after the alias joined for the pause check.
   */
  const remoteText = collected.remoteWords
    .slice(1,)
    .join(' ',);
  if ((pauseContains !== '') && remoteText.includes(pauseContains,)) {
    /**
     Whether this gate was already reached by another call.
     */
    let gateReached = false;
    if ((world.pauseReached ?? '') !== '') {
      try {
        await readFile(
          world.pauseReached ?? '',
        );
        gateReached = true;
      }
      catch (error: unknown) {
        if (!Error.isError(error,))
          throw error;
      }
    }
    if (!gateReached) {
      if ((world.pauseReached !== undefined) && (world.pauseReached !== '')) {
        await writeFile(
          world.pauseReached,
          'reached',
        );
      }
      /**
       Longest this paused call waits for its release file.
       */
      const pauseStartedAt = Date.now();
      while ((Date.now() - pauseStartedAt) < PAUSE_RELEASE_TIMEOUT_MS) {
        if ((world.pauseRelease ?? '') !== '') {
          try {
            // oxlint-disable-next-line no-await-in-loop -- one look for the release file per wait step
            await readFile(
              world.pauseRelease ?? '',
            );
            break;
          }
          catch (error: unknown) {
            if (!Error.isError(error,))
              throw error;
          }
        }
        // oxlint-disable-next-line no-await-in-loop -- waiting for the release file the test writes
        await delay(10,);
      }
    }
  }
  /**
   Alias's throwaway home.
   */
  const home = join(
    state,
    alias,
    'home',
  );
  await mkdir(
    home,
    { recursive: true, },
  );
  /**
   Join of the remote words after the alias.
   */
  const remote = collected.remoteWords
    .slice(1,);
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
      ? joined
        .slice(
        1,
        -1,
        )
        .replaceAll(
        String.raw`'\''`,
        "'",
        )
      : joined;
    /**
     Script with the Mac's external drive path pointed at the state folder, so
     the base's drive check passes on this computer.
     */
    const hostScript = script.replaceAll(
      '/Volumes/MacData',
      state,
    );
    /**
     Whether this is the odd-word control script.
     */
    const oddWord = world.mode === 'odd-word';
    /**
     Whether the script asks a two-word question.
     */
    const twoWords = hostScript.includes('printf YES') || hostScript.includes('printf ALIVE');
    if (oddWord && twoWords) {
      process.stdout
        .write('MAYBE',);
      return 0;
    }
    /**
     Stand-in programs folder.
     */
    const bin = await ensureStandInBin();
    /**
     Child shell running the remote script against the throwaway home.
     */
    const child = spawn(
      '/bin/sh',
      [
        '-c',
        hostScript,
      ],
      {
        env: {
          HOME: home,
          MVM_FAKE_HOST_ALIAS: alias,
          MVM_FAKE_SSH_STATE: state,
          PATH: `${bin}:${dirname(await nodeProgram(),)}:/usr/bin:/bin`,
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
    child.stdout
      .on(
      'data',
      function pushOut(piece: Buffer,) {
        out.push(piece,);
      },
      );
    child.stderr
      .on(
      'data',
      function pushErr(piece: Buffer,) {
        err.push(piece,);
      },
      );
    /**
     Process completion.
     */
    const ended = Promise.withResolvers<number>();
    child.once(
      'close',
      function resolveEnded(code: unknown,) {
        ended.resolve((typeof code) === 'number' ? code : 1,);
      },
    );
    /**
     Exit status the child shell reported.
     */
    const status = await ended.promise;
    process.stdout
      .write(Buffer.concat(out,),);
    process.stderr
      .write(Buffer.concat(err,),);
    return status;
  }
  return 0;
}

process.exitCode = await main();

//endregion One invocation
