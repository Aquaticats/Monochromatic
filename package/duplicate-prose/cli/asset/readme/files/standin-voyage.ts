/**
 Stand-in for Voyage in the terminal recordings.

 It listens on loopback and knows the sentences of the invented shop.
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
 First words of each sentence.
 The first sentence of a place stands before the second,
 so a whole place goes by the name of its first sentence.
 */
const SENTENCES = [
  'Count the money',
  'Bread that is',
  'Switch off both',
  'Wipe the counter',
  'Whoever goes home',
  'Loaves nobody bought',
  'Wash your hands',
  'Read the allergen',
  'Turn the two',
  'Before you leave',
] as const;

/**
 How strongly a vector points in the direction all places share.
 With {@link OWN_DIRECTION} it makes any two places similar enough to be compared.
 */
const SHARED_DIRECTION = 1;

/**
 How strongly a vector points in the direction of its own place.
 */
const OWN_DIRECTION = 0.9;

/**
 Words that stand only in the question whether a whole place says another one again.
 */
const ONCE_QUESTION = 'would write it only once';

/**
 One of the known sentences, named by its first words.
 */
type Sentence = (typeof SENTENCES)[number];

/**
 What the real rerankers answered, by model, question, text asked about and place compared.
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

 @throws {@link Error} when the stand-in knows no such text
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
 Answers an embedding request: each place gets a direction of its own beside the shared one.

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
       Direction of this place; the first number is the shared direction.
       */
      const axis = SENTENCES.indexOf(sentenceOf(text,),) + 1;
      return {
        index,
        embedding: Array.from(
          { length: VECTOR_WIDTH, },
          function toNumber(
            _unused,
            position,
          ): number {
            if (position === 0)
              return SHARED_DIRECTION;
            return position === axis ? OWN_DIRECTION : 0;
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
  /**
   Which of the two questions the instruction in front of the text asks.
   */
  const question = query.includes(ONCE_QUESTION,) ? 'once' : 'says';
  return {
    data: documents.map(function toScore(
      document,
      index,
    ) {
      /**
       Recorded score of this pair.
       */
      const score = scores.get(
        `${model} ${question} | ${sentenceOf(query,)} | ${sentenceOf(document,)}`,
      );
      if (score === undefined)
        throw new Error(`no recorded score of ${model} (${question}) for: ${query} | ${document}`,);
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
