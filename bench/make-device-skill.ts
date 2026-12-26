/** Trains the skill for machines, robots, homes and computers, and writes it to examples/devices.skill.txt. Run `npm run data` first. */
import { writeFileSync } from 'node:fs'
import { learn, packSkill } from '../src/index.ts'
import { massive } from './data.ts'
import { DEVICES, makeSentences } from './devices.ts'

const { other = [], ...tools } = makeSentences(400)
const spoken = massive('en-US', 'train')
const utterances = (intent: string) => spoken.filter((row) => row.intent === intent).map(({ utt }) => utt)
tools.lights_on!.push(...utterances('iot_hue_lighton'))
tools.lights_off!.push(...utterances('iot_hue_lightoff'))
// Other requests to an assistant are something else, but not those about lights, cleaning and sockets.
other.push(...spoken.filter(({ intent }) => !/^iot_(?:hue|cleaning|wemo)/.test(intent)).filter((_, i) => i % 8 === 0).map(({ utt }) => utt))

const skill = learn(DEVICES, { tools, other }, { maxFeatures: 2000, maxWeight: 9 })
// The made sentences are easier than real ones, so ask for a bigger lead than they need before a machine moves.
const packed = await packSkill({ ...skill, sureFrom: 10 })
writeFileSync(new URL('../examples/devices.skill.txt', import.meta.url), packed)
console.log(`${packed.length} characters.`)
