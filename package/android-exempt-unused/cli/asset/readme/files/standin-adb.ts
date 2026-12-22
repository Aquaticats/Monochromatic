#!/usr/bin/env node
/**
 Stand-in for `adb` in the README recordings: answers only the commands the
 scenarios need, with invented devices and apps, and says so on every run.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  join,
} from 'node:path';
import process from 'node:process';

/**
 Exit status for a request the stand-in does not answer.
 */
const UNEXPECTED_EXIT_CODE = 2;

/**
 Appops operation the recorded CLI manages.
 */
const AUTO_REVOKE_OP = 'AUTO_REVOKE_PERMISSIONS_IF_UNUSED';

/**
 Appops mode that exempts an app from auto-revoke.
 */
const MODE_IGNORE = 'ignore';

/**
 Appops mode that restores the system default.
 */
const MODE_DEFAULT = 'default';

/**
 Marker of an empty package or exemption list in the state file.
 */
const EMPTY_LIST = '-';

/**
 Invented state of one device.
 */
type DeviceState = {
  readonly serial: string;
  readonly state: string;
  readonly packages: readonly string[];
  readonly exemption: readonly string[];
};

/**
 Reports an unexpected request or unreadable state and ends.

 @param detail - what the stand-in could not answer
 */
function fail(detail: string,): never {
  process.stderr
    .write(`adb (stand-in): ${detail}\n`,);
  process.exit(UNEXPECTED_EXIT_CODE,);
}

/**
 Path of the scenario's state file in the invented home folder.

 @returns absolute path of the state file
 */
function stateFilePath(): string {
  return join(
    homedir(),
    'stand-in',
    'adb-state.txt',
  );
}

/**
 Formats a package list field for the state file.

 @param names - package names

 @returns comma-separated names, or the empty-list marker
 */
function listText(names: readonly string[],): string {
  return names.length === 0 ? EMPTY_LIST : names.join(',',);
}

/**
 State file lines, with blank lines removed.
 */
const stateLines = (await readFile(
  stateFilePath(),
  'utf8',
)).split('\n',)
  .map(function trim(line,): string {
    return line.trim();
  },)
  .filter(function isNonEmpty(line,): boolean {
    return line.length > 0;
  },);

/**
 Invented state of every device named in the state file.
 */
const state: readonly DeviceState[] = stateLines.map(function parseLine(line,): DeviceState {
  /**
   Whitespace-separated fields: serial, adb state, packages, exemption.
   */
  const [serial, deviceState, packages = EMPTY_LIST, exemption = EMPTY_LIST] = line.split(' ',);
  if ((serial === undefined) || (deviceState === undefined))
    fail(`unreadable state line ${line}`,);
  return {
    serial,
    state: deviceState,
    packages: packages === EMPTY_LIST ? [] : packages.split(',',),
    exemption: exemption === EMPTY_LIST ? [] : exemption.split(',',),
  };
},);

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);
/**
 Device serial named by a leading `-s`.
 */
const serial = args[0] === '-s' ? args[1] : undefined;
/**
 Arguments after the optional `-s <serial>`.
 */
const commandArgs = args[0] === '-s' ? args.slice(2,) : args;

process.stderr
  .write('adb (stand-in): invented devices and apps for this recording\n',);

if ((commandArgs.length === 1) && (commandArgs[0] === 'devices')) {
  /**
   Output lines of `adb devices`.
   */
  const rows = state.map(function toRow(device,): string {
    return `${device.serial}\t${device.state}`;
  },);
  process.stdout
    .write([
      'List of devices attached',
      ...rows,
      '',
    ]
      .join('\n',),);
}
else if (commandArgs[0] === 'shell') {
  /**
   Serial the request targets, or the only device when `-s` is absent.
   */
  /**
   First device in the state, when the state has exactly one.
   */
  const [onlyDevice] = state;
  /**
   Only device serial, when the state has exactly one device.
   */
  const onlySerial = (state.length === 1) && (onlyDevice !== undefined)
    ? onlyDevice.serial
    : undefined;
  /**
   Serial the request targets.
   */
  const target = serial ?? onlySerial;
  /**
   State of the targeted device.
   */
  const device = state.find(function matches(item,): boolean {
    return item.serial === target;
  },);
  if (target === undefined)
    fail('a shell request needs -s <serial>',);
  if (device === undefined)
    fail(`unknown device ${target}`,);
  /**
   Words after `adb shell`.
   */
  const shellArgs = commandArgs.slice(1,);
  /**
   Shell words joined for exact command comparison.
   */
  const command = shellArgs.join(' ',);
  /**
   Installed and exempt packages of the targeted device.
   */
  const {
    exemption,
    packages,
  } = device;
  if (command === 'pm list packages -3') {
    /**
     `package:` lines for the device's installed apps.
     */
    const packageLines = packages
      .map(function toLine(name,): string {
        return `package:${name}`;
      },);
    /**
     Joined package lines for stdout.
     */
    const packageText = packageLines
      .join('\n',);
    process.stdout
      .write(`${packageText}\n`,);
  }
  else if (command === `cmd appops query-op ${AUTO_REVOKE_OP} ${MODE_IGNORE}`) {
    /**
     `query-op` answer for this device.
     */
    const noExemption = exemption.length === 0;
    /**
     Exempt package names joined by newlines.
     */
    const exemptionText = exemption
      .join('\n',);
    /**
     `query-op` answer for this device.
     */
    const answer = noExemption
      ? 'No operations.\n'
      : `${exemptionText}\n`;
    process.stdout
      .write(answer,);
  }
  else {
    /**
     Words of the appops set request.
     */
    const [tool, group, action, packageName, operation, mode, ...extra] = shellArgs;
    if ((tool !== 'cmd')
      || (group !== 'appops')
      || (action !== 'set')
      || (operation !== AUTO_REVOKE_OP)
      || (extra.length > 0)
      || (packageName === undefined)
      || (mode === undefined)) {
      fail(`unexpected request: adb -s ${device.serial} shell ${command}`,);
    }
    /**
     Whether the device has the package the request sets.
     */
    const knownPackage = packages
      .includes(packageName,);
    if (!knownPackage)
      fail(`unknown package ${packageName}`,);
    if ((mode !== MODE_IGNORE) && (mode !== MODE_DEFAULT))
      fail(`unknown appops mode ${mode}`,);
    /**
     Exempt packages other than the one being set.
     */
    const others = exemption
      .filter(function keepsOther(name,): boolean {
        return name !== packageName;
      },);
    /**
     State of every device after this one's mode is applied.
     */
    const updated = state.map(function updateState(item,): DeviceState {
      if (item.serial !== device.serial)
        return item;
      return {
        ...item,
        exemption: mode === MODE_IGNORE
          ? [
            ...others,
            packageName,
          ]
          : others,
      };
    },);
    /**
     State file lines for every device.
     */
    const updatedLines = updated.map(function toLine(item,): string {
      return [
        item.serial,
        item.state,
        listText(item.packages,),
        listText(item.exemption,),
      ]
        .join(' ',);
    },);
    await writeFile(
      stateFilePath(),
      `${updatedLines.join('\n',)}\n`,
    );
  }
}
else {
  fail(`unexpected request: adb ${args.join(' ',)}`,);
}
