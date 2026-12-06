/**
 Verifies the built NeuralWatt extension registers the provider and lifecycle
 handlers Pi expects.

 The fake Pi API follows the built-module verification pattern in
 `package/pi-plugin/thinking-default/src/mise.verify-extension.ts`.

 @module
 */

import {
  createEventBus,
  type ExecResult,
  type ExtensionAPI,
  type ExtensionFactory,
} from '@earendil-works/pi-coding-agent';
import { setTimeout as delay, } from 'node:timers/promises';
import {
  NEURALWATT_ROUTE,
} from '@monochromatic-dev/agent-harness-shared-neuralwatt-listing/ts';

//region Constants

/**
 Built extension path consumed by Pi.
 */
const BUILT_EXTENSION_PATH = '../dist/final/node/index.mjs';

/**
 Expected registrations from the extension entry point.
 */
const EXPECTED_REGISTRATIONS = [
  'provider:neuralwatt',
  'event:session_start',
  'event:session_shutdown',
] as const;

/**
 Bound this verification waits for the extension factory.

 The factory reads the provider's live listing before it registers anything, and
 a read with no network waits up to the shared 10,000 ms listing bound; the bound
 here sits above that so a slow but working read still passes, and a read that
 never settles is reported instead of hanging the task.
 */
const FACTORY_BOUND_MS = 15_000;

//endregion Constants

//region Types

/**
 Built NeuralWatt extension module shape.
 */
type NeuralWattExtensionModule = {
  /**
   Pi extension factory.
   */
  readonly default: ExtensionFactory;
};

//endregion Types

//region Verification

/**
 Type guard for the built extension module shape.

 @param value - imported module namespace

 @returns whether the module carries a default extension factory
 */
function isNeuralWattExtensionModule(
  value: unknown,
): value is NeuralWattExtensionModule {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('default' in value)
    && ((typeof value.default) === 'function');
}

/**
 Build a fake Pi API recording registrations.

 @returns the fake API and its registration log
 */
function fakePiApi(): {
  readonly api: ExtensionAPI;
  readonly registrations: string[];
} {
  /**
   Registrations the extension made, in order.
   */
  const registrations: string[] = [];
  /**
   Fake Pi API implementation recording every registration it receives.
   */
  const api: ExtensionAPI = {
    on(event: string,) {
      registrations.push(`event:${event}`,);
      return function unsubscribe(): void {
        registrations.push(`unevent:${event}`,);
      };
    },
    registerTool(tool: { readonly name: string; },) {
      registrations.push(`tool:${tool.name}`,);
    },
    registerCommand(name: string,) {
      registrations.push(`command:${name}`,);
    },
    registerShortcut(shortcut: string,) {
      registrations.push(`shortcut:${shortcut}`,);
    },
    registerFlag(name: string,) {
      registrations.push(`flag:${name}`,);
    },
    getFlag() {
      return undefined;
    },
    registerMessageRenderer(customType: string,) {
      registrations.push(`renderer:${customType}`,);
    },
    registerMarkdownTransformer() {
      registrations.push('transformer:registered',);
    },
    registerEntryRenderer(customType: string,) {
      registrations.push(`entry-renderer:${customType}`,);
    },
    registerToolRenderer() {
      registrations.push('tool-renderer:registered',);
    },
    sendMessage(message: { readonly customType: string; },) {
      registrations.push(`message:${message.customType}`,);
    },
    sendUserMessage() {
      registrations.push('user-message:sent',);
    },
    appendEntry(customType: string,) {
      registrations.push(`entry:${customType}`,);
    },
    appendUsage(_record: unknown,) {
      // Pi 1.8.0 lets an extension record usage the session's own messages do not carry; this host keeps no ledger.
    },
    setSessionName() {
      registrations.push('session-name:set',);
    },
    getSessionName() {
      return undefined;
    },
    setLabel() {
      registrations.push('label:set',);
    },
    exec(): Promise<ExecResult> {
      return Promise.resolve({
        stdout: '',
        stderr: '',
        code: 0,
        killed: false,
        truncated: false,
      },);
    },
    getActiveTools() {
      return [];
    },
    getAllTools() {
      return [];
    },
    getSettings() {
      return {};
    },
    setActiveTools() {
      registrations.push('active-tools:set',);
    },
    getCommands() {
      return [];
    },
    setModel() {
      return Promise.resolve(false,);
    },
    getThinkingLevel() {
      return 'high';
    },
    setThinkingLevel() {
      registrations.push('thinking-level:set',);
    },
    registerProvider(providerOrName: unknown,) {
      /**
       Provider identity recorded for both registration forms.
       */
      const providerId = ((typeof providerOrName) === 'string')
        ? providerOrName
        : (((typeof providerOrName) === 'object')
          && (providerOrName !== null)
          && ('id' in providerOrName)
          && ((typeof providerOrName.id) === 'string')
          ? providerOrName.id
          : 'complete-provider');
      registrations.push(`provider:${providerId}`,);
    },
    unregisterProvider(name: string,) {
      registrations.push(`unprovider:${name}`,);
    },
    registerMcpServer(name: string,) {
      registrations.push(`mcp-server:${name}`,);
    },
    unregisterMcpServer(name: string,) {
      registrations.push(`unmcp-server:${name}`,);
    },
    getMcpServers() {
      return [];
    },
    registerVirtualModel() {
      registrations.push('virtual-model:registered',);
    },
    unregisterVirtualModel(
      provider: string,
      id: string,
    ) {
      registrations.push(`unvirtual-model:${provider}/${id}`,);
    },
    events: createEventBus(),
  };
  return {
    api,
    registrations,
  };
}

/**
 Assert the built extension reports no missing registration.

 @param registrations - registration log the fake API recorded

 @throws when an expected registration is absent
 */
function assertRegistrations(
  registrations: readonly string[],
): void {
  /**
   Expected registrations not observed.
   */
  const missing = EXPECTED_REGISTRATIONS.filter(function isMissing(expected,) {
    return !registrations.includes(expected,);
  },);
  if (missing.length > 0)
    throw new Error(
      `built neuralwatt extension is missing registrations: ${missing.join(', ')}`,
    );
}

/**
 A promise that rejects once the factory's bound has passed.

 Unref'd, so a bound that never passes still lets the process end on its own.
 */
async function expireAfterFactoryBound(): Promise<never> {
  await delay(
    FACTORY_BOUND_MS,
    undefined,
    { ref: false, },
  );
  throw new Error(`the extension factory did not settle within ${String(FACTORY_BOUND_MS,)} ms: it awaits the live listing read before it registers the provider, which is what the owner's answer of 2026-11-30 accepted for a start with no network`,);
}

/**
 Await the factory under a bound, so a read that never settles fails the
 verification instead of hanging it.

 @param factory - built extension factory to drive

 @param api - fake Pi API the factory registers against

 @throws when the factory has not settled within {@link FACTORY_BOUND_MS}
 */
async function driveFactory({
  factory,
  api,
}: {
  readonly factory: ExtensionFactory;
  readonly api: ExtensionAPI;
},): Promise<void> {
  /**
   Wait that ends the verification when the factory has not settled, unref'd so
   it never holds the process open on its own.
   */
  const expiry = expireAfterFactoryBound();
  await Promise.race([
    Promise.resolve(factory(api,),),
    expiry,
  ],);
}

/**
 Verify the built extension exports, registers, and names the route.

 @returns verification result text

 @throws when the built extension import or registration fails

 @example
 ```typescript
 console.log(await verifyBuiltExtension());
 ```
 */
async function verifyBuiltExtension(): Promise<string> {
  /**
   Built extension module imported through package output.
   */
  const mod: unknown = await import(BUILT_EXTENSION_PATH);
  if (!isNeuralWattExtensionModule(mod,)) {
    throw new Error(
      'built neuralwatt extension does not export a default extension factory',
    );
  }

  /**
   Fake Pi API plus its captured registration log.
   */
  const {
    api,
    registrations,
  } = fakePiApi();
  await driveFactory({
    factory: mod.default,
    api,
  },);
  assertRegistrations(registrations,);
  return `PASS neuralwatt extension: ${registrations.join(', ')} (route ${NEURALWATT_ROUTE})`;
}

//endregion Verification

/**
 Run the verification and print its result.
 */
const result = await verifyBuiltExtension();
console.log(result);
