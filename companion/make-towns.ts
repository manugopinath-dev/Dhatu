/**
 * Makes `towns.tsv` from GeoNames: `npm pack cities.json@1.1.67`, unpack it, and run
 * `node make-towns.ts path/to/package`. That package has the places of GeoNames with about 1,000 people or more.
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

type City = { name: string; lat: string; lng: string; country: string; admin1: string; admin2: string }
type Area = { code: string; name: string }

const from = process.argv[2]
if (!from) throw new Error('Say where the unpacked package is.')
const read = <T,>(file: string) => JSON.parse(readFileSync(join(from, file), 'utf8')) as T
const names = (file: string) => new Map(read<Area[]>(file).map(({ code, name }) => [code, plain(name).replace(/^District /, '')]))
/** Bālāsore becomes Balasore. */
const plain = (name: string) => name.normalize('NFD').replace(/\p{M}/gu, '').trim()
const RENAMED: Record<string, string> = { Panjim: 'Panaji' }

const states = names('admin1.json')
const districts = names('admin2.json')
const towns = read<City[]>('cities.json')
  .filter(({ country }) => country === 'IN')
  .map(({ name, lat, lng, admin1, admin2 }) => ({
    name: RENAMED[plain(name)] ?? plain(name),
    state: states.get(`IN.${admin1}`) ?? '',
    district: districts.get(`IN.${admin1}.${admin2}`) ?? '',
    north: Math.round(Number(lat) * 60),
    east: Math.round(Number(lng) * 60),
  }))
  // A number in a name would look like a date, and a few names are damaged or not in Latin letters.
  .filter(({ name, state }) => state && /^[A-Za-z][A-Za-z .'-]*$/.test(name))

const count = new Map<string, number>()
for (const { name, state } of towns) count.set(`${name}\t${state}`, (count.get(`${name}\t${state}`) ?? 0) + 1)
const lines = new Map<string, string>()
for (const { name, state, district, north, east } of towns) {
  // The district only stands where a state has the name more than once.
  const key = [state, name, count.get(`${name}\t${state}`)! > 1 ? district : ''].join('\t')
  if (!lines.has(key)) lines.set(key, `${key}\t${north}\t${east}`)
}
const sorted = [...lines.values()].sort((a, b) => (a < b ? -1 : 1))
writeFileSync(new URL('towns.tsv', import.meta.url), `# Towns of India from GeoNames (geonames.org), CC BY 4.0, https://creativecommons.org/licenses/by/4.0/. Shortened and rounded by make-towns.ts.\n${sorted.join('\n')}\n`)
console.log(`${sorted.length} towns, ${towns.length - sorted.length} left out because the district has the name twice`)
