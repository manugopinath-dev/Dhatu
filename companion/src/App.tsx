import { useEffect, useRef, useState, type FormEvent } from 'react'
import { addBook, checkUpdates, getBook, removeBook, say, shelf, type Ask, type Newer, type Reply, type Shelf } from './api.ts'
import mark from './mark.svg'
import { Answer, LANGUAGES, type Language } from './Answer.tsx'

type Entry = { id: number; text: string; reply: Reply | { kind: 'error'; message: string } | null }

const IDEAS = ['What does astrology say about me?', 'Do you know astrology?', 'What is the tithi today?', 'What does the Kural say about friendship?', 'திருக்குறள் 391', 'Turn on the kitchen light']
const KEPT = 40
const STATES = { new: 'New', changed: 'Newer version', removed: 'You removed it' }
const megabytes = (size: number) => `${Math.max(0.1, size / 1e6).toFixed(1)} MB`

/** What to choose next, so that typing is only for what isn't here. */
function choices(entry: Entry | undefined): Ask[] {
  if (!entry?.reply) return []
  const plain = (text: string) => ({ does: text, ask: text })
  const { reply } = entry
  const next = reply.kind === 'verses' ? ['Next verse', 'Previous verse'].map(plain) : reply.kind === 'calculation' ? (reply.more ?? []) : []
  return [...next, ...IDEAS.filter((idea) => idea !== entry.text).map(plain)]
}

/** The conversation stays on this phone. */
const saved = <T,>(key: string, otherwise: T): T => {
  try {
    return JSON.parse(localStorage.getItem(key) ?? '') as T
  } catch {
    return otherwise
  }
}

export function App() {
  const [library, setLibrary] = useState<Shelf | null>(null)
  const [problem, setProblem] = useState<string | null>(null)
  const [entries, setEntries] = useState<Entry[]>(() => saved<Entry[]>('entries', []).filter(({ reply }) => reply))
  const [language, setLanguage] = useState<Language>(() => saved<Language>('language', 'english'))
  const [text, setText] = useState('')
  const [subject, setSubject] = useState<string | null>(null)
  const [progress, setProgress] = useState<number | null>(null)
  const [isTyping, setIsTyping] = useState(false)
  const [newer, setNewer] = useState<Newer[] | null>(null)
  const [isChecking, setIsChecking] = useState(false)
  const [isAbout, setIsAbout] = useState(false)
  const file = useRef<HTMLInputElement>(null)
  const newest = useRef<HTMLElement>(null)

  useEffect(() => void shelf().then(setLibrary, (error) => setProblem(String(error))), [])
  useEffect(() => localStorage.setItem('entries', JSON.stringify(entries.slice(-KEPT))), [entries])
  useEffect(() => localStorage.setItem('language', JSON.stringify(language)), [language])
  useEffect(() => {
    newest.current?.scrollIntoView({ block: 'start', behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' })
  }, [entries])

  async function ask(question: string) {
    const asked = question.trim()
    if (!asked) return
    const id = Date.now()
    setText('')
    setIsTyping(false)
    setEntries((list) => [...list, { id, text: asked, reply: null }])
    const reply = await say(asked).then((said) => { setSubject(said.subject); return said.reply }, (error) => ({ kind: 'error' as const, message: String(error) }))
    setEntries((list) => list.map((entry) => (entry.id === id ? { ...entry, reply } : entry)))
  }

  async function pick(chosen: File[]) {
    setProblem(null)
    try {
      for (const [i, book] of chosen.entries()) {
        setLibrary(await addBook(book, (part) => setProgress((i + part) / chosen.length)).catch((error) => Promise.reject(`${book.name}: ${error}`)))
      }
    } catch (error) {
      setProblem(String(error))
    } finally {
      setProgress(null)
    }
  }

  async function check() {
    setProblem(null)
    setIsChecking(true)
    await checkUpdates().then(setNewer, (error) => { setNewer(null); setProblem(String(error)) })
    setIsChecking(false)
  }

  async function get(books: Newer[]) {
    setProblem(null)
    setProgress(0)
    try {
      for (const [i, { file }] of books.entries()) {
        setLibrary(await getBook(file, (part) => setProgress((i + part) / books.length)))
        setNewer((list) => list?.filter((book) => book.file !== file) ?? null)
      }
    } catch (error) {
      setProblem(String(error))
    } finally {
      setProgress(null)
    }
  }

  const submit = (event: FormEvent) => {
    event.preventDefault()
    void ask(text)
  }
  const isEmpty = library?.books.length === 0
  // A book that someone removed comes back only when they ask for it.
  const wanted = newer?.filter(({ state }) => state !== 'removed') ?? []

  return (
    <div className="app">
      <header>
        <img src={mark} alt="" width="36" height="36" />
        <h1>Dhatu</h1>
        <button type="button" className="quiet" aria-expanded={isAbout} onClick={() => setIsAbout(!isAbout)}>Library</button>
      </header>

      {isAbout && (
        <section className="about">
          {isEmpty && <p>There are no books on this phone yet.</p>}
          <ul>
            {library?.books.map(({ file, title, verses }) => (
              <li key={file}>
                <span>{title}<br /><span className="small">{verses.toLocaleString()} verses</span></span>
                <button type="button" className="quiet" aria-label={`Remove ${title}`} onClick={() => void removeBook(file).then(setLibrary, (error) => setProblem(String(error)))}>Remove</button>
              </li>
            ))}
          </ul>
          {library?.credits.map(([key, value]) => <p key={key} className="small">{value}</p>)}
          <div className="row">
            <button type="button" onClick={() => file.current?.click()} disabled={progress !== null}>Add books</button>
            <button type="button" className="quiet" onClick={() => void check()} disabled={isChecking || progress !== null}>{isChecking ? 'Checking…' : 'Check for updates'}</button>
            {entries.length > 0 && <button type="button" className="quiet" onClick={() => setEntries([])}>Clear conversation</button>}
          </div>
          <div role="status">
            {newer && (newer.length === 0 ? <p>Your books are up to date.</p> : (
              <>
                {wanted.length > 1 && <button type="button" disabled={progress !== null} onClick={() => void get(wanted)}>Get {wanted.length} books, {megabytes(wanted.reduce((sum, { size }) => sum + size, 0))}</button>}
                <ul>
                  {newer.map((book) => (
                    <li key={book.file}>
                      <span>{book.title}<br /><span className="small">{STATES[book.state]}, {megabytes(book.size)}</span></span>
                      <button type="button" className="quiet" aria-label={`Get ${book.title}`} disabled={progress !== null} onClick={() => void get([book])}>Get</button>
                    </li>
                  ))}
                </ul>
              </>
            ))}
          </div>
          <p className="small">Checking for updates asks GitHub for a list of books. Your questions stay on this phone.</p>
        </section>
      )}
      <input ref={file} type="file" multiple hidden onChange={(event) => { void pick([...(event.target.files ?? [])]); event.target.value = '' }} />
      {progress !== null && <progress value={progress} aria-label="Adding books" />}
      {problem && <p role="alert" className="problem">{problem}</p>}

      <main aria-live="polite">
        {entries.length === 0 && (
          <section className="welcome">
            <h2>Ask the ancient books</h2>
            <p>In English, Hindi or Tamil. Every answer is a verse with its source, and your questions never leave this phone.</p>
            {isEmpty && <button type="button" onClick={() => file.current?.click()} disabled={progress !== null}>Add books to begin</button>}
            <ul>{IDEAS.map((idea) => <li key={idea}><button type="button" className="idea" onClick={() => void ask(idea)}>{idea}</button></li>)}</ul>
          </section>
        )}
        {entries.map((entry, i) => (
          <article key={entry.id} ref={i === entries.length - 1 ? newest : null}>
            <p className="asked">{entry.text}</p>
            {entry.reply?.kind === 'error' ? <p role="alert" className="problem">{entry.reply.message}</p> : entry.reply && <Answer reply={entry.reply} language={language} onAsk={ask} onAdd={() => file.current?.click()} />}
          </article>
        ))}
      </main>

      <footer>
        {subject && <div className="row subject"><span>Looking in: {subject}</span><button type="button" className="quiet" onClick={() => void ask('All books')}>Use all books</button></div>}
        <div className="languages" role="group" aria-label="Show translations in">
          {LANGUAGES.map(({ id, label }) => <button key={id} type="button" aria-pressed={language === id} onClick={() => setLanguage(id)}>{label}</button>)}
        </div>
        {isTyping ? <form onSubmit={submit}>
          <button type="button" className="quiet" aria-label="Back to the choices" onClick={() => setIsTyping(false)}>←</button>
          <input autoFocus value={text} onChange={(event) => setText(event.target.value)} placeholder="Ask, or tell your board" aria-label="Your question" enterKeyHint="send" autoComplete="off" />
          <button type="submit" disabled={!text.trim()}>Ask</button>
        </form> : <div className="next">
          <div className="choices" role="group" aria-label="What to ask next" key={entries.at(-1)?.id}>
            {choices(entries.at(-1)).map(({ does, ask: question }) => <button key={question} type="button" className="quiet" onClick={() => void ask(question)}>{does}</button>)}
          </div>
          <button type="button" onClick={() => setIsTyping(true)}>Other</button>
        </div>}
      </footer>
    </div>
  )
}
