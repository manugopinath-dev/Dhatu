/**
 * Learns Sanskrit grammar from the Ramayana and the Mahabharata, with whole numbers only.
 *   node train/epics.ts download           get the texts
 *   node train/epics.ts splits|kinds|stems learn one part (run them side by side)
 *   node train/epics.ts pack               put the parts together in src/epics-data.ts
 *   node train/epics.ts test [text]        measure on chapters that it has never seen, or on another text
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { KINDS, letterFeatures, parse, split, stemKey, wordFeatures, type Grammar } from '../src/grammar.ts'
import { packGrammar, unpackGrammar } from '../src/grammar-file.ts'
import { align } from './align.ts'
import { download, EPICS, lines, type Joined } from './corpus.ts'
import { learnPoints } from './perceptron.ts'

const [command = '', other = ''] = process.argv.slice(2)
const partFile = (name: string) => new URL(`data/${name}.json`, import.meta.url)
const training = (): Joined[][] => EPICS.flatMap((text) => lines(text, 'train'))
const joinedText = ({ parts }: Joined) => parts.map(({ text }) => text).join('+')

/** Every written word of the texts, and how often it is made of which words. */
function writtenWords() {
  const counts = new Map<string, Map<string, number>>()
  for (const word of training().flat()) add(counts, word.text, joinedText(word))
  return counts
}

function learnSplits() {
  const counts = writtenWords()
  const words = [...counts].map(([word, answers]) => [word, align(word, most(answers))] as const)
  const outputs = new Map<string, Map<string, number>>()
  for (const [word, output] of words) for (const [i, letter] of [...word].entries()) add(outputs, letter, output[i]!)
  const letters = new Map([...outputs].map(([letter, found]) => [letter, [...found].filter(([, count]) => count >= 20).sort((a, b) => b[1] - a[1]).map(([out]) => out)]))
  for (const [letter, choices] of letters) if (!choices.length) letters.delete(letter)
  function* samples() {
    for (const [word, output] of words) {
      for (const [i, letter] of [...word].entries()) {
        const choices = letters.get(letter) ?? []
        const label = choices.indexOf(output[i]!)
        if (label >= 0 && choices.length > 1) yield { features: letterFeatures(word, i), label, size: choices.length }
      }
    }
  }
  return { letters: [...letters], splits: learnPoints(samples, { leastSeen: 12, most: 12, rounds: 3 }) }
}

function learnKinds() {
  const sentences = training().map((line) => line.flatMap(({ parts }) => parts))
  function* samples() {
    for (const words of sentences) {
      const texts = words.map(({ text }) => text)
      for (const [i, { kind }] of words.entries()) yield { features: wordFeatures(texts, i), label: kind, size: KINDS.length }
    }
  }
  return { kinds: learnPoints(samples, { leastSeen: 10, most: 9, rounds: 4 }) }
}

function learnStems() {
  const rules = new Map<string, Map<string, number>>()
  for (const { text, kind, stem } of training().flat().flatMap(({ parts }) => parts)) {
    if (!stem) continue
    let same = 0
    while (same < text.length && text[same] === stem[same]) same++
    if (text.length - same > 9) continue
    const rule = `${text.length - same}${stem.slice(same)}`
    for (let size = 0; size <= Math.min(text.length, 9); size++) add(rules, stemKey(kind, text.slice(text.length - size)), rule)
    add(rules, stemKey(kind, text, true), rule)
  }
  // Shorter endings first, so that a longer one is kept only where it changes the answer.
  const stems = new Map<string, string>()
  const ending = (key: string) => key.slice(key[1] === '=' ? 2 : 1)
  for (const [key, found] of [...rules].sort(([a], [b]) => ending(a).length - ending(b).length || a.length - b.length)) {
    const total = [...found.values()].reduce((sum, count) => sum + count, 0)
    const rule = most(found)
    let shorter: string | undefined
    for (let size = ending(key).length - (key[1] === '=' ? 0 : 1); shorter === undefined && size >= 0; size--) shorter = stems.get(key[0]! + ending(key).slice(ending(key).length - size))
    if (total >= 2 && rule !== shorter) stems.set(key, rule)
  }
  return { stems: [...stems] }
}

async function test(tested: Joined[][]) {
  const grammar = await unpackGrammar((await import('../src/epics-data.ts')).default)
  const known = new Set(training().flat().map(({ text }) => text))
  const score = { words: [0, 0], 'joined words split': [0, 0], 'new words split': [0, 0], 'kind of the word': [0, 0], 'role of the word': [0, 0], 'stem or root': [0, 0], 'root of the verb': [0, 0] }
  const count = (name: keyof typeof score, isRight: boolean) => {
    score[name][1]!++
    if (isRight) score[name][0]!++
  }
  for (const line of tested) {
    const pieces = line.map(({ text }) => split(grammar, text))
    const words = parse(grammar, line.map(({ text }) => text))
    let end = -1
    for (const [i, word] of line.entries()) {
      end += pieces[i]!.length
      const isSplit = pieces[i]!.join('+') === joinedText(word)
      count('words', isSplit)
      if (word.parts.length > 1) count('joined words split', isSplit)
      if (!known.has(word.text)) count('new words split', isSplit)
      const [gold, guess] = [word.parts.at(-1), words[end]]
      if (!gold || !guess) continue
      const isKind = KINDS[gold.kind] === guess.kind
      count('kind of the word', isKind)
      if (gold.kind < 6) count('role of the word', isKind)
      if (gold.stem) count('stem or root', isKind && guess.stem === gold.stem)
      if (gold.kind === 8) count('root of the verb', isKind && guess.stem === gold.stem)
    }
  }
  for (const [name, [right, all]] of Object.entries(score)) console.log(`${name}: ${((right! / all!) * 100).toFixed(1)}% of ${all}`)
}

function add(counts: Map<string, Map<string, number>>, key: string, value: string) {
  let found = counts.get(key)
  if (!found) counts.set(key, (found = new Map()))
  found.set(value, (found.get(value) ?? 0) + 1)
}
const most = (counts: Map<string, number>) => [...counts].reduce((a, b) => (b[1] > a[1] ? b : a))[0]

const learners: Record<string, () => object> = { splits: learnSplits, kinds: learnKinds, stems: learnStems }
if (command === 'download') download(other ? [...EPICS, other] : EPICS)
else if (learners[command]) writeFileSync(partFile(command), JSON.stringify(learners[command]!()))
else if (command === 'pack') {
  const { letters, splits, kinds, stems } = Object.assign({}, ...Object.keys(learners).map((name) => JSON.parse(readFileSync(partFile(name), 'utf8'))))
  const rows = (points: [string, number[]][]) => new Map(points.map(([feature, row]) => [feature, Int8Array.from(row)]))
  const grammar: Grammar = { words: new Map(), letters: new Map(letters), splits: rows(splits), kinds: rows(kinds), stems: new Map(stems) }
  for (const [word, answers] of writtenWords()) {
    const seen = [...answers.values()].reduce((sum, count) => sum + count, 0)
    const parts = most(answers)
    if (seen >= 5 && split(grammar, word).join('+') !== parts) grammar.words.set(word, parts)
  }
  const packed = await packGrammar(grammar)
  writeFileSync(new URL('../src/epics-data.ts', import.meta.url), `// Made by train/epics.ts from the Digital Corpus of Sanskrit by Oliver Hellwig, CC BY 4.0.\nconst data: string = '${packed}'\nexport default data\n`)
  console.log(`${grammar.words.size} words, ${Math.round(packed.length / 1024)} KB`)
} else if (command === 'test' || command === 'dev') await test(other ? lines(other, 'all') : EPICS.flatMap((text) => lines(text, command)))
else console.log('Use download, splits, kinds, stems, pack or test')
