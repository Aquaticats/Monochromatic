/**
 Ask the installed Pi what window and output cap it gives a model that declares neither, and write
 the pair as the module this package's catalog entry imports.

 The pair is a limit Pi owns (`AGENTS.md` rule `OLR`), so nobody types either number: this step asks
 the installed release, through the public `ModelRuntime` that release exports, and writes
 `src/pi-fallback-limits.generated.ts`, which Git ignores. A checkout without that file has it
 written by the same task before the build, the type check or the tests read it.

 Two controls run before anything is written:

 - a model declaring a pair of its own comes back with exactly that pair, so the probe is shown able
   to report a difference;
 - the model that declares nothing comes back with a positive integer pair, so a Pi that answered
   nothing is never written down as a pair of zeroes.

 When Pi cannot answer (absent, or its public interface or the models file it reads has moved) this
 step prints one line naming what to run, and writes nothing. The text it writes is rendered by
 `src/render-pi-fallback-limits-module.ts`, which is separate so that neither module outgrows the
 package's line limit.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import { parseArgs, } from 'node:util';
import { InMemoryCredentialStore, } from '@earendil-works/pi-ai';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import {
  renderGeneratedModule,
  writeGeneratedModule,
} from './render-pi-fallback-limits-module.ts';

//region Paths and names

/**
 This package's folder, the base of the paths below.
 */
const PACKAGE_ROOT = fileURLToPath(new URL(
  '..',
  import.meta.url,
),);

/**
 Module this step writes, which Git ignores and `src/model-pools.ts` imports.
 */
const GENERATED_MODULE_PATH = join(
  PACKAGE_ROOT,
  'src',
  'pi-fallback-limits.generated.ts',
);

/**
 File name the module is written under inside the package's sources, for the line this step prints.
 */
const GENERATED_MODULE_NAME = 'src/pi-fallback-limits.generated.ts';

/**
 Package this step asks by default, named once for the resolver, the messages and the record.
 */
const PI_PACKAGE = '@earendil-works/pi-coding-agent';

/**
 Provider id inside the probe's own models file, which nothing else reads.
 */
const PROBE_PROVIDER = 'pi-fallback-limits-probe';

/**
 Model id of the probe that declares no window and no output cap.
 */
const WINDOWLESS_MODEL = 'declares-neither';

/**
 Model id of the control that declares a pair of its own.
 */
const DECLARING_MODEL = 'declares-both';

/**
 Window the control model declares for itself.

 Made up: no release publishes it, and it is the input that shows this probe reports a declaration
 instead of repeating the window-less answer. Boundary: what a provider's catalog states for a
 model, which is the field Pi's fallback replaces when a model states none.
 */
const CONTROL_CONTEXT_WINDOW = 200_000;

/**
 Output cap the control model declares for itself, made up for the same reason.
 */
const CONTROL_MAX_TOKENS = 8_000;

/**
 Base URL of a port nothing listens on: a catalog is composed from it and nothing dials it.
 */
const PROBE_BASE_URL = 'http://127.0.0.1:0/v1';

//endregion Paths and names

//region Failures

/**
 The installed Pi could not answer, so this step wrote nothing.
 */
class PiFallbackLimitsError extends Error {
  /**
   Names this step's own refusal apart from a defect inside it.
   */
  override readonly name = 'PiFallbackLimitsError';
}

/**
 What to run, which every refusal of this step ends with.
 */
const RUN_THIS = `Run pants --no-pantsd export-codegen //package/pi-plugin/rate-limit-fallback:generate.pi-fallback-limits from a checkout whose workspace dependencies are installed.`;

/**
 One refusal, worded so a reader knows what moved and what to run.
 
 @param detail - what this step could not read
 
 @param cause - the failure that showed it, or undefined for a check this step made itself
 
 @returns the error to throw
 */
function cannotAsk({
  detail,
  cause,
}: {
  readonly detail: string;
  readonly cause?: unknown;
},): PiFallbackLimitsError {
  return new PiFallbackLimitsError(
    `rate-limit-fallback: cannot ask the installed Pi what window it gives a model that declares none: ${detail}. ${RUN_THIS}`,
    { cause, },
  );
}

//endregion Failures

//region Types this step reads

/**
 Window and output cap one composed catalog record carries.
 */
type ComposedLimits = Readonly<{
  contextWindow: number;
  maxTokens: number
}>;

/**
 Options the installed factory is given: this step's models file, no stored credential, no network.
 */
type CreateRuntimeOptions = Readonly<{
  credentials: InMemoryCredentialStore;
  modelsPath: string;
  refreshOnCreate: boolean;
  allowModelNetwork: boolean
}>;

/**
 The static factory this step calls, with the class as receiver as the installed code declares it.
 */
type RuntimeCreator = (
  this: unknown,
  factoryOptions: CreateRuntimeOptions,
) => Promise<unknown>;

/**
 Factory this step holds once the installed export is checked: one call, one runtime.
 */
type RuntimeFactory = (factoryOptions: CreateRuntimeOptions) => Promise<unknown>;

/**
 The one operation this step asks of the composed runtime: a lookup by provider and model id.
 */
type ModelLookup = (
  providerId: string,
  modelId: string,
) => unknown;

//endregion Types this step reads

//region Guards on what the installed package hands over

/**
 Whether a value is something a field can be read from.
 
 An exported class is a function, so this accepts functions beside objects.
 
 @param value - value taken from the installed package's namespace
 
 @returns whether the value is a non-null object or function
 
 @example
 ```ts
 isObjectLike({}); // true
 ```
 */
function isObjectLike(value: unknown,): value is Record<string, unknown> {
  if (value === null)
    return false;
  return ((typeof value) === 'object') || ((typeof value) === 'function');
}

/**
 Whether the static factory this step calls is one.
 
 What the function takes and returns is the interface this step asks of the installed release, not
 something a `typeof` check can read: the guards below hold the answer to the shapes it must have.
 
 @param value - value read off the installed package's exported class
 
 @returns whether the value is a function this step may call
 
 @example
 ```ts
 isRuntimeCreator(ModelRuntime.create); // true
 ```
 */
function isRuntimeCreator(value: unknown,): value is RuntimeCreator {
  return (typeof value) === 'function';
}

/**
 Whether a value is the lookup this step asks a composed runtime for.
 
 @param value - value read off the composed runtime
 
 @returns whether it is a function this step may call
 
 @example
 ```ts
 isModelLookup(runtime.getModel); // true
 ```
 */
function isModelLookup(value: unknown,): value is ModelLookup {
  return (typeof value) === 'function';
}

/**
 Whether a composed record answers with the positive integers this step writes down.
 
 @param value - value the installed runtime returned for one model id
 
 @returns whether it carries a usable pair
 
 @example
 ```ts
 isComposedLimits({ contextWindow: 200_000, maxTokens: 8_000 }); // true
 ```
 */
function isComposedLimits(value: unknown,): value is ComposedLimits {
  if (!isObjectLike(value,))
    return false;
  /**
   Window and cap the record carries, which a composed chat model states as numbers.
   */
  const {
    contextWindow,
    maxTokens,
  } = value;
  if ((typeof contextWindow) !== 'number')
    return false;
  if ((typeof maxTokens) !== 'number')
    return false;
  if (!Number.isInteger(contextWindow,))
    return false;
  if (!Number.isInteger(maxTokens,))
    return false;
  return (contextWindow > 0) && (maxTokens > 0);
}

//endregion Guards on what the installed package hands over

//region Reading Pi's answer

/**
 Load one module, turning a resolution failure into this step's own refusal.
 
 @param piPackage - specifier of the package to load
 
 @returns its namespace
 
 @throws PiFallbackLimitsError when the package cannot be loaded
 */
async function loadModule(piPackage: string,): Promise<unknown> {
  try {
    return await import(piPackage,);
  }
  catch (error) {
    throw cannotAsk({
      detail: `${piPackage} could not be loaded (${String(error,)})`,
      cause: error,
    },);
  }
}

/**
 Namespace of the installed package, loaded at run time so an absent Pi is one plain line rather than
 a resolution failure while this module loads.
 
 @param piPackage - specifier of the package to load
 
 @returns the package's namespace
 
 @throws PiFallbackLimitsError when the package is absent or loads as no namespace
 */
async function installedPi(piPackage: string,): Promise<Record<string, unknown>> {
  /**
   What the resolver and the loader gave for that specifier.
   */
  const imported = await loadModule(piPackage,);
  if (!isObjectLike(imported,))
    throw cannotAsk({ detail: `${piPackage} loaded as no module namespace`, });
  return imported;
}

/**
 The installed release's own factory, checked at run time rather than assumed from a type.
 
 @param namespace - the installed package's namespace
 
 @returns factory taking one options object and resolving the runtime
 
 @throws PiFallbackLimitsError when the class or its static factory has moved
 */
function runtimeFactoryFrom(namespace: Record<string, unknown>,): RuntimeFactory {
  /**
   Exported class this step calls, absent when the package moved its public surface.
   */
  const modelRuntime = namespace.ModelRuntime;
  if (!isObjectLike(modelRuntime,))
    throw cannotAsk({ detail: `${PI_PACKAGE} no longer exports ModelRuntime from its root entry`, });
  /**
   The static factory this step calls, with the class as receiver.
   */
  const { create, } = modelRuntime;
  if (!isRuntimeCreator(create,))
    throw cannotAsk({ detail: `the ModelRuntime ${PI_PACKAGE} exports has no static create()`, });
  /**
   One call of that factory, which composes a runtime over the models file it is given.
   */
  return function compose(factoryOptions: CreateRuntimeOptions,): Promise<unknown> {
    return create.call(
      modelRuntime,
      factoryOptions,
    );
  };
}

/**
 Read one manifest, turning a read failure into this step's own refusal.
 
 @param manifestUrl - manifest to read
 
 @returns its text
 
 @throws PiFallbackLimitsError when it cannot be read
 */
async function readManifest(manifestUrl: URL,): Promise<string> {
  try {
    return await readFile(
      manifestUrl,
      'utf8',
    );
  }
  catch (error) {
    throw cannotAsk({
      detail: `its manifest at ${manifestUrl.href} could not be read (${String(error,)})`,
      cause: error,
    },);
  }
}

/**
 Version of the installed release, for the line this step writes into the module's header.
 
 @param piPackage - specifier of the package whose manifest is read
 
 @returns the version its manifest states
 
 @throws PiFallbackLimitsError when the manifest or its version cannot be read
 */
async function installedPiVersion(piPackage: string,): Promise<string> {
  /**
   Manifest beside the entry the resolver found: the release a build actually reads.
   */
  const manifestUrl = new URL(
    '../package.json',
    import.meta.resolve(piPackage,),
  );
  /**
   Its text, which this step's own refusal replaces when it cannot be read.
   */
  const manifestText = await readManifest(manifestUrl,);
  /**
   Parsed manifest, or whatever its text held.
   */
  const manifest: unknown = JSON.parse(manifestText,);
  if (!isObjectLike(manifest,))
    throw cannotAsk({ detail: `its manifest at ${manifestUrl.href} is no object`, });
  /**
   Version that manifest states.
   */
  const { version, } = manifest;
  if ((typeof version) !== 'string')
    throw cannotAsk({ detail: `its manifest at ${manifestUrl.href} states no version`, });
  return version;
}

/**
 The lookup one composed runtime answers with, bound to that runtime.
 
 @param runtime - what the installed factory composed
 
 @returns lookup by provider and model id
 
 @throws PiFallbackLimitsError when the runtime has no lookup to read
 */
function lookupFrom(runtime: unknown,): ModelLookup {
  if (!isObjectLike(runtime,))
    throw cannotAsk({ detail: 'the runtime the installed package composed is no object', });
  /**
   The runtime's own lookup, read off the object so this step can bind it.
   */
  const { getModel, } = runtime;
  if (!isModelLookup(getModel,))
    throw cannotAsk({ detail: 'the runtime the installed package composed has no getModel()', });
  return getModel.bind(runtime,);
}

/**
 The pair the installed Pi composed for each declaration in one models file it read.
 
 @param factory - factory over this step's own models file
 
 @param folder - folder the models file is written in
 
 @param models - declarations the file states, each carrying its id
 
 @returns composed pair by declaration id
 
 @throws PiFallbackLimitsError when Pi composes no usable pair for a declaration
 */
async function composedProbeLimits({
  factory,
  folder,
  models,
}: {
  readonly factory: RuntimeFactory;
  readonly folder: string;
  readonly models: readonly Readonly<Record<string, unknown>>[];
},): Promise<Map<string, ComposedLimits>> {
  /**
   The models file Pi reads the probe provider from, inside this step's temporary folder.
   */
  const modelsPath = join(
    folder,
    'models.json',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    modelsPath,
    `${JSON.stringify(
      {
        providers: {
          [PROBE_PROVIDER]: {
            baseUrl: PROBE_BASE_URL,
            api: 'openai-completions',
            models,
          },
        },
      },
      null,
      2,
    )}\n`,
  );
  /**
   Runtime composed from Pi's own reader, with no credential store on disk and no catalog network.
   */
  const lookup = lookupFrom(await factory({
    credentials: new InMemoryCredentialStore(),
    modelsPath,
    refreshOnCreate: false,
    allowModelNetwork: false,
  },),);
  /**
   Pairs the runtime composed, keyed by the id each declaration carried.
   */
  const composed = new Map<string, ComposedLimits>();
  for (const model of models) {
    /**
     Id the declaration carries, which a model record must state.
     */
    const { id, } = model;
    if ((typeof id) !== 'string')
      throw new Error('The probe declared a model with no id, so this step could prove nothing.',);
    /**
     What Pi composed for that declaration.
     */
    const record = lookup(
      PROBE_PROVIDER,
      id,
    );
    if (!isComposedLimits(record,))
      throw cannotAsk({ detail: `it composed no usable window and output cap for ${PROBE_PROVIDER}/${id}, so the models file it reads a provider from has moved`, });
    composed.set(
      id,
      {
        contextWindow: record.contextWindow,
        maxTokens: record.maxTokens,
      },
    );
  }
  return composed;
}

/**
 Run both probes and hold the window-less answer to the control.
 
 @param piPackage - specifier of the package the answer is read from
 
 @returns the window and output cap the installed Pi gives a model that declares neither
 
 @throws PiFallbackLimitsError when Pi composes no pair, or the control does not come through
 */
async function piFallbackLimits(piPackage: string,): Promise<ComposedLimits> {
  /**
   Namespace of the installed package, read at run time.
   */
  const namespace = await installedPi(piPackage,);
  /**
   Factory over this step's own models file.
   */
  const factory = runtimeFactoryFrom(namespace,);
  /**
   Cache folder the probe's own folder is made in, beside the one the type check writes.
   */
  const cacheFolder = join(
    PACKAGE_ROOT,
    '.cache',
  );
  await mkdir(
    cacheFolder,
    { recursive: true, },
  );
  /**
   Both declarations in one file Pi reads, so one runtime composes the answer and the control.
   */
  await using probeFolder = await mkdtempDisposable(join(
    cacheFolder,
    'pi-fallback-limits-probe-',
  ),);
  /**
   What Pi composed for the declaration that states nothing and for the control beside it.
   */
  const composed = await composedProbeLimits({
    factory,
    folder: probeFolder.path,
    models: [
      { id: WINDOWLESS_MODEL, },
      {
        id: DECLARING_MODEL,
        contextWindow: CONTROL_CONTEXT_WINDOW,
        maxTokens: CONTROL_MAX_TOKENS,
      },
    ],
  },);
  /**
   The pair Pi gave the model that declared neither limit.
   */
  const windowless = composed.get(WINDOWLESS_MODEL,);
  if (windowless === undefined)
    throw cannotAsk({ detail: `it answered nothing for ${PROBE_PROVIDER}/${WINDOWLESS_MODEL}`, });
  /**
   What Pi composed for the declaration that states both limits itself.
   */
  const control = composed.get(DECLARING_MODEL,);
  if (control === undefined)
    throw cannotAsk({ detail: `it answered nothing for ${PROBE_PROVIDER}/${DECLARING_MODEL}`, });
  if ((control.contextWindow !== CONTROL_CONTEXT_WINDOW) || (control.maxTokens !== CONTROL_MAX_TOKENS)) {
    throw cannotAsk({ detail: `it composed ${String(control.contextWindow,)}/${String(control.maxTokens,)} for a model declaring ${String(CONTROL_CONTEXT_WINDOW,)}/${String(CONTROL_MAX_TOKENS,)}, so this probe cannot report a difference and its answer proves nothing`, });
  }
  return windowless;
}

//endregion Reading Pi's answer

//region Run

/**
 Logger for this step's one line.
 */
const l = tagged({ tag: 'generate-pi-fallback-limits', },);

/**
 This step's options.

 Both exist for the package's own controls, which point the step at a package whose public interface
 has moved and at a file of their own: the task runs it with neither.
 */
const { values: options, } = parseArgs({
  options: {
    'pi-package': {
      type: 'string',
      default: PI_PACKAGE,
    },
    output: {
      type: 'string',
      default: GENERATED_MODULE_PATH,
    },
  },
},);

/**
 Output file this run writes, which the success line names.
 */
const OUTPUT_NAME = options.output === GENERATED_MODULE_PATH
  ? GENERATED_MODULE_NAME
  : options.output;

try {
  /**
   The pair the installed Pi gives, read through the public runtime this step asks.
   */
  const limits = await piFallbackLimits(options['pi-package'],);
  /**
   Release that answered, which the module's header names.
   */
  const piVersion = await installedPiVersion(options['pi-package'],);
  await writeGeneratedModule({
    text: renderGeneratedModule({
      limits,
      piVersion,
      piPackage: options['pi-package'],
    },),
    outputPath: options.output,
  },);
  l.info(`the installed Pi ${piVersion} gives a model that declares no limit a window of ${String(limits.contextWindow,)} tokens and ${String(limits.maxTokens,)} output; wrote ${OUTPUT_NAME}`,);
}
catch (error) {
  if (!(error instanceof PiFallbackLimitsError))
    throw error;
  // One line, because a reader meets this inside a larger task's output: the text lives in the
  // error, and anything that is not this step's own refusal keeps its stack.
  l.error(error.message,);
  process.exitCode = 1;
}

//endregion Run
