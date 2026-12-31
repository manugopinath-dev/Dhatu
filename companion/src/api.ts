/** What the Rust side answers. The types follow `companion/core/src`. */
import { invoke } from '@tauri-apps/api/core'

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
export type Reply =
  | { kind: 'verses'; verses: Verse[] }
  | { kind: 'meaning'; meanings: { word: string; meaning: string }[] }
  | { kind: 'command'; decision: { action: 'call' | 'stop'; tool: string; inputs: Record<string, string> }; does: string; uses: 'camera' | 'microphone' | 'movement' | null }
  | { kind: 'nothing' }
  | { kind: 'noLibrary' }

export type Shelf = { books: { file: string; title: string; verses: number }[]; credits: [string, string][] }

export const shelf = () => invoke<Shelf>('shelf')
export const removeBook = (name: string) => invoke<Shelf>('remove_book', { name })
export const say = (text: string) => invoke<Reply>('say', { text })

const PIECE = 4 * 1024 * 1024

/** Hands a book to the Rust side in pieces, because it can be too large for the web view to hold at once. */
export async function addBook(file: File, onProgress: (part: number) => void): Promise<Shelf> {
  for (let at = 0; at < file.size; at += PIECE) {
    await invoke('add_piece', await file.slice(at, at + PIECE).arrayBuffer(), { headers: { at: String(at) } })
    onProgress(Math.min(1, (at + PIECE) / file.size))
  }
  return invoke<Shelf>('finish_book', { name: file.name, size: file.size })
}
