/**
 Reads the model catalog the installed `@earendil-works/pi-ai` ships.

 Both verification surfaces read this instead of pinning a copy: the unit suite asserts
 the rule's invariants over it, and the gated host task asks it which models and
 providers to look at. A catalog that moves therefore changes what is checked and never
 turns a check red on its own.

 Only chat models are read, because the plugin's pass reads `ModelRegistry.getAll()`,
 which reports chat models alone. Image and classifier models are counted by a live host
 instead, since a wrong count there is a filtering defect rather than a rule input.

 @internal

 @module
 */

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import { fileURLToPath, } from 'node:url';
import type { CatalogEntry, } from './retirement-rule.ts';

//region Constants

/**
 File the catalog's own stamp lives in, beside the per-provider documents.

 The manifest is not a provider document, so the reader skips it while walking providers.
 */
const MANIFEST_FILE = '.manifest.json';

/**
 Suffix every per-provider catalog document carries.
 */
const PROVIDER_FILE_SUFFIX = '.json';

//endregion Constants

//region Types

/**
 One chat model exactly as the installed catalog declares it.
 */
export type InstalledChatModel = {
  /**
   Provider the document belongs to, taken from its file name.
   */
  readonly provider: string;
  /**
   API type the model is served under.
   */
  readonly api: string;
  /**
   Model id the document carries.
   */
  readonly id: string;
  /**
   Endpoint the catalog declares, empty when pi composes the endpoint elsewhere.

   A configuration registration cannot re-declare a model without one, which is what
   puts its provider on the wrapper path.
   */
  readonly baseUrl: string;
  /**
   Context window the catalog declares, which every chat model carries.
   */
  readonly contextWindow: number;
  /**
   How many thinking levels the catalog maps, read from the model's level map.
   */
  readonly thinkingLevels: number;
};

/**
 One reading of the installed catalog.
 */
export type InstalledCatalog = {
  /**
   Timestamp the catalog's manifest declares, which names the catalog this reading saw.
   */
  readonly generatedAt: string;
  /**
   Schema version the manifest declares, so a reader can tell two shapes apart.
   */
  readonly schemaVersion: number;
  /**
   Chat models in provider file and API order.
   */
  readonly chatModels: readonly InstalledChatModel[];
};

/**
 What {@link readJsonRecord} found at one path.
 */
type ReadDocument = {
  /**
   Provider id the file name carried.
   */
  readonly provider: string;
  /**
   Parsed document.
   */
  readonly document: Record<string, unknown>;
};

//endregion Types

//region Guards

/**
 Test whether an unknown value is a plain object record.

 @param value - parsed JSON value

 @returns whether the value can be read by key

 @example
 ```typescript
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Test whether an unknown value is one catalog chat model record.

 @param value - value from a provider document

 @returns whether the record carries an id and declares the chat type

 @example
 ```typescript
 isChatModel({ id: 'glm-5.3', type: 'chat' }); // true
 ```
 */
function isChatModel(
  value: unknown,
): value is Readonly<Record<string, unknown>> & { readonly id: string; } {
  return isRecord(value,)
    && ((typeof value.id) === 'string')
    && (value.type === 'chat');
}

/**
 Read one string field out of a record.

 @param record - record to read

 @param key - field name

 @returns the field value

 @throws when the field is missing or is not a string

 @example
 ```typescript
 readString({ record: { generatedAt: 'now' }, key: 'generatedAt' }); // 'now'
 ```
 */
function readString(
  {
    record,
    key,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly key: string;
  },
): string {
  /**
   Value stored under the key.
   */
  const value = record[key];
  if ((typeof value) !== 'string')
    throw new Error(`catalog manifest field ${key} is not a string`,);
  return value;
}

/**
 Read one number field out of a record.

 @param record - record to read

 @param key - field name

 @returns the field value

 @throws when the field is missing or is not a number

 @example
 ```typescript
 readNumber({ record: { schemaVersion: 6 }, key: 'schemaVersion' }); // 6
 ```
 */
function readNumber(
  {
    record,
    key,
  }: {
    readonly record: Readonly<Record<string, unknown>>;
    readonly key: string;
  },
): number {
  /**
   Value stored under the key.
   */
  const value = record[key];
  if ((typeof value) !== 'number')
    throw new Error(`catalog manifest field ${key} is not a number`,);
  return value;
}

//endregion Guards

//region Reading

/**
 Resolve the installed catalog directory through pi-ai's public export subpath.

 @returns absolute path of the directory holding one JSON file per provider

 @example
 ```typescript
 catalogDirectory(); // '/.../pi-ai/dist/providers/data'
 ```
 */
export function catalogDirectory(): string {
  /**
   Resolved URL of pi-ai's provider entry, which sits beside the data directory.
   */
  const providersEntry = import.meta.resolve('@earendil-works/pi-ai/providers/all');
  return fileURLToPath(new URL(
    'data/',
    providersEntry,
  ),);
}

/**
 Parse one JSON document from the catalog directory.

 @param path - file to read

 @param provider - provider id that file name carries

 @returns the parsed document with the provider it belongs to

 @throws when the file does not hold a JSON object

 @example
 ```typescript
 await readJsonRecord({ path: '/.../openai-codex.json', provider: 'openai-codex' });
 ```
 */
async function readJsonRecord(
  {
    path,
    provider,
  }: {
    readonly path: string;
    readonly provider: string;
  },
): Promise<ReadDocument> {
  /**
   Parsed file contents.
   */
  const parsed: unknown = JSON.parse(
    await readFile(
      path,
      'utf8',
    ),
  ) as unknown;
  if (!isRecord(parsed,))
    throw new Error(`catalog file ${path} does not hold a JSON object`,);
  return {
    provider,
    document: parsed,
  };
}

/**
 Turn one catalog model record into the reading this package compares.

 @param identity - provider, API, and id the record sits under

 @param model - model record from a provider document

 @returns the model with the fields a verification reads

 @throws when the record declares no context window, which every chat model carries

 @example
 ```typescript
 toChatModel({ identity: { provider: 'azure', api: 'azure-openai-responses', id: 'gpt-4.1' } }, record);
 ```
 */
function toChatModel(
  {
    identity,
    model,
  }: {
    readonly identity: {
      readonly provider: string;
      readonly api: string;
      readonly id: string;
    };
    readonly model: Readonly<Record<string, unknown>>;
  },
): InstalledChatModel {
  return {
    provider: identity.provider,
    api: identity.api,
    id: identity.id,
    baseUrl: (typeof model.baseUrl) === 'string' ? model.baseUrl : '',
    contextWindow: readNumber({
      record: model,
      key: 'contextWindow',
    },),
    thinkingLevels: isRecord(model.thinkingLevelMap,)
      ? Object.keys(model.thinkingLevelMap,)
        .length
      : 0,
  };
}

/**
 Read every chat model one provider document declares.

 @param document - parsed provider document

 @param provider - provider id its file name carries

 @returns chat models in document order

 @example
 ```typescript
 chatModelsOf({ document: { 'azure-openai-responses': {} }, provider: 'azure' });
 ```
 */
function chatModelsOf(
  {
    document,
    provider,
  }: {
    readonly document: Readonly<Record<string, unknown>>;
    readonly provider: string;
  },
): InstalledChatModel[] {
  /**
   Chat models collected so far.
   */
  const models: InstalledChatModel[] = [];
  for (const [api, declared,] of Object.entries(document,)) {
    if (!isRecord(declared,))
      continue;
    for (const model of Object.values(declared,)) {
      if (!isChatModel(model,))
        continue;
      models.push(toChatModel({
        identity: {
          provider,
          api,
          id: model.id,
        },
        model,
      },),);
    }
  }
  return models;
}

/**
 Read every chat model the installed catalog declares.

 @returns chat models in provider file and API order

 @example
 ```typescript
 await readChatModels(); // 1666 models of the 2026-12-03 catalog
 ```
 */
async function readChatModels(): Promise<InstalledChatModel[]> {
  /**
   Directory holding one JSON file per provider.
   */
  const directory = catalogDirectory();
  /**
   Provider documents to read, in file-name order.
   */
  const files = (await readdir(directory,)).toSorted()
    .filter(function isProviderDocument(file,) {
      return file.endsWith(PROVIDER_FILE_SUFFIX,) && (file !== MANIFEST_FILE);
    },);
  /**
   Every provider document, read at once.
   */
  const documents = await Promise.all(files.map(function readOne(file,) {
    return readJsonRecord({
      path: `${directory}/${file}`,
      provider: file.slice(
        0,
        -PROVIDER_FILE_SUFFIX.length,
      ),
    },);
  },),);
  /**
   Chat models collected so far.
   */
  const models: InstalledChatModel[] = [];
  for (const document of documents)
    models.push(...chatModelsOf(document,),);
  return models;
}

/**
 Read the installed catalog once.

 @returns the manifest's stamp and schema version with every chat model it declares

 @example
 ```typescript
 const { chatModels, generatedAt } = await readInstalledCatalog();
 ```
 */
export async function readInstalledCatalog(): Promise<InstalledCatalog> {
  /**
   Parsed manifest, which carries the stamp naming this catalog.
   */
  const manifest = await readJsonRecord({
    path: `${catalogDirectory()}/${MANIFEST_FILE}`,
    provider: MANIFEST_FILE,
  },);
  return {
    generatedAt: readString({
      record: manifest.document,
      key: 'generatedAt',
    },),
    schemaVersion: readNumber({
      record: manifest.document,
      key: 'schemaVersion',
    },),
    chatModels: await readChatModels(),
  };
}

/**
 Reduce a catalog reading to the entries the retirement rule orders.

 @param models - chat models to reduce

 @returns one entry per model, carrying only the identity the rule compares

 @example
 ```typescript
 toCatalogEntries({ models: catalog.chatModels });
 ```
 */
export function toCatalogEntries(
  {
    models,
  }: {
    readonly models: readonly InstalledChatModel[];
  },
): CatalogEntry[] {
  return models.map(function toEntry(model,) {
    return {
      provider: model.provider,
      api: model.api,
      modelId: model.id,
    };
  },);
}

//endregion Reading
