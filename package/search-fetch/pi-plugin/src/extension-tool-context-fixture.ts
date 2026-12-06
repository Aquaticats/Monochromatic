/**
 Complete {@link ExtensionToolContext} double for adapter tests.

 Pi types `execute` against a whole host context even though adapter execution ignores it.
 Every member is implemented explicitly so adapter tests need neither type assertions nor
 lint suppressions, and the registry is a real `ModelRegistry` over offline in-memory stores
 because pi's class carries private state no plain object can imitate.

 @module
 */

import {
  ModelRegistry,
  ModelRuntime,
  type ExtensionToolContext,
  type ExtensionUIContext,
} from '@earendil-works/pi-coding-agent';
import {
  InMemoryCredentialStore,
  InMemoryModelsStore,
} from '@earendil-works/pi-ai';

//region Public API

/**
 Build a fully typed host context whose members answer inert defaults.

 @returns context accepted by `ToolDefinition.execute`

 @example
 ```ts
 const ctx = await fakeExtensionToolContext();
 await tool.execute('call-1', { query: 'docs' }, undefined, undefined, ctx);
 ```
 */
export async function fakeExtensionToolContext(): Promise<ExtensionToolContext> {
  /**
   Real registry over offline stores, so no home directory state is read.
   */
  const modelRegistry = new ModelRegistry(await ModelRuntime.create({
    modelsPath: null,
    credentials: new InMemoryCredentialStore(),
    modelsStore: new InMemoryModelsStore(),
  },),);

  return {
    ui: fakeUiContext(),
    mode: 'rpc',
    hasUI: false,
    cwd: '/tmp',
    sessionManager: fakeSessionManager(),
    modelRegistry,
    model: undefined,
    scopedModels: [],
    isIdle(): boolean {
      return true;
    },
    isProjectTrusted(): boolean {
      return true;
    },
    signal: undefined,
    abort(): void {
      // Fixture stub: these tests drive no aborts.
    },
    hasPendingMessages(): boolean {
      return false;
    },
    shutdown(): void {
      // Fixture stub: these tests own no session.
    },
    getContextUsage(): ReturnType<ExtensionToolContext['getContextUsage']> {
      return undefined;
    },
    compact(): ReturnType<ExtensionToolContext['compact']> {
      // Fixture stub: these tests compact nothing.
    },
    getSystemPrompt(): string {
      return '';
    },
    tools: [],
    executeTool(): Promise<never> {
      throw new Error('fake ExtensionToolContext cannot run nested tools',);
    },
  };
}

//endregion Public API

//region Helpers

/**
 Build the UI half of the double, answering inert defaults.

 @returns UI context whose calls never reach a terminal

 @example
 ```ts
 fakeUiContext();
 ```
 */
function fakeUiContext(): ExtensionUIContext {
  return {
    select(): ReturnType<ExtensionUIContext['select']> {
      return Promise.resolve(undefined,);
    },
    confirm(): ReturnType<ExtensionUIContext['confirm']> {
      return Promise.resolve(false,);
    },
    input(): ReturnType<ExtensionUIContext['input']> {
      return Promise.resolve(undefined,);
    },
    notify(): void {
      // Fixture stub: these tests observe no notifications.
    },
    onTerminalInput(): ReturnType<ExtensionUIContext['onTerminalInput']> {
      return function unsubscribe(): void {
        // Fixture stub: no terminal input is ever delivered.
      };
    },
    setStatus(): void {
      // Fixture stub: no status line exists.
    },
    setWorkingMessage(): void {
      // Fixture stub: no working indicator exists.
    },
    setWorkingVisible(): void {
      // Fixture stub: no working indicator exists.
    },
    setWorkingIndicator(): void {
      // Fixture stub: no working indicator exists.
    },
    setHiddenThinkingLabel(): void {
      // Fixture stub: no thinking label exists.
    },
    setWidget(): void {
      // Fixture stub: no widgets exist.
    },
    setFooter(): void {
      // Fixture stub: no footer exists.
    },
    setHeader(): void {
      // Fixture stub: no header exists.
    },
    setTitle(): void {
      // Fixture stub: no title exists.
    },
    custom(): Promise<never> {
      throw new Error('fake ExtensionToolContext cannot host overlays',);
    },
    pasteToEditor(): void {
      // Fixture stub: no editor exists.
    },
    setEditorText(): void {
      // Fixture stub: no editor exists.
    },
    getEditorText(): string {
      return '';
    },
    editor(): ReturnType<ExtensionUIContext['editor']> {
      return Promise.resolve(undefined,);
    },
    addAutocompleteProvider(): void {
      // Fixture stub: no autocomplete exists.
    },
    setEditorComponent(): void {
      // Fixture stub: no editor component exists.
    },
    getEditorComponent(): ReturnType<ExtensionUIContext['getEditorComponent']> {
      return undefined;
    },
    /**
     Theme slot these tests never render; accessing it names the gap instead of faking one.
     */
    get theme(): never {
      throw new Error('fake ExtensionToolContext cannot render themes; extend the fixture if a test needs one',);
    },
    getAllThemes(): ReturnType<ExtensionUIContext['getAllThemes']> {
      return [];
    },
    getTheme(): ReturnType<ExtensionUIContext['getTheme']> {
      return undefined;
    },
    setTheme(): ReturnType<ExtensionUIContext['setTheme']> {
      return { success: true, };
    },
    getToolsExpanded(): boolean {
      return false;
    },
    setToolsExpanded(): void {
      // Fixture stub: no tool output state exists.
    },
  };
}

/**
 Build the read-only session half of the double over an empty session.

 @returns session manager reporting one empty session

 @example
 ```ts
 fakeSessionManager();
 ```
 */
function fakeSessionManager(): ExtensionToolContext['sessionManager'] {
  return {
    getCwd(): ReturnType<ExtensionToolContext['sessionManager']['getCwd']> {
      return '/tmp';
    },
    getSessionDir(): ReturnType<ExtensionToolContext['sessionManager']['getSessionDir']> {
      return '/tmp';
    },
    getSessionId(): ReturnType<ExtensionToolContext['sessionManager']['getSessionId']> {
      return 'fake-session';
    },
    getSessionFile(): ReturnType<ExtensionToolContext['sessionManager']['getSessionFile']> {
      return undefined;
    },
    getSessionName(): ReturnType<ExtensionToolContext['sessionManager']['getSessionName']> {
      return undefined;
    },
    getLeafId(): ReturnType<ExtensionToolContext['sessionManager']['getLeafId']> {
      return null;
    },
    getLeafEntry(): ReturnType<ExtensionToolContext['sessionManager']['getLeafEntry']> {
      return undefined;
    },
    getEntry(): ReturnType<ExtensionToolContext['sessionManager']['getEntry']> {
      return undefined;
    },
    getLabel(): ReturnType<ExtensionToolContext['sessionManager']['getLabel']> {
      return undefined;
    },
    getBranch(): ReturnType<ExtensionToolContext['sessionManager']['getBranch']> {
      return [];
    },
    buildContextEntries(): ReturnType<ExtensionToolContext['sessionManager']['buildContextEntries']> {
      return [];
    },
    buildSessionProjection(): ReturnType<ExtensionToolContext['sessionManager']['buildSessionProjection']> {
      return {
        entries: [],
        messages: [],
        thinkingLevel: 'off',
        model: null,
      };
    },
    getHeader(): ReturnType<ExtensionToolContext['sessionManager']['getHeader']> {
      return null;
    },
    getEntries(): ReturnType<ExtensionToolContext['sessionManager']['getEntries']> {
      return [];
    },
    getTree(): ReturnType<ExtensionToolContext['sessionManager']['getTree']> {
      return [];
    },
  };
}

//endregion Helpers
