/**
 Runs one Oxlint plugin rule over a captured source tree with the rule's own
 visitors and hooks, counting reports without invoking fixes.

 The timing tests parse a source once outside the clock, then call this runner
 in repeated rounds. It reproduces the host's create/createOnce dispatch,
 before and after hooks, enter and exit visitors, and source-code surface while
 leaving the real plugin artifact as the code under test.

 @module
 */

import type {
  Context,
  Node,
  Plugin,
  Rule,
  VisitorWithHooks,
} from '@oxlint/plugins';

import type { CapturedLintSource, } from './lint-source-capture.ts';

//region Rule options
// Per-rule options a timing test passes where a rule requires configuration.

/**
 Options supplied to one rule by name.
 */
export type RuleOptionsByRule = Readonly<Record<string, readonly unknown[]>>;

/**
 Reads the options one rule run receives.

 @param params - rule name, configured options, and rule metadata

 @returns option array for this rule
 */
function optionsForRule({
  ruleName,
  optionsByRule,
  rule,
}: {
  readonly ruleName: string;
  readonly optionsByRule: RuleOptionsByRule | undefined;
  readonly rule: Rule;
},): readonly unknown[] {
  const configured = optionsByRule?.[ruleName];
  if (configured !== undefined)
    return configured;
  const defaults = rule.meta?.defaultOptions;
  return Array.isArray(defaults,) ? defaults : [];
}

//endregion Rule options

//region Tree traversal
// Iterative enter/exit walk over the captured AST, matching Oxlint visitor
// order without recursing on deeply nested sources.

/**
 Narrows a captured child to a traversable AST node.

 @param value - candidate child value

 @returns whether value carries a node type and source range
 */
function isTraversableNode(value: unknown,): value is Node {
  if (value === null || ((typeof value) !== 'object'))
    return false;
  const record = value as Readonly<Record<string, unknown>>;
  return ((typeof record.type) === 'string')
    && Array.isArray(record.range,);
}

/**
 Builds the enter and exit visitor maps from a rule's returned visitor object.

 @param visitor - visitor object with optional exit hooks

 @returns maps keyed by node type
 */
function visitorMapsOf(visitor: Readonly<Record<string, unknown>>,): {
  readonly enter: Map<string, (node: Node,) => void>;
  readonly exit: Map<string, (node: Node,) => void>;
} {
  const enter = new Map<string, (node: Node,) => void>();
  const exit = new Map<string, (node: Node,) => void>();
  for (const [key, value,] of Object.entries(visitor,)) {
    if ((typeof value) !== 'function')
      continue;
    const handler = function callVisitor(node: Node,): void {
      Reflect.apply(
        value,
        undefined,
        [node,],
      );
    };
    if (key.endsWith(':exit',))
      exit.set(
        key.slice(
          0,
          -':exit'.length,
        ),
        handler,
      );
    else
      enter.set(
        key,
        handler,
      );
  }
  return {
    enter,
    exit,
  };
}

/**
 Walks one captured AST, calling enter and exit handlers in source order.

 @param params - captured source, visitor maps, and visitor keys
 */
function walkSource({
  source,
  enter,
  exit,
  visitorKeys,
}: {
  readonly source: CapturedLintSource;
  readonly enter: ReadonlyMap<string, (node: Node,) => void>;
  readonly exit: ReadonlyMap<string, (node: Node,) => void>;
  readonly visitorKeys: Readonly<Record<string, readonly string[]>>;
},): void {
  const pending: {
    readonly node: Node;
    readonly exiting: boolean;
  }[] = [
    {
      node: source.ast,
      exiting: false,
    },
  ];
  while (pending.length > 0) {
    const item = pending.pop();
    if (item === undefined)
      continue;
    const { node, exiting, } = item;
      /* oxlint-disable typescript/no-unsafe-type-assertion -- Oxlint's Node spans the whole AST without per-node fields, so field reads go through one runtime record view */
    const nodeRecord = node as unknown as Readonly<Record<string, unknown>>;
    /* oxlint-enable typescript/no-unsafe-type-assertion */
    const nodeType = nodeRecord.type;
    if ((typeof nodeType) !== 'string')
      continue;
    if (exiting) {
      exit.get(nodeType,)?.(node,);
      continue;
    }
    enter.get(nodeType,)?.(node,);
    pending.push({
      node,
      exiting: true,
    },);
    const childKeys = visitorKeys[nodeType] ?? [];
    for (let keyIndex = childKeys.length - 1; keyIndex >= 0; keyIndex -= 1) {
      const childValue = nodeRecord[childKeys[keyIndex] ?? ''];
      if (Array.isArray(childValue,)) {
        for (let childIndex = childValue.length - 1; childIndex >= 0; childIndex -= 1) {
          const child = childValue[childIndex];
          if (isTraversableNode(child,)) {
            pending.push({
              node: child,
              exiting: false,
            },);
          }
        }
        continue;
      }
      if (isTraversableNode(childValue,)) {
        pending.push({
          node: childValue,
          exiting: false,
        },);
      }
    }
  }
}

//endregion Tree traversal

//region Rule execution
// One rule context over captured source, with report counting and host hooks.

/**
 Builds the rule visitor for a rule, preferring createOnce's hook surface.

 @param params - rule and rule context

 @returns visitor with optional before and after hooks
 */
function visitorOfRule({
  rule,
  context,
}: {
  readonly rule: Rule;
  readonly context: Context;
},): VisitorWithHooks {
  if (('createOnce' in rule) && ((typeof rule.createOnce) === 'function'))
    return rule.createOnce(context,);
  if (('create' in rule) && ((typeof rule.create) === 'function'))
    return rule.create(context,);
  throw new Error('rule exposes neither createOnce nor create',);
}

/**
 Runs one rule over one captured source and returns how many diagnostics it
 reported.

 @param params - captured source, rule, optional name and options

 @returns number of diagnostics reported by the rule

 @throws Error when the rule exposes neither createOnce nor create
 */
export function runPluginRule({
  source,
  rule,
  ruleName = 'rule',
  pluginName = 'plugin',
  optionsByRule,
  cwd = process.cwd(),
}: {
  readonly source: CapturedLintSource;
  readonly rule: Rule;
  readonly ruleName?: string | undefined;
  readonly pluginName?: string | undefined;
  readonly optionsByRule?: RuleOptionsByRule | undefined;
  readonly cwd?: string | undefined;
},): number {
  const reported = { count: 0, };
  const options = optionsForRule({
    ruleName,
    optionsByRule,
    rule,
  },);
  const contextObject = {
    id: `${pluginName}/${ruleName}`,
    options,
    filename: source.filename,
    physicalFilename: source.filename,
    cwd,
    sourceCode: source.sourceCode,
    languageOptions: {
      parserOptions: {},
      ecmaVersion: 2026,
      sourceType: 'module',
      parser: {
        parse(): never {
          throw new Error('captured source already parsed',);
        },
      },
    },
    settings: {},
    parserOptions: {},
    getSourceCode(): object {
      return source.sourceCode;
    },
    getFilename(): string {
      return source.filename;
    },
    getPhysicalFilename(): string {
      return source.filename;
    },
    getCwd(): string {
      return cwd;
    },
    report(diagnostic: unknown,): void {
      void diagnostic;
      reported.count += 1;
    },
  };
  /* oxlint-disable typescript/no-unsafe-type-assertion -- rules are typed against Oxlint's full Context, while this harness supplies the runtime surface over captured plain data; one boundary assertion keeps every rule call checked by its own artifact types */
  const context = contextObject as unknown as Context;
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  const rawVisitor = visitorOfRule({
    rule,
    context,
  },);
  const { before, after, ...plainVisitor } = rawVisitor;
  const skip = (typeof before) === 'function' && before() === false;
  if (skip)
    return reported.count;
  const maps = visitorMapsOf(plainVisitor as Readonly<Record<string, unknown>>,);
  walkSource({
    source,
    enter: maps.enter,
    exit: maps.exit,
    visitorKeys: source.visitorKeys,
  },);
  if ((typeof after) === 'function')
    after();
  return reported.count;
}

/**
 Runs every rule of a plugin over one captured source and returns the total
 number of diagnostics reported.

 @param params - captured source and plugin artifact under test

 @returns total diagnostics reported across the plugin's rules

 @example
 ```ts
 runPluginRules({ source, plugin, optionsByRule: { 'rule-name': ['always'] } });
 ```
 */
export function runPluginRules({
  source,
  plugin,
  pluginName,
  optionsByRule,
  cwd,
}: {
  readonly source: CapturedLintSource;
  readonly plugin: Pick<Plugin, 'rules' | 'meta'>;
  readonly pluginName?: string | undefined;
  readonly optionsByRule?: RuleOptionsByRule | undefined;
  readonly cwd?: string | undefined;
},): number {
  let reported = 0;
  for (const [ruleName, rule,] of Object.entries(plugin.rules,)) {
    reported += runPluginRule({
      source,
      rule,
      ruleName,
      pluginName: pluginName ?? plugin.meta?.name ?? 'plugin',
      optionsByRule,
      cwd,
    },);
  }
  return reported;
}

//endregion Rule execution
