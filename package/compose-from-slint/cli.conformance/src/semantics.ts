/**
 Normalizing and comparing what a screen reader gets from Slint and Compose: role, label, value,
 description, checked, enabled, selected and actions. Every field that differs becomes one reason
 the caller turns into a failure line.
 */

import type {
  ElementMeasurement,
} from './measurement.ts';

/**
 Normalizes a role for comparison: case and punctuation that the two toolkits spell differently go, so
 Slint's `CheckBox` and Compose's `Checkbox` agree.

 @param role - the role string, absent when the element has none

 @returns the normalized role, or `none` when the element has none

 @example
 ```ts
 normalizeRole('CheckBox'); // 'checkbox'
 ```
 */
export function normalizeRole(role?: string,): string {
  if ((role === undefined) || (role === '')) return 'none';
  /* oxlint-disable no-restricted-syntax/no-regex -- Unicode letter and number classes need property escapes; input is a short role name with no nested quantifiers */
  /**
   Lowercase role with punctuation removed.
   */
  const normalized = role.replaceAll(
    /[^\p{L}\p{N}]/gu,
    '',
  )
    .toLowerCase();
  /* oxlint-enable no-restricted-syntax/no-regex */
  if ((normalized === '') || (normalized === 'none')) return 'none';
  return normalized;
}

/**
 Compares two role, label, value, description, state and action sets and collects the fields that differ.

 @param slint - Slint element

 @param compose - Compose element

 @returns readable reasons, empty when equal

 @example
 ```ts
 compareSemantics({ slint: slintElement, compose: composeElement });
 ```
 */
export function compareSemantics({
  slint,
  compose,
}: {
  readonly slint: ElementMeasurement;
  readonly compose: ElementMeasurement;
},): string[] {
  /**
   Reasons collected in a fixed field order.
   */
  const reasons: string[] = [];
  /**
   Slint's role, normalized for comparison.
   */
  const slintRole = normalizeRole(slint.role,);
  /**
   Compose's role, normalized for comparison.
   */
  const composeRole = normalizeRole(compose.role,);
  if (slintRole !== composeRole) {
    reasons.push(`role Slint=${slintRole} Compose=${composeRole}`,);
  }
  if (slint.label !== compose.label) {
    reasons.push(`name Slint=${JSON.stringify(slint.label)} Compose=${JSON.stringify(compose.label)}`,);
  }
  if (slint.value !== compose.value) {
    reasons.push(`value Slint=${JSON.stringify(slint.value)} Compose=${JSON.stringify(compose.value)}`,);
  }
  if (slint.description !== compose.description) {
    reasons.push(`description Slint=${JSON.stringify(slint.description)} Compose=${JSON.stringify(compose.description)}`,);
  }
  if (slint.checked !== compose.checked) {
    reasons.push(`checked Slint=${String(slint.checked)} Compose=${String(compose.checked)}`,);
  }
  if (slint.enabled !== compose.enabled) {
    reasons.push(`enabled Slint=${String(slint.enabled)} Compose=${String(compose.enabled)}`,);
  }
  if (slint.selected !== compose.selected) {
    reasons.push(`selected Slint=${String(slint.selected)} Compose=${String(compose.selected)}`,);
  }
  /**
   Slint's actions, sorted and joined for comparison.
   */
  const slintActions = slint.actions
    .toSorted()
    .join(',',);
  /**
   Compose's actions, sorted and joined for comparison.
   */
  const composeActions = compose.actions
    .toSorted()
    .join(',',);
  if (slintActions !== composeActions) {
    reasons.push(`actions Slint=[${slintActions}] Compose=[${composeActions}]`,);
  }
  return reasons;
}
