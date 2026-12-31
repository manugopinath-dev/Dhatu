import type { Reply, Verse } from './api.ts'

export const LANGUAGES = [{ id: 'english', label: 'English' }, { id: 'hindi', label: 'हिन्दी' }, { id: 'tamil', label: 'தமிழ்' }] as const
export type Language = (typeof LANGUAGES)[number]['id']

type Props = { reply: Reply; language: Language; onAsk: (text: string) => void; onAdd: () => void }

export function Answer({ reply, language, onAsk, onAdd }: Props) {
  switch (reply.kind) {
    case 'verses':
      return (
        <>
          {reply.verses.map((verse) => <VerseCard key={`${verse.file} ${verse.id}`} verse={verse} language={language} />)}
          {reply.verses.length === 1 && (
            <div className="row">
              <button type="button" className="quiet" onClick={() => onAsk('Previous verse')}>Previous verse</button>
              <button type="button" className="quiet" onClick={() => onAsk('Next verse')}>Next verse</button>
            </div>
          )}
        </>
      )
    case 'meaning':
      return <>{reply.meanings.map(({ word, meaning }) => <Meaning key={word + meaning} word={word} meaning={meaning} />)}</>
    case 'command': {
      const { action, inputs } = reply.decision
      return (
        <section className="card">
          <p>{action === 'stop' ? 'Understood, I will leave that.' : `Understood. ${reply.does}.`}</p>
          {action === 'call' && <p className="small">{Object.entries(inputs).map(([name, value]) => `${name}: ${value}`).join(', ')}</p>}
          <p className="small">No board is connected yet, so nothing happened.{action === 'call' && reply.uses && ` Your board will use its ${reply.uses} only after you allow it.`}</p>
        </section>
      )
    }
    case 'nothing':
      return <section className="card"><p>The books on this phone have nothing on that. Try another word, or the name of a book.</p></section>
    case 'noLibrary':
      return <section className="card"><p>That is a question for the library, and there are no books on this phone yet.</p><button type="button" onClick={onAdd}>Add books</button></section>
  }
}

function VerseCard({ verse, language }: { verse: Verse; language: Language }) {
  // A translation in another language is better than none.
  const shown = [language, 'english' as const, 'hindi' as const, 'tamil' as const].find((id) => verse[id])
  const isByPerson = verse.translated_by?.includes('Pope') && shown === 'english'
  return (
    <section className="card">
      <p className="original">{verse.original}</p>
      {shown && <p>{verse[shown]}</p>}
      {shown && <p className="small">{isByPerson ? `Translated by ${verse.translated_by}` : 'Translated by a machine. The original is what counts.'}</p>}
      {verse.word_by_word?.includes('=') && (
        <details open={!shown}>
          <summary>Word by word</summary>
          <dl>
            {verse.word_by_word.split('; ').map((pair, i) => {
              const [word, meaning] = pair.split('=')
              return <div key={i}><dt>{word}</dt><dd>{meaning}</dd></div>
            })}
          </dl>
        </details>
      )}
      <p className="citation">{verse.citation}</p>
    </section>
  )
}

function Meaning({ word, meaning }: { word: string; meaning: string }) {
  const all = meaning.split('; ')
  return (
    <section className="card">
      <p className="original">{word}</p>
      <p>{all.slice(0, 6).join('; ')}</p>
      {all.length > 6 && <details><summary>{all.length - 6} more meanings</summary><p>{all.slice(6).join('; ')}</p></details>}
    </section>
  )
}
