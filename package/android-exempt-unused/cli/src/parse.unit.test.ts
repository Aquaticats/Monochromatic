/**
 Tests for the pure adb-output parsers.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AdbCommandError,
  isValidPackageName,
  parseDevices,
  parseExemptedGet,
  parseExemptedQuery,
  parsePackageList,
} from '../dist/final/node/index.mjs';

await describe({
  name: 'parse',
  children: [
    describe({
      name: isValidPackageName.name,
      children: [
        it({
          name: 'accepts a dotted application id',
          fn: async () => {
            expect(isValidPackageName({ name: 'com.example.app', },),).toBe(true,);
          },
        },),
        it({
          name: 'rejects empty, spaced, and shell-metachar names',
          fn: async () => {
            expect(isValidPackageName({ name: '', },),).toBe(false,);
            expect(isValidPackageName({ name: 'com example', },),).toBe(false,);
            expect(isValidPackageName({ name: 'com;rm -rf', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: parsePackageList.name,
      children: [
        it({
          name: 'strips the package: prefix',
          fn: async () => {
            expect(parsePackageList({ stdout: 'package:com.a\npackage:com.b\n', },),).toEqual(['com.a', 'com.b',],);
          },
        },),
        it({
          name: 'drops blank lines, CR, and non-package lines',
          fn: async () => {
            expect(
              parsePackageList({ stdout: 'warning: noise\npackage:com.a\r\n\npackage:com.b\r\n', },),
            ).toEqual(['com.a', 'com.b',],);
          },
        },),
        it({
          name: 'throws on an unparseable package name',
          fn: async () => {
            expect(function parseInvalid() {
              parsePackageList({ stdout: 'package:com a\n', },);
            },)
              .toThrow(AdbCommandError,);
          },
        },),
      ],
    },),
    describe({
      name: parseDevices.name,
      children: [
        it({
          name: 'parses serial and state, skipping the header',
          fn: async () => {
            expect(parseDevices({ stdout: 'List of devices attached\nABC123\tdevice\n', },),).toEqual([
              { serial: 'ABC123', state: 'device', },
            ],);
          },
        },),
        it({
          name: 'keeps every state and skips daemon chatter',
          fn: async () => {
            const stdout = '* daemon not running; starting now\n'
              + 'List of devices attached\n'
              + 'ABC\tdevice\n'
              + 'XYZ\tunauthorized\n'
              + 'emulator-5554\toffline\n';
            expect(parseDevices({ stdout, },),).toEqual([
              { serial: 'ABC', state: 'device', },
              { serial: 'XYZ', state: 'unauthorized', },
              { serial: 'emulator-5554', state: 'offline', },
            ],);
          },
        },),
        it({
          name: 'tolerates space separation',
          fn: async () => {
            expect(parseDevices({ stdout: 'ABC   device\n', },),).toEqual([{ serial: 'ABC', state: 'device', },],);
          },
        },),
      ],
    },),
    describe({
      name: parseExemptedQuery.name,
      children: [
        it({
          name: 'keeps bare valid package names',
          fn: async () => {
            expect(parseExemptedQuery({ stdout: 'com.a\ncom.b\n', },),).toEqual(['com.a', 'com.b',],);
          },
        },),
        it({
          name: 'accepts the No operations. line Android prints for an empty result',
          fn: async () => {
            expect(parseExemptedQuery({ stdout: 'No operations.\n', },),).toEqual([],);
          },
        },),
        it({
          name: 'throws instead of returning an empty set for empty output',
          fn: async () => {
            expect(function parseEmpty() {
              parseExemptedQuery({ stdout: '', },);
            },)
              .toThrow(AdbCommandError,);
          },
        },),
        it({
          name: 'throws on a line that is neither a package name nor No operations.',
          fn: async () => {
            expect(function parseChatter() {
              parseExemptedQuery({ stdout: 'Uid 10123:\ncom.a\n', },);
            },)
              .toThrow(AdbCommandError,);
          },
        },),
        it({
          name: 'throws when No operations. is mixed with package names',
          fn: async () => {
            expect(function parseMixed() {
              parseExemptedQuery({ stdout: 'com.a\nNo operations.\n', },);
            },)
              .toThrow(AdbCommandError,);
          },
        },),
      ],
    },),
    describe({
      name: parseExemptedGet.name,
      children: [
        it({
          name: 'reads the package op line Android prints',
          fn: async () => {
            expect(parseExemptedGet({ stdout: 'AUTO_REVOKE_PERMISSIONS_IF_UNUSED: ignore\n', },),).toBe(true,);
            expect(parseExemptedGet({ stdout: 'AUTO_REVOKE_PERMISSIONS_IF_UNUSED: default\n', },),).toBe(false,);
          },
        },),
        it({
          name: 'reads the Uid mode prefix and trailing time fields Android prints',
          fn: async () => {
            expect(
              parseExemptedGet({ stdout: 'Uid mode: AUTO_REVOKE_PERMISSIONS_IF_UNUSED: ignore; time=1s ago\n', },),
            ).toBe(true,);
          },
        },),
        it({
          name: 'reads No operations. with Default mode as not exempted and ignore as exempted',
          fn: async () => {
            expect(
              parseExemptedGet({ stdout: 'No operations.\nDefault mode: default\n', },),
            ).toBe(false,);
            expect(
              parseExemptedGet({ stdout: 'No operations.\nDefault mode: ignore\n', },),
            ).toBe(true,);
          },
        },),
        it({
          name: 'throws on empty output or a line Android does not print',
          fn: async () => {
            expect(function parseEmpty() {
              parseExemptedGet({ stdout: '', },);
            },)
              .toThrow(AdbCommandError,);
            expect(function parseUnknown() {
              parseExemptedGet({ stdout: 'AUTO_REVOKE_PERMISSIONS_IF_UNUSED: maybe\n', },);
            },)
              .toThrow(AdbCommandError,);
          },
        },),
      ],
    },),
  ],
},);
