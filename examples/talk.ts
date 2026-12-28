/** Run: node examples/talk.ts */
import { createInterface } from 'node:readline/promises'
import { learn, talk } from '../src/index.ts'

const contacts = ['Meera Nair', 'Meera Das', 'Asha Rao']

const skill = learn(
  [
    { name: 'send_email', root: 'preṣ', inputs: { to: 'sampradana', what: 'karma', when: 'time' } },
    { name: 'play_music', root: 'vāday', inputs: { what: 'karma' } },
  ],
  {
    tools: {
      send_email: ['email the report to asha', 'send a mail to my boss', 'write to the team', 'send the invoice to priya'],
      play_music: ['play some jazz', 'put on my workout songs', 'play the new album', 'play a song'],
    },
    other: ['what is the time', 'how tall is everest', 'tell me a joke', 'who won the match'],
  },
)

const conversation = talk(skill, { needs: { send_email: ['to', 'what'] } })
const screen = createInterface({ input: process.stdin, output: process.stdout })

while (true) {
  let turn = conversation.say(await screen.question('> '))

  // A doubt in the middle of the work: two people have this name.
  const { to } = turn.inputs
  const people = to ? contacts.filter((name) => name.toLowerCase().includes(to.toLowerCase())) : []
  if (turn.action === 'call' && people.length > 1) turn = conversation.ask(turn, 'to', `Which one: ${people.join(' or ')}?`)

  if (turn.action === 'ask') console.log(turn.question)
  else if (turn.action === 'call') console.log(`Calling ${turn.tool} with`, turn.inputs)
  else console.log(turn.action === 'stop' ? 'Okay, I will leave it.' : 'No tool fits.')
}
