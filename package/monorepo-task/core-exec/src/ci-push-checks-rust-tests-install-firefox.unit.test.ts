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
  MOZILLA_LIST_ASKED_AT_FILE,
  MOZILLA_LIST_FAILURE,
  MOZILLA_LIST_OPTION,
  OTHER_CRATE,
  WRONG_FINGERPRINT,
  prepareFixture,
  recordedCalls,
  runFirefoxInstall,
  runPrepareRunner,
  standInCalls,
  sudoCallsOf,
  sudoTouchedPackages,
  type StandInCall,
} from './ci-push-checks-rust-tests-install-firefox-fixture.ts';
import { aptGetUpdateArgumentsForUbuntuPackageLists, } from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  FIREFOX_APT_REPOSITORY_URL,
  FIREFOX_SIGNING_KEY_FINGERPRINT,
  FIREFOX_SIGNING_KEY_URL,
} from '../dist/final/node/ci-push-checks-rust-tests-testing.mjs';

/**
 The arguments that install Firefox.
 */
const INSTALL_FIREFOX = [
  'apt-get',
  'install',
  '--yes',
  '--no-install-recommends',
  '--allow-downgrades',
  'firefox',
];

/**
 The pause the timed case asks for, far longer than starting the stand-ins takes to differ.
 */
const TIMED_WAIT_MILLISECONDS = 500;

/**
 Pauses for the case where Mozilla's server never answers: one of 10 and one of 20 milliseconds fit, one of 40 does not.
 */
const SHORT_RETRY = {
  firstWaitMilliseconds: 10,
  maximumTotalWaitMilliseconds: 50,
};

/**
 The attempts that schedule allows: the first one and one after each pause that fits.
 */
const SHORT_RETRY_ATTEMPTS = 3;

/**
 What the step says when the other crates go on without Firefox.
 */
const GOES_ON = '::warning::Firefox was not installed';

/**
 The start of the output line that hands the leg's Ubuntu packages to the next step.
 */
const NEXT_STEP_OUTPUT = 'libraries=';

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
        /**
         The updates of package lists, in order.
         */
        const updates = sudoCalls.filter(function isUpdate(args: readonly string[],): boolean {
          return args.includes('update',);
        },);
        // Ubuntu's own lists and Mozilla's are asked, and no list of another vendor's server.
        expect(updates.length,).toBe(2,);
        expect(updates[0],).toStrictEqual(['apt-get', ...aptGetUpdateArgumentsForUbuntuPackageLists(),],);
        expect(updates[1],).toContain(MOZILLA_LIST_OPTION,);
        expect(updates[1],).toContain('Dir::Etc::sourceparts=-',);
        expect(updates[1],).toContain('--error-on=any',);
        expect(sudoCalls,).toContainEqual(INSTALL_FIREFOX,);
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
      name: 'asks for Mozilla\'s package list again after the pause when its server was taking a release in',
      fn: async function asksAgain() {
        await using fixture = await prepareFixture();
        const run = await runFirefoxInstall({
          fixture,
          failures: 1,
          updateRetry: {
            firstWaitMilliseconds: TIMED_WAIT_MILLISECONDS,
            maximumTotalWaitMilliseconds: TIMED_WAIT_MILLISECONDS,
          },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).not
          .toContain(GOES_ON,);
        const sudoCalls = sudoCallsOf(await standInCalls(fixture,),);
        expect(sudoCalls,).toContainEqual(INSTALL_FIREFOX,);
        const askedAt = await recordedCalls({
          fixture,
          name: MOZILLA_LIST_ASKED_AT_FILE,
        },);
        expect(askedAt.length,).toBe(2,);
        expect(Number(askedAt[1],) - Number(askedAt[0],),).toBeGreaterThanOrEqual(TIMED_WAIT_MILLISECONDS,);
      },
    },),
    it({
      name: 'goes on without Firefox and says what the server answered when every question inside the bound fails',
      fn: async function neverAnswered() {
        await using fixture = await prepareFixture();
        const run = await runFirefoxInstall({
          fixture,
          failures: SHORT_RETRY_ATTEMPTS + 1,
          updateRetry: SHORT_RETRY,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(GOES_ON,);
        expect(run.stderr,).toContain(`${FIREFOX_APT_REPOSITORY_URL} could not be fetched after ${String(SHORT_RETRY_ATTEMPTS,)} apt-get update attempts`,);
        expect(run.stderr,).toContain(MOZILLA_LIST_FAILURE,);
        const askedAt = await recordedCalls({
          fixture,
          name: MOZILLA_LIST_ASKED_AT_FILE,
        },);
        expect(askedAt.length,).toBe(SHORT_RETRY_ATTEMPTS,);
        const sudoCalls = sudoCallsOf(await standInCalls(fixture,),);
        expect(sudoCalls,).not
          .toContainEqual(INSTALL_FIREFOX,);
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
      name: 'names what to do and lets the other crates be tested when the key fingerprint is not Mozilla\'s documented one, before trusting the source',
      fn: async function wrongFingerprint() {
        await using fixture = await prepareFixture();
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
          env: { FAKE_GPG_FINGERPRINT: WRONG_FINGERPRINT, },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(GOES_ON,);
        expect(run.githubOutput,).toContain(NEXT_STEP_OUTPUT,);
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
      name: 'names what to do and lets the other crates be tested when gpg cannot read the downloaded key',
      fn: async function unreadableKey() {
        await using fixture = await prepareFixture();
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
          env: { FAKE_GPG_EXIT: '1', },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(GOES_ON,);
        expect(run.githubOutput,).toContain(NEXT_STEP_OUTPUT,);
        expect(run.stderr,).toContain('could not be read by gpg',);
        expect(run.stderr,).toContain('update FIREFOX_SIGNING_KEY_FINGERPRINT',);
        const calls = await standInCalls(fixture,);
        const touched = sudoTouchedPackages(sudoCallsOf(calls,),);
        expect(touched,).toBe(false,);
      },
    },),
    it({
      name: 'names what to do and lets the other crates be tested when the signing key cannot be downloaded',
      fn: async function downloadFails() {
        await using fixture = await prepareFixture({ keyStatus: 404, },);
        const run = await runPrepareRunner({
          fixture,
          packages: FIREFOX_CRATE,
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(GOES_ON,);
        expect(run.githubOutput,).toContain(NEXT_STEP_OUTPUT,);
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
