/** Downloads the public sentences that the benchmark uses, about 40 MB, into bench/data. */
import { execFileSync } from 'node:child_process'
import { mkdirSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const folder = fileURLToPath(new URL('data/', import.meta.url))
const BANKING = 'https://raw.githubusercontent.com/PolyAI-LDN/task-specific-datasets/master/banking_data'
const files = {
  'massive.tar.gz': 'https://amazon-massive-nlu-dataset.s3.amazonaws.com/amazon-massive-dataset-1.1.tar.gz',
  'banking-train.csv': `${BANKING}/train.csv`,
  'banking-test.csv': `${BANKING}/test.csv`,
}
mkdirSync(folder, { recursive: true })
for (const [name, url] of Object.entries(files)) {
  const response = await fetch(url)
  if (!response.ok) throw new Error(`${url} answered ${response.status}`)
  writeFileSync(folder + name, new Uint8Array(await response.arrayBuffer()))
  console.log(name)
}
execFileSync('tar', ['xzf', 'massive.tar.gz', '1.1/data/en-US.jsonl', '1.1/data/hi-IN.jsonl', '1.1/data/ml-IN.jsonl'], { cwd: folder })
