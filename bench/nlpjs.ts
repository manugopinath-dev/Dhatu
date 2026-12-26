/**
 * The same test for NLP.js, with its own classifier, tokenizer and stemmer. It needs `npm i --no-save @nlpjs/neural @nlpjs/lang-en` first.
 * With its default learning rate it stops too early on sets of this size and gets about half of the requests right, so this uses a lower one.
 */
import { createRequire } from 'node:module'
import { assistant, banking, everyIntent } from './data.ts'

const load = createRequire(process.env.NLPJS ?? import.meta.url)
const { NeuralNetwork } = load('@nlpjs/neural')
const { StemmerEn, TokenizerEn } = load('@nlpjs/lang-en')
const [stemmer, tokenizer] = [new StemmerEn(), new TokenizerEn()]
const input = (text: string) => Object.fromEntries(stemmer.stem(tokenizer.tokenize(text.toLowerCase(), true)).map((word: string) => [word, 1]))

const which = process.argv[2] ?? 'assistant'
const samples = (part: 'train' | 'test') => (which === 'banking' ? banking(part) : which === 'every' ? everyIntent('en-US', part) : assistant('en-US', part))
const [train, test] = [samples('train'), samples('test')]

const network = new NeuralNetwork({ log: false, learningRate: 0.05, iterations: 300 })
const start = performance.now()
network.train(train.map(({ text, tool }) => ({ input: input(text), output: { [tool]: 1 } })))
const trained = performance.now()
let right = 0
for (const { text, tool } of test) {
  const scores = Object.entries<number>(network.run(input(text)))
  if (scores.reduce((best, next) => (next[1] > best[1] ? next : best))[0] === tool) right++
}
console.log(`NLP.js ${which}: ${((right / test.length) * 100).toFixed(1)}% right, trained in ${Math.round((trained - start) / 1000)} s, ${((performance.now() - trained) / test.length).toFixed(2)} ms per request`)
