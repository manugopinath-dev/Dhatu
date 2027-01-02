import { findRoot } from './roots.ts'

/** Signs that people type for a full stop, a comma and the rest, in other scripts and on other keyboards. */
const SIGNS: [sign: RegExp, plain: string][] = [
  [/[\u200B\u200E\u200F\u2060\uFEFF]/g, ''], // Nobody sees these, but copied text has them
  [/’/g, "'"],
  [/["“”„«»「」『』]/g, ' '],
  [/[।॥。｡۔…]/g, '. '],
  [/！/g, '! '],
  [/[？؟]/g, '? '],
  [/[；؛]/g, '; '],
  [/[，、､،]/g, ', '],
  // "5：30" stays one word
  [/：/g, ':'],
  [/．/g, '.'],
]

/**
 * Every sentence goes through this once, before anything reads it. "Asha.", "Asha।", "Asha 。" and "“Asha”!"
 * all become "Asha", so the rest of Dhatu only has to know the plain signs, and none of them at the end.
 */
export function clean(text: string): string {
  let plain = text.normalize('NFC')
  for (const [sign, other] of SIGNS) plain = plain.replace(sign, other)
  plain = plain.replace(/\s+/g, ' ').replace(/ ([.,!?;:]+)(?= |$)/g, '$1')
  let end = plain.length
  while (end && ' .,!?;:'.includes(plain[end - 1]!)) end--
  return plain.slice(0, end).trimStart()
}

/** Lowercase words. Marks stay with their letters, so Hindi and Malayalam words are not cut apart. */
export function words(text: string): string[] {
  return clean(text).toLowerCase().match(/[\p{L}\p{M}\p{N}']+/gu) ?? []
}

/** What the model looks at: words, verb roots, pairs of neighbours, and short pieces that survive typos and endings. */
export function features(text: string): string[] {
  const list = words(text)
  const found = new Set(list)
  for (const [i, word] of list.entries()) {
    const next = list[i + 1]
    if (next) found.add(`${word} ${next}`)
    const root = findRoot(word, next)?.root
    if (root) found.add(`√${root}`)
    const padded = `^${word}$`
    for (const size of [3, 4]) {
      for (let at = 0; at + size <= padded.length; at++) found.add(`#${padded.slice(at, at + size)}`)
    }
  }
  return [...found]
}
