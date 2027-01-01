/**
 Turns the viewer's flat element-tree answer into the named element measurements the comparison reads:
 place, size, role, label, value, description, checked, enabled, selected and actions.
 */

import {
  normalizeRole,
} from './semantics.ts';
import type {
  ElementMeasurement,
} from './measurement.ts';

/**
 The element-tree answer as the viewer writes it.
 */
export type ViewerTree = {
  /**
   Whether the viewer cut the tree off before all elements.
   */
  readonly truncated?: boolean;
  /**
   Flat list of elements in tree order.
   */
  readonly elements?: readonly {
    /**
     Absolute position of the element's top-left corner.
     */
    readonly absolutePosition?: {
      readonly x?: number;
      readonly y?: number
    };
    /**
     Element size.
     */
    readonly size?: {
      readonly width?: number;
      readonly height?: number
    };
    /**
     Screen-reader role name.
     */
    readonly accessibleRole?: string;
    /**
     Screen-reader label.
     */
    readonly accessibleLabel?: string;
    /**
     Screen-reader value.
     */
    readonly accessibleValue?: string | number;
    /**
     Screen-reader description.
     */
    readonly accessibleDescription?: string;
    /**
     Whether the element accepts input.
     */
    readonly accessibleEnabled?: boolean;
    /**
     Checked state.
     */
    readonly accessibleChecked?: boolean;
    /**
     Selected state.
     */
    readonly accessibleItemSelected?: boolean;
    /**
     Type names and ids on this element.
     */
    readonly typeNamesAndIds?: readonly {
      readonly id?: string;
      readonly typeName?: string
    }[];
  }[];
};

/**
 Screen-reader actions a role offers, as far as this bench compares them.

 @param role - normalized role

 @returns sorted action names

 @example
 ```ts
 actionsForRole('button'); // ['click']
 ```
 */
export function actionsForRole(role: string,): string[] {
  if ((role === 'button') || (role === 'checkbox')
    || (role === 'switch')
    || (role === 'tab')) {
    return ['click',];
  }
  return [];
}

/**
 Turns the viewer's flat element tree into named elements in tree order.

 @param tree - the viewer's answer

 @returns named element measurements

 @example
 ```ts
 elementsFromTree(tree);
 ```
 */
export function elementsFromTree(tree: ViewerTree,): ElementMeasurement[] {
  /**
   Named elements collected in tree order.
   */
  const elements: ElementMeasurement[] = [];
  for (const element of tree.elements ?? []) {
    /**
     Type names and ids attached to this element.
     */
    const ids = element.typeNamesAndIds ?? [];
    /**
     The element's Slint type name.
     */
    const typeName = ids[0]
      ?.typeName
      ?? '';
    if (typeName === 'Window') continue;
    /**
     The first id that is not the component's root id.
     */
    const idEntry = ids.find(function hasId(entry,) {
      return (entry.id !== undefined) && (!entry.id
        .endsWith('::root',));
    },);
    /**
     The accessible label, when the viewer reports one.
     */
    const label = element.accessibleLabel;
    /**
     The element's local id, when it has one.
     */
    const localId = idEntry?.id
      ?.split('::',)
      .at(-1,);
    /**
     The name the bench compares under: local id, or label.
     */
    const name = localId ?? label;
    if ((name === undefined) || (name === '')) continue;
    /**
     Normalized screen-reader role.
     */
    const role = normalizeRole(element.accessibleRole,);
    elements.push({
      name,
      kind: typeName,
      x: element.absolutePosition
        ?.x
        ?? 0,
      y: element.absolutePosition
        ?.y
        ?? 0,
      width: element.size
        ?.width
        ?? 0,
      height: element.size
        ?.height
        ?? 0,
      role,
      enabled: element.accessibleEnabled ?? true,
      actions: actionsForRole(role,),
      ...(label === undefined ? {} : { label, }),
      ...(element.accessibleValue === undefined ? {} : { value: String(element.accessibleValue,), }),
      ...(element.accessibleDescription === undefined ? {} : { description: element.accessibleDescription, }),
      ...(element.accessibleChecked === undefined ? {} : { checked: element.accessibleChecked, }),
      ...(element.accessibleItemSelected === undefined ? {} : { selected: element.accessibleItemSelected, }),
    },);
  }
  return elements;
}
