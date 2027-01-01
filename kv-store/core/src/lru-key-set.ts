import { ABSENT, } from './constants.ts';
import { InvalidLruMaxSizeError, } from './errors.ts';

/**
 Link to no neighbouring node in the LRU list.
 */
const NO_NODE: unique symbol = Symbol('lru-key-set: no neighbour node in list',);

/**
 One key in the LRU list, with links to its older and newer neighbours.
 */
type LruNode = {
  readonly key: string;
  /**
   Neighbour closer to the oldest end of the list, or {@link NO_NODE}.
   */
  older: LruNode | typeof NO_NODE;
  /**
   Neighbour closer to the newest end of the list, or {@link NO_NODE}.
   */
  newer: LruNode | typeof NO_NODE;
};

/**
 Ordered key set that tracks LRU access order.
 Keeps a doubly linked list of keys and a map from key to its node, so moving
 a key to the newest end and dropping the oldest key touch no key order scan.
 A `Set` with insertion-order iteration was tried first; reading its oldest key
 through a fresh iterator scans the deleted slots before it, so a full cache
 that evicts one key per write took the square of its entries.
 Does not store values; the store handles that.
 
 Internal helper for store eviction; not part of the package public API.
 
 @example
 ```ts
 const lru = createLruKeySet(1024);
 const evicted = lru.touch('my-key');
 ```
 */
export type LruKeySet = {
  /**
   Mark a key as recently accessed. Returns evicted key, or `ABSENT` when under capacity.
   */
  readonly touch: (key: string,) => string | typeof ABSENT;
  /**
   Remove a key from tracking.
   */
  readonly remove: (key: string,) => void;
  /**
   Clear all tracked keys.
   */
  readonly clear: () => void;
};

/**
 Builds one detached LRU node with neither neighbour.
 
 @param key - tracked key
 
 @returns node linked to no neighbour
 */
function makeNode(key: string,): LruNode {
  return {
    key,
    older: NO_NODE,
    newer: NO_NODE,
  };
}

/**
 Create an LRU key set that evicts the oldest key when capacity is exceeded.
 
 @param maxSize - maximum tracked keys before eviction; must be a positive integer
 
 @returns LRU key set where {@link LruKeySet.touch} returns evicted key or {@link ABSENT}
 
 @throws InvalidLruMaxSizeError when maxSize is zero, negative or not an integer
 
 @example
 ```ts
 const lru = createLruKeySet(256);
 const evicted = lru.touch('new-key');
 if (evicted !== ABSENT) {
   store.delete(evicted);
 }
 ```
 */
export function createLruKeySet(
  maxSize: number,
): LruKeySet {
  if ((!Number.isInteger(maxSize,)) || (maxSize < 1))
    throw new InvalidLruMaxSizeError(maxSize,);

  /**
   Nodes by key, so moving or removing a key finds its node directly.
   */
  const nodes = new Map<string, LruNode>();
  /**
   Ends of the recency list, each {@link NO_NODE} while empty.
   */
  const ends: {
    newest: LruNode | typeof NO_NODE;
    oldest: LruNode | typeof NO_NODE;
  } = {
    newest: NO_NODE,
    oldest: NO_NODE,
  };

  /**
   Detaches one node from the recency list without touching the map.
   
   @param node - node to detach
   */
  function detach(node: LruNode,): void {
    /**
     Neighbours of the node being detached.
     */
    const {
      newer,
      older,
    } = node;
    if (newer === NO_NODE)
      ends.newest = older;
    else
      newer.older = older;
    if (older === NO_NODE)
      ends.oldest = newer;
    else
      older.newer = newer;
    node.older = NO_NODE;
    node.newer = NO_NODE;
  }

  /**
   Attaches one node at the newest end of the recency list.
   
   @param node - node to attach
   */
  function attachNewest(node: LruNode,): void {
    /**
     Current newest node, or {@link NO_NODE} while empty.
     */
    const { newest, } = ends;
    node.newer = NO_NODE;
    node.older = newest;
    if (newest === NO_NODE)
      ends.oldest = node;
    else
      newest.newer = node;
    ends.newest = node;
  }

  return {
    touch(key: string,): string | typeof ABSENT {
      /**
       Node already tracking the key, when present.
       */
      const existing = nodes.get(key,);
      if (existing !== undefined)
        detach(existing,);
      /**
       Node tracking the key after this touch.
       */
      const node = existing ?? makeNode(key,);
      if (existing === undefined)
        nodes.set(
          key,
          node,
        );
      attachNewest(node,);

      if (nodes.size
        > maxSize) {
        /**
         Current oldest node, or {@link NO_NODE} while empty.
         */
        const { oldest, } = ends;
        if (oldest === NO_NODE)
          return ABSENT;
        /**
         Oldest key to evict, dropped from the map and the list.
         */
        const evicted = oldest;
        detach(evicted,);
        nodes.delete(evicted.key,);
        return evicted.key;
      }

      return ABSENT;
    },

    remove(key: string,): void {
      /**
       Node tracking the key, when present.
       */
      const node = nodes.get(key,);
      if (node === undefined)
        return;
      detach(node,);
      nodes.delete(key,);
    },

    clear(): void {
      nodes.clear();
      ends.newest = NO_NODE;
      ends.oldest = NO_NODE;
    },
  };
}

/**
 No-op {@link LruKeySet} used when a store has no eviction policy.
 Tracks nothing and never evicts, so {@link LruKeySet.touch} always returns {@link ABSENT};
 lets call sites treat eviction uniformly without a nullable LRU reference.
 
 @example
 ```ts
 const lru = lruPolicy === undefined ? noopLruKeySet : createLruKeySet(lruPolicy.maxSize);
 ```
 */
export const noopLruKeySet: LruKeySet = {
  touch(_key: string,): typeof ABSENT {
    return ABSENT;
  },

  remove(_key: string,): void {
    // No tracking to update.
  },

  clear(): void {
    // No tracking to clear.
  },
};
