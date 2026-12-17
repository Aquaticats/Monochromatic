#!/usr/bin/node
/**
 Install under the command names in the troubleshooting record. This single
 entry point never dispatches a command chosen by a Konsole argument.
 It must work outside the checkout, including in a desktop launcher.

 @module
 */
import { spawnSync, } from 'node:child_process';
import {
  closeSync,
  constants,
  fstatSync,
  lstatSync,
  mkdirSync,
  openSync,
  readFileSync,
  readlinkSync,
  writeSync,
} from 'node:fs';
import { homedir, userInfo, } from 'node:os';
import { basename, isAbsolute, join, } from 'node:path';
import { sanitizeArguments, } from './sanitize-arguments.ts';

//region Konsole itself and the launchers whose installed code selects it

const reasons = new Map([
  ['konsole', 'Something asked for Konsole, which is not installed here. Use xdg-terminal-exec for the default terminal.',],
  ['cachyos-hello', 'CachyOS Hello checks a fixed terminal list including Konsole for system maintenance.',],
  ['winetricks', 'Its graphical Shell and Wine Command Prompt actions check a fixed terminal list including Konsole.',],
  ['servicemenuinstaller', 'Dolphin’s service menu installer can run an installation script in Konsole.',],
  ['veracrypt', 'Its filesystem check looks up Konsole in system directories independently of the desktop setting.',],
  ['lutris', 'Installer tasks can pick Konsole even when the game terminal preference is set.',],
  ['hp-toolbox', 'HP Device Manager can pick Konsole for diagnostics or upgrades from a fixed terminal list.',],
],);

const name = basename(process.argv[1] ?? '',);
const isKonsole = name === 'konsole';
const reason = reasons.get(name,);
if (!reason)
  throw new Error('Run this diagnostic through an installed command name.',);

//endregion Konsole itself and the launchers whose installed code selects it

//region Private evidence, without parent command lines or environment dumps

/** Only OS error codes belong in diagnostics. Error messages can contain user data. */
function failureCode(error: unknown,): string {
  if (error instanceof Error && 'code' in error && typeof error.code === 'string')
    return error.code;
  return 'unavailable';
}

/** A short-lived parent may have gone away between reads. Preserve the evidence still available. */
function evidence(read: () => string,): string {
  try {
    return read();
  }
  catch (error) {
    return '[' + failureCode(error,) + ']';
  }
}

/** Follow live parent IDs. A launcher handed to systemd may already have lost its original parent. */
function callers() {
  const seen = new Set<number>();
  const chain = [];
  let pid = process.ppid;
  while (pid > 0 && !seen.has(pid,)) {
    seen.add(pid,);
    const base = '/proc/' + String(pid,);
    const status = evidence(() => readFileSync(join(base, 'status',), 'utf8',),);
    const executable = evidence(() => readlinkSync(join(base, 'exe',),),);
    const command = /^Name:\s*(.*)$/mu.exec(status,)?.[1];
    chain.push({ pid, command, executable, },);
    pid = Number(/^PPid:\s*(\d+)$/mu.exec(status,)?.[1],);
  }
  return chain;
}

/** A privileged invocation must never follow HOME or XDG_STATE_HOME into another user's files. */
function stateDirectory(): string {
  if (process.geteuid?.() === 0)
    return join(userInfo().homedir, '.local', 'state',);
  const state = process.env.XDG_STATE_HOME;
  return state && isAbsolute(state,) ? state : join(homedir(), '.local', 'state',);
}

/** Append one pre-sanitized JSON record in a single write, even under concurrent starts. */
function recordLaunch(): void {
  const directory = join(stateDirectory(), 'konsole-launches',);
  const logFile = join(directory, 'launches.jsonl',);
  const line = Buffer.from(JSON.stringify({
    time: new Date().toISOString(),
    event: isKonsole ? 'konsole-request' : 'application-start',
    program: name,
    args: sanitizeArguments(process.argv.slice(2,),),
    pid: process.pid,
    callers: callers(),
    cwd: evidence(() => process.cwd(),),
    desktopFile: process.env.GIO_LAUNCHED_DESKTOP_FILE,
    desktopPid: process.env.GIO_LAUNCHED_DESKTOP_FILE_PID,
    cgroup: evidence(() => readFileSync('/proc/self/cgroup', 'utf8',).trimEnd(),),
  },) + '\n',);
  mkdirSync(directory, { recursive: true, mode: 0o700, },);
  const folder = lstatSync(directory,);
  const uid = process.getuid?.();
  if (!folder.isDirectory() || folder.uid !== uid || (folder.mode & 0o077) !== 0)
    throw new Error('Expected a private directory owned by the current user.',);

  const flags = constants.O_CREAT | constants.O_APPEND | constants.O_WRONLY
    | constants.O_NOFOLLOW | constants.O_NONBLOCK | constants.O_NOCTTY;
  const fd = openSync(logFile, flags, 0o600,);
  try {
    const file = fstatSync(fd,);
    if (!file.isFile() || file.uid !== uid || file.nlink !== 1 || (file.mode & 0o077) !== 0)
      throw new Error('The log must be a private regular file with one link owned by the current user.',);
    if (writeSync(fd, line,) !== line.length)
      throw new Error('Incomplete diagnostic write.',);
  }
  finally {
    closeSync(fd,);
  }
}

//endregion Private evidence, without parent command lines or environment dumps

//region Warnings must work independently of the log and of each other

/** Write before exec, including when the caller has redirected stderr to a pipe. */
function warn(text: string,): string {
  try {
    writeSync(2, text + '\n',);
    return '';
  }
  catch (error) {
    // A closed stderr must not prevent the desktop warning or the real application.
    return ' Could not write to stderr (' + failureCode(error,) + ').';
  }
}

const title = isKonsole ? 'Konsole was requested' : name + ' can launch Konsole';
let outcome = 'Sanitized arguments logged in konsole-launches/launches.jsonl under your state directory.';
try {
  recordLaunch();
}
catch (error) {
  outcome = 'Could not record this launch (' + failureCode(error,) + '). Check the private log directory and file.';
}
const stderrFailure = warn('Warning: ' + title + '. ' + reason + ' ' + outcome,);
const notification = spawnSync('/usr/bin/notify-send', [
  '--app-name=Terminal launch warning',
  '--icon=dialog-warning',
  '--',
  title,
  reason + ' ' + outcome + stderrFailure,
], { stdio: 'ignore', },);
if (notification.status !== 0)
  warn('notify-send could not deliver the warning. Check the desktop notification service.',);

// Konsole is not installed, so there is nothing to start. The caller has to see a failure.
if (isKonsole)
  process.exitCode = 1;
else {
  const executable = '/usr/bin/' + name;
  if (!process.execve)
    throw new Error('The warning launcher requires Node with process.execve.',);
  process.execve(executable, [executable, ...process.argv.slice(2,),], process.env,);
}

//endregion Warnings must work independently of the log and of each other
