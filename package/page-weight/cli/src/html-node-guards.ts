/**
 Type guards for hast tree nodes shared by HTML extraction modules.
 */
import type {
  Element,
  Node,
  Text,
} from 'hast';

import type { DeepReadonly, } from './types.ts';

/**
 Type-guards a generic hast node as an `Element` (has `tagName` and children).
 
 @param node - hast node to test
 
 @returns whether the node is an element
 
 @example
 ```ts
 isElement({ type: 'element', tagName: 'img', properties: {}, children: [] }); // true
 ```
 */
export function isElement(node: DeepReadonly<Node>,): node is DeepReadonly<Element> {
  return node.type
    === 'element';
}

/**
 Type-guards a generic hast node as a `Text` node.
 
 @param node - hast node to test
 
 @returns whether the node is a text node
 
 @example
 ```ts
 isText({ type: 'text', value: 'hello' }); // true
 ```
 */
export function isText(node: DeepReadonly<Node>,): node is DeepReadonly<Text> {
  return node.type
    === 'text';
}
