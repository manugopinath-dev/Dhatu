/**
 * The six roles (kāraka) that a word can have around a verb in Pāṇini's grammar. They say what a word does in
 * the action, and not where it stands in the sentence.
 */
export type Role =
  | 'karta' // who does it
  | 'karma' // what it is done to
  | 'karana' // with what
  | 'sampradana' // for whom, to whom
  | 'apadana' // from where
  | 'adhikarana' // where, in or on what

export type Reading = {
  /** The Sanskrit root of the action, or null if there is no verb that Dhatu knows. */
  root: string | null
  /** The verb as it was written. */
  verb: string | null
  roles: Partial<Record<Role, string>>
  /** When it should happen. Pāṇini counts time as a place, but tools want it on its own. */
  time: string | null
  /** True for "don't send it". */
  isNegated: boolean
}
