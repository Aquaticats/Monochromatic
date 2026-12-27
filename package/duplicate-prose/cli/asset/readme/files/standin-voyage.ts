/**
 Stand-in for Voyage in the terminal recordings.

 It listens on loopback and knows the six sentences of the invented shop.
 The reranker scores are what the real Voyage answered for these sentences on
 2026-12-26; the vectors and token counts are made up.

 @module
 */

import { once, } from 'node:events';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import { json, } from 'node:stream/consumers';

/**
 Loopback port the shell start-up points `duplicate-prose` at.
 */
const PORT = 18_080;

/**
 Loopback host the stand-in binds.
 */
const HOST = '127.0.0.1';

/**
 HTTP status of an answered request.
 */
const HTTP_OK = 200;

/**
 HTTP status for text the stand-in does not know.
 */
const HTTP_BAD_REQUEST = 400;

/**
 How many numbers a vector of `voyage-4-large` holds.
 */
const VECTOR_WIDTH = 1_024;

/**
 Letters counted as one token, a usual rule of thumb for English.
 */
const LETTERS_PER_TOKEN = 4;

/**
 First words of each sentence, in the order that gives its vector a direction.
 */
const SENTENCES = [
  'Count the money',
  'Bread that is',
  'The last person',
  'Switch off both',
  'Wash your hands',
  'Loaves nobody bought',
] as const;

/**
 One of the six known sentences, named by its first words.
 */
type Sentence = (typeof SENTENCES)[number];

/**
 What the real rerankers answered, by model, sentence asked about and sentence compared.
 */
const scores = new Map<string, number>(Object.entries(JSON.parse(await readFile(
  new URL(
    'voyage-scores.json',
    import.meta.url,
  ),
  'utf8',
),) as Record<string, number>,),);

/**
 Finds which known sentence a text is.

 @param text - text `duplicate-prose` sent, with the instruction in front for the second reranker

 @returns sentence's first words

 @throws {@link Error} when the text is none of the six
 */
function sentenceOf(text: string,): Sentence {
  /**
   Sentence whose first words stand in the text.
   */
  const known = SENTENCES.find(function standsIn(sentence,): boolean {
    return text.includes(sentence,);
  },);
  if (known === undefined)
    throw new Error(`the stand-in does not know this text: ${text}`,);
  return known;
}

/**
 Counts tokens the way the sample data does.

 @param texts - texts of one request

 @returns made-up token count
 */
function tokensOf(texts: readonly string[],): number {
  /**
   All texts in one string.
   */
  const joined = texts.join(' ',);
  return Math.ceil(joined.length / LETTERS_PER_TOKEN,);
}

/**
 Answers an embedding request: each sentence gets a direction of its own.

 @param input - texts to embed

 @returns answer in Voyage's shape
 */
function embeddingsAnswer(input: readonly string[],): unknown {
  return {
    data: input.map(function toVector(
      text,
      index,
    ) {
      /**
       Direction of this sentence.
       */
      const axis = SENTENCES.indexOf(sentenceOf(text,),);
      return {
        index,
        embedding: Array.from(
          { length: VECTOR_WIDTH, },
          function toNumber(
            _unused,
            position,
          ): number {
            return position === axis ? 1 : 0;
          },
        ),
      };
    },),
    usage: { total_tokens: tokensOf(input,), },
  };
}

/**
 Answers a rerank request with the recorded scores.

 @param model - reranker's name

 @param query - text the documents are compared with

 @param documents - texts to score

 @returns answer in Voyage's shape

 @throws {@link Error} when Voyage was never asked about a pair
 */
function rerankAnswer({
  model,
  query,
  documents,
}: {
  readonly model: string;
  readonly query: string;
  readonly documents: readonly string[];
},): unknown {
  return {
    data: documents.map(function toScore(
      document,
      index,
    ) {
      /**
       Recorded score of this pair.
       */
      const score = scores.get(`${model} | ${sentenceOf(query,)} | ${sentenceOf(document,)}`,);
      if (score === undefined)
        throw new Error(`no recorded score of ${model} for: ${document}`,);
      return {
        index,
        relevance_score: score,
      };
    },),
    usage: {
      total_tokens: tokensOf([
        query,
        ...documents,
      ],),
    },
  };
}

/**
 Reads one request and writes its answer.

 @param request - request of `duplicate-prose`

 @param response - response to write on
 */
async function answer({
  request,
  response,
}: {
  readonly request: IncomingMessage;
  readonly response: ServerResponse;
},): Promise<void> {
  /**
   Request body, whose shape the recorded program fixes.
   */
  const body = await json(request,) as {
    readonly model: string;
    readonly input: readonly string[];
    readonly query: string;
    readonly documents: readonly string[];
  };
  /**
   Answer to send.
   */
  const reply = request.url === '/v1/embeddings' ? embeddingsAnswer(body.input,) : rerankAnswer(body,);
  response.writeHead(
    HTTP_OK,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify(reply,),);
}

/**
 Server that answers the recorded program.
 */
const server = createServer(async function onRequest(
  request,
  response,
): Promise<void> {
  try {
    await answer({
      request,
      response,
    },);
  }
  catch (error) {
    console.error(error,);
    response.writeHead(HTTP_BAD_REQUEST,);
    response.end(String(error,),);
  }
},);
server.listen(
  PORT,
  HOST,
);
await once(
  server,
  'listening',
);
await writeFile(
  new URL(
    'ready',
    import.meta.url,
  ),
  '',
);
