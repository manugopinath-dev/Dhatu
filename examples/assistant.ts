/** Run: node examples/assistant.ts "remind me to water the plants at six pm" */
import { readFileSync } from 'node:fs'
import { decide, unpackSkill } from '../src/index.ts'

// A skill with ten tools, small enough for one QR code.
const skill = await unpackSkill(readFileSync(new URL('assistant.skill.txt', import.meta.url), 'utf8'))
const { action, tool, inputs, missing } = decide(skill, process.argv[2] ?? 'add milk to my shopping list')

// Replace console.log with your own tools and your own LLM.
if (action === 'call') console.log(`Calling ${tool} with`, inputs, missing.length ? `and asking for ${missing.join(', ')}` : '')
else if (action === 'ask') console.log(`Not sure, maybe ${tool ?? 'no tool'}. This is the moment for an LLM, or a question to the person.`)
else console.log(action === 'stop' ? `The person said no to ${tool}.` : 'No tool fits.')
