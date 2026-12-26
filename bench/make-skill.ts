/** Trains the skill of the demo from MASSIVE and writes it to examples/assistant.skill.txt. Run `npm run data` first. */
import { writeFileSync } from 'node:fs'
import { learn, packSkill } from '../src/index.ts'
import { assistant, ASSISTANT, byTool, OTHER } from './data.ts'

const { [OTHER]: other, ...tools } = byTool(assistant('en-US', 'train'))
const skill = learn(ASSISTANT.map(({ intent: _, ...tool }) => tool), { tools, other }, { maxFeatures: 330, maxWeight: 5 })
const packed = await packSkill(skill)
writeFileSync(new URL('../examples/assistant.skill.txt', import.meta.url), packed)
console.log(`${packed.length} characters. One QR code holds 4,296.`)
