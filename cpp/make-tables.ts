/** Writes dhatu_tables.h, the part of the C++ version that comes from the TypeScript. `npm run build` runs it. */
import { writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { DETERMINERS } from '../src/english.ts'
import { ROUNDS, TARGET } from '../src/learn.ts'
import { ENDINGS, IRREGULAR, ROOTS } from '../src/roots.ts'

/** Latin, Indian and other alphabets. Beyond this there is mostly Chinese, Japanese and Korean. */
const LAST = 0x30ff

const hex = (n: number) => `0x${n.toString(16)}`
const row = (values: (number | string)[]) => `{${values.map((value) => (typeof value === 'number' ? hex(value) : value)).join(', ')}}`
const quote = (text: string) => `"${[...text].map((c) => (c < '\x7f' ? c : `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`)).join('')}"`
const table = (list: string[], perLine: number) => {
  const lines: string[] = []
  for (let i = 0; i < list.length; i += perLine) lines.push(`  ${list.slice(i, i + perLine).join(', ')},`)
  return `{\n${lines.join('\n')}\n}`
}

/** The letters that can be in a word, as [first, last]. */
function letterRanges(): number[][] {
  const ranges: number[][] = []
  for (let c = 0, from = -1; c <= LAST + 1; c++) {
    const isLetter = c <= LAST && /[\p{L}\p{M}\p{N}']/u.test(String.fromCharCode(c))
    if (isLetter && from < 0) from = c
    if (!isLetter && from >= 0) {
      ranges.push([from, c - 1])
      from = -1
    }
  }
  return ranges
}

/** Capitals and their small letters, as [first, last, small letter of the first, step]. */
function lowercase(): number[][] {
  const rows: { from: number; last: number; to: number; step: number }[] = []
  for (let c = 0x80; c <= LAST; c++) {
    const small = String.fromCharCode(c).toLowerCase()
    if (small.length !== 1 || small.charCodeAt(0) === c) continue
    const to = small.charCodeAt(0)
    const before = rows.at(-1)
    const step = before ? c - before.last : 0
    if (before && before.to - before.from === to - c && (step === 1 || step === 2) && (!before.step || before.step === step)) {
      before.step = step
      before.last = c
    } else rows.push({ from: c, last: c, to, step: 0 })
  }
  return rows.map(({ from, last, to, step }) => [from, last, to, step || 1])
}

/** How NFC writes a letter with a mark: some pairs become one letter, and some letters are always taken apart. */
function pairs(): { join: number[][]; split: number[][] } {
  const join: number[][] = []
  const split: number[][] = []
  for (let c = 0x80; c <= LAST; c++) {
    if (c >= 0x370 && c < 0x900) continue
    const letter = String.fromCharCode(c)
    const whole = letter.normalize('NFC')
    if (whole !== letter) {
      split.push([c, whole.charCodeAt(0), whole.length > 1 ? whole.charCodeAt(1) : 0])
      continue
    }
    const apart = letter.normalize('NFD')
    if (apart.length < 2) continue
    const start = apart.slice(0, -1).normalize('NFC')
    const mark = apart.slice(-1)
    if (start.length === 1 && (start + mark).normalize('NFC') === letter) join.push([start.charCodeAt(0), mark.charCodeAt(0), c])
  }
  return { join, split }
}

export function makeTables(): string {
  const { join, split } = pairs()
  const verbs = [...new Map(ROOTS.flatMap(({ root, verbs }) => verbs.map((verb) => [verb, root] as const)))].sort(([a], [b]) => (a < b ? -1 : 1))
  return `// Written by cpp/make-tables.ts from the TypeScript in src and from Unicode. Do not edit.
#pragma once
#include <stdint.h>

namespace dhatu {
struct Range { uint16_t from, to; };
struct Lower { uint16_t from, last, to, step; };
struct Three { uint16_t a, b, c; };
struct Verb { const char *verb; const char16_t *root; };
struct Irregular { const char *form, *verb; };

const int ROUNDS = ${ROUNDS}, TARGET = ${TARGET};
const Range LETTERS[] = ${table(letterRanges().map(row), 8)};
const Lower LOWER[] = ${table(lowercase().map(row), 5)};
// {letter, mark, both in one}
const Three JOIN[] = ${table(join.map(row), 6)};
// {letter that is always written apart, letter, mark}
const Three SPLIT[] = ${table(split.map(row), 6)};
const Verb VERBS[] = ${table(verbs.map(([verb, root]) => row([quote(verb), `u${quote(root)}`])), 4)};
const Irregular IRREGULAR[] = ${table(Object.entries(IRREGULAR).map((pair) => row(pair.map(quote))), 6)};
const char *const ENDINGS[] = ${row(ENDINGS.map(quote))};
const char *const DETERMINERS[] = ${row([...DETERMINERS].map(quote))};
}  // namespace dhatu
`
}

if (process.argv[1] === fileURLToPath(import.meta.url)) writeFileSync(new URL('dhatu_tables.h', import.meta.url), makeTables())
