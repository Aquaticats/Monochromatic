/**
 Writes and lifts the temporary `overrides` entries that hold patched packages at their exact patched versions for one
 dependency update.

 An override is written for the length of the command only: the lock keeps the held version while `pnpm-workspace.yaml`
 keeps saying what the repository means, so a later run with an updated patch moves on with nothing to delete.

 @module
 */

import { splitLine, } from './daily-update-catalog-hold-line.ts';
import { FILE_NOT_THERE, } from './daily-update-file-absence.ts';
import type { DailyUpdateEffects, } from './daily-update-run-types.ts';
import type { PatchedPackage, } from './daily-update-patch-entries.ts';

//region Constants

/**
 Top-level key of `pnpm-workspace.yaml` whose entries pin resolved versions.
 */
const OVERRIDES_KEY = 'overrides';

/**
 Indentation used for an override entry when no existing entry gives one.
 */
const OVERRIDES_ENTRY_INDENT = 2;

/**
 Answer of {@link overridesBlockOf} for a workspace file with no top-level `overrides` block.
 */
const NO_OVERRIDES = Symbol('the workspace file has no top-level pinning block',);

/**
 Answer of {@link directOverrideIn} for a package with no direct entry.
 */
const NO_DIRECT_ENTRY = Symbol('the package is pinned only through a parent or dependency path, never as a whole name',);

//endregion Constants

//region Types

/**
 How one temporary override entry was written and how to put it back.
 */
export type PatchOverridePin = {
  /**
   The package name the entry keys.
   */
  readonly name: string;
  /**
   The exact version written into the entry.
   */
  readonly version: string;
  /**
   The override line before the pin, absent when this pin inserted a new line.
   */
  readonly originalLine?: string;
  /**
   The line this pin inserted, absent when it rewrote an existing line.
   */
  readonly insertedLine?: string;
};

/**
 The workspace text with a patch hold applied, and what is needed to lift it.
 */
export type PatchHoldPlan = {
  /**
   The packages the hold keeps at their patched versions.
   */
  readonly patches: readonly PatchedPackage[];
  /**
   The workspace text with their temporary override entries written.
   */
  readonly pinnedText: string;
  /**
   How each temporary override entry was written.
   */
  readonly pins: readonly PatchOverridePin[];
  /**
   Whether the workspace had no `overrides` block and this plan created one.
   */
  readonly createdOverridesBlock: boolean;
};

/**
 One direct entry of the top-level `overrides` block.
 */
type OverrideEntry = {
  readonly lineIndex: number;
  readonly valueStart: number;
  readonly valueEnd: number;
};

/**
 The lines of the top-level `overrides` block.
 */
type OverridesBlock = {
  readonly header: number;
  readonly end: number;
  readonly entryIndent: number;
};

//endregion Types

//region Finding and rewriting entries

/**
 The top-level `overrides` block of a workspace file, or {@link NO_OVERRIDES} when it has none.

 @param lines - workspace lines

 @returns the block's line positions and entry indentation, or {@link NO_OVERRIDES}
 */
function overridesBlockOf(lines: readonly string[],): OverridesBlock | typeof NO_OVERRIDES {
  /**
   Line index of the top-level `overrides:` header.
   */
  const state = { header: -1, };
  for (const [lineIndex, line,] of lines.entries()) {
    /**
     The line split.
     */
    const split = splitLine(line,);
    if ((split.indent === 0) && (split.key === OVERRIDES_KEY)) {
      state.header = lineIndex;
      break;
    }
  }
  if (state.header === (-1))
    return NO_OVERRIDES;
  /**
   Line index where the block ends, and its entry indentation once seen.
   */
  const walk = {
    end: lines.length,
    entryIndent: -1,
  };
  for (let lineIndex = state.header + 1; lineIndex < lines.length; lineIndex += 1) {
    /**
     One line of the file.
     */
    const split = splitLine(lines[lineIndex] ?? '',);
    if ((split.indent === 0) && (split.key !== '')) {
      walk.end = lineIndex;
      break;
    }
    if ((split.key === '') || (split.valueStart === (-1)))
      continue;
    if (walk.entryIndent === (-1))
      walk.entryIndent = split.indent;
  }
  return {
    header: state.header,
    end: walk.end,
    entryIndent: walk.entryIndent,
  };
}

/**
 The direct override entry for a package, if the block has one.

 @param lines - workspace lines

 @param block - the `overrides` block

 @param name - package name

 @returns the entry, or {@link NO_DIRECT_ENTRY}
 */
function directOverrideIn({
  lines,
  block,
  name,
}: {
  readonly lines: readonly string[];
  readonly block: OverridesBlock;
  readonly name: string;
},): OverrideEntry | typeof NO_DIRECT_ENTRY {
  for (let lineIndex = block.header + 1; lineIndex < block.end; lineIndex += 1) {
    /**
     The line split.
     */
    const split = splitLine(lines[lineIndex] ?? '',);
    if ((split.key !== name) || (split.valueStart === (-1)))
      continue;
    return {
      lineIndex,
      valueStart: split.valueStart,
      valueEnd: split.valueEnd,
    };
  }
  return NO_DIRECT_ENTRY;
}

/**
 Writes a temporary override for each patched package into `pnpm-workspace.yaml`.

 @param workspaceText - workspace text before the hold

 @param patches - patch entries whose packages to hold

 @returns the pinned text and how to lift each pin

 @throws Error when one package has two exact-version patch entries naming different versions

 @example
 ```ts
 const plan = pinPatchOverrides({ workspaceText, patches, });
 ```
 */
export function pinPatchOverrides({
  workspaceText,
  patches,
}: {
  readonly workspaceText: string;
  readonly patches: readonly PatchedPackage[];
},): PatchHoldPlan {
  /**
   One patch entry per package, refusing two versions of the same package.
   */
  const byName = new Map<string, PatchedPackage>();
  for (const patch of patches) {
    /**
     An earlier entry for the same package.
     */
    const earlier = byName.get(patch.name,);
    if ((earlier !== undefined) && (earlier.version !== patch.version)) {
      throw new Error(
        `pnpm-workspace.yaml patches ${patch.name} at both ${earlier.version} and ${patch.version}, so no single version holds it`,
      );
    }
    byName.set(
      patch.name,
      patch,
    );
  }
  /**
   What the pins have written so far.
   */
  const state: {
    text: string;
    createdOverridesBlock: boolean;
  } = {
    text: workspaceText,
    createdOverridesBlock: false,
  };
  /**
   How each pin was written.
   */
  const pins: PatchOverridePin[] = [];
  for (const patch of byName.values()) {
    /**
     The workspace text as the pins have written it so far.
     */
    const { text: currentText, } = state;
    /**
     The current workspace lines.
     */
    const lines = currentText.split('\n',);
    /**
     The current overrides block.
     */
    const block = overridesBlockOf(lines,);
    if (block === NO_OVERRIDES) {
      state.createdOverridesBlock = true;
      /**
       The inserted override line.
       */
      const insertedLine = `${' '.repeat(OVERRIDES_ENTRY_INDENT,)}'${patch.name}': '${patch.version}'`;
      if (lines.at(-1,) === '') {
        lines.splice(
          -1,
          0,
          `${OVERRIDES_KEY}:`,
          insertedLine,
        );
      }
      else {
        lines.push(
          `${OVERRIDES_KEY}:`,
          insertedLine,
        );
      }
      state.text = lines.join('\n',);
      pins.push({
        name: patch.name,
        version: patch.version,
        insertedLine,
      },);
      continue;
    }
    /**
     The direct override entry for this package.
     */
    const existing = directOverrideIn({
      lines,
      block,
      name: patch.name,
    },);
    if (existing !== NO_DIRECT_ENTRY) {
      /**
       The line before the pin.
       */
      const originalLine = lines[existing.lineIndex] ?? '';
      lines[existing.lineIndex] = `${originalLine.slice(
        0,
        existing.valueStart,
      )}${patch.version}${originalLine.slice(existing.valueEnd,)}`;
      state.text = lines.join('\n',);
      pins.push({
        name: patch.name,
        version: patch.version,
        originalLine,
      },);
      continue;
    }
    /**
     Indentation of an existing overrides entry, or the default.
     */
    const indent = block.entryIndent === (-1) ? OVERRIDES_ENTRY_INDENT : block.entryIndent;
    /**
     The inserted override line.
     */
    const insertedLine = `${' '.repeat(indent,)}'${patch.name}': '${patch.version}'`;
    lines.splice(
      block.header + 1,
      0,
      insertedLine,
    );
    state.text = lines.join('\n',);
    pins.push({
      name: patch.name,
      version: patch.version,
      insertedLine,
    },);
  }
  return {
    patches: [...byName.values(),],
    pinnedText: state.text,
    pins,
    createdOverridesBlock: state.createdOverridesBlock,
  };
}

/**
 Lifts the temporary override entries a patch hold wrote.

 @param workspaceText - workspace text as the command left it

 @param pins - how each pin was written

 @param createdOverridesBlock - whether the hold created the overrides block

 @returns the workspace text with every pin put back

 @example
 ```ts
 const lifted = unpinPatchOverrides({ workspaceText, pins, createdOverridesBlock, });
 ```
 */
export function unpinPatchOverrides({
  workspaceText,
  pins,
  createdOverridesBlock,
}: {
  readonly workspaceText: string;
  readonly pins: readonly PatchOverridePin[];
  readonly createdOverridesBlock: boolean;
},): string {
  /**
   The current workspace lines.
   */
  const lines = workspaceText.split('\n',);
  for (const pin of pins) {
    if (pin.insertedLine !== undefined) {
      /**
       Position of the line this pin inserted.
       */
      const at = lines.indexOf(pin.insertedLine,);
      if (at !== (-1)) {
        lines.splice(
          at,
          1,
        );
      }
      continue;
    }
    if (pin.originalLine === undefined)
      continue;
    /**
     The current overrides block.
     */
    const block = overridesBlockOf(lines,);
    if (block === NO_OVERRIDES)
      continue;
    /**
     The entry that replaced the original line.
     */
    const entry = directOverrideIn({
      lines,
      block,
      name: pin.name,
    },);
    if (entry !== NO_DIRECT_ENTRY)
      lines[entry.lineIndex] = pin.originalLine;
  }
  if (createdOverridesBlock) {
    /**
     Position of the header this hold created.
     */
    const header = lines.indexOf(`${OVERRIDES_KEY}:`,);
    if (header !== (-1)) {
      lines.splice(
        header,
        1,
      );
    }
  }
  return lines.join('\n',);
}

//endregion Finding and rewriting entries

//region Applying and lifting the pins

/**
 Writes the pinned workspace text a patch hold computed.

 @param effects - the outside world

 @param repositoryPath - repository-relative path of the workspace file

 @param plan - the patch hold plan

 @example
 ```ts
 await applyPatchHold({ effects, repositoryPath: 'pnpm-workspace.yaml', plan, },);
 ```
 */
export async function applyPatchHold({
  effects,
  repositoryPath,
  plan,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
  readonly plan: PatchHoldPlan;
},): Promise<void> {
  /**
   The pins written and the workspace text that carries them.
   */
  const {
    pins,
    pinnedText,
  } = plan;
  if (pins.length === 0)
    return;
  await effects.writeText({
    absolutePath: `${effects.repository}/${repositoryPath}`,
    text: pinnedText,
  },);
}

/**
 Reads the workspace as the command left it and lifts every temporary override a patch hold wrote.

 @param effects - the outside world

 @param repositoryPath - repository-relative path of the workspace file

 @param plan - the patch hold plan whose pins to lift

 @example
 ```ts
 await liftPatchHold({ effects, repositoryPath: 'pnpm-workspace.yaml', plan, },);
 ```
 */
export async function liftPatchHold({
  effects,
  repositoryPath,
  plan,
}: {
  readonly effects: DailyUpdateEffects;
  readonly repositoryPath: string;
  readonly plan: PatchHoldPlan;
},): Promise<void> {
  /**
   The pins to lift and whether the plan created the overrides block.
   */
  const {
    pins,
    createdOverridesBlock,
  } = plan;
  if (pins.length === 0)
    return;
  /**
   Absolute path of the workspace file.
   */
  const absolutePath = `${effects.repository}/${repositoryPath}`;
  /**
   The workspace as the command left it.
   */
  const current = await effects.readText(absolutePath,);
  if (current === FILE_NOT_THERE)
    return;
  /**
   The workspace with the pins lifted.
   */
  const lifted = unpinPatchOverrides({
    workspaceText: current,
    pins,
    createdOverridesBlock,
  },);
  if (lifted !== current) {
    await effects.writeText({
      absolutePath,
      text: lifted,
    },);
  }
}

//endregion Applying and lifting the pins
