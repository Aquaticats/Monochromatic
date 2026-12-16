// Find the three shapes the fixer's recorded defects need, in a list of files.
import { readFileSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'

const root: string = process.argv[2] ?? ''
const listPath: string = process.argv[3] ?? ''
const outPath: string = process.argv[4] ?? '/dev/stdout'

const files: string[] = readFileSync(listPath, 'utf8')
  .split('\n')
  .filter((line: string): boolean => line.length > 0)

const fencedDocComment: string[] = []
const codeSpanUrl: string[] = []
const pipeTable: string[] = []

for (const filename of files) {
  const text: string = readFileSync(`${root}/${filename}`, 'utf8')
  if (/`[^`\n]*https?:\/\/[^`\n]*`/.test(text)) codeSpanUrl.push(filename)
  const lines: string[] = text.split('\n')
  let inFence: boolean = false
  let holdsDocComment: boolean = false
  for (let index: number = 0; index < lines.length; index += 1) {
    const line: string = lines[index] ?? ''
    if (/^[ \t]*(```|~~~)/.test(line)) {
      inFence = !inFence
      continue
    }
    if (inFence && /^[ \t]*\/\/[/!]/.test(line)) holdsDocComment = true
    const next: string = lines[index + 1] ?? ''
    if (/\|[ \t]*$/.test(line) && /^[ \t]*\|?[ \t]*:?-{2,}/.test(next)) pipeTable.push(`${filename}:${index + 1}`)
  }
  if (holdsDocComment) fencedDocComment.push(filename)
}

const out: string[] = []
out.push(`files examined: ${files.length}`)
out.push(`files holding a /// or //! line inside a fenced block: ${fencedDocComment.length}`)
for (const filename of fencedDocComment) out.push(`  ${filename}`)
out.push(`files holding a URL inside a code span: ${codeSpanUrl.length}`)
for (const filename of codeSpanUrl) out.push(`  ${filename}`)
out.push(`pipe-table separator rows: ${pipeTable.length}`)
for (const row of pipeTable) out.push(`  ${row}`)
out.push(`HEAD: ${execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim()}`)
writeFileSync(outPath, `${out.join('\n')}\n`)
