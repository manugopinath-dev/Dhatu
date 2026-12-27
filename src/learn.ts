import { features } from './text.ts'
import type { Skill, Tool } from './skill.ts'

export type Examples = {
  /** Requests for each tool, by its name. */
  tools: Record<string, string[]>
  /** Requests that no tool should take. They teach Dhatu to stay out of the rest. */
  other?: string[]
}
export type LearnOptions = {
  /** Keep only this many features, for a smaller skill. */
  maxFeatures?: number
  /** Squeeze the numbers into -maxWeight to maxWeight. 3 is enough for most skills. */
  maxWeight?: number
  /** Of 100 requests that Dhatu answers without asking, how many should be right. */
  target?: number
}
type Sample = { features: string[]; label: number }

export const ROUNDS = 6
/** The default of `target`. */
export const TARGET = 97

/**
 * Learns from examples with an averaged perceptron, an idea from 1958. It only adds and subtracts whole
 * numbers, so a laptop or phone does it in seconds, and the same examples always give the same skill.
 */
export function learn(tools: Tool[], examples: Examples, options: LearnOptions = {}): Skill {
  const samples: Sample[] = [
    ...tools.flatMap(({ name }, label) => (Object.hasOwn(examples.tools, name) ? examples.tools[name]! : []).map((text) => ({ features: features(text), label }))),
    ...(examples.other ?? []).map((text) => ({ features: features(text), label: tools.length })),
  ]
  const size = tools.length + 1
  return { tools, weights: fit(samples, size, options), sureFrom: findSureFrom(samples, size, options) }
}

function fit(samples: Sample[], size: number, { maxFeatures, maxWeight }: LearnOptions): Skill['weights'] {
  let weights = train(samples, size)
  if (maxFeatures && weights.size > maxFeatures) {
    const spread = (row: Int32Array) => Math.max(...row) - Math.min(...row)
    const kept = new Set([...weights].sort(([, a], [, b]) => spread(b) - spread(a)).slice(0, maxFeatures).map(([feature]) => feature))
    // The kept features have to do the work of the others, so they learn again.
    weights = train(samples.map(({ features, label }) => ({ label, features: features.filter((feature) => kept.has(feature)) })), size)
  }
  return maxWeight ? squeeze(weights, maxWeight) : weights
}

function train(samples: Sample[], size: number): Skill['weights'] {
  const now = new Map<string, Int32Array>()
  const sums = new Map<string, Int32Array>()
  for (const { features } of samples) {
    for (const feature of features) {
      if (now.has(feature)) continue
      now.set(feature, new Int32Array(size))
      sums.set(feature, new Int32Array(size))
    }
  }
  const steps = ROUNDS * samples.length
  // Keeps the sums of large sets inside 32 bits.
  const shift = Math.max(0, 32 - Math.clz32(steps) - 10)
  const order = shuffled(samples)
  let step = 0
  for (let round = 0; round < ROUNDS; round++) {
    for (const { features, label } of round % 2 ? order.toReversed() : order) {
      const scores = score(now, features, size)
      const rival = best(scores, label)
      // Learns from mistakes, and from answers that were right by too little.
      if (scores[label]! - scores[rival]! < features.length) {
        const weight = (steps - step) >> shift
        for (const feature of features) {
          const [row, sum] = [now.get(feature)!, sums.get(feature)!]
          row[label]!++
          row[rival]!--
          sum[label]! += weight
          sum[rival]! -= weight
        }
      }
      step++
    }
  }
  return sums
}

function squeeze(weights: Skill['weights'], maxWeight: number): Skill['weights'] {
  let largest = 1
  for (const row of weights.values()) for (const value of row) largest = Math.max(largest, Math.abs(value))
  // Few numbers are close to the largest, so those are cut off to leave room for the others.
  const limit = (value: number) => Math.max(-maxWeight, Math.min(maxWeight, Math.round((value * maxWeight * 2) / largest)))
  return new Map([...weights].map(([feature, row]) => [feature, row.map(limit)] as const).filter(([, row]) => row.some(Boolean)))
}

/** Tests on examples it did not learn from, and finds the lead from which enough answers are right. */
function findSureFrom(samples: Sample[], size: number, options: LearnOptions): number {
  const { target = TARGET } = options
  const folds = samples.length > 3000 ? 1 : 5
  const mixed = shuffled(samples)
  const results: { lead: number; isRight: boolean }[] = []
  for (let fold = 0; fold < folds; fold++) {
    const weights = fit(mixed.filter((_, i) => i % 5 !== fold), size, options)
    for (const { features, label } of mixed.filter((_, i) => i % 5 === fold)) {
      const { label: guess, lead } = rank(weights, features, size)
      results.push({ lead, isRight: guess === label })
    }
  }
  results.sort((a, b) => b.lead - a.lead)
  let right = 0
  let sureFrom = (results[0]?.lead ?? 0) + 1
  for (const [i, { lead, isRight }] of results.entries()) {
    if (isRight) right++
    if (right * 100 >= target * (i + 1) && results[i + 1]?.lead !== lead) sureFrom = lead
  }
  return Math.max(1, sureFrom)
}

/** The best label, and how far it is ahead of the next one, per feature and in hundredths. */
export function rank(weights: Skill['weights'], features: string[], size: number): { label: number; lead: number } {
  const scores = score(weights, features, size)
  const label = best(scores)
  const lead = ((scores[label]! - scores[best(scores, label)]!) * 100) / Math.max(1, features.length)
  return { label, lead: Math.trunc(lead) }
}

function score(weights: Skill['weights'], features: string[], size: number): Int32Array {
  const scores = new Int32Array(size)
  for (const feature of features) {
    const row = weights.get(feature)
    if (row) for (let i = 0; i < size; i++) scores[i]! += row[i]!
  }
  return scores
}

function best(scores: Int32Array, except = -1): number {
  let top = except === 0 ? 1 : 0
  for (let i = top + 1; i < scores.length; i++) if (i !== except && scores[i]! > scores[top]!) top = i
  return top
}

/** Always the same order for the same list. */
function shuffled<T>(list: T[]): T[] {
  const out = [...list]
  let seed = 7
  for (let i = out.length - 1; i > 0; i--) {
    seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff
    const j = seed % (i + 1)
    ;[out[i], out[j]] = [out[j]!, out[i]!]
  }
  return out
}
