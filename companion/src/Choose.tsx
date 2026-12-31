import { useEffect, useState } from 'react'
import { townsOf, type Form, type Towns } from './api.ts'

const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December']
const FIRST_YEAR = 1900
const two = (number: number) => String(number).padStart(2, '0')
const count = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => from + i)

/** Asks for a date, a time and a town with lists, so that nobody has to type them. */
export function Choose({ form, onAsk }: { form: Form; onAsk: (text: string) => void }) {
  const [year, setYear] = useState(form.date ? String(form.date[0]) : '')
  const [month, setMonth] = useState(form.date ? String(form.date[1]) : '')
  const [day, setDay] = useState(form.date ? String(form.date[2]) : '')
  const [hour, setHour] = useState(form.time === null ? '' : String(Math.floor(form.time / 60)))
  const [minute, setMinute] = useState(form.time === null ? '0' : String(form.time % 60))
  const [state, setState] = useState(form.place?.[0] ?? '')
  const [town, setTown] = useState(form.place?.[1] ?? '')
  const [towns, setTowns] = useState<Towns | null>(null)

  useEffect(() => {
    let isOld = false
    setTowns(null)
    if (state) void townsOf(state).then((found) => { if (!isOld) setTowns(found) })
    return () => { isOld = true }
  }, [state])

  const years = count(FIRST_YEAR, new Date().getFullYear()).reverse()
  // A question can have a year that isn't in the list.
  if (form.date && !years.includes(form.date[0])) years.push(form.date[0])
  // Without a year, 29 February stays possible.
  const days = month ? new Date(Number(year) || 2000, Number(month), 0).getDate() : 31
  const isDate = year && month && day && Number(day) <= days
  const isReady = isDate && (hour || !form.needs.includes('time')) && (town || (!state && !form.needs.includes('place')))
  const unsure = (need: string) => (form.needs.includes(need) ? 'Choose' : 'Not sure')
  const clock = (value: number) => `${(value + 11) % 12 + 1} ${value < 12 ? 'am' : 'pm'}`

  const send = () => {
    const at = Number(hour)
    const time = hour && `${(at + 11) % 12 + 1}:${two(Number(minute))} ${at < 12 ? 'am' : 'pm'}`
    onAsk(`${form.does}: ${[`${day} ${MONTHS[Number(month) - 1]} ${year}`, time, town && `${town}, ${state}`].filter(Boolean).join(', ')}`)
  }

  return (
    <div className="choose">
      <div role="group" aria-label="Date">
        <Pick label="Day" value={Number(day) <= days ? day : ''} onPick={setDay} empty="Day" options={count(1, days).map((n) => [String(n), String(n)])} />
        <Pick label="Month" value={month} onPick={setMonth} empty="Month" options={MONTHS.map((name, i) => [String(i + 1), name])} />
        <Pick label="Year" value={year} onPick={setYear} empty="Year" options={years.map((n) => [String(n), String(n)])} />
      </div>
      {form.takes.includes('time') && (
        <div role="group" aria-label="Time">
          <Pick label="Hour" value={hour} onPick={setHour} empty={unsure('time')} options={count(0, 23).map((n) => [String(n), clock(n)])} />
          {hour && <Pick label="Minute" value={minute} onPick={setMinute} options={count(0, 59).map((n) => [String(n), two(n)])} />}
        </div>
      )}
      {form.takes.includes('place') && (
        <>
          <Pick label="State" value={state} onPick={(next) => { setState(next); setTown('') }} empty={unsure('place')} options={form.states.map((name) => [name, name])} />
          {state && (
            <label>
              <span className="small">Town, or the nearest one</span>
              <select value={towns ? town : ''} disabled={!towns} onChange={(event) => setTown(event.target.value)}>
                <option value="">Choose</option>
                {towns && towns.large.length > 0 && <optgroup label="Large cities">{towns.large.map((name) => <option key={name}>{name}</option>)}</optgroup>}
                {towns && <optgroup label="All towns">{towns.all.filter((name) => !towns.large.includes(name)).map((name) => <option key={name}>{name}</option>)}</optgroup>}
              </select>
            </label>
          )}
        </>
      )}
      <button type="button" disabled={!isReady} onClick={send}>Show the answer</button>
    </div>
  )
}

function Pick({ label, value, onPick, empty, options }: { label: string; value: string; onPick: (value: string) => void; empty?: string; options: [string, string][] }) {
  return (
    <label>
      <span className="small">{label}</span>
      <select value={value} onChange={(event) => onPick(event.target.value)}>
        {empty && <option value="">{empty}</option>}
        {options.map(([id, name]) => <option key={id} value={id}>{name}</option>)}
      </select>
    </label>
  )
}
