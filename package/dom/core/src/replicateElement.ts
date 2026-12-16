import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

/**
 Deep clones a DOM node, preserving all descendants and attributes.
 
 @param element - Node to clone
 
 @returns Deep clone of the node with the same type
 
 @example
 ```ts
 const link = document.querySelector<HTMLAnchorElement>('a.primary',)!;
 const linkClone = deepCloneNode(link,);
 // linkClone retains its HTMLAnchorElement type without a manual cast.
 linkClone.href = '/secondary';
 document.body.append(linkClone,);
 ```
 */
export function deepCloneNode<const T extends Node,>(element: T,): T {
  // oxlint-disable-next-line typescript-eslint/no-unsafe-type-assertion -- DOM Node.cloneNode returns Node; the whole purpose of this wrapper is to restore the concrete type T at the call site
  return element.cloneNode(true,) as T;
}

/**
 Replaces a parent's children with clones of a template element in one insertion.
 
 Clones are collected in a DocumentFragment in a loop so no call receives one
 argument per clone, which would hit an engine's argument limit on large counts.
 
 @param parentElement - parent whose children are replaced
 
 @param templateElement - template element cloned for each slot
 
 @param targetCount - number of clones to create
 
 @mutates parentElement - `replaceChildren` replaces its child list
 */
function replaceChildrenWithClones(
  {
    parentElement,
    templateElement,
    targetCount,
  }: Readonly<{
    parentElement: HTMLElement;
    templateElement: HTMLElement;
    targetCount: number;
  }>,
): void {
  /**
   Number of whole clones to create for the target count.
   */
  const cloneCount = Math.trunc(targetCount,);
  /**
   Fragment collecting every clone before the single parent insertion.
   */
  const fragment = templateElement.ownerDocument
    .createDocumentFragment();
  for (let index = 0; index < cloneCount; index += 1)
    fragment.append(deepCloneNode(templateElement,));
  parentElement.replaceChildren(fragment,);
}

/**
 Replaces an element's parent's content with clones of that element, each
 produced via {@link deepCloneNode}.
 Any other sibling elements will be removed.
 
 @param templateElement - Reference to element
 
 @param targetCount - Desired number of cloned elements to become the new children of the parent. A count of 0 will remove all children.
 
 @mutates templateElement - `parent.replaceChildren` replaces children of reachable parent element
 
 @example
 ```html
 <!-- Initial DOM -->
 <div id="container">
   <span>Some other element</span>
   <p class="element-to-replicate">Original</p>
   <span>Another element</span>
 </div>
 ```
 ```ts
 const elementToReplicate = document.querySelector<HTMLElement>('.element-to-replicate',)!;
 replicateElementAsParentContent({ templateElement: elementToReplicate, targetCount: 3, },);
 ```
 ```html
 <!-- Resulting DOM -->
 <div id="container">
   <p class="element-to-replicate">Original</p>
   <p class="element-to-replicate">Original</p>
   <p class="element-to-replicate">Original</p>
 </div>
 ```
 */
export function replicateElementAsParentContent(
  {
    templateElement,
    targetCount,
  }: ForeignBorrowed<Readonly<{
    templateElement: HTMLElement;
    targetCount: number;
  }>>,
): void {
  /**
   Parent of the template; required because replication targets its children.
   */
  const parent = templateElement.parentElement;

  // If the element has no parent, we can't replace children.
  if (!parent) {
    throw new Error(
      `Cannot replicate: The element '${templateElement.outerHTML}' has no parent.`,
    );
  }

  // Replace all children of the parent element with the newly created clones.
  replaceChildrenWithClones({
    parentElement: parent,
    templateElement,
    targetCount,
  },);
}

/**
 Replaces a target parent element's content with clones of a template
 element, each produced via {@link deepCloneNode}.
 
 @param templateElement - Element to clone
 
 @param parentElement - Parent element whose children will be replaced
 
 @param targetCount - Number of clones to insert
 
 @mutates parentElement - `parentElement.replaceChildren` replaces target child list
 
 @example
 ```html
 <!-- Initial DOM -->
 <template id="row-template"><li class="row">…</li></template>
 <ul id="list"></ul>
 ```
 ```ts
 const template = (document.querySelector<HTMLTemplateElement>('#row-template',)!).content
   .firstElementChild as HTMLElement;
 const list = document.querySelector<HTMLElement>('#list',)!;
 replicateElementAsContentOf({ templateElement: template, parentElement: list, targetCount: 3, },);
 // #list now holds three independent clones; the <template> is untouched.
 ```
 */
export function replicateElementAsContentOf(
  {
    templateElement,
    parentElement,
    targetCount,
  }: ForeignBorrowed<Readonly<{
    templateElement: HTMLElement;
    parentElement: HTMLElement;
    targetCount: number;
  }>>,
): void {
  replaceChildrenWithClones({
    parentElement,
    templateElement,
    targetCount,
  },);
}
