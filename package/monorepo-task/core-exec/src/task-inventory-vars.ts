/**
 Expands mise `{{vars.*}}` placeholders for the static task inventory.

 @module
 */

/**
 One expanded text and the variable names it uses.
 */
export type VariableExpansion = {
  readonly text: string;
  readonly direct: readonly string[];
  readonly all: readonly string[];
  readonly unresolved: readonly string[];
};

/**
 Expands one template in place, recording names it could not resolve.

 @param text - text to expand
 
 @param vars - available variable strings
 
 @param seen - variables already on the expansion path
 
 @param direct - direct variables encountered at any depth
 
 @param all - every variable encountered
 
 @param unresolved - placeholder names without a value
 
 @param configRoot - replacement for `{{config_root}}`
 
 @returns expanded text
 */
function expandText({
  text,
  vars,
  seen,
  direct,
  all,
  unresolved,
  configRoot,
}: {
  readonly text: string;
  readonly vars: Readonly<Record<string, string>>;
  readonly seen: ReadonlySet<string>;
  readonly direct?: Set<string>;
  readonly all: Set<string>;
  readonly unresolved: Set<string>;
  readonly configRoot: string;
}): string {
  /**
   The pieces value.
   */
  const pieces: string[] = [];
  for (let index = 0; index < text.length;) {
    /**
     The open value.
     */
    const open = text.indexOf(
      '{{',
      index,
    );
    if (open === (-1)) {
      pieces.push(text.slice(index,),);
      break;
    }
    pieces.push(text.slice(
      index,
      open,
    ),);
    /**
     The close value.
     */
    const close = text.indexOf(
      '}}',
      open + 2,
    );
    if (close === (-1)) {
      pieces.push(text.slice(open,),);
      break;
    }
    /**
     The inner value.
     */
    const inner = text.slice(
      open + 2,
      close,
    );
    if (inner.trim() === 'config_root') {
      pieces.push(configRoot,);
      index = close + 2;
      continue;
    }
    /**
     The trimmed inner value.
     */
    const trimmedInner = inner.trim();
    if (!trimmedInner.startsWith('vars.',)) {
      pieces.push(text.slice(
        open,
        close + 2,
      ),);
      index = close + 2;
      continue;
    }
    /**
     The name value.
     */
    const name = trimmedInner.slice('vars.'.length,)
      .trim();
    if (name === '') {
      pieces.push(text.slice(
        open,
        close + 2,
      ),);
      index = close + 2;
      continue;
    }
    if (direct !== undefined)
      direct.add(name,);
    all.add(name,);
    /**
     The value value.
     */
    const value = vars[name];
    if ((value === undefined) || seen.has(name,)) {
      unresolved.add(name,);
      pieces.push(text.slice(
        open,
        close + 2,
      ),);
      index = close + 2;
      continue;
    }
    /**
     The next seen value.
     */
    const nextSeen = new Set(seen,);
    nextSeen.add(name,);
    pieces.push(expandText({
      text: value,
      vars,
      seen: nextSeen,
      all,
      unresolved,
      configRoot,
    },),);
    index = close + 2;
  }
  return pieces.join('',);
}

/**
 Expands a task text through the package and root variables.

 @param text - raw template text
 
 @param vars - merged root and package variable strings
 
 @param configRoot - path that stands for the task's configuration root

 @returns expanded text, direct variables, transitive variables, unresolved names

 @example
 ```ts
 expandVariables({ text: '{{vars.x}}', vars: { x: 'one' }, configRoot: '.' }).text; // 'one'
 ```
 */
export function expandVariables({
  text,
  vars,
  configRoot,
}: {
  readonly text: string;
  readonly vars: Readonly<Record<string, string>>;
  readonly configRoot: string;
}): VariableExpansion {
  /**
   The direct value.
   */
  const direct = new Set<string>();
  /**
   The all value.
   */
  const all = new Set<string>();
  /**
   The unresolved value.
   */
  const unresolved = new Set<string>();
  /**
   The expanded value.
   */
  const expanded = expandText({
    text,
    vars,
    seen: new Set(),
    direct,
    all,
    unresolved,
    configRoot,
  },);
  return {
    text: expanded,
    direct: [...direct,].toSorted(),
    all: [...all,].toSorted(),
    unresolved: [...unresolved,].toSorted(),
  };
}

/**
 Expands every string of one run value, keeping the structure mise printed.

 @param run - mise's run array
 
 @param vars - merged variable strings
 
 @param configRoot - path for the task's configuration root
 
 @returns expanded text joined by newlines and every variable name used

 @example
 ```ts
 expandRun({ run: ['mise run build'], vars: {}, configRoot: '.' }).text;
 ```
 */
export function expandRun({
  run,
  vars,
  configRoot,
}: {
  readonly run: readonly unknown[];
  readonly vars: Readonly<Record<string, string>>;
  readonly configRoot: string;
}): VariableExpansion {
  /**
   The direct value.
   */
  const direct = new Set<string>();
  /**
   The all value.
   */
  const all = new Set<string>();
  /**
   The unresolved value.
   */
  const unresolved = new Set<string>();
  /**
   The texts value.
   */
  const texts: string[] = [];
  for (const step of run) {
    /**
     The step text value.
     */
    const stepText = (typeof step) === 'string'
      ? step
      : JSON.stringify(step,);
    /**
     The expanded value.
     */
    const expanded = expandText({
      text: stepText,
      vars,
      seen: new Set(),
      direct,
      all,
      unresolved,
      configRoot,
    },);
    texts.push(expanded,);
  }
  return {
    text: texts.join('\n',),
    direct: [...direct,].toSorted(),
    all: [...all,].toSorted(),
    unresolved: [...unresolved,].toSorted(),
  };
}
