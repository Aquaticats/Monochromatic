/**
 Exercises the Firefox install of the Rust tests prepare-runner step through a subprocess, as the workflow starts it.

 The source file is run, not a built copy of it, because the runner runs it from source. `gpg`, `sudo` and `firefox` are
 stand-ins; the fixture's `curl` serves the signing key. `PATH` holds only the fixture's programs, so a real `firefox`
 on the machine that runs the tests cannot hide a missing one.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { readFile, } from 'node:fs/promises';

import {
  FAKE_FIREFOX_SOURCE,
  FIREFOX_CRATE,
  OTHER_CRATE,
  WRONG_FINGERPRINT,
  prepareFixture,
  recordedCalls,
  runPrepareRunner,
  standInCalls,
  sudoCallsOf,
  sudoTouchedPackages,
  type StandInCall,
} from './ci-push-checks-rust-tests-install-firefox-fixture.ts';
import {
  FIREFOX_APT_REPOSITORY_URL,
  FIREFOX_SIGNING_KEY_FINGERPRINT,
  FIREFOX_SIGNING_KEY_URL,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

await describe({
  name: 'the Firefox install of the Rust tests prepare-runner',
  children: [
    it({
      name: 'installs Mozilla\'s Firefox package when the leg has a crate that needs it and PATH has none',
      fn: async function installsMozillaFirefox() {
        await using fixture = await prepareFixture();
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
          env: { FAKE_GPG_FINGERPRINT: FIREFOX_SIGNING_KEY_FINGERPRINT, },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('Installed Mozilla\'s Firefox package from packages.mozilla.org',);
        const calls = await standInCalls(fixture,);
        const gpgIndex = calls.findIndex(function isGpg(call: StandInCall,): boolean {
          return call.program === 'gpg';
        },);
        expect(gpgIndex,).toBeGreaterThanOrEqual(0,);
        expect(calls[gpgIndex]?.args,).toContain('--show-keys',);
        const sudoCalls = sudoCallsOf(calls,);
        expect(sudoTouchedPackages(sudoCalls,),).toBe(true,);
        expect(sudoCalls,).toContainEqual(['install', '--directory', '--mode=0755', '/etc/apt/keyrings',],);
        expect(sudoCalls.some(function installsKey(args: readonly string[],): boolean {
          return (args[0] === 'install') && (args.at(-1) === '/etc/apt/keyrings/packages.mozilla.org.asc');
        },),).toBe(true,);
        const sourceInstall = sudoCalls.find(function installsSource(args: readonly string[],): boolean {
          return (args[0] === 'install') && (args.at(-1) === '/etc/apt/sources.list.d/mozilla.sources');
        },);
        expect(sourceInstall,).toBeDefined();
        expect(await readFile(sourceInstall?.[2] ?? '', 'utf8',),).toContain(`URIs: ${FIREFOX_APT_REPOSITORY_URL}`,);
        expect(await readFile(sourceInstall?.[2] ?? '', 'utf8',),).toContain('Suites: mozilla',);
        const preferencesInstall = sudoCalls.find(function installsPreferences(args: readonly string[],): boolean {
          return (args[0] === 'install') && (args.at(-1) === '/etc/apt/preferences.d/mozilla');
        },);
        expect(preferencesInstall,).toBeDefined();
        const preferences = await readFile(preferencesInstall?.[2] ?? '', 'utf8',);
        expect(preferences,).toContain('Pin: origin packages.mozilla.org',);
        expect(preferences,).toContain('Pin-Priority: 1000',);
        expect(preferences,).toContain('Package: firefox',);
        expect(preferences,).toContain('Pin-Priority: -1',);
        expect(sudoCalls,).toContainEqual(['apt-get', 'update',],);
        expect(sudoCalls,).toContainEqual(['apt-get', 'install', '--yes', '--no-install-recommends', '--allow-downgrades', 'firefox',],);
        const curlCalls = await recordedCalls({
          fixture,
          name: 'curl-calls.jsonl',
        },);
        expect(curlCalls.flat(),).toContain(FIREFOX_SIGNING_KEY_URL,);
        const firstPackageChange = calls.findIndex(function changes(call: StandInCall,): boolean {
          return (call.program === 'sudo')
            && ((call.args[0] === 'install') || (call.args[0] === 'apt-get'));
        },);
        expect(gpgIndex,).toBeLessThan(firstPackageChange,);
      },
    },),
    it({
      name: 'installs nothing when firefox already answers on PATH',
      fn: async function firefoxPresent() {
        await using fixture = await prepareFixture();
        await fixture.writeProgram({
          name: 'firefox',
          source: FAKE_FIREFOX_SOURCE,
        },);
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('Firefox is already on PATH',);
        const calls = await standInCalls(fixture,);
        expect(calls.filter(function isGpg(call: StandInCall,): boolean {
          return call.program === 'gpg';
        },),).toStrictEqual([],);
        const touched = sudoTouchedPackages(sudoCallsOf(calls,),);
        expect(touched,).toBe(false,);
        expect(await recordedCalls({
          fixture,
          name: 'curl-calls.jsonl',
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'installs nothing for a leg whose crates do not need Firefox',
      fn: async function noFirefoxCrate() {
        await using fixture = await prepareFixture();
        const run = await runPrepareRunner({
          fixture,
          packages: OTHER_CRATE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('Firefox false',);
        const calls = await standInCalls(fixture,);
        expect(calls.filter(function isGpg(call: StandInCall,): boolean {
          return call.program === 'gpg';
        },),).toStrictEqual([],);
        const touched = sudoTouchedPackages(sudoCallsOf(calls,),);
        expect(touched,).toBe(false,);
        expect(await recordedCalls({
          fixture,
          name: 'curl-calls.jsonl',
        },),).toStrictEqual([],);
      },
    },),
    it({
      name: 'ends red with what to do when the key fingerprint is not Mozilla\'s documented one, before trusting the source',
      fn: async function wrongFingerprint() {
        await using fixture = await prepareFixture();
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
          env: { FAKE_GPG_FINGERPRINT: WRONG_FINGERPRINT, },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`has fingerprint ${WRONG_FINGERPRINT}`,);
        expect(run.stderr,).toContain(`not Mozilla's documented ${FIREFOX_SIGNING_KEY_FINGERPRINT}`,);
        expect(run.stderr,).toContain('update FIREFOX_SIGNING_KEY_FINGERPRINT',);
        const calls = await standInCalls(fixture,);
        expect(calls.some(function isGpg(call: StandInCall,): boolean {
          return call.program === 'gpg';
        },),).toBe(true,);
        const touched = sudoTouchedPackages(sudoCallsOf(calls,),);
        expect(touched,).toBe(false,);
      },
    },),
    it({
      name: 'ends red with what to do when gpg cannot read the downloaded key',
      fn: async function unreadableKey() {
        await using fixture = await prepareFixture();
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
          env: { FAKE_GPG_EXIT: '1', },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('could not be read by gpg',);
        expect(run.stderr,).toContain('update FIREFOX_SIGNING_KEY_FINGERPRINT',);
        const calls = await standInCalls(fixture,);
        const touched = sudoTouchedPackages(sudoCallsOf(calls,),);
        expect(touched,).toBe(false,);
      },
    },),
    it({
      name: 'ends red with what to do when the signing key cannot be downloaded',
      fn: async function downloadFails() {
        await using fixture = await prepareFixture({ keyStatus: 404, },);
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain(`could not be downloaded from ${FIREFOX_SIGNING_KEY_URL}`,);
        expect(run.stderr,).toContain('packages.mozilla.org',);
        const calls = await standInCalls(fixture,);
        expect(calls.filter(function isGpg(call: StandInCall,): boolean {
          return call.program === 'gpg';
        },),).toStrictEqual([],);
        const touched = sudoTouchedPackages(sudoCallsOf(calls,),);
        expect(touched,).toBe(false,);
      },
    },),
  ],
},);
