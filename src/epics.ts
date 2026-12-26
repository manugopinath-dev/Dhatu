import data from './epics-data.ts'
import { unpackGrammar } from './grammar-file.ts'

export { parse, type Kind, type Word } from './grammar.ts'
/** Sanskrit grammar learned from the Ramayana and the Mahabharata. Pass it to `read` or `decide`. */
export const epics = await unpackGrammar(data)
