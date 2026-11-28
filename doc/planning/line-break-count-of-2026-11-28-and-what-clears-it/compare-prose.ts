// What the fixer changed besides whitespace: compare the prose word stream of each
// copy before and after the run, with Rust doc-comment markers folded away.
import { readFileSync, writeFileSync } from 'node:fs'

const beforeRoot: string = process.argv[2] ?? ''
const afterRoot: string = process.argv[3] ?? ''
const fileList: string = process.argv[4] ?? ''
const outPath: string = process.argv[5] ?? '/dev/stdout'

const files: string[] = readFileSync(fileList, 'utf8')
  .split('\n')
  .filter((line: string): boolean => line.length > 0)

// Rust doc comments carry a marker per physical line; joining two lines drops one marker,
// which is the reflow itself, so the marker is folded away before the words are compared.
const proseWords = (filename: string, text: string): string => {
  const lines: string[] = text.split('\n')
  const folded: string[] = lines.map((line: string): string => {
    if (!filename.endsWith('.rs')) return line
    return line.replace(/^(\s*)\/\/[/!]\s?/, '$1')
  })
  return folded.join(' ').split(/\s+/).filter((part: string): boolean => part.length > 0).join(' ')
}

const rows: string[] = []
const differing: string[] = []
for (const filename of files) {
  const before: string = readFileSync(`${beforeRoot}/${filename}`, 'utf8')
  const after: string = readFileSync(`${afterRoot}/${filename}`, 'utf8')
  const same: boolean = proseWords(filename, before) === proseWords(filename, after)
  if (!same) differing.push(filename)
  rows.push(`${filename}\t${same ? 'same-prose-words' : 'prose-words-differ'}`)
}

const out: string[] = []
out.push(`files examined: ${files.length}`)
out.push(`files whose prose word stream is unchanged by the fix: ${files.length - differing.length}`)
out.push(`files whose prose word stream differs: ${differing.length}`)
out.push('')
for (const filename of differing) out.push(filename)
writeFileSync(outPath, `${out.join('\n')}\n`)
writeFileSync(`${outPath}.files.tsv`, `${rows.join('\n')}\n`)
