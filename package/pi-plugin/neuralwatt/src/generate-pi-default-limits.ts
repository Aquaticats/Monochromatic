/**
 Generator for the Pi default pair: the context window and output cap Pi gives a
 model that declares neither.

 The owner's answer of 2026-11-30 ("Generate at build",
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`)
 moved this package's copy of that pair out of a typed constant and into a file a
 build writes from the installed Pi, read through Pi's public `ModelRuntime`:
 Pi composes a model declared without limits through
 `dist/core/provider-composer.js` (`modelFromJson`, `contextWindow: definition
 .contextWindow ?? 128000` and `maxTokens: definition.maxTokens ?? 16384` at
 1.7.0), so a model registered without either limit comes back carrying whatever
 Pi gives it.

 The write is not checked in (Git ignores `src/generated/`), and a Pi that cannot
 answer ends the build with one plain line instead of a typed number.
 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { fileURLToPath, } from 'node:url';

//region Layout

/**
 Folder the generated module is written into, relative to this module's package
 root. Git ignores it.
 */
const GENERATED_FOLDER = 'generated';

/**
 Source folder the generated module sits in, beside the module that imports it.
 */
const SOURCE_FOLDER = 'src';

/**
 Module the read is written to, and the module `constants.ts` re-exports.
 */
const MODULE_NAME = 'pi-default-limits.ts';

/**
 Models file the read declares one model through: `ModelRuntime.create` reads a
 models file, and a model that declares no window and no cap is what the read
 needs. It stays beside the module it produced, in the ignored folder.
 */
const MODELS_FILE_NAME = 'pi-default-limits-models.json';

/**
 Provider id the read declares its one model under; it exists only for the
 duration of the read.
 */
const PROBE_PROVIDER = 'pi-default-limits-read';

/**
 Model id the read declares; it exists only for the duration of the read.
 */
const PROBE_MODEL = 'declares-no-window-and-no-cap';

/**
 Base URL the declared model carries because Pi requires one. Nothing contacts
 it: the runtime is created with `refreshOnCreate: false` and
 `allowModelNetwork: false`.
 */
const UNCONTACTED_BASE_URL = 'http://127.0.0.1:9/v1';

/**
 Folders this module may sit in, to the package root: the source layout, and the
 built layout two folders deeper.
 */
const PACKAGE_ROOT_HOPS = [
  '../',
  '../../../',
] as const;

/**
 The task a person runs to write this file.
 */
const WRITING_TASK = 'pants --no-pantsd export-codegen //package/pi-plugin/neuralwatt:generate.pi-default-limits';

//endregion Layout

//region Failures

/**
 The installed Pi did not answer the read, with what to do about it.
 */
class PiDefaultLimitsUnreadableError extends Error {
  /**
   Build one refusal.

   @param detail - which part of the read did not answer
   */
  constructor(detail: string,) {
    super(detail,);
    this.name = 'PiDefaultLimitsUnreadableError';
  }
}

/**
 The text a caught value carries, through the shared formatter.

 @param error - value the read threw

 @returns the thrown error's message, or the thrown value as text
 */
function caughtText(error: unknown,): string {
  return caughtValueText(error,);
}

/**
 Report one refusal as the build's whole message: what could not be read, and the
 task that reads it again.

 @param detail - which part of the read did not answer
 */
function refuse(detail: string,): never {
  process.stderr
    .write(`The Pi default pair could not be read from the installed Pi: ${detail} Run \`${WRITING_TASK}\` again with that Pi installed.\n`,);
  process.exitCode = 1;
  throw new PiDefaultLimitsUnreadableError(detail,);
}

//endregion Failures

//region Folder

/**
 This package's root folder: the first candidate hop from this module that reads
 a package manifest, which is what makes it the root. The built copy sits two
 folders deeper than the source.

 @returns `file:` URL of the package root, with a trailing separator
 */
async function packageRootUrl(): Promise<URL> {
  /**
   Candidate package roots, one per layout this module is emitted into.
   */
  const candidates = PACKAGE_ROOT_HOPS.map(function toCandidate(hops: string,) {
    return new URL(
      hops,
      import.meta.url,
    );
  },);
  /**
   Manifest text each candidate carries, or nothing when it carries none.
   */
  const manifests = await Promise.all(candidates.map(readManifest,),);
  /**
   Index of the first candidate that carried a manifest.
   */
  const index = manifests.findIndex(function carried(manifest) {
    return manifest.manifest !== undefined;
  },);
  return candidates[index] ?? new URL(
    './',
    import.meta.url,
  );
}

/**
 Read one folder's package manifest, if it holds one.

 @param folder - folder URL to probe

 @returns the manifest text, or nothing when the folder holds no manifest
 */
async function readManifest(folder: URL,): Promise<{ readonly manifest?: string }> {
  try {
    return { manifest: await readFile(
      new URL(
        'package.json',
        folder,
      ),
      'utf8',
    ), };
  }
  catch (error) {
    // The answer "this folder is not the package root" needs no text.
    void caughtText(error,);
    return {};
  }
}

//endregion Folder

//region The read

/**
 Pi's `ModelRuntime` class, imported through its public package entry.

 @returns the class the read creates a runtime from
 */
async function loadModelRuntime(): Promise<unknown> {
  try {
    /**
     The installed package's public namespace.
     */
    const entry = await import('@earendil-works/pi-coding-agent',) as Record<string, unknown>;
    return entry.ModelRuntime;
  }
  catch (error) {
    return refuse(`\`@earendil-works/pi-coding-agent\` could not be imported (${caughtText(error,)}).`);
  }
}

/**
 The in-memory credential store, imported through Pi's public `pi-ai` entry, so
 the read touches no stored credential.

 @returns the store class the runtime is created with
 */
async function loadCredentialStore(): Promise<unknown> {
  try {
    /**
     The installed `pi-ai` namespace.
     */
    const entry = await import('@earendil-works/pi-ai',) as Record<string, unknown>;
    return entry.InMemoryCredentialStore;
  }
  catch (error) {
    return refuse(`\`@earendil-works/pi-ai\` could not be imported (${caughtText(error,)}).`);
  }
}

/**
 The installed `@earendil-works/pi-coding-agent` version, reported beside the
 numbers so a reader knows which Pi they came from. Pi's export map does not
 expose its manifest, so the version is read from the manifest beside the entry it
 resolves.

 @returns the version string
 */
async function installedPiVersion(): Promise<string> {
  /**
   URL the installed package's entry resolves to.
   */
  const entryUrl = import.meta.resolve('@earendil-works/pi-coding-agent',);
  /**
   Manifest beside that entry.
   */
  const manifestPath = fileURLToPath(new URL(
    '../package.json',
    entryUrl,
  ),);
  /**
   Manifest as the installed package published it.
   */
  const manifest: unknown = JSON.parse(await readFile(
    manifestPath,
    'utf8',
  ),);
  if (((typeof manifest) !== 'object') || (manifest === null))
    return refuse(`the installed Pi's manifest at \`${manifestPath}\` is not a JSON object.`);
  /**
   Version the manifest declares, read off the parsed value without declaring its shape.
   */
  const version: unknown = Reflect.get(
    manifest,
    'version',
  );
  if (((typeof version) !== 'string') || (version
    .length
    === 0))
    return refuse(`the installed Pi's manifest at \`${manifestPath}\` names no version.`);
  return version;
}

/**
 One numeric capacity the read answered with.

 @param value - value Pi put on the declared model

 @param field - name of that field, for the refusal

 @returns the number Pi answered

 @throws PiDefaultLimitsUnreadableError when Pi put no number there
 */
function answeredNumber({
  value,
  field,
}: {
  readonly value: unknown;
  readonly field: string;
},): number {
  if (((typeof value) === 'number') && Number.isFinite(value,)
    && (value > 0))
    return value;
  return refuse(`Pi's \`${field}\` for a model that declares none is ${String(value,)}, which is not a capacity.`);
}

/**
 Write the models file the read declares its one model through.

 @param modelsPath - absolute path to write
 */
async function writeProbeModels(modelsPath: string,): Promise<void> {
  await writeFile(
    modelsPath,
    `${JSON.stringify(
      {
      providers: {
        [PROBE_PROVIDER]: {
          baseUrl: UNCONTACTED_BASE_URL,
          api: 'openai-completions',
          models: [{ id: PROBE_MODEL, },],
        },
      },
    },
      null,
      2,
    )}\n`,
    'utf8',
  );
}

/**
 Read Pi's default window and output cap through `ModelRuntime`.

 @param modelsPath - models file the read declares its one model through

 @returns the pair Pi gave the model that declared neither
 */
async function readPiDefaultLimits(modelsPath: string,): Promise<{
  contextWindow: number;
  maxTokens: number
}> {
  /**
   The installed Pi's runtime class, through its public entry.
   */
  const ModelRuntime = await loadModelRuntime();
  if ((typeof ModelRuntime) !== 'function')
    return refuse('`@earendil-works/pi-coding-agent` exports no `ModelRuntime` class any more.');
  /**
   The installed `pi-ai` credential store class, so the read touches no store.
   */
  const CredentialStore = await loadCredentialStore();
  if ((typeof CredentialStore) !== 'function')
    return refuse('`@earendil-works/pi-ai` exports no `InMemoryCredentialStore` class any more.');
  await writeProbeModels(modelsPath,);
  /**
   The class method the read calls, taken off the class the module named rather
   than declared here, so no assertion states a shape the installed package may
   not have.
   */
  const createRuntime: unknown = Reflect.get(
    ModelRuntime,
    'create',
  );
  if ((typeof createRuntime) !== 'function')
    return refuse('`ModelRuntime` answers no `create` method any more.');
  /**
   An empty in-memory credential store, so the read reaches none of the account's own.
   */
  const credentials: unknown = Reflect.construct(
    CredentialStore,
    [],
  );
  try {
    /**
     Runtime the read asks, offline and with no stored credential.
     */
    const runtime: unknown = await Reflect.apply(
      createRuntime,
      ModelRuntime,
      [{
        credentials,
        modelsPath,
        refreshOnCreate: false,
        allowModelNetwork: false,
      },],
    );
    if (((typeof runtime) !== 'object') || (runtime === null))
      return refuse('`ModelRuntime.create` answered no runtime object.');
    /**
     The runtime's own model lookup, taken the same way.
     */
    const readModel: unknown = Reflect.get(
      runtime,
      'getModel',
    );
    if ((typeof readModel) !== 'function')
      return refuse('`ModelRuntime` answers no `getModel` method any more.');
    /**
     What Pi reports for the declared id, narrowed before any field read.
     */
    const reported: unknown = Reflect.apply(
      readModel,
      runtime,
      [
        PROBE_PROVIDER,
        PROBE_MODEL,
      ],
    );
    if (((typeof reported) !== 'object') || (reported === null))
      return refuse('`ModelRuntime.getModel` did not report the model the read declared.');
    /**
     The pair fields Pi put on that model.
     */
    const model = reported as {
      readonly contextWindow?: unknown;
      readonly maxTokens?: unknown
    };
    return {
      contextWindow: answeredNumber({
        value: model.contextWindow,
        field: 'contextWindow',
      },),
      maxTokens: answeredNumber({
        value: model.maxTokens,
        field: 'maxTokens',
      },),
    };
  }
  catch (error) {
    return error instanceof PiDefaultLimitsUnreadableError
      ? refuse(error.message,)
      : refuse(`the read threw ${caughtText(error,)}.`);
  }
}

//endregion The read

//region Entry point

/**
 The module source the pair is written as.

 @param contextWindow - context window Pi gives a model that declares none

 @param maxTokens - output cap Pi gives a model that declares none

 @param piVersion - installed Pi version the pair was read from

 @returns the module source
 */
function moduleText({
  contextWindow,
  maxTokens,
  piVersion,
}: {
  readonly contextWindow: number;
  readonly maxTokens: number;
  readonly piVersion: string;
},): string {
  return `/**
 Generated from the installed \`@earendil-works/pi-coding-agent\` ${piVersion} through
 its public \`ModelRuntime\`: the context window and output cap Pi gives a model
 that declares neither. Written by \`${WRITING_TASK}\`; Git ignores it. @module
 */

//region Public API

/**
 Context window Pi gives a model that declares none.
 */
export const PI_DEFAULT_CONTEXT_WINDOW = ${String(contextWindow,)};

/**
 Output cap Pi gives a model that declares none.
 */
export const PI_DEFAULT_MAX_TOKENS = ${String(maxTokens,)};

//endregion Public API
`;
}

/**
 Write the generated module from the installed Pi, and report what it wrote.

 @returns the installed Pi version and the pair, as the line the build prints

 @throws PiDefaultLimitsUnreadableError when the installed Pi cannot answer, after
 printing one line that names the task to run
 */
async function generatePiDefaultLimits(): Promise<string> {
  /**
   The installed Pi the pair is read from.
   */
  const piVersion = await installedPiVersion();
  /**
   Folder the module is written into.
   */
  const folder = new URL(
    `${SOURCE_FOLDER}/${GENERATED_FOLDER}/`,
    await packageRootUrl(),
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Models file the read declares its one model through, kept beside the module.
   */
  const modelsPath = fileURLToPath(new URL(
    MODELS_FILE_NAME,
    folder,
  ),);
  /**
   The pair the installed Pi answered with.
   */
  const pair = await readPiDefaultLimits(modelsPath,);
  await writeFile(
    fileURLToPath(new URL(
      MODULE_NAME,
      folder,
    ),),
    moduleText({
      contextWindow: pair.contextWindow,
      maxTokens: pair.maxTokens,
      piVersion,
    },),
    'utf8',
  );
  return `Pi default pair written from installed Pi ${piVersion}: contextWindow ${String(pair.contextWindow,)}, maxTokens ${String(pair.maxTokens,)}`;
}

try {
  process.stdout
    .write(`${await generatePiDefaultLimits()}\n`,);
}
catch (error) {
  // A refusal above already wrote the build's one line and set the exit code;
  // anything else is still the build's message, never a stack trace.
  if (!(error instanceof PiDefaultLimitsUnreadableError))
    refuse(`the read threw ${caughtText(error,)}.`);
}

//endregion Entry point
