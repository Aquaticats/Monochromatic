/**
 The tags of an XML report, read one after another, so the Android checks can say what a test or lint report holds.

 Gradle writes JUnit reports and Android Lint writes its own report as XML. The step that reads them runs on the runner's
 own Node with no workspace dependency installed, so no XML library is there to ask. This reads tags and their attributes,
 and skips what may hold text that looks like a tag: CDATA sections, comments and processing instructions. It reads no more
 of XML than those two reports use.

 @module
 */

//region The words XML is written in

/**
 One tag of a report: its name, whether it opens, closes or is empty, and its attributes with their entities read.
 */
export type XmlTag = {
  /**
   The tag's name.
   */
  readonly name: string;
  /**
   `opening` for `<a>`, `closing` for `</a>`, `empty` for `<a/>`.
   */
  readonly kind: 'closing' | 'empty' | 'opening';
  /**
   Each attribute's value by its name.
   */
  readonly attributes: ReadonlyMap<string, string>;
};

/**
 Each stretch of a report that holds no tag, by how it starts and how it ends.
 */
const SPANS_WITHOUT_TAGS: readonly {
  readonly opening: string;
  readonly closing: string;
}[] = [
  {
    opening: '<![CDATA[',
    closing: ']]>',
  },
  {
    opening: '<!--',
    closing: '-->',
  },
  {
    opening: '<?',
    closing: '?>',
  },
];

/**
 The characters XML's five named entities stand for.
 */
const NAMED_ENTITIES: ReadonlyMap<string, string> = new Map([
  [
    'amp',
    '&',
  ],
  [
    'apos',
    '\'',
  ],
  [
    'gt',
    '>',
  ],
  [
    'lt',
    '<',
  ],
  [
    'quot',
    '"',
  ],
],);

/**
 What starts a numbered entity written in hexadecimal.
 */
const HEXADECIMAL_LEAD = '#x';
/**
 What starts a numbered entity written in decimal.
 */
const DECIMAL_LEAD = '#';
/**
 The base a hexadecimal entity is written in.
 */
const HEXADECIMAL = 16;
/**
 The base a decimal entity is written in.
 */
const DECIMAL = 10;
/**
 The characters that separate a tag's name and attributes.
 */
const BLANKS = ' \t\r\n';
/**
 The characters that end a tag's name.
 */
const NAME_ENDS = `${BLANKS}/>`;

//endregion The words XML is written in

//region Entities

/**
 The text one entity stands for.

 @param entity - what stands between `&` and `;`

 @returns the text, or the entity as written when XML names no such entity

 @example
 ```ts
 textOfEntity('#10'); // '\n'
 ```
 */
function textOfEntity(entity: string,): string {
  /**
   The character a named entity stands for, when it is one of the five.
   */
  const named = NAMED_ENTITIES.get(entity,);
  if (named !== undefined) return named;
  if (entity.startsWith(HEXADECIMAL_LEAD,)) {
    return String.fromCodePoint(Number.parseInt(
      entity.slice(HEXADECIMAL_LEAD.length,),
      HEXADECIMAL,
    ),);
  }
  if (entity.startsWith(DECIMAL_LEAD,)) {
    return String.fromCodePoint(Number.parseInt(
      entity.slice(DECIMAL_LEAD.length,),
      DECIMAL,
    ),);
  }
  return `&${entity};`;
}

/**
 An attribute's value with its entities read.

 @param text - the value as the report writes it

 @returns the value it stands for

 @example
 ```ts
 decodedXmlText('a &lt; b'); // 'a < b'
 ```
 */
export function decodedXmlText(text: string,): string {
  /**
   The value's pieces in order.
   */
  const pieces: string[] = [];
  /**
   How much of the text has been read.
   */
  const read = { to: 0, };
  while (read.to < text.length) {
    /**
     Where the next entity starts.
     */
    const ampersandAt = text.indexOf(
      '&',
      read.to,
    );
    /**
     Where it ends.
     */
    const semicolonAt = ampersandAt === (-1) ? (-1) : text.indexOf(
      ';',
      ampersandAt,
    );
    if (semicolonAt === (-1)) {
      pieces.push(text.slice(read.to,),);
      break;
    }
    pieces.push(
      text.slice(
        read.to,
        ampersandAt,
      ),
      textOfEntity(text.slice(
        ampersandAt + 1,
        semicolonAt,
      ),),
    );
    read.to = semicolonAt + 1;
  }
  return pieces.join('',);
}

//endregion Entities

//region Tags

/**
 The first position at or after one that holds no blank.

 @param text - the report

 @param from - where to start

 @returns that position, or the report's length

 @example
 ```ts
 pastBlanks({ text: '  a', from: 0 }); // 2
 ```
 */
function pastBlanks({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
},): number {
  /**
   How far the scan has come.
   */
  const scan = { at: from, };
  while ((scan.at < text.length) && BLANKS.includes(text.charAt(scan.at,),)) scan.at += 1;
  return scan.at;
}

/**
 The tag that starts at one position, and where the report goes on after it.

 @param text - the report

 @param at - where the tag's `<` stands

 @returns the tag and the position after its `>`

 @throws {@link Error} When the tag does not end as XML ends one

 @example
 ```ts
 tagAt({ text: '<a b="1"/>', at: 0 }).end; // 10
 ```
 */
function tagAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly tag: XmlTag;
  readonly end: number;
} {
  /**
   Whether this is a closing tag.
   */
  const closing = text.charAt(at + 1,) === '/';
  /**
   Where the name starts.
   */
  const nameStart = at + (closing ? 2 : 1);
  /**
   How far the scan has come.
   */
  const scan = { at: nameStart, };
  while ((scan.at < text.length) && (!NAME_ENDS.includes(text.charAt(scan.at,),))) scan.at += 1;
  /**
   The tag's name.
   */
  const name = text.slice(
    nameStart,
    scan.at,
  );
  /**
   The attributes read so far.
   */
  const attributes = new Map<string, string>();
  while (scan.at < text.length) {
    scan.at = pastBlanks({
      text,
      from: scan.at,
    },);
    if (text.startsWith(
      '>',
      scan.at,
    )) {
      return {
        tag: {
          name,
          kind: closing ? 'closing' : 'opening',
          attributes,
        },
        end: scan.at + 1,
      };
    }
    if (text.startsWith(
      '/>',
      scan.at,
    )) {
      return {
        tag: {
          name,
          kind: 'empty',
          attributes,
        },
        end: scan.at + 2,
      };
    }
    /**
     Where this attribute's name ends.
     */
    const equalsAt = text.indexOf(
      '=',
      scan.at,
    );
    if (equalsAt === (-1)) break;
    /**
     Where its quoted value starts.
     */
    const quoteAt = pastBlanks({
      text,
      from: equalsAt + 1,
    },);
    /**
     The quote that opens the value, which also closes it.
     */
    const quote = text.charAt(quoteAt,);
    if ((quote !== '"') && (quote !== '\'')) break;
    /**
     Where the value ends.
     */
    const closeAt = text.indexOf(
      quote,
      quoteAt + 1,
    );
    if (closeAt === (-1)) break;
    attributes.set(
      text.slice(
        scan.at,
        equalsAt,
      )
        .trim(),
      decodedXmlText(text.slice(
        quoteAt + 1,
        closeAt,
      ),),
    );
    scan.at = closeAt + 1;
  }
  throw new Error(`cannot read the XML tag <${name}: it does not end, so the report is cut off or is not XML`,);
}

/**
 Every tag of a report, in the order the report writes them.

 @param text - the report

 @returns each tag, without what CDATA sections, comments and processing instructions hold

 @throws {@link Error} When a tag or one of those stretches does not end

 @example
 ```ts
 xmlTagsOf('<a><![CDATA[<b>]]></a>').map((tag) => tag.name); // ['a', 'a']
 ```
 */
export function xmlTagsOf(text: string,): readonly XmlTag[] {
  /**
   The tags read so far.
   */
  const tags: XmlTag[] = [];
  /**
   Where the next tag or stretch starts.
   */
  const scan = { at: text.indexOf('<',), };
  while (scan.at !== (-1)) {
    /**
     The stretch without tags that starts here, when one does.
     */
    const span = SPANS_WITHOUT_TAGS.find(function startsHere({ opening, },): boolean {
      return text.startsWith(
        opening,
        scan.at,
      );
    },);
    if (span === undefined) {
      /**
       The tag that starts here.
       */
      const read = tagAt({
        text,
        at: scan.at,
      },);
      tags.push(read.tag,);
      scan.at = text.indexOf(
        '<',
        read.end,
      );
      continue;
    }
    /**
     Where the stretch ends.
     */
    const closeAt = text.indexOf(
      span.closing,
      scan.at
        + span.opening
          .length,
    );
    if (closeAt === (-1)) throw new Error(`cannot read the XML report: a stretch that starts with ${span.opening} does not end`,);
    scan.at = text.indexOf(
      '<',
      closeAt
        + span.closing
          .length,
    );
  }
  return tags;
}

//endregion Tags
