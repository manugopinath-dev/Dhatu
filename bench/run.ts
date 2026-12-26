/** Measures Dhatu on sentences that it has never seen. Run `npm run data` first. */
import { decide, learn, packSkill, type LearnOptions, type Skill } from '../src/index.ts'
import { assistant, ASSISTANT, banking, byTool, everyIntent, OTHER, type Sample } from './data.ts'
import { checkInputs } from './slots.ts'

const percent = (part: number, all: number) => `${((part / all) * 100).toFixed(1)}%`

function measure(name: string, skill: Skill, test: Sample[]) {
  let [right, answered, answeredRight, calls, wrongCalls] = [0, 0, 0, 0, 0]
  const start = performance.now()
  for (const { text, tool } of test) {
    const { action, tool: guess } = decide(skill, text)
    const isRight = (guess ?? OTHER) === tool
    if (isRight) right++
    if (action === 'ask') continue
    answered++
    if (isRight) answeredRight++
    if (guess) calls++
    if (guess && !isRight) wrongCalls++
  }
  const time = (performance.now() - start) / test.length
  console.log(
    `${name}: ${percent(right, test.length)} right. Sure about ${percent(answered, test.length)}, and right in ${percent(answeredRight, answered)} of those. ` +
      `${wrongCalls} of its ${calls} tool calls were wrong. ${time.toFixed(2)} ms per request, ${skill.weights.size} features.`,
  )
}

function teach(samples: Sample[], options?: LearnOptions): Skill {
  const { [OTHER]: other, ...tools } = byTool(samples)
  const known = ASSISTANT.filter(({ name }) => tools[name]).map(({ intent: _, ...tool }) => tool)
  return learn(other ? known : Object.keys(tools).map((name) => ({ name })), { tools, other }, options)
}

const which = process.argv[2]
if (!which || which === 'assistant') {
  const test = assistant('en-US', 'test')
  console.log(`Ten tools, or none of them (${test.length} requests, ${percent(test.filter(({ tool }) => tool === OTHER).length, test.length)} need no tool)`)
  const start = performance.now()
  const skill = teach(assistant('en-US', 'train'))
  console.log(`  learned in ${((performance.now() - start) / 1000).toFixed(1)} s`)
  measure('  full skill', skill, test)
  const small = teach(assistant('en-US', 'train'), { maxFeatures: 330, maxWeight: 5 })
  measure(`  skill in one QR code (${(await packSkill(small)).length} of 4,296 characters)`, small, test)
  const counts = Object.entries(checkInputs('test'))
  const [right, all] = counts.reduce(([a, b], [, [c, d]]) => [a + c, b + d], [0, 0])
  console.log(`  words put into the right input: ${percent(right, all)} of ${all}`)
}
if (!which || which === 'few') {
  for (const size of [10, 50, 200]) {
    const samples = Object.entries(byTool(assistant('en-US', 'train'))).flatMap(([tool, texts]) =>
      (tool === OTHER ? texts : texts.slice(0, size)).map((text) => ({ text, tool })),
    )
    measure(`Ten tools, ${size} examples of each, and all the others`, teach(samples), assistant('en-US', 'test'))
  }
}
if (!which || which === 'every') measure('All 60 intents of MASSIVE, English', teach(everyIntent('en-US', 'train')), everyIntent('en-US', 'test'))
if (!which || which === 'hindi') measure('All 60 intents of MASSIVE, Hindi', teach(everyIntent('hi-IN', 'train')), everyIntent('hi-IN', 'test'))
if (!which || which === 'malayalam') measure('All 60 intents of MASSIVE, Malayalam', teach(everyIntent('ml-IN', 'train')), everyIntent('ml-IN', 'test'))
if (!which || which === 'banking') measure('77 questions to a bank', teach(banking('train')), banking('test'))
