/**
 Probe extension for the gated disposable-host verification.

 pi loads this file directly, so it stays dependency-free and reports through JSON
 lines on stderr, which RPC mode reserves for the host protocol on stdout.
 It loads before the built extension so its `session_start` handler sees the catalog
 before filtering, and its `resources_discover` handler sees the catalog after,
 because the probe measured `resources_discover` firing after `session_start`.

 @module
 */

//region Constants

/**
 Marker every record carries so the host task can pick it out of the protocol stream.
 */
const PROBE_MARKER = 'model-retirement';

/**
 Context window reported for a model that declares none.
 */
const NO_CONTEXT_WINDOW = -1;

/**
 Providers whose configuration another package owns, reported before and after
 filtering so a lost `streamSimple` or credential is visible.
 */
const OWNER_PROVIDERS = [
  'radius',
  'synthetic',
  'hyper'
];

//endregion Constants

//region Types

/**
 One chat model as the registry reports it.
 */
type ProbeModel = {
  readonly provider: string;
  readonly api: string;
  readonly id: string;
  readonly contextWindow?: number;
  readonly thinkingLevelMap?: Readonly<Record<string, unknown>>;
};

/**
 One chat model as this probe reports it.

 The host task decides which ids matter, so none is named here: a catalog that moves
 changes what the task looks at and never what the probe reports.
 */
type ReportedModel = {
  readonly provider: string;
  readonly api: string;
  readonly id: string;
  readonly contextWindow: number;
  readonly thinkingLevels: number;
};

/**
 Registry surface the probe reads.
 */
type ProbeRegistry = {
  readonly getAll: () => readonly ProbeModel[];
  readonly getModelsOfType: (type: string,) => readonly unknown[];
  readonly getRegisteredProviderConfig: (name: string,) => unknown;
};

/**
 Event context the probe receives.
 */
type ProbeContext = {
  readonly modelRegistry: ProbeRegistry;
};

/**
 Extension API surface the probe registers against.
 */
type ProbeApi = {
  readonly on: (
    event: string,
    handler: (
      payload: unknown,
      ctx: ProbeContext,
    ) => void,
  ) => void;
};

//endregion Types

//region Reporting

/**
 Write one JSON record to stderr.

 @param record - fields to report

 @example
 ```typescript
 emit({ phase: 'factory' });
 ```
 */
function emit(record: Record<string, unknown>,): void {
  process.stderr
    .write(`${JSON.stringify({
      probe: PROBE_MARKER,
      ...record,
    })}\n`,);
}

/**
 List the providers a catalog read names, without repeats.

 @param models - chat models the registry reported

 @returns provider ids in name order

 @example
 ```typescript
 providerNames([{ provider: 'hyper' } as ProbeModel]); // ['hyper']
 ```
 */
function providerNames(models: readonly ProbeModel[],): string[] {
  return [...new Set(models.map(function onProvider(model,) {
    return model.provider;
  },),),].toSorted();
}

/**
 List the providers pi returned a configuration for.

 A configuration is what pi merges a re-registration over, so naming the providers that
 carry one is how the host task tells the two filtering mechanisms apart.

 @param registry - registry the event carried

 @param names - every provider the catalog read named

 @returns provider ids pi returned a configuration for

 @example
 ```typescript
 providersWithConfig({ registry, names: ['hyper'] }); // []
 ```
 */
function providersWithConfig(
  {
    registry,
    names,
  }: {
    readonly registry: ProbeRegistry;
    readonly names: readonly string[];
  },
): string[] {
  return names.filter(function hasConfig(name,) {
    /**
     Configuration pi holds for this provider, when it holds one.
     */
    const config = registry.getRegisteredProviderConfig(name,);
    return ((typeof config) === 'object') && (config !== null);
  },);
}

/**
 Report one chat model with the fields the host task keys on.

 @param model - chat model the registry reported

 @returns the model's identity, context window, and thinking level count

 @example
 ```typescript
 toReportedModel(model);
 ```
 */
function toReportedModel(model: ProbeModel,): ReportedModel {
  return {
    provider: model.provider,
    api: model.api,
    id: model.id,
    contextWindow: model.contextWindow ?? NO_CONTEXT_WINDOW,
    thinkingLevels: model.thinkingLevelMap === undefined
      ? 0
      : Object.keys(model.thinkingLevelMap,)
        .length,
  };
}

/**
 Summarize the configuration pi holds for each provider another package owns.

 @param registry - registry the event carried

 @returns one `name=<key count><stream marker>` group per provider

 @example
 ```typescript
 describeOwnerConfigs(registry); // 'radius=2keys+stream synthetic=4keys-stream hyper=absent'
 ```
 */
function describeOwnerConfigs(registry: ProbeRegistry,): string {
  /**
   One summary group per provider another package owns.
   */
  const described = OWNER_PROVIDERS.map(function describeOne(name,) {
    /**
     Configuration pi holds for this provider, when it holds one.
     */
    const config = registry.getRegisteredProviderConfig(name,);
    if (((typeof config) !== 'object') || (config === null))
      return `${name}=absent`;
    /**
     Keys the incumbent configuration carries.
     */
    const keys = Object.keys(config,);
    /**
     Whether the incumbent still carries a custom stream handler.
     */
    const stream = keys.includes('streamSimple',) ? '+stream' : '-stream';
    return `${name}=${String(keys.length,)}keys${stream}`;
  },);
  return described.join(' ',);
}

/**
 Report one catalog snapshot.

 @param registry - registry the event carried

 @param phase - lifecycle point the snapshot was taken at

 @example
 ```typescript
 snapshot({ registry: ctx.modelRegistry, phase: 'session_start' });
 ```
 */
function snapshot(
  {
    registry,
    phase,
  }: {
    readonly registry: ProbeRegistry;
    readonly phase: string;
  },
): void {
  /**
   Chat models the registry reports at this phase.
   */
  const chat = registry.getAll();
  emit({
    phase,
    chatModels: chat.map(toReportedModel,),
    imageCount: registry.getModelsOfType('image',)
      .length,
    classifierCount: registry.getModelsOfType('classifier',)
      .length,
    providersWithConfig: providersWithConfig({
      registry,
      names: providerNames(chat,),
    },),
    ownerConfigs: describeOwnerConfigs(registry,),
  },);
}

//endregion Reporting

//region Entry point

/**
 Register the two snapshot handlers.

 @param pi - extension API the host passes to this factory

 @mutates pi - `pi.on` registers a session-start and a resources-discover handler

 @example
 ```typescript
 // pi --extension src/verify-probe.ts
 ```
 */
export default function verifyProbe(pi: ProbeApi,): void {
  emit({ phase: 'factory', },);
  pi.on(
    'session_start',
    function onSessionStart(
      _payload: unknown,
      ctx: ProbeContext,
    ): void {
      snapshot({
        registry: ctx.modelRegistry,
        phase: 'session_start',
      },);
    },
  );
  pi.on(
    'resources_discover',
    function onResourcesDiscover(
      _payload: unknown,
      ctx: ProbeContext,
    ): void {
      snapshot({
        registry: ctx.modelRegistry,
        phase: 'resources_discover',
      },);
    },
  );
}

//endregion Entry point
