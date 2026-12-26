/**
 * Sanskrit grammar learned from real text: how joined words split, what each word does, and which stem or root it
 * comes from. `train/epics.ts` learns it, and `dhatu/epics` has it ready to use.
 */
export type Grammar = {
  /** Common words that `splits` alone gets wrong, and what they are made of. */
  words: Map<string, string>
  /** For each letter, what it may have been before the words were joined. "+" is the border between two words. */
  letters: Map<string, string[]>
  /** Points for each choice in `letters`, by the letters around it. */
  splits: Map<string, Int8Array>
  /** Points for each of `KINDS`, by the word and its neighbours. */
  kinds: Map<string, Int8Array>
  /** How to get from the end of a word to the end of its stem, by kind and ending. */
  stems: Map<string, string>
}

/** The seven cases and the vocative, then a finite verb, any other word, and the first part of a compound. */
export const KINDS = ['karta', 'karma', 'karana', 'sampradana', 'apadana', 'adhikarana', 'genitive', 'vocative', 'verb', 'other', 'compound'] as const
export type Kind = (typeof KINDS)[number]
export type Word = {
  text: string
  kind: Kind
  stem: string
  /** True if it was joined to the word before it. */
  isJoined: boolean
}

const REACH = 5
/** Points against a split, so that newer words such as pustaka (book) stay in one piece. */
const CAUTION = 5
const AROUND = [[1, 1], [2, 2], [3, 3], [1, 3], [3, 1], [4, 2], [2, 4]] as const

/** What the grammar looks at to decide about one letter: up to five letters on each side. */
export function letterFeatures(word: string, i: number): string[] {
  const padded = `^^^^^${word}$$$$$`
  const at = i + REACH
  const out = [word[i]!]
  for (let size = 1; size <= REACH; size++) out.push(`L${padded.slice(at - size, at + 1)}`, `R${padded.slice(at, at + size + 1)}`)
  for (const [before, after] of AROUND) out.push(`B${before}${padded.slice(at - before, at + after + 1)}`)
  return out
}

/** What the grammar looks at to decide about one word: its endings, and the words next to it. */
export function wordFeatures(words: string[], i: number): string[] {
  const word = words[i]!
  const before = words[i - 1] ?? '^'
  const after = words[i + 1] ?? '$'
  const out = ['', `=${word}`]
  for (let size = 1; size <= 5 && size < word.length; size++) out.push(`-${word.slice(-size)}`)
  out.push(`p${before}`, `n${after}`, `P${before.slice(-2)}`, `N${after.slice(-2)}`)
  out.push(`S${word.slice(-2)}|${before.slice(-2)}`, `T${word.slice(-2)}|${after.slice(-2)}`)
  out.push(`V${word.slice(-3)}|${before.slice(-1)}`, `U${word.slice(-3)}|${after.slice(-1)}`, `I${word.slice(-1)}${after[0]}`)
  return out
}

/** Splits, sorts and strips the words of a Sanskrit line in IAST. Words in `whole` are never split. */
export function parse(grammar: Grammar, line: string[], whole?: ReadonlyMap<string, unknown>): Word[] {
  const pieces = line.map((word) => (whole?.has(word) ? [word] : split(grammar, word)))
  const texts = pieces.flat()
  return pieces.flatMap((parts) => parts.map((text, i) => ({ text, isJoined: i > 0, isLast: i === parts.length - 1 }))).map(({ text, isJoined, isLast }, i) => {
    // "compound" is the last kind. The last part of a word can't be one, because a compound goes on.
    const kind = best(grammar.kinds, wordFeatures(texts, i), KINDS.length - (isLast ? 1 : 0))
    return { text, kind: KINDS[kind]!, stem: stemOf(grammar.stems, text, kind), isJoined }
  })
}

/** "nāsti" gives "na" and "asti". */
export function split({ words, letters, splits }: Grammar, word: string): string[] {
  const known = words.get(word)
  if (known !== undefined) return known.split('+')
  const out = [...word].map((letter, i) => {
    const choices = letters.get(letter)
    return choices ? choices[best(splits, letterFeatures(word, i), choices.length, (choice) => (choices[choice]!.includes('+') ? CAUTION : 0))]! : letter
  })
  return out.join('').split('+').filter(Boolean)
}

export const stemKey = (kind: number, ending: string, isWhole = false) => `${String.fromCharCode(97 + kind)}${isWhole ? '=' : ''}${ending}`

/** Looks for the whole word first, and then for its longest known ending. */
export function stemOf(stems: Map<string, string>, word: string, kind: number): string {
  let rule = stems.get(stemKey(kind, word, true))
  for (let size = Math.min(word.length - 1, 9); rule === undefined && size >= 0; size--) rule = stems.get(stemKey(kind, word.slice(word.length - size)))
  if (!rule) return word
  const cut = Number(rule[0])
  return cut >= word.length + 1 ? word : word.slice(0, word.length - cut) + rule.slice(1)
}

function best(points: Map<string, Int8Array>, features: string[], size: number, cost: (choice: number) => number = () => 0): number {
  const sums = new Int32Array(size)
  for (const feature of features) {
    // Zeros at the end of a row are left out.
    points.get(feature)?.forEach((value, i) => i < size && (sums[i]! += value))
  }
  let top = 0
  for (let i = 0; i < size; i++) {
    sums[i]! -= cost(i)
    if (sums[i]! > sums[top]!) top = i
  }
  return top
}
