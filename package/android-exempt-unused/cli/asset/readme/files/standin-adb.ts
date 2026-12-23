#!/usr/bin/env node
/**
 Stand-in for `adb` in the README recordings: answers only the commands the
 scenarios need, with invented devices and apps, and says so on every run.
 The state file holds one line per device:
 `<serial> <state> <comma-separated packages or -> <comma-separated exemption or ->`.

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
 Reports an unexpected request or unreadable state and ends.

 @param detail - what the stand-in could not answer
 */
function fail(detail: string,): never {
  process.stderr
    .write(`adb (stand-in): ${detail}\n`,);
  process.exit(UNEXPECTED_EXIT_CODE,);
}

/**
 State file path in the invented home folder.
 */
const stateFilePath = join(
  homedir(),
  'stand-in',
  'adb-state.txt',
);

/**
 State file lines, with blank lines removed.
 */
const deviceLines = (await readFile(
  stateFilePath,
  'utf8',
)).split('\n',)
  .map(function trim(line,): string {
    return line.trim();
  },)
  .filter(function isNonEmpty(line,): boolean {
    return line.length > 0;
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
   Device rows with their adb state.
   */
  const rows = deviceLines.map(function toRow(line,): string {
    /**
     Serial and adb state fields of the line.
     */
    const [deviceSerial, deviceState] = line.split(' ',);
    return `${deviceSerial ?? ''}\t${deviceState ?? ''}`;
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
  if ((serial === undefined) && (deviceLines.length !== 1))
    fail(`unexpected request: adb ${args.join(' ',)}`,);
  /**
   First state line, when the state file holds one.
   */
  const [firstLine] = deviceLines;
  /**
   Serial the request targets, or the only device when `-s` is absent.
   */
  const target = serial ?? ((firstLine === undefined) ? undefined : firstLine.split(' ',)[0]);
  /**
   State line of the targeted device.
   */
  const deviceLine = deviceLines
    .find(function matches(line,): boolean {
      return line.split(' ',)[0] === target;
    },);
  if (deviceLine === undefined)
    fail(`unknown device ${String(target)}`,);
  /**
   Fields: serial, adb state, packages field, exemption field.
   */
  const [deviceSerial, , packagesField = '-', exemptionField = '-'] = deviceLine.split(' ',);
  /**
   Installed and exempt package names of the targeted device.
   */
  const packages = packagesField === '-' ? [] : packagesField.split(',',);
  /**
   Exempt package names of the targeted device.
   */
  const exemption = exemptionField === '-' ? [] : exemptionField.split(',',);
  /**
   Words after `adb shell`, joined for comparison.
   */
  const shell = commandArgs.slice(1,)
    .join(' ',);
  if (shell === 'pm list packages -3') {
    /**
     `package:` lines for the device's installed apps.
     */
    const packageLines = packages.map(function toLine(name,): string {
      return `package:${name}`;
    },);
    process.stdout
      .write(`${packageLines.join('\n',)}\n`,);
  }
  else if (shell === `cmd appops query-op ${AUTO_REVOKE_OP} ignore`) {
    process.stdout
      .write(exemption.length === 0
        ? 'No operations.\n'
        : `${exemption.join('\n',)}\n`,);
  }
  else {
    /**
     Words of the appops set request.
     */
    const [tool, group, action, packageName, operation, mode, ...extra] = shell.split(' ',);
    if ((tool !== 'cmd')
      || (group !== 'appops')
      || (action !== 'set')
      || (operation !== AUTO_REVOKE_OP)
      || (extra.length > 0)
      || (packageName === undefined)
      || (mode === undefined)) {
      fail(`unexpected request: adb -s ${deviceSerial ?? ''} shell ${shell}`,);
    }
    if (!packages.includes(packageName,))
      fail(`unknown package ${packageName}`,);
    if ((mode !== 'ignore') && (mode !== 'default'))
      fail(`unknown appops mode ${mode}`,);
    /**
     Exempt packages after the requested mode is applied.
     */
    const nextExemption = exemption.filter(function keepsOther(name,): boolean {
      return name !== packageName;
    },);
    if (mode === 'ignore')
      nextExemption.push(packageName,);
    /**
     Exemption field of the updated state line.
     */
    const exemptionText = nextExemption.length === 0 ? '-' : nextExemption.join(',',);
    /**
     Updated state file lines for every device.
     */
    const updatedLines = deviceLines.map(function updateLine(line,): string {
      /**
       Fields of this device's state line.
       */
      const fields = line.split(' ',);
      if (fields[0] !== deviceSerial)
        return line;
      return `${fields[0] ?? ''} ${fields[1] ?? ''} ${packagesField} ${exemptionText}`;
    },);
    await writeFile(
      stateFilePath,
      `${updatedLines.join('\n',)}\n`,
    );
  }
}
else {
  fail(`unexpected request: adb ${args.join(' ',)}`,);
}
