/**
 * Makes `villages.deflate` from GeoNames: unzip https://download.geonames.org/export/dump/IN.zip, unpack the npm package
 * of `make-towns.ts` for the names of states and districts, and run `node make-villages.ts path/to/IN.txt path/to/package`.
 *
 * Inside is plain text: "=state, tab, district", then the villages of that district as "name, tab, north, tab, east".
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { deflateRawSync } from 'node:zlib'

type Village = { name: string; state: string; district: string; north: number; east: number }

const [from, names] = process.argv.slice(2)
if (!from || !names) throw new Error('Say where IN.txt and the unpacked package are.')
const plain = (name: string) => name.normalize('NFD').replace(/\p{M}/gu, '').trim()
const areas = (file: string) => new Map((JSON.parse(readFileSync(join(names, file), 'utf8')) as { code: string; name: string }[]).map(({ code, name }) => [code, plain(name).replace(/^District /, '')]))
const [states, districts] = [areas('admin1.json'), areas('admin2.json')]
/** They would be read as a part of the sentence. */
const WORDS = new Set(['in', 'at', 'from', 'near', 'of', 'born', 'village'])

const all: Village[] = []
for (const line of readFileSync(from, 'utf8').split('\n')) {
  const [, name, , , lat, lng, kind, , , , admin1, admin2] = line.split('\t')
  const state = states.get(`IN.${admin1}`)
  if (kind !== 'P' || !state) continue
  const typed = plain(name!)
  if (!/^[A-Za-z][A-Za-z .'-]*$/.test(typed) || WORDS.has(typed.toLowerCase())) continue
  all.push({ name: typed, state, district: districts.get(`IN.${admin1}.${admin2}`) ?? '', north: Math.round(Number(lat) * 60), east: Math.round(Number(lng) * 60) })
}
// A village without a district gets the one of its nearest neighbour in the state.
const byState = Map.groupBy(all.filter(({ district }) => district), ({ state }) => state)
let guessed = 0
for (const village of all.filter(({ district }) => !district)) {
  let best = Infinity
  for (const near of byState.get(village.state) ?? []) {
    const far = (near.north - village.north) ** 2 + (near.east - village.east) ** 2
    if (far < best) [best, village.district] = [far, near.district]
  }
  guessed++
}

const compare = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0)
const middle = (list: number[]) => list.sort((a, b) => a - b)[Math.floor(list.length / 2)]!
let count = 0
let text = '# Villages of India from GeoNames (geonames.org), CC BY 4.0, https://creativecommons.org/licenses/by/4.0/. Shortened and rounded by make-villages.ts.\n'
for (const [area, villages] of [...Map.groupBy(all, ({ state, district }) => `${state}\t${district}`)].sort(([a], [b]) => compare(a, b))) {
  text += `=${area}\n`
  // Several villages of one name in a district become one, in the middle of them. The district is small enough for that.
  for (const [name, same] of [...Map.groupBy(villages, ({ name }) => name)].sort(([a], [b]) => compare(a, b))) {
    text += `${name}\t${middle(same.map(({ north }) => north))}\t${middle(same.map(({ east }) => east))}\n`
    count++
  }
}
const packed = deflateRawSync(text, { level: 9 })
writeFileSync(new URL('villages.deflate', import.meta.url), packed)
console.log(`${count} names from ${all.length} villages, ${guessed} with the district of a neighbour, ${(text.length / 1e6).toFixed(1)} MB, packed ${(packed.length / 1e6).toFixed(1)} MB`)
