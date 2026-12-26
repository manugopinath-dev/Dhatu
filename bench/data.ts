/** Real sentences for the benchmark. `npm run data` downloads them; they are not part of this package. */
import { readFileSync } from 'node:fs'
import type { Tool } from '../src/index.ts'

export type Sample = { text: string; tool: string }
const folder = new URL('data/', import.meta.url)
const file = (name: string) => readFileSync(new URL(name, folder), 'utf8')

/** Ten tools of an assistant, and the intents of MASSIVE that ask for them. Its 50 other intents are requests that no tool fits. */
export const ASSISTANT: (Tool & { intent: string })[] = [
  { intent: 'email_sendemail', name: 'send_email', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time' } },
  { intent: 'alarm_set', name: 'set_alarm', root: 'jāgṛ', inputs: { when: 'time' } },
  { intent: 'play_music', name: 'play_music', root: 'vāday', inputs: { what: 'karma', by: 'karana' } },
  { intent: 'weather_query', name: 'get_weather', inputs: { where: ['adhikarana', 'sampradana'], when: 'time' } },
  { intent: 'calendar_set', name: 'add_event', root: 'sthāpay', inputs: { what: ['sampradana', 'karma'], when: 'time' } },
  { intent: 'calendar_remove', name: 'remove_event', root: 'lup', inputs: { what: 'karma', when: 'time' } },
  { intent: 'lists_createoradd', name: 'add_to_list', root: 'yuj', inputs: { what: 'karma', list: ['sampradana', 'adhikarana'] } },
  { intent: 'takeaway_order', name: 'order_food', root: 'krī', inputs: { what: 'karma', from: 'apadana' } },
  { intent: 'transport_taxi', name: 'book_taxi', root: 'ānī', inputs: { to: 'sampradana', from: 'apadana', when: 'time' } },
  { intent: 'qa_currency', name: 'convert_money', root: 'parivṛt', inputs: { what: 'karma', to: 'sampradana' } },
]
export const OTHER = 'other'

type Row = { partition: string; intent: string; utt: string; annot_utt: string }
export const massive = (locale: string, partition: string): Row[] =>
  file(`1.1/data/${locale}.jsonl`).trim().split('\n').map((line): Row => JSON.parse(line)).filter((row) => row.partition === partition)

export function assistant(locale: string, partition: string): Sample[] {
  const names = new Map(ASSISTANT.map(({ intent, name }) => [intent, name]))
  return massive(locale, partition).map(({ utt, intent }) => ({ text: utt, tool: names.get(intent) ?? OTHER }))
}
export const everyIntent = (locale: string, partition: string): Sample[] => massive(locale, partition).map(({ utt, intent }) => ({ text: utt, tool: intent }))

export function banking(partition: 'train' | 'test'): Sample[] {
  const rows = [...file(`banking-${partition}.csv`).matchAll(/(?:"((?:[^"]|"")*)"|([^,\n]*)),([^\n]*)\n/g)].slice(1)
  return rows.map(([, quoted, plain, tool = '']) => ({ text: (quoted ?? plain ?? '').replaceAll('""', '"').replaceAll('\n', ' ').trim(), tool: tool.trim() }))
}

export function byTool(samples: Sample[]): Record<string, string[]> {
  const out: Record<string, string[]> = {}
  for (const { tool, text } of samples) (out[tool] ??= []).push(text)
  return out
}
