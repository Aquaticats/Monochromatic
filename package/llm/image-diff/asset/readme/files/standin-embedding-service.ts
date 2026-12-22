/**
 Stand-in embedding and description service for the recording. It answers
 only the Voyage and Gemini requests the scenario makes, with invented
 sample vectors and a sample description, and names itself a stand-in in
 its description and log lines.

 @module
 */

// oxlint-disable typescript/no-unsafe-type-assertion -- stand-in request bodies are parsed JSON with the API's request shapes

import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';

/**
 Port the stand-in service listens on inside the recorded home.
 */
const PORT = 8_787;

/**
 Address the stand-in service binds to, loopback only.
 */
const LOOPBACK_ADDRESS = '127.0.0.1';

/**
 Cosine similarity the invented before and after sample vectors have.
 */
const COSINE_SIMILARITY = 0.92;

/**
 Embedding dimension of the Voyage sample vector.
 */
const VOYAGE_DIMENSIONS = 1_024;

/**
 Embedding dimension of the Gemini sample vector.
 */
const GEMINI_DIMENSIONS = 3_072;

/**
 Pixel count the Voyage API counts as one image token.
 */
const PIXELS_PER_TOKEN = 560;

/**
 Sample description returned for both compare providers.
 */
const SAMPLE_DESCRIPTION =
  'Stand-in description: the after image adds a red bar along the top.';

/**
 HTTP status code of a successful stand-in answer.
 */
const STATUS_OK = 200;

/**
 HTTP status code of an unknown stand-in route.
 */
const STATUS_NOT_FOUND = 404;

/**
 Data URI separator before an image's base64 payload.
 */
const DATA_URI_SEPARATOR = ',';

/**
 Smallest PNG byte sequence holding the header fields the pixel count reads.
 */
const PNG_MINIMUM_LENGTH = 24;

/**
 Byte offset where the PNG signature text starts inside a PNG file.
 */
const PNG_SIGNATURE_START = 1;

/**
 Byte offset where the PNG signature text ends inside a PNG file.
 */
const PNG_SIGNATURE_END = 4;

/**
 Byte offset of the width field inside the PNG IHDR chunk.
 */
const PNG_WIDTH_OFFSET = 16;

/**
 Byte offset of the height field inside the PNG IHDR chunk.
 */
const PNG_HEIGHT_OFFSET = 20;

/**
 Content item of one Voyage input.
 */
type VoyageContentItem = {
  readonly type?: string;
  readonly image_base64?: string;
};

/**
 One input of a Voyage multimodal embedding request.
 */
type VoyageInput = {
  readonly content?: readonly VoyageContentItem[];
};

/**
 Request body the Voyage multimodal endpoint receives.
 */
type VoyageRequestBody = {
  readonly inputs?: readonly VoyageInput[];
  readonly model?: string;
};

/**
 One content part of a Gemini embedding request.
 */
type GeminiPart = {
  readonly inline_data?: {
    readonly data?: string;
  };
};

/**
 One per-image request of a Gemini batch embedding request.
 */
type GeminiEmbedRequest = {
  readonly content?: {
    readonly parts?: readonly GeminiPart[];
  };
};

/**
 Request body a Gemini batch embedding endpoint receives.
 */
type GeminiBatchRequestBody = {
  readonly requests?: readonly GeminiEmbedRequest[];
};

/**
 Request body shape the stand-in parses from one HTTP request.
 */
type StandinRequestBody = VoyageRequestBody & GeminiBatchRequestBody;

/**
 Size of one PNG image read from its header.
 */
type ImageSize = {
  readonly width: number;
  readonly height: number;
};

/**
 Writes one labelled stand-in line to standard output.

 @param line - message after the stand-in prefix
 */
function log(line: string,): void {
  process.stdout
    .write(`stand-in: ${line}\n`,);
}

/**
 Sends one JSON response.

 @param status - HTTP status code

 @param res - response being written

 @param body - JSON-serializable response body
 */
function reply({
  status,
  res,
  body,
}: {
  readonly status: number;
  readonly res: ServerResponse;
  readonly body: unknown;
},): void {
  /**
   Serialized response text.
   */
  const text = JSON.stringify(body,);
  res.writeHead(
    status,
    {
      'Content-Type': 'application/json',
      'Content-Length': Buffer.byteLength(text,),
    },
  );
  res.end(text,);
}

/**
 Spells an embedding count with a singular or plural noun.

 @param count - number of embeddings

 @returns count followed by `embedding` or `embeddings`
 */
function embeddingCount(count: number,): string {
  /**
   Singular or plural noun for the count.
   */
  const noun = count === 1 ? 'embedding' : 'embeddings';
  return `${String(count,)} ${noun}`;
}

/**
 Builds one invented unit vector for an input's position in the request.

 @param dimensions - length of the embedding vector

 @param index - zero-based position of the input

 @returns unit vector whose dot product with input zero is the sample cosine
 */
function unitVector({
  dimensions,
  index,
}: {
  readonly dimensions: number;
  readonly index: number;
},): number[] {
  /**
   Zero-filled vector with the sample direction's components set.
   */
  const values = Array.from(
    { length: dimensions, },
    function zero(): number {
      return 0;
    },
  );
  if (index === 0) {
    values[0] = 1;
  }
  else {
    values[0] = COSINE_SIMILARITY;
    values[1] = Math.sqrt(1 - (COSINE_SIMILARITY * COSINE_SIMILARITY),);
  }
  return values;
}

/**
 Reads the width and height from one base64 PNG image.

 @param encoded - data URI or raw base64 image payload

 @returns image dimensions, or zeroes when the payload is not a PNG
 */
function decodedImage(encoded: string,): ImageSize {
  /**
   Position of the data URI separator in the encoded payload.
   */
  const maybeDataUri = encoded.indexOf(DATA_URI_SEPARATOR,);
  /**
   Raw base64 payload without a data URI prefix.
   */
  const payload = maybeDataUri === (-1)
    ? encoded
    : encoded.slice(maybeDataUri + 1,);
  /**
   Decoded image bytes.
   */
  const bytes = Buffer.from(
    payload,
    'base64',
  );
  /**
   Whether the decoded bytes carry a PNG header.
   */
  const isPng = (bytes.length >= PNG_MINIMUM_LENGTH)
    && (bytes.toString(
      'ascii',
      PNG_SIGNATURE_START,
      PNG_SIGNATURE_END,
    ) === 'PNG');
  if (isPng) {
    return {
      width: bytes.readUInt32BE(PNG_WIDTH_OFFSET,),
      height: bytes.readUInt32BE(PNG_HEIGHT_OFFSET,),
    };
  }
  return {
    width: 0,
    height: 0,
  };
}

/**
 Sums the pixel counts of the images carried by content items.

 @param items - content items of one embedding request

 @returns total pixel count
 */
function imagePixels(items: readonly VoyageContentItem[],): number {
  return items.reduce(
    function pixelsOfItem(
      sum,
      item,
    ): number {
      /**
       Encoded image payload carried by this content item.
       */
      const encoded = item.image_base64;
      if (encoded === undefined)
        return sum;
      /**
       Size read from the encoded image header.
       */
      const size = decodedImage(encoded,);
      return sum + (size.width * size.height);
    },
    0,
  );
}

/**
 Parses a request body into the shapes the stand-in reads.

 @param raw - raw request text

 @returns parsed request body, or an empty object for an empty body
 */
function parseRequestBody(raw: string,): StandinRequestBody {
  if (raw === '')
    return {};
  return JSON.parse(raw,) as StandinRequestBody;
}

/**
 Builds the Voyage multimodal embedding response.

 @param body - parsed Voyage request body

 @returns Voyage response body
 */
function voyageResponse(body: VoyageRequestBody,): unknown {
  /**
   Inputs named by the Voyage request.
   */
  const inputs = body.inputs ?? [];
  /**
   Total image pixels across the request inputs.
   */
  const pixels = inputs.reduce(
    function pixelsOfInput(
      sum,
      input,
    ): number {
      return sum + imagePixels(input.content ?? [],);
    },
    0,
  );
  return {
    object: 'list',
    data: inputs.map(function embeddingOfInput(
      _,
      index,
    ) {
      return {
        object: 'embedding',
        embedding: unitVector({
          dimensions: VOYAGE_DIMENSIONS,
          index,
        },),
        index,
      };
    },),
    model: body.model ?? 'voyage-multimodal-3.5',
    usage: {
      text_tokens: 0,
      image_pixels: pixels,
      video_pixels: 0,
      total_tokens: Math.ceil(pixels / PIXELS_PER_TOKEN,),
    },
  };
}

/**
 HTTP server answering the recording's Voyage and Gemini requests.
 */
const server = createServer(function handleRequest(
  req: IncomingMessage,
  res: ServerResponse,
): void {
  /**
   Raw request body chunks collected from the stream.
   */
  const chunks: Buffer[] = [];
  req.on(
    'data',
    function collectChunk(chunk: Buffer,): void {
      chunks.push(chunk,);
    },
  );
  req.on(
    'end',
    function answerRequest(): void {
      /**
       Request path the stand-in answers.
       */
      const path = req.url ?? '';
      if (path === '/health') {
        reply({
          status: STATUS_OK,
          res,
          body: { ok: true, },
        },);
        return;
      }
      /**
       Parsed request body after the chunks ended.
       */
      const body = parseRequestBody(Buffer.concat(chunks,)
        .toString('utf8',),);

      if (path === '/v1/multimodalembeddings') {
        /**
         Parsed Voyage inputs of this request.
         */
        const inputs = body.inputs ?? [];
        log(
          `answered POST ${path} with ${
            embeddingCount(inputs.length,)
          } of ${String(VOYAGE_DIMENSIONS,)} dimensions`,
        );
        reply({
          status: STATUS_OK,
          res,
          body: voyageResponse(body,),
        },);
        return;
      }

      if (path.endsWith(':generateContent',)) {
        log(`answered POST ${path} with a sample description`,);
        reply({
          status: STATUS_OK,
          res,
          body: {
            candidates: [
              {
                content: {
                  parts: [{ text: SAMPLE_DESCRIPTION, },],
                },
              },
            ],
          },
        },);
        return;
      }

      if (path.endsWith(':batchEmbedContents',)) {
        /**
         Parsed Gemini batch requests.
         */
        const requests = body.requests ?? [];
        log(
          `answered POST ${path} with ${
            embeddingCount(requests.length,)
          } of ${String(GEMINI_DIMENSIONS,)} dimensions`,
        );
        reply({
          status: STATUS_OK,
          res,
          body: {
            embeddings: requests.map(function embeddingOfRequest(
              _,
              index,
            ) {
              return {
                values: unitVector({
                  dimensions: GEMINI_DIMENSIONS,
                  index,
                },),
              };
            },),
          },
        },);
        return;
      }

      if (path.endsWith(':embedContent',)) {
        log(
          `answered POST ${path} with 1 embedding of ${String(GEMINI_DIMENSIONS,)} dimensions`,
        );
        reply({
          status: STATUS_OK,
          res,
          body: {
            embedding: {
              values: unitVector({
                dimensions: GEMINI_DIMENSIONS,
                index: 0,
              },),
            },
          },
        },);
        return;
      }

      reply({
        status: STATUS_NOT_FOUND,
        res,
        body: { error: `stand-in has no answer for POST ${path}`, },
      },);
    },
  );
},);

server.listen(
  PORT,
  LOOPBACK_ADDRESS,
  function reportListening(): void {
    log(`listening on ${LOOPBACK_ADDRESS}:${String(PORT,)}`,);
  },
);
