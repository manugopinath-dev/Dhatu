import { inputsOf, read } from '../src/index.ts'
import { ASSISTANT, massive } from './data.ts'

/** The parts of a sentence that MASSIVE marks, and the input of the tool that should hold each one. */
const SLOTS: Record<string, Record<string, string>> = {
  send_email: { person: 'to', relation: 'to' },
  set_alarm: { time: 'when', date: 'when' },
  add_event: { time: 'when', date: 'when', event_name: 'what' },
  remove_event: { time: 'when', date: 'when', event_name: 'what' },
  get_weather: { place_name: 'where', date: 'when', time: 'when' },
  add_to_list: { list_name: 'list' },
  order_food: { food_type: 'what', business_name: 'from' },
  book_taxi: { time: 'when', date: 'when', place_name: 'to' },
}

const plain = (text: string) => text.toLowerCase().replace(/[^\p{L}\p{N} ]/gu, '').trim()

/** How often the input that a role fills holds the words that people marked for it. */
export function checkInputs(partition: string, show = 0) {
  const counts: Record<string, [right: number, all: number]> = {}
  for (const { intent, utt, annot_utt } of massive('en-US', partition)) {
    const tool = ASSISTANT.find((tool) => tool.intent === intent)
    const slots = tool && SLOTS[tool.name]
    if (!slots) continue
    const reading = read(utt)
    const inputs = inputsOf(tool, reading)
    for (const [, slot = '', value = ''] of annot_utt.matchAll(/\[(\w+) : ([^\]]+)\]/g)) {
      const input = slots[slot]
      if (!input) continue
      const count = (counts[`${tool.name}.${input}`] ??= [0, 0])
      const found = inputs[input] ?? ''
      const isRight = plain(found).includes(plain(value))
      count[1]++
      if (isRight) count[0]++
      else if (show-- > 0) console.log(`${tool.name}.${input}: "${value}" in "${utt}" | found "${found}" | ${JSON.stringify(reading.roles)}`)
    }
  }
  return counts
}
