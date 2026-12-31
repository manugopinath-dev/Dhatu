import type { Line, Reply, Verse } from './api.ts'

export const LANGUAGES = [{ id: 'english', label: 'English' }, { id: 'hindi', label: 'हिन्दी' }, { id: 'tamil', label: 'தமிழ்' }] as const
export type Language = (typeof LANGUAGES)[number]['id']

type Props = { reply: Reply; language: Language; onAsk: (text: string) => void; onAdd: () => void }

export function Answer({ reply, language, onAsk, onAdd }: Props) {
  switch (reply.kind) {
    case 'verses':
      return (
        <>
          {reply.note && <p className="small">{reply.note}</p>}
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
    case 'subject':
      return (
        <section className="card">
          {reply.books.length === 0 ? (
            <><p>There is no book about {reply.title} on this phone yet.</p><button type="button" onClick={onAdd}>Add books</button></>
          ) : (
            <>
              <p>Yes. From now on I look in {reply.books.length === 1 ? 'this book' : 'these books'} for {reply.title}:</p>
              <ul className="plain">{reply.books.map(({ title, verses }) => <li key={title}>{title} <span className="small">{verses.toLocaleString()} verses</span></li>)}</ul>
              {reply.note && <p className="small">{reply.note}</p>}
              {reply.asks.length > 0 && (
                <>
                  <p>I can also work these out:</p>
                  <Asks asks={reply.asks.slice(0, 6)} onAsk={onAsk} />
                  {reply.asks.length > 6 && <details><summary>{reply.asks.length - 6} more</summary><Asks asks={reply.asks.slice(6)} onAsk={onAsk} /></details>}
                </>
              )}
            </>
          )}
        </section>
      )
    case 'everything':
      return <section className="card"><p>From now on I look in all books.</p></section>
    case 'calculation':
      return <Calculation title={reply.title} worked={reply.worked} />
    case 'problem':
      return <section className="card"><p>{reply.message}</p></section>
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

function Asks({ asks, onAsk }: { asks: { does: string; ask: string }[]; onAsk: (text: string) => void }) {
  return <ul className="plain">{asks.map(({ does, ask }) => <li key={does}><button type="button" className="idea" onClick={() => onAsk(ask)}>{does}</button></li>)}</ul>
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

function Calculation({ title, worked }: { title: string; worked: { answer: string; by: string | null; note: string | null; lines: Line[] } }) {
  return (
    <section className="card">
      <p className="original">{worked.answer}</p>
      <p className="small">{worked.by ?? `Worked out as the ${title} says.`}{worked.note && ` ${worked.note}`}</p>
      <details>
        <summary>How it got there, in {worked.lines.length} steps</summary>
        <ol className="steps">
          {worked.lines.map((line, i) => (
            <li key={i}>
              <p>{line.says}</p>
              {line.work && <p className="small">{line.work}</p>}
              {line.words.length > 0 && <p className="small">In words, last digits first: {line.words.map(([word, digits]) => `${word} ${digits}`).join(', ')}</p>}
              {line.value && <p><strong>{line.value}</strong></p>}
              {line.original && <details><summary>{line.citation}</summary><p className="original">{line.original}</p></details>}
            </li>
          ))}
        </ol>
      </details>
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
