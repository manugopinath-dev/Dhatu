export type Sample = { features: string[]; label: number; /** How many labels this sample can choose from. */ size: number }
type Options = { /** Leaves out rarer features. */ leastSeen: number; /** The weights go from -most to most. */ most: number; rounds: number }

/** The averaged perceptron of `learn`, on flat arrays, for millions of samples. */
export function learnPoints(samples: () => Iterable<Sample>, { leastSeen, most, rounds }: Options): [string, number[]][] {
  const seen = new Map<string, number>()
  const sizes = new Map<string, number>()
  for (const { features, size } of samples()) {
    for (const feature of features) {
      seen.set(feature, (seen.get(feature) ?? 0) + 1)
      sizes.set(feature, Math.max(sizes.get(feature) ?? 0, size))
    }
  }
  const starts = new Map<string, number>()
  let total = 0
  for (const [feature, count] of seen) {
    if (count < leastSeen) continue
    starts.set(feature, total)
    total += sizes.get(feature)!
  }
  const inputs: number[][] = []
  const labels: number[] = []
  const choices: number[] = []
  for (const { features, label, size } of samples()) {
    inputs.push(features.flatMap((feature) => starts.get(feature) ?? []))
    labels.push(label)
    choices.push(size)
  }

  const now = new Int32Array(total)
  // Whole numbers that outgrow 32 bits. A 64-bit number holds them exactly.
  const sums = new Float64Array(total)
  const steps = rounds * inputs.length
  // A step that shares no factor with the count visits every sample once.
  const stride = [7919, 7907, 7901].find((prime) => inputs.length % prime)!
  for (let step = 0; step < steps; step++) {
    const at = (step * stride) % inputs.length
    const [input, label, size] = [inputs[at]!, labels[at]!, choices[at]!]
    const scores = new Int32Array(size)
    for (const start of input) for (let i = 0; i < size; i++) scores[i]! += now[start + i]!
    let rival = label ? 0 : 1
    for (let i = 0; i < size; i++) if (i !== label && scores[i]! > scores[rival]!) rival = i
    if (scores[label]! - scores[rival]! >= input.length) continue
    for (const start of input) {
      now[start + label]!++
      now[start + rival]!--
      sums[start + label]! += steps - step
      sums[start + rival]! -= steps - step
    }
  }

  // The few largest numbers are cut off to leave room for the others.
  const sizesInOrder = sums.filter(Boolean).map(Math.abs).sort()
  const limit = sizesInOrder[Math.floor(sizesInOrder.length * 0.9995)] ?? 1
  const round = (value: number) => Math.max(-most, Math.min(most, Math.round((value / limit) * most))) || 0
  return [...starts].map(([feature, start]): [string, number[]] => [feature, [...sums.subarray(start, start + sizes.get(feature)!)].map(round)]).filter(([, row]) => row.some(Boolean))
}
