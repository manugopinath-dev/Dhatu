/** What the Rust side answers. The types follow `companion/core/src`. */
import { Channel, invoke } from '@tauri-apps/api/core'

export type Verse = {
  file: string
  id: number
  citation: string
  source: string
  original: string
  english: string | null
  hindi: string | null
  tamil: string | null
  translated_by: string | null
  word_by_word: string | null
  speaker: string | null
}
/** One step of a calculation, with the verse it comes from. */
export type Line = { says: string; work: string; value: string; words: [string, string][]; citation: string | null; original: string | null }
/** What people can choose instead of typing. */
export type Form = { does: string; date: [number, number, number] | null; time: number | null; place: [state: string, town: string] | null; needs: string[]; takes: string[]; states: string[] }
export type Towns = { large: string[]; all: string[] }
export type Ask = { does: string; ask: string }
export type Reply =
  | { kind: 'verses'; verses: Verse[]; note?: string | null }
  | { kind: 'subject'; title: string; note: string | null; books: { title: string; verses: number }[]; asks: Ask[] }
  | { kind: 'everything' }
  | { kind: 'calculation'; title: string; worked: { answer: string; by: string | null; note: string | null; lines: Line[] }; more?: Ask[]; form?: Form | null }
  | { kind: 'problem'; message: string; form?: Form | null }
  | { kind: 'meaning'; meanings: { word: string; meaning: string }[] }
  | { kind: 'command'; decision: { action: 'call' | 'stop'; tool: string; inputs: Record<string, string> }; does: string; uses: 'camera' | 'microphone' | 'movement' | null }
  | { kind: 'nothing' }
  | { kind: 'noLibrary' }

export type Shelf = { books: { file: string; title: string; verses: number }[]; credits: [string, string][] }

export const shelf = () => invoke<Shelf>('shelf')
export const townsOf = (state: string) => invoke<Towns>('towns', { state })
export const districtsOf = (state: string) => invoke<string[]>('districts', { state })
export const villagesOf = (state: string, district: string) => invoke<string[]>('villages', { state, district })
export const removeBook = (name: string) => invoke<Shelf>('remove_book', { name })
/** The answer, and what the conversation is about from now on. */
export const say = (text: string) => {
  const now = new Date()
  const today = [now.getFullYear(), now.getMonth() + 1, now.getDate()].join('-')
  return invoke<{ reply: Reply; subject: string | null }>('say', { text, today })
}

const PIECE = 4 * 1024 * 1024

/** Hands a book to the Rust side in pieces, because it can be too large for the web view to hold at once. */
export async function addBook(file: File, onProgress: (part: number) => void): Promise<Shelf> {
  for (let at = 0; at < file.size; at += PIECE) {
    await invoke('add_piece', await file.slice(at, at + PIECE).arrayBuffer(), { headers: { at: String(at) } })
    onProgress(Math.min(1, (at + PIECE) / file.size))
  }
  return invoke<Shelf>('finish_book', { name: file.name, size: file.size })
}

/** A book on the internet that is different from the one on this phone. */
export type Newer = { file: string; title: string; size: number; state: 'new' | 'changed' | 'removed' }

export const checkUpdates = () => invoke<Newer[]>('check_updates')
export function getBook(name: string, onProgress: (part: number) => void): Promise<Shelf> {
  const progress = new Channel<number>()
  progress.onmessage = onProgress
  return invoke<Shelf>('get_book', { name, progress })
}
