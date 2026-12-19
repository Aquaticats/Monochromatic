/**
 Streaming redaction of secret values for child process output and diagnostics.

 The redactor replaces each declared value with a marker naming its key. A
 streaming writer may split a value across chunk boundaries, so a suffix that
 is still a proper prefix of a value is held back until the next chunk or the
 finish call proves whether it becomes the value.

 @module
 */

//region Types

/**
 One secret value and the key that declared it.

 `value` is never logged, thrown or written anywhere except through the
 redactor.
 */
export type SecretToRedact = {
  /**
   Environment variable name the caller requested.
   */
  readonly key: string;

  /**
   Secret value resolved for that key.
   */
  readonly value: string;
};

/**
 One completed match stored at a trie node.
 */
type RedactionMatch = {
  /**
   Marker that replaces the matched value.
   */
  readonly marker: string;
};

/**
 Node of the prefix trie built from all distinct secret values.
 */
type TrieNode = {
  /**
   Child nodes keyed by one UTF-16 code unit.
   */
  readonly children: Map<string, TrieNode>;

  /**
   Marker present when a secret value ends at this node.
   */
  match?: RedactionMatch;
};

/**
 Emitted text piece safe to write now.
 */
type EmitPiece = {
  /**
   Step discriminator.
   */
  readonly kind: 'emit';

  /**
   Text emitted for this step.
   */
  readonly text: string;

  /**
   Number of input characters consumed by this step.
   */
  readonly consumed: number;
};

/**
 Request to hold the current position until more input arrives.
 */
type HoldPiece = {
  /**
   Step discriminator.
   */
  readonly kind: 'hold';
};

/**
 One step of scanning text from the current position.
 */
type EmissionPiece = EmitPiece | HoldPiece;

/**
 Redactor that accepts text in chunks and emits safe text immediately.

 @example
 ```ts
 const redactor = createStreamingRedactor({ secrets });
 const first = redactor.push('value prefix');
 const rest = redactor.finish();
 ```
 */
export type StreamingRedactor = {
  /**
   Consumes one text chunk and returns the safe prefix to write now.

   @param chunk - next text chunk from the stream

   @returns text that cannot be part of a secret value crossing the boundary
   */
  readonly push: (chunk: string) => string;

  /**
   Ends the stream and returns held-back text after redaction.

   @returns redacted remainder of the stream
   */
  readonly finish: () => string;
};

//endregion Types

//region Markers

/**
 Marker that stands where a requested secret value was found.

 @param key - environment variable name that declared the value

 @returns marker naming the key

 @example
 ```ts
 const marker = maskedSecretMarker('EXA_API_KEY');
 ```
 */
export function maskedSecretMarker(key: string,): string {
  return `[masked secret value of ${key}]`;
}

/**
 Whether a marker would itself print one of the secret values.

 @param marker - candidate replacement text

 @param secrets - secrets the redactor arms

 @returns `true` when the marker holds any non-empty secret value

 @example
 ```ts
 markerHoldsSecret({ marker: '[masked]', secrets });
 ```
 */
function markerHoldsSecret({
  marker,
  secrets,
}: {
  readonly marker: string;
  readonly secrets: readonly SecretToRedact[];
},): boolean {
  return secrets.some(function secretAppears(secret: SecretToRedact,): boolean {
    return (secret.value !== '') && marker.includes(secret.value,);
  },);
}

/**
 Chooses a replacement marker that does not print another declared value.

 @param key - environment variable name that declared the value

 @param index - one-based position among declared secrets

 @param secrets - every secret value the redactor arms

 @returns marker safe to write in place of the value

 @example
 ```ts
 const marker = markerForSecret({ key: 'A', index: 1, secrets });
 ```
 */
function markerForSecret({
  key,
  index,
  secrets,
}: {
  readonly key: string;
  readonly index: number;
  readonly secrets: readonly SecretToRedact[];
},): string {
  /**
   Marker naming the key, which is the ordinary form.
   */
  const named = maskedSecretMarker(key,);
  if (!markerHoldsSecret({
    marker: named,
    secrets,
  },)) {
    return named;
  }
  /**
   Marker naming the position only, used when the key name holds a value.
   */
  const aliased = `[masked secret value #${String(index + 1,)}]`;
  if (!markerHoldsSecret({
    marker: aliased,
    secrets,
  },)) {
    return aliased;
  }
  return '';
}

//endregion Markers

//region Trie building

/**
 Adds one secret value and marker to the prefix trie.

 @param root - root node being built

 @param value - secret value to arm

 @param marker - replacement written for this value

 @example
 ```ts
 addSecretToTrie({ root, value: 'secret', marker: '[masked]' });
 ```
 */
function addSecretToTrie({
  root,
  value,
  marker,
}: {
  readonly root: TrieNode;
  readonly value: string;
  readonly marker: string;
},): void {
  /**
   Walk state tracks the current node without a function-root binding.
   */
  const walk = {
    node: root,
  };
  for (let index = 0; index < value.length; index += 1) {
    /**
     One code unit of the secret value.
     */
    const character = value.charAt(index,);
    /**
     Node whose children continue from the current prefix.
     */
    const { node, } = walk;
    /**
     Child nodes of the current prefix.
     */
    const { children, } = node;
    /**
     Existing child for that code unit, when one was already created.
     */
    const existing = children.get(character,);
    if (existing !== undefined) {
      walk.node = existing;
      continue;
    }
    /**
     Fresh child node for this code unit.
     */
    const created: TrieNode = {
      children: new Map(),
    };
    children.set(
      character,
      created,
    );
    walk.node = created;
  }
  /**
   Final node that completes the secret value.
   */
  const terminal = walk.node;
  terminal.match = {
    marker,
  };
}

/**
 Builds the prefix trie for every distinct non-empty secret value.

 @param secrets - secret values to arm, in declaration order

 @returns root node of the trie

 @example
 ```ts
 const root = buildTrie({ secrets });
 ```
 */
function buildTrie({
  secrets,
}: {
  readonly secrets: readonly SecretToRedact[];
},): TrieNode {
  /**
   Root node of the trie.
   */
  const root: TrieNode = {
    children: new Map(),
  };
  /**
   Values already armed, so a repeated value keeps the first key's marker.
   */
  const armedValues = new Set<string>();
  for (const [index, secret,] of secrets.entries()) {
    if ((secret.value === '') || armedValues.has(secret.value,)) {
      continue;
    }
    armedValues.add(secret.value,);
    addSecretToTrie({
      marker: markerForSecret({
        index,
        key: secret.key,
        secrets,
      },),
      root,
      value: secret.value,
    },);
  }
  return root;
}

//endregion Trie building

//region Scanning

/**
 Scans one text position for the longest armed secret starting there.

 @param buffer - text currently buffered

 @param final - whether no more text will arrive

 @param root - prefix trie of armed values

 @param start - position to inspect

 @returns either safe emitted text or a request to hold from this position

 @example
 ```ts
 const piece = pieceAt({ buffer, final: false, root, start: 0 });
 ```
 */
function pieceAt({
  buffer,
  final,
  root,
  start,
}: {
  readonly buffer: string;
  readonly final: boolean;
  readonly root: TrieNode;
  readonly start: number;
},): EmissionPiece {
  /**
   Walk state records the deepest trie node and longest complete match seen.
   */
  const walk = {
    found: false,
    length: 0,
    marker: '',
    node: root,
    scan: start,
  };
  while (walk.scan < buffer.length) {
    /**
     Next character of the buffered text.
     */
    const character = buffer.charAt(walk.scan,);
    /**
     Node whose children continue the current prefix.
     */
    const { node, } = walk;
    /**
     Child nodes of the current prefix.
     */
    const { children, } = node;
    /**
     Child node that continues a secret prefix with that character.
     */
    const child = children.get(character,);
    if (child === undefined) {
      break;
    }
    walk.node = child;
    walk.scan += 1;
    /**
     Complete match ending at this node, when the path is a whole secret value.
     */
    const { match, } = walk.node;
    if (match !== undefined) {
      walk.found = true;
      walk.length = walk.scan - start;
      walk.marker = match.marker;
    }
  }
  /**
   Node reached at the end of the walk.
   */
  const { node, } = walk;
  /**
   Child nodes reachable from that node.
   */
  const { children, } = node;
  /**
   Whether the walk consumed the whole available buffer.
   */
  const atBufferEnd = walk.scan === buffer.length;
  /**
   Whether a longer secret value can still continue from this node.
   */
  const canGrow = children.size > 0;
  if ((!final)
    && atBufferEnd
    && canGrow) {
    return {
      kind: 'hold',
    };
  }
  if (walk.found) {
    return {
      consumed: walk.length,
      kind: 'emit',
      text: walk.marker,
    };
  }
  return {
    consumed: 1,
    kind: 'emit',
    text: buffer.charAt(start,),
  };
}

//endregion Scanning

//region Redactor

/**
 Creates a streaming redactor for the declared secret values.

 A value split across chunks is held only as far as a proper prefix of some
 value, and the longest complete match at the earliest position wins.

 @param secrets - secret values and keys to redact

 @returns streaming redactor whose `push` and `finish` methods emit safe text

 @example
 ```ts
 const redactor = createStreamingRedactor({ secrets });
 const text = redactor.push(chunk) + redactor.finish();
 ```
 */
export function createStreamingRedactor({
  secrets,
}: {
  readonly secrets: readonly SecretToRedact[];
},): StreamingRedactor {
  /**
   Trie holding every distinct non-empty secret value.
   */
  const root = buildTrie({
    secrets,
  },);
  /**
   Streaming redactor state; pending text is never emitted before it is proven
   safe.
   */
  const state = {
    finished: false,
    pending: '',
  };

  /**
   Drains every complete or safe piece from the pending text.

   @param final - whether no more text will arrive

   @returns text safe to emit now
   */
  function drain({ final }: { readonly final: boolean; },): string {
    /**
     Text currently pending from earlier chunks.
     */
    const buffer = state.pending;
    /**
     Pieces ready to emit in order.
     */
    const pieces: string[] = [];
    /**
     Scanner state tracks the next input position and whether a suffix was held.
     */
    const scan = {
      held: false,
      position: 0,
    };
    while (scan.position < buffer.length) {
      /**
       One emission or hold step at the current position.
       */
      const piece = pieceAt({
        buffer,
        final,
        root,
        start: scan.position,
      },);
      if (piece.kind === 'hold') {
        scan.held = true;
        break;
      }
      pieces.push(piece.text,);
      scan.position += piece.consumed;
    }
    state.pending = scan.held
      ? buffer.slice(scan.position,)
      : '';
    return pieces.join('',);
  }

  return {
    finish: function finish(): string {
      if (state.finished) {
        return '';
      }
      state.finished = true;
      return drain({ final: true, },);
    },
    push: function push(chunk: string,): string {
      if (state.finished) {
        throw new Error('cannot push text after finishing a streaming redactor',);
      }
      state.pending += chunk;
      return drain({ final: false, },);
    },
  };
}

/**
 Redacts every armed value in one complete text.

 @param text - complete text to redact

 @param secrets - secret values and keys to redact

 @returns text with every armed value replaced by its marker

 @example
 ```ts
 const safe = redactText({ text: error.message, secrets });
 ```
 */
export function redactText({
  text,
  secrets,
}: {
  readonly text: string;
  readonly secrets: readonly SecretToRedact[];
},): string {
  if ((text === '') || (secrets.length === 0)) {
    return text;
  }
  /**
   Redactor bounded to this one complete text.
   */
  const redactor = createStreamingRedactor({
    secrets,
  },);
  return `${redactor.push(text,)}${redactor.finish()}`;
}

//endregion Redactor
