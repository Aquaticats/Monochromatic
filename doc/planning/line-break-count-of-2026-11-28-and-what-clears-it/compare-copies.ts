// Compare the pristine copies with the copies the installed fixer rewrote.
import { readFileSync, writeFileSync } from 'node:fs'

const beforeRoot: string = process.argv[2] ?? ''
const afterRoot: string = process.argv[3] ?? ''
const postFixJsonl: string = process.argv[4] ?? ''
const fileList: string = process.argv[5] ?? ''
const outPath: string = process.argv[6] ?? '/dev/stdout'

const ruleId: string = 'markdown/semantic-line-breaks'

const files: string[] = readFileSync(fileList, 'utf8')
  .split('\n')
  .filter((line: string): boolean => line.length > 0)

type Finding = { code: string; filename: string }
const remaining = new Map<string, number>()
for (const line of readFileSync(postFixJsonl, 'utf8').split('\n')) {
  if (line.length === 0) continue
  const finding: Finding = JSON.parse(line) as Finding
  if (finding.code !== ruleId) continue
  remaining.set(finding.filename, (remaining.get(finding.filename) ?? 0) + 1)
}

const tokens = (text: string): string => text.split(/\s+/).filter((part: string): boolean => part.length > 0).join(' ')
const lineCount = (text: string): number => text.split('\n').length

const rows: string[] = []
let changed: number = 0
let unchanged: number = 0
let wordStreamSame: number = 0
let wordStreamDiffers: number = 0
const differing: { filename: string; before: string; after: string }[] = []

for (const filename of files) {
  const before: string = readFileSync(`${beforeRoot}/${filename}`, 'utf8')
  const after: string = readFileSync(`${afterRoot}/${filename}`, 'utf8')
  const left: number = remaining.get(filename) ?? 0
  const isChanged: boolean = before !== after
  if (isChanged) changed += 1
  else unchanged += 1
  const sameWords: boolean = tokens(before) === tokens(after)
  if (isChanged) {
    if (sameWords) wordStreamSame += 1
    else {
      wordStreamDiffers += 1
      differing.push({ filename, before, after })
    }
  }
  rows.push(
    `${filename}\t${isChanged ? 'changed' : 'unchanged'}\t${left}\t${sameWords ? 'same-words' : 'other-than-whitespace'}\t${lineCount(before)}\t${lineCount(after)}`,
  )
}

const stillHolding: string[] = rows.filter((row: string): boolean => Number(row.split('\t')[2]) > 0)
const out: string[] = []
out.push(`files examined: ${files.length}`)
out.push(`files the fixer changed: ${changed}`)
out.push(`files the fixer left byte-identical: ${unchanged}`)
out.push(`files whose word stream is unchanged (whitespace-only change): ${wordStreamSame}`)
out.push(`files whose word stream differs (something other than whitespace changed): ${wordStreamDiffers}`)
out.push(`files left with no finding of the rule: ${files.length - stillHolding.length}`)
out.push(`files still holding a finding of the rule: ${stillHolding.length}`)
out.push(`findings left in those files: ${[...remaining.values()].reduce((sum: number, value: number): number => sum + value, 0)}`)
out.push('')
out.push('files still holding a finding:')
for (const row of stillHolding) {
  const parts: string[] = row.split('\t')
  out.push(`${String(parts[2]).padStart(4)}  ${parts[0]}`)
}
out.push('')
out.push('files whose word stream differs:')
for (const entry of differing) out.push(entry.filename)

writeFileSync(outPath, `${out.join('\n')}\n`)
writeFileSync(
  `${outPath}.files.tsv`,
  `filename\tchanged\tfindings-left\tword-stream\tlines-before\tlines-after\n${rows.join('\n')}\n`,
)
