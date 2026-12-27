/**
 The desktop app's Cargo metadata JSON and the `cargo metadata` call: reading a packages entry and the fields the
 package walk needs.

 @module
 */

import {
  requiredEnvironment,
  runProgram,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 The desktop app's folder from the repository root.
 */
export const APP_FOLDER: string = 'package/music-player/desktop-app';

/**
 The desktop app's manifest from the repository root.
 */
const APP_MANIFEST = `${APP_FOLDER}/Cargo.toml`;

/**
 The app's target directory from the repository root, shared by every package's tests.
 */
export const APP_TARGET_DIRECTORY: string = `${APP_FOLDER}/target`;

/**
 What {@link objectOf} answers for a JSON value that is neither object nor array.
 */
export const NOT_AN_OBJECT: unique symbol = Symbol('JSON value whose type is neither object nor array',);

/**
 What {@link textFieldOf} answers for a field that is absent or not a text string.
 */
export const NOT_TEXT: unique symbol = Symbol('JSON field that is absent or not a text string',);

/**
 What {@link metadataPackageOf} answers for a packages entry missing its identifier, name or manifest path.
 */
export const NOT_A_PACKAGE: unique symbol = Symbol('packages entry missing its identifier, name or manifest path',);

/**
 One package entry as the metadata document holds it.
 */
export type MetadataPackage = {
  /**
   The package identifier.
   */
  readonly id: string;
  /**
   The package name.
   */
  readonly name: string;
  /**
   The manifest path.
   */
  readonly manifestPath: string;
  /**
   The package's target names.
   */
  readonly targetNames: readonly string[];
};

/**
 Checks that parsed JSON is an object and returns it without a type assertion.

 @param value - Parsed JSON

 @returns The object, or {@link NOT_AN_OBJECT}

 @example
 ```ts
 const object = objectOf({ name: 'music-player', });
 ```
 */
export function objectOf(value: unknown,): object | typeof NOT_AN_OBJECT {
  if (((typeof value) !== 'object') || (value === null)
    || Array.isArray(value,))
    return NOT_AN_OBJECT;
  return value;
}

/**
 Reads a string field from an object.

 @param object - Object to read

 @param key - Field name

 @returns The string, or {@link NOT_TEXT} for a missing or non-string field

 @example
 ```ts
 const name = textFieldOf({ object, key: 'name', });
 ```
 */
export function textFieldOf({
  object,
  key,
}: {
  readonly object: object;
  readonly key: string;
},): string | typeof NOT_TEXT {
  /**
   The value at the field.
   */
  const value: unknown = Reflect.get(
    object,
    key,
  );
  return (typeof value) === 'string' ? value : NOT_TEXT;
}

/**
 Reads an array field from an object.

 @param object - Object to read

 @param key - Field name

 @returns The array, or none when the field is absent or not an array

 @example
 ```ts
 const packages = arrayFieldOf({ object, key: 'packages', });
 ```
 */
export function arrayFieldOf({
  object,
  key,
}: {
  readonly object: object;
  readonly key: string;
},): readonly unknown[] {
  /**
   The value at the field.
   */
  const value: unknown = Reflect.get(
    object,
    key,
  );
  return Array.isArray(value,) ? value : [];
}

/**
 One package as the metadata document holds it.

 @param value - One entry of `packages`

 @returns The package, or {@link NOT_A_PACKAGE} when it lacks a name, identifier or manifest path

 @example
 ```ts
 const packageEntry = metadataPackageOf(entry);
 ```
 */
export function metadataPackageOf(value: unknown,): MetadataPackage | typeof NOT_A_PACKAGE {
  /**
   The entry as an object.
   */
  const object = objectOf(value,);
  if (object === NOT_AN_OBJECT)
    return NOT_A_PACKAGE;
  /**
   The package name.
   */
  const name = textFieldOf({
    object,
    key: 'name',
  },);
  /**
   The package identifier.
   */
  const id = textFieldOf({
    object,
    key: 'id',
  },);
  /**
   The manifest path.
   */
  const manifestPath = textFieldOf({
    object,
    key: 'manifest_path',
  },);
  if ((name === NOT_TEXT) || (id === NOT_TEXT)
    || (manifestPath === NOT_TEXT))
    return NOT_A_PACKAGE;
  /**
   The package's targets.
   */
  const targets = arrayFieldOf({
    object,
    key: 'targets',
  },);
  /**
   The target names Cargo printed.
   */
  const targetNames = targets.flatMap(function targetNameOf(target: unknown,): readonly string[] {
    /**
     The target as an object.
     */
    const targetObject = objectOf(target,);
    if (targetObject === NOT_AN_OBJECT)
      return [];
    /**
     The target's name.
     */
    const targetName = textFieldOf({
      object: targetObject,
      key: 'name',
    },);
    return targetName === NOT_TEXT ? [] : [targetName,];
  },);
  return {
    id,
    name,
    manifestPath,
    targetNames,
  };
}

/**
 Reads `cargo metadata` for the desktop app for the target of the run.

 @param cwd - Checkout root

 @param target - Target triple of the run

 @returns The parsed document

 @throws {@link StepExitError} With Cargo's status when it fails, or 1 when its output is not JSON

 @example
 ```ts
 const metadata = await readAppCargoMetadata({ cwd: process.cwd(), target: 'x86_64-pc-windows-msvc' });
 ```
 */
export async function readAppCargoMetadata({
  cwd,
  target,
}: {
  readonly cwd: string;
  readonly target: string;
},): Promise<unknown> {
  /**
   What Cargo printed.
   */
  const result = await runProgram({
    file: 'cargo',
    args: [
      'metadata',
      '--format-version',
      '1',
      '--locked',
      '--filter-platform',
      target,
      '--manifest-path',
      APP_MANIFEST,
    ],
    cwd,
    captureStdout: true,
  },);
  if (result.status !== 0)
    throw new StepExitError(result.status,);
  try {
    return JSON.parse(result.stdout,) as unknown;
  }
  catch (error) {
    sayOnStandardError(`::error::cargo metadata did not print JSON (${String(error,)}). Run the step from the repository root after the checkout step, so that ${APP_MANIFEST} exists and its lock file is committed.`,);
    throw new StepExitError(1,);
  }
}
