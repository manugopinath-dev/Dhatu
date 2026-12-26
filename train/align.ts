const isVowel = (letter: string) => /[aāiīuūṛṝeo]/.test(letter)

/** Finds which letters of `words` ("na+asti") each letter of `joined` ("nāsti") stands for: n, ā = "a+a", s, t, i. */
export function align(joined: string, words: string): string[] {
  const [rows, columns] = [joined.length + 1, words.length + 1]
  const cost = Array.from({ length: rows }, () => new Float64Array(columns).fill(Infinity))
  const step = Array.from({ length: rows }, () => new Uint8Array(columns))
  cost[0]![0] = 0
  for (let i = 1; i < rows; i++) {
    for (let j = 0; j < columns; j++) {
      const [a, b] = [joined[i - 1]!, words[j - 1] ?? '']
      const swap = a === b ? 0 : b === '+' ? 3 : isVowel(a) === isVowel(b) ? 1 : 1.6
      const ways = [j ? cost[i - 1]![j - 1]! + swap : Infinity, j ? cost[i]![j - 1]! + (b === '+' ? 0.1 : 1) : Infinity, cost[i - 1]![j]! + 1.2]
      const least = Math.min(...ways)
      cost[i]![j] = least
      step[i]![j] = ways.indexOf(least)
    }
  }
  const out = new Array<string>(joined.length).fill('')
  let [i, j] = [joined.length, words.length]
  while (i > 0) {
    const way = step[i]![j]!
    if (way !== 2) out[i - 1] = words[--j]! + out[i - 1]
    if (way !== 1) i--
  }
  if (j > 0) out[0] = words.slice(0, j) + (out[0] ?? '')
  return out
}
