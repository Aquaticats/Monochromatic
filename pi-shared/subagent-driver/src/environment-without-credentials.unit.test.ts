/**
 What Pi's environment may hold: a name rule that fails closed, and the few names kept in spite of it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  carriesCredentialName,
  CREDENTIAL_NAME_WORDS,
  stripCredentialsFromEnvironment,
  VARIABLES_KEPT_DESPITE_CREDENTIAL_NAME,
} from '../dist/final/node/index.mjs';

/**
 A value a test can look for, so a leak shows as a value rather than as a name.
 */
const CREDENTIAL_VALUE = 'value-that-must-not-reach-a-command';

/**
 A value whose name carries no credential word, which every call must keep.
 */
const ORDINARY_VALUE = 'value-any-command-may-read';

/**
 The variables that let a program reach the owner's desktop display, which Pi and anything it starts must not inherit.
 */
const OWNER_DISPLAY_VARIABLES = [
  'DISPLAY',
  'WAYLAND_DISPLAY',
  'XAUTHORITY',
] as const;

/**
 The session bus address the desktop notification of an agent sends over, which Pi must keep.
 */
const SESSION_BUS_ADDRESS = 'unix:path=/run/user/0/probe-bus';

await describe({
  name: '',
  children: [
    describe({
      name: carriesCredentialName.name,
      children: [
        ...CREDENTIAL_NAME_WORDS.map(function mapWord(word,) {
          return it({
            name: `answers true for a name carrying ${word}`,
            fn: async () => {
              expect(carriesCredentialName({ name: `EXAMPLE_${word}`, },),).toBe(true,);
            },
          },);
        },),
        it({
          name: 'answers true whatever the letter case',
          fn: async () => {
            expect(carriesCredentialName({ name: 'example_api_token', },),).toBe(true,);
            expect(carriesCredentialName({ name: 'ExamplePassword', },),).toBe(true,);
            expect(carriesCredentialName({ name: 'someApiKey', },),).toBe(true,);
            expect(carriesCredentialName({ name: 'aws_credentials', },),).toBe(true,);
          },
        },),
        it({
          name: 'answers false for a name carrying none of the words',
          fn: async () => {
            expect(carriesCredentialName({ name: 'HOME', },),).toBe(false,);
            expect(carriesCredentialName({ name: 'PATH', },),).toBe(false,);
            expect(carriesCredentialName({ name: 'EXAMPLE_SHELL', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: stripCredentialsFromEnvironment.name,
      children: [
        it({
          name: 'removes a variable for every credential word and keeps nothing of them',
          fn: async () => {
            /**
             One variable per credential word, so a word left out of the rule shows.
             */
            const environment: NodeJS.ProcessEnv = Object.fromEntries(
              CREDENTIAL_NAME_WORDS.map(function toVariable(word,) {
                return [`EXAMPLE_${word}`, CREDENTIAL_VALUE,];
              },),
            );
            const stripped = stripCredentialsFromEnvironment({ environment, },);
            expect(stripped.removedNames,).toEqual(
              CREDENTIAL_NAME_WORDS.map(function toName(word,) {
                return `EXAMPLE_${word}`;
              },)
                .toSorted(),
            );
            expect(Object.keys(stripped.environment,),).toEqual([],);
            expect(JSON.stringify(stripped.environment,),).not.toContain(CREDENTIAL_VALUE,);
          },
        },),
        it({
          name: 'keeps the variables whose names carry no credential word',
          fn: async () => {
            const stripped = stripCredentialsFromEnvironment({
              environment: {
                HOME: ORDINARY_VALUE,
                PATH: ORDINARY_VALUE,
              },
            },);
            expect(stripped.environment,).toEqual({
              HOME: ORDINARY_VALUE,
              PATH: ORDINARY_VALUE,
            },);
            expect(stripped.removedNames,).toEqual([],);
          },
        },),
        it({
          name: 'removes the credential and keeps the rest in the same call',
          fn: async () => {
            const stripped = stripCredentialsFromEnvironment({
              environment: {
                EXAMPLE_GITHUB_TOKEN: CREDENTIAL_VALUE,
                HOME: ORDINARY_VALUE,
              },
            },);
            expect(Object.hasOwn(stripped.environment, 'EXAMPLE_GITHUB_TOKEN',),).toBe(false,);
            expect(stripped.environment.HOME,).toBe(ORDINARY_VALUE,);
            expect(stripped.removedNames,).toEqual(['EXAMPLE_GITHUB_TOKEN',],);
          },
        },),
        ...OWNER_DISPLAY_VARIABLES.map(function mapOwnerDisplayVariable(name,) {
          return it({
            name: `removes ${name}, which reaches the owner's desktop display, and keeps the session bus address`,
            fn: async () => {
              const stripped = stripCredentialsFromEnvironment({
                environment: {
                  [name]: CREDENTIAL_VALUE,
                  DBUS_SESSION_BUS_ADDRESS: SESSION_BUS_ADDRESS,
                },
              },);
              expect(stripped.environment,).toEqual({ DBUS_SESSION_BUS_ADDRESS: SESSION_BUS_ADDRESS, },);
              expect(stripped.removedNames,).toEqual([name,],);
              expect(JSON.stringify(stripped.environment,),).not.toContain(CREDENTIAL_VALUE,);
            },
          },);
        },),
        it({
          name: 'removes all three owner display variables together and reports each name',
          fn: async () => {
            const stripped = stripCredentialsFromEnvironment({
              environment: {
                ...Object.fromEntries(OWNER_DISPLAY_VARIABLES.map(function toVariable(name,) {
                  return [name, CREDENTIAL_VALUE,];
                },),),
                DBUS_SESSION_BUS_ADDRESS: SESSION_BUS_ADDRESS,
              },
            },);
            expect(stripped.environment,).toEqual({ DBUS_SESSION_BUS_ADDRESS: SESSION_BUS_ADDRESS, },);
            expect(stripped.removedNames,).toEqual([...OWNER_DISPLAY_VARIABLES,].toSorted(),);
          },
        },),
        it({
          name: 'leaves the environment it was handed untouched',
          fn: async () => {
            const environment: NodeJS.ProcessEnv = {
              EXAMPLE_GITHUB_TOKEN: CREDENTIAL_VALUE,
              HOME: ORDINARY_VALUE,
            };
            /**
             The same environment as it was before the call.
             */
            const before = { ...environment, };
            stripCredentialsFromEnvironment({ environment, },);
            expect(environment,).toEqual(before,);
          },
        },),
        it({
          name: 'answers an empty environment for an empty one, having removed nothing',
          fn: async () => {
            const stripped = stripCredentialsFromEnvironment({ environment: {}, },);
            expect(stripped.environment,).toEqual({},);
            expect(stripped.removedNames,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'VARIABLES_KEPT_DESPITE_CREDENTIAL_NAME',
      children: [
        it({
          name: 'is empty, because no credential-named variable is kept in Pi\'s environment',
          fn: async () => {
            expect(VARIABLES_KEPT_DESPITE_CREDENTIAL_NAME,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'CREDENTIAL_NAME_WORDS',
      children: [
        it({
          name: 'holds the words the brief names, each upper case, so the rule reads one way',
          fn: async () => {
            expect(CREDENTIAL_NAME_WORDS,).toEqual([
              'TOKEN',
              'SECRET',
              'KEY',
              'PASSWORD',
              'CREDENTIAL',
              'AUTH',
            ],);
          },
        },),
      ],
    },),
  ],
},);
