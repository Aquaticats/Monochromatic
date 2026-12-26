/**
 SSH and key handling for macOS guests on the Mac, and reading the address of a
 guest from the Mac's own DHCP leases by its hardware address. No address is
 printed or kept in code: the lease file is read on the Mac and only the result
 is used to reach the guest.

 @module
 */

import {
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';

import type { ExecResult, } from '../../exec.ts';
import { shellLineFromWords, } from '../../exec-shell.ts';
import {
  makerProcessPath,
  parseMakerProcess,
  readHostText,
  runOnHost,
  type MakerProcess,
} from '../hosts/index.ts';
import { utmDataDir, } from './config.ts';
import {
  ensureKeypair,
  machineKeyDir,
  utmPullFile,
  utmPushFile,
  utmSshCommand,
} from './utm-ssh.ts';
import { posixQuote, } from './utmctl.ts';

//region Constants

/**
 Guest account the kept macOS base carries.
 */
export const MACOS_GUEST_USER = 'mvm';

/**
 Folder inside the base's own folder holding its key and its password, read by
 the account alone.
 */
const BASE_ACCESS_FOLDER = 'access';

/**
 File name of the base's private key inside the base's access folder.
 */
const BASE_KEY_FILE = 'guest_key';

/**
 File name of the base's password inside the base's access folder.
 */
const BASE_PASSWORD_FILE = 'guestpass.txt';

/**
 Environment variable naming the lease file read on the Mac, for stand-ins.
 */
export const MACOS_LEASES_PATH_ENV = 'MVM_UTM_MACOS_LEASES_PATH';

/**
 Where macOS writes its DHCP leases on the Mac.
 */
const DEFAULT_MACOS_LEASES_PATH = '/var/db/dhcpd_leases';

/**
 File name of a key inside its folder.
 */
const KEY_FILE_NAME = 'id_ed25519';

/**
 Permissions of every key and password file mvm keeps.
 */
const SECRET_FILE_MODE = 0o600;

/**
 Permissions of a folder holding a secret.
 */
const SECRET_FOLDER_MODE = 0o700;

//endregion Constants

//region Paths

/**
 Folder on this computer holding the macOS base's own key and password.
 *
 * @returns folder path
 */
export function macosBaseSecretDir(): string {
  return join(
    utmDataDir(),
    'macos-base',
  );
}

/**
 Folder of the base's access files on the Mac.
 *
 * @param baseBundle - path of the kept macOS base bundle on the Mac
 *
 * @returns folder path on the Mac
 */
function baseAccessFolderOnMac(baseBundle: string,): string {
  return `${baseBundle.slice(0, baseBundle.lastIndexOf('/',),)}/${BASE_ACCESS_FOLDER}`;
}

//endregion Paths

//region Secrets

/**
 Copies one access file of the base from the Mac into mvm's own folder on this
 computer, readable by the account alone, when it is not there yet. The content
 stays in memory only and is never printed.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param baseBundle - path of the base bundle on the Mac
 *
 * @param fileName - name of the access file
 *
 * @returns path of the local file
 *
 * @throws Error when the Mac cannot read the file or it cannot be written
 */
async function ensureBaseSecret({
  alias,
  baseBundle,
  fileName,
}: {
  readonly alias: string;
  readonly baseBundle: string;
  readonly fileName: string;
},): Promise<string> {
  /**
   Folder on this computer.
   */
  const dir = macosBaseSecretDir();
  await mkdir(
    dir,
    {
      mode: SECRET_FOLDER_MODE,
      recursive: true,
    },
  );
  await chmod(
    dir,
    SECRET_FOLDER_MODE,
  );
  /**
   Local path.
   */
  const localPath = join(
    dir,
    fileName,
  );
  /**
   Whether the local file already stands.
   */
  const present = await (async function exists(): Promise<boolean> {
    try {
      await readFile(localPath,);
      return true;
    }
    catch (error: unknown) {
      void error;
      return false;
    }
  })();
  if (present)
    return localPath;
  /**
   Path on the Mac.
   */
  const macPath = `${baseAccessFolderOnMac(baseBundle,)}/${fileName}`;
  /**
   Answer carrying the file on standard output.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(`cat ${posixQuote(macPath,)}`,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the macOS base's ${fileName} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr.trim() || 'no output'}`,);
  }
  await writeFile(
    localPath,
    answer.stdout.endsWith('\n')
      ? answer.stdout
      : `${answer.stdout}\n`,
    { mode: SECRET_FILE_MODE, },
  );
  await chmod(
    localPath,
    SECRET_FILE_MODE,
  );
  return localPath;
}

/**
 Reads the macOS base's private key from the Mac into mvm's own folder on this
 computer, readable by the account alone.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param baseBundle - path of the kept macOS base bundle on the Mac
 *
 * @returns path of the private key on this computer
 */
export async function ensureMacosBaseKey({
  alias,
  baseBundle,
}: {
  readonly alias: string;
  readonly baseBundle: string;
},): Promise<string> {
  return await ensureBaseSecret({
    alias,
    baseBundle,
    fileName: BASE_KEY_FILE,
  },);
}

/**
 Reads the macOS base's guest password from the Mac into mvm's own folder on
 this computer, readable by the account alone, for the shutdown inside the
 guest.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param baseBundle - path of the kept macOS base bundle on the Mac
 *
 * @returns path of the password file on this computer
 */
export async function ensureMacosBasePassword({
  alias,
  baseBundle,
}: {
  readonly alias: string;
  readonly baseBundle: string;
},): Promise<string> {
  return await ensureBaseSecret({
    alias,
    baseBundle,
    fileName: BASE_PASSWORD_FILE,
  },);
}

/**
 Makes an ed25519 keypair of the machine's own on this computer, readable by the
 account alone, in the folder the other providers keep keys in.
 *
 * @param uuid - machine UTM identifier
 *
 * @returns private key path and public key line
 */
export async function ensureMacosMachineKey({ uuid, }: { readonly uuid: string; },): Promise<{
  readonly privateKeyPath: string;
  readonly publicKey: string;
}> {
  /**
   Folder of the keypair.
   */
  const dir = machineKeyDir({ uuid, },);
  /**
   Keypair made or already standing.
   */
  const key = await ensureKeypair({ dir, },);
  await chmod(
    dir,
    SECRET_FOLDER_MODE,
  );
  await chmod(
    key.privateKeyPath,
    SECRET_FILE_MODE,
  );
  return {
    privateKeyPath: join(
      dir,
      KEY_FILE_NAME,
    ),
    publicKey: key.publicKey,
  };
}

/**
 Path of a macOS machine's own private key on this computer.
 *
 * @param uuid - machine UTM identifier
 *
 * @returns private key path
 */
export function macosMachineKeyPath({ uuid, }: { readonly uuid: string; },): string {
  return join(
    machineKeyDir({ uuid, },),
    KEY_FILE_NAME,
  );
}

//endregion Secrets

//region Guest commands

/**
 Builds ssh's arguments for one command in a macOS guest through the Mac's
 alias, quiet on success so no address is printed.

 @param alias - SSH alias of the Mac

 @param address - guest address

 @param keyPath - machine's private key

 @param command - line the guest shell reads

 @returns arguments after ssh's own
 */
function macosGuestSshArgs({
  address,
  alias,
  command,
  keyPath,
}: {
  readonly alias: string;
  readonly address: string;
  readonly command: string;
  readonly keyPath: string;
},): readonly string[] {
  return [
    '-i',
    keyPath,
    '-J',
    alias,
    '-o',
    'BatchMode=yes',
    '-o',
    'StrictHostKeyChecking=no',
    '-o',
    'UserKnownHostsFile=/dev/null',
    '-o',
    'LogLevel=ERROR',
    '-o',
    'ConnectTimeout=10',
    '-l',
    MACOS_GUEST_USER,
    address,
    command,
  ];
}


/**
 Runs a command in a macOS guest by SSH with the given key, its words becoming
 the line the guest shell reads, and an optional input text on standard input.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param address - guest address
 *
 * @param keyPath - machine's or base's private key
 *
 * @param input - text handed to standard input, absent for none
 *
 * @param standardInput - `end` gives an input already at its end, `forward` hands this process's own in
 *
 * @param words - words the caller gave
 *
 * @returns captured stdout, stderr and exit code
 */
export async function macosGuestExec({
  address,
  alias,
  input,
  keyPath,
  standardInput = 'end',
  words,
}: {
  readonly address: string;
  readonly alias: string;
  readonly input?: string;
  readonly keyPath: string;
  readonly standardInput?: 'end' | 'forward';
  readonly words: readonly string[];
},): Promise<ExecResult> {
  /**
   Program and leading words of ssh.
   */
  const [program, ...leading] = utmSshCommand();
  /**
   Arguments of ssh.
   */
  const args = macosGuestSshArgs({
    address,
    alias,
    command: shellLineFromWords({
      osFamily: 'linux',
      words,
    },),
    keyPath,
  },);
  /**
   Spawn options carrying standard input.
   */
  const options = (input !== undefined)
    ? { input, }
    : (standardInput === 'forward')
      ? { stdin: 'inherit' as const, }
      : { stdin: 'ignore' as const, };
  try {
    /**
     Successful call's streams.
     */
    const result = await nanoSpawn(
      program,
      [
        ...leading,
        ...args,
      ],
      options,
    );
    return {
      exitCode: 0,
      stderr: result.stderr,
      stdout: result.stdout,
    };
  }
  catch (error: unknown) {
    if (error instanceof SubprocessError) {
      return {
        exitCode: error.exitCode ?? 255,
        stderr: error.stderr,
        stdout: error.stdout,
      };
    }
    throw error;
  }
}

/**
 Installs the machine's own public key in the guest's authorized keys through
 SSH with the base key, so every machine reaches its guest with a key of its
 own.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param address - guest address read from the Mac's leases
 *
 * @param baseKeyPath - the base key on this computer
 *
 * @param publicKey - the machine's own public key line
 *
 * @returns the public key line once installed
 */
export async function installMacosMachineKey({
  address,
  alias,
  baseKeyPath,
  publicKey,
}: {
  readonly address: string;
  readonly alias: string;
  readonly baseKeyPath: string;
  readonly publicKey: string;
},): Promise<string> {
  /**
   Public key line as one shell word, so no quoting crosses the guest shell.
   */
  const line = posixQuote(publicKey,);
  /**
   Guest command that writes the key into the account's authorized keys.
   */
  const command = `mkdir -p "$HOME/.ssh" && chmod 700 "$HOME/.ssh" && { grep -qxF ${line} "$HOME/.ssh/authorized_keys" 2>/dev/null || printf '%s\\n' ${line} >> "$HOME/.ssh/authorized_keys"; } && chmod 600 "$HOME/.ssh/authorized_keys" && printf KEY_INSTALLED`;
  /**
   Result of the command.
   */
  const result = await macosGuestExec({
    address,
    alias,
    keyPath: baseKeyPath,
    words: [
      'sh',
      '-c',
      command,
    ],
  },);
  if ((result.exitCode !== 0) || (!result.stdout.includes('KEY_INSTALLED',))) {
    throw new Error(`installing the machine's key in its macOS guest on host ${alias} failed with status ${String(result.exitCode,)}`,);
  }
  return publicKey;
}

/**
 Waits until SSH with a key answers inside a freshly booted macOS guest,
 bounded.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param address - guest address
 *
 * @param keyPath - key to reach the guest
 *
 * @param deadlineMs - longest the wait may last
 */
export async function waitForMacosGuestSsh({
  address,
  alias,
  deadlineMs,
  keyPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly deadlineMs: number;
  readonly keyPath: string;
},): Promise<void> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < deadlineMs) {
    // oxlint-disable-next-line no-await-in-loop -- one probe at a time, ending at the deadline
    const probe = await macosGuestExec({
      address,
      alias,
      keyPath,
      words: ['true',],
    },);
    if (probe.exitCode === 0)
      return;
    // oxlint-disable-next-line no-await-in-loop -- wait between probes
    await new Promise(function pause(resolve,) {
      setTimeout(
        resolve,
        1_000,
      );
    },);
  }
  throw new Error(`macOS guest on host ${alias} did not answer by SSH within ${String(deadlineMs,)} ms`,);
}

/**
 Pushes bytes into a macOS guest file with the given key.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param address - guest address
 *
 * @param keyPath - key to reach the guest
 *
 * @param guestPath - file to write in the guest
 *
 * @param content - bytes to write
 *
 * @returns the guest path
 */
export async function macosGuestPushFile({
  address,
  alias,
  content,
  guestPath,
  keyPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly content: Buffer;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<string> {
  return await utmPushFile({
    address,
    alias,
    content,
    guestPath,
    keyPath,
  },);
}

/**
 Pulls a macOS guest file out with the given key.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param address - guest address
 *
 * @param keyPath - key to reach the guest
 *
 * @param guestPath - file to read in the guest
 *
 * @returns its bytes
 */
export async function macosGuestPullFile({
  address,
  alias,
  guestPath,
  keyPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly guestPath: string;
  readonly keyPath: string;
},): Promise<Buffer> {
  return await utmPullFile({
    address,
    alias,
    guestPath,
    keyPath,
  },);
}

/**
 Asks the macOS guest to shut down through SSH with its key and the base's
 password, as the trial did with `sudo shutdown -h now`. The password is handed
 on standard input and never printed.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param address - guest address
 *
 * @param keyPath - key to reach the guest
 *
 * @param passwordPath - file holding the base's password on this computer
 */
export async function shutdownMacosGuest({
  address,
  alias,
  keyPath,
  passwordPath,
}: {
  readonly address: string;
  readonly alias: string;
  readonly keyPath: string;
  readonly passwordPath: string;
},): Promise<void> {
  /**
   Password text, kept in memory only.
   */
  const password = (await readFile(
    passwordPath,
    'utf8',
  )).trim();
  await macosGuestExec({
    address,
    alias,
    input: `${password}\n`,
    keyPath,
    words: [
      'sh',
      '-c',
      'sudo -S -p "" shutdown -h now',
    ],
  },);
}

//endregion Guest commands

//region Address from leases

/**
 Finds the address of a guest in macOS's DHCP lease file by its hardware address.
 The file is read on the Mac; nothing here prints an address.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param macAddress - hardware address the machine's bundle carries
 *
 * @returns the address, or empty text when the lease has not been written yet
 */
export async function macosGuestAddressFromLease({
  alias,
  macAddress,
}: {
  readonly alias: string;
  readonly macAddress: string;
},): Promise<string> {
  /**
   Hardware address as macOS's lease file writes it: the leading zero of each
   octet dropped.
   */
  const shortMac = macAddress.split(':',)
    .map(function trim(octet,) {
      /**
       Octet without its leading zero.
       */
      return Number.parseInt(octet, 16,).toString(16,);
    },)
    .join(':',);
  /**
   Lease file path on the Mac, overridden in tests.
   */
  const leasePath = (process.env[MACOS_LEASES_PATH_ENV] ?? '').trim() || DEFAULT_MACOS_LEASES_PATH;
  /**
   Script reading the lease file and printing the address of the entry whose
   hardware address matches, or nothing.
   */
  const script = `lease=${posixQuote(leasePath,)}
if [ ! -r "$lease" ]; then exit 0; fi
awk -v mac=${posixQuote(shortMac,)} '
  /^\\{$/ { found="" }
  /ip_address=/ { sub(/^.*ip_address=/, ""); ip=$0 }
  /hw_address=/ {
    sub(/^.*hw_address=/, "");
    if (index($0, ",") > 0) {
      sub(/^[^,]*,/, "");
      if (tolower($0) == tolower(mac)) found=ip
    }
  }
  /^\\}$/ { if (found != "") { print found; exit } }
' "$lease" | head -1`;
  /**
   Answer of the read.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  if (answer.status !== 0)
    return '';
  return answer.stdout.trim();
}

/**
 Waits until the Mac's lease file names an address for this machine's hardware
 address, bounded.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param macAddress - hardware address of the machine
 *
 * @param deadlineMs - longest the wait may last
 *
 * @param name - machine name for the refusal
 *
 * @returns the address
 *
 * @throws Error when no address appears before the deadline
 */
export async function waitForMacosGuestAddress({
  alias,
  deadlineMs,
  macAddress,
  name,
}: {
  readonly alias: string;
  readonly deadlineMs: number;
  readonly macAddress: string;
  readonly name: string;
},): Promise<string> {
  /**
   When the wait started.
   */
  const startedAt = Date.now();
  while ((Date.now() - startedAt) < deadlineMs) {
    // oxlint-disable-next-line no-await-in-loop -- one lease read at a time, ending at the deadline
    /**
     Address the lease file names.
     */
    const address = await macosGuestAddressFromLease({
      alias,
      macAddress,
    },);
    if (address !== '')
      return address;
    // oxlint-disable-next-line no-await-in-loop -- wait between lease reads
    await new Promise(function pause(resolve,) {
      setTimeout(
        resolve,
        1_000,
      );
    },);
  }
  throw new Error(`macOS machine ${name} on host ${alias} took no address in the Mac's DHCP leases within ${String(deadlineMs,)} ms`,);
}

//endregion Address from leases

//region Helper process record

/**
 Path of the helper process record inside an attempt folder.
 *
 * @param folder - attempt folder
 *
 * @returns record path
 */
export function macosHelperProcessPath(folder: string,): string {
  return `${folder}/guest-process`;
}

/**
 Reads the helper process record a macOS machine's attempt folder holds.
 *
 * @param alias - SSH alias of the Mac
 *
 * @param folder - attempt folder
 *
 * @returns recorded process or undefined
 */
export async function readMacosHelperProcess({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<MakerProcess | undefined> {
  /**
   Text of the record.
   */
  const text = await readHostText({
    alias,
    os: 'macos',
    path: macosHelperProcessPath(folder,),
  },);
  return parseMakerProcess(text,);
}

//endregion Helper process record
