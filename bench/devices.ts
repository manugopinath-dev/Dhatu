/** Requests for machines, robots, a home and a computer: the tools, and patterns that make training sentences for them. */
import type { Tool } from '../src/index.ts'

export const DEVICES: Tool[] = [
  { name: 'water_field', root: 'sic', inputs: { where: ['adhikarana', 'sampradana', 'karma'], when: 'time' } },
  { name: 'lights_on', inputs: { where: ['adhikarana', 'karma'], when: 'time' } },
  { name: 'lights_off', inputs: { where: ['adhikarana', 'karma'], when: 'time' } },
  { name: 'call_help', inputs: { who: 'karma', to: ['sampradana', 'adhikarana'], when: 'time' } },
  { name: 'bring_item', root: 'ānī', inputs: { what: 'karma', from: ['apadana', 'adhikarana'], to: 'sampradana' } },
  { name: 'place_part', root: 'yuj', inputs: { what: 'karma', into: ['adhikarana', 'sampradana'] } },
  { name: 'stop_machine', root: 'stambh', inputs: { what: 'karma' } },
  { name: 'start_machine', root: 'ārabh', inputs: { what: 'karma', when: 'time' } },
  { name: 'open_gate', root: 'udghāṭ', inputs: { what: 'karma', for: 'sampradana' } },
  { name: 'close_gate', root: 'pidhā', inputs: { what: 'karma', when: 'time' } },
  { name: 'inspect_field', root: 'parīkṣ', inputs: { what: 'karma', for: 'sampradana' } },
  { name: 'set_temperature', root: 'sthāpay', inputs: { what: 'karma', to: ['sampradana', 'adhikarana'] } },
  { name: 'clean_area', root: 'mārjay', inputs: { what: ['karma', 'adhikarana'], with: 'karana', when: 'time' } },
  { name: 'click_item', root: 'spṛś', inputs: { what: ['karma', 'adhikarana'] } },
  { name: 'scroll_page', root: 'sṛp', inputs: { where: ['sampradana', 'karma'] } },
  { name: 'type_text', root: 'likh', inputs: { what: 'karma', into: ['adhikarana', 'sampradana'] } },
  { name: 'change_slide', inputs: { which: ['sampradana', 'karma'] } },
]

const LISTS: Record<string, string> = {
  please: '||||please |can you |could you |could you please |would you |i want you to |now |kindly |hey, |robot, |{name}, |computer, |would you kindly |i need you to |would you please |hey system, |when you have a moment, |okay, ',
  name: 'maria|alex|emily|david|arjun|priya|mike|assistant|google|alexa|leo',
  end: '|||||| please| now| right away|, thanks| for me| for me, please|, please| before {event}| after {event}| when you can| when you get a chance| as soon as possible| if you can| until {event}| so we can {begin|continue|leave|finish}| in the {area}| in the {area}| immediately| again',
  event: 'the next shift|lunch|the visit|the meeting|the rain starts|the inspection|the guests arrive|the next batch|i leave|you go|the night shift|the test|the audit',
  area: 'west wing|east block|main building|plant|packing area|north zone|basement|tool room|loading area|school|corner|new building|cold area|clinic|warehouse|second hall',
  for: '||| for {n} minutes| for an hour| for half an hour| for two hours| at {n} am| tonight| tomorrow morning| at sunrise',
  when: '|||| at {n} pm| tonight| tomorrow| in ten minutes| every evening',
  n: '2|5|6|8|10|15|20|30|45|seven|nine|ten|twenty',
  field: 'north field|south field|field|rice field|wheat|corn rows|tomatoes|tomato beds|greenhouse|orchard|garden|vegetable garden|crops|plants|lawn|vineyard|banana plants|chilli plants|seedlings|coconut trees|paddy|lettuce|roses|flower beds|farm|herbs|strawberry patch',
  room: 'kitchen|bedroom|living room|hall|hallway|bathroom|garage|porch|dining room|study|office|kids room|nursery|garden|balcony|attic|basement|guest room|stairs|patio|lounge',
  lights: 'lights|light|lamp|lamps|{room} lights|{room} light|{room} lamp|bedside lamp|ceiling light|night light|christmas lights',
  who: 'nurse|doctor|ambulance|the nurse|a nurse|a doctor|the doctor|an ambulance|my daughter|my son|my wife|my husband|my brother|my sister|my family|dr rao|nurse priya|the caretaker|the hospital|the emergency services|paramedics|help|someone|my neighbour|my mother',
  care: 'my room|room {n}|the bedroom|the garden|the bathroom|bed {n}|my bed|the living room',
  thing: 'box|blue box|red box|parcel|package|crate|toolbox|pallet|bottle of water|water bottle|spare battery|tape|labels|gloves|box of screws|printer paper|helmet|medicine|laptop|carton of milk|trolley|bag of cement|bin of parts|order {n}|wrench|glass of water|towel',
  shelf: 'shelf {n}|aisle {n}|rack {n}|the storeroom|the warehouse|the top shelf|shelf B2|the back|the kitchen|zone C|dock {n}',
  person: 'me|ravi|anita|john|sarah|us|the driver|the packer|the customer|meera',
  spot: 'the packing table|the front desk|dock {n}|the loading bay|station {n}|the office|the truck|the counter|the assembly line|packing',
  part: 'part|gear|screw|bolt|nut|chip|circuit board|panel|lid|cap|motor|battery|metal plate|bearing|component|piece|widget|red cube|block|bottle|sensor|valve|bracket|tray|module',
  bin: 'tray|bin|box|left tray|right bin|red bin|holder|slot|case|crate|fixture|frame|rack|machine|container|housing|tray {n}|bin {n}|jig',
  machine: 'conveyor|conveyor belt|belt|press|motor|machine|robot|robot arm|saw|line {n}|production line|pump|drill|lathe|mixer|packaging line|cutter|hydraulic press|compressor|crane|fan|machine {n}|conveyor {n}|assembly line|engine|generator|furnace|dryer|spindle|bottling line',
  gate: 'gate|front gate|main gate|back gate|side gate|garage|garage door|front door|main door|barrier|parking barrier|gate {n}|door|loading dock door|entrance|back door|shutter',
  guest: 'ravi|anita|the delivery van|the courier|the milk van|the school bus|the truck|the guests|my brother|the ambulance|the electrician|the car|the visitors|mr thomas|the taxi|the plumber|a delivery|dad',
  land: 'north field|south field|field|crops|wheat field|orchard|vineyard|roof|barn roof|fence|east fence|solar panels|corn|rice field|greenhouse roof|plantation|farm|boundary|river bank|paddy field|warehouse roof',
  sign: 'pests|damage|weeds|leaks|disease|dry spots|cracks|water stress|intruders|storm damage|broken panels|insects',
  fridge: 'fridge|vaccine fridge|freezer|cold room|cold storage|vaccine freezer|lab fridge|incubator|medicine fridge|refrigerator|cooler|blood bank fridge|fridge {n}',
  deg: '2|3|4|5|6|8|minus 10|minus 20|minus 70|-18|four|five|37|-20',
  unit: ' degrees| degrees| degrees celsius|°C| °C|| celsius',
  ward: 'ward {n}|room {n}|the corridor|the lobby|the operating theatre|the icu|the waiting room|the emergency room|the children\'s ward|the hallway|the reception|the toilets|the lab|the second floor|the lift|the maternity ward|the pharmacy|bay {n}|the canteen',
  with: '|||| with disinfectant| with bleach| with soap| with hot water| with uv light| with a dry mop',
  button: 'submit|login|save|cancel|send|search|play|next|ok|download|buy now|checkout|subscribe|sign in|close|start|reply|confirm|print|delete|upload',
  icon: '{button} button|{button} button|{button}|{button} link|settings icon|first link|second link|blue button|menu|file menu|contact link|checkbox|cart icon|logo|first result|profile picture|red button|trash icon|chrome icon|pricing tab|image|folder|documents folder|desktop icon|third photo',
  words: 'hello world|hello|good morning|my name|manu|john smith|best coffee in kochi|42|yes|thank you|weather in delhi|new york|see you tomorrow|my address|the date|the invoice number|test|total sales|i will be late|cheap flights to goa',
  box: 'search box|search bar|name field|email field|message box|chat|address bar|first cell|cell B{n}|title|notes|comment box|form|city field|subject line|document|password field|phone number field|text box|coupon box',
  slide: 'next slide|previous slide|last slide|first slide|slide {n}|next page of the deck|slide before|title slide|slide number {n}',
}

const PATTERNS: Record<string, string> = {
  water_field: `{please}{water|irrigate|sprinkle water on|spray|give water to} the {field}{for}{end}
{please}{start|begin} {watering|irrigating|the irrigation in|the irrigation for|the sprinklers in|irrigation on|the drip line in} the {field}{for}{end}
{please}turn on the {sprinklers|sprinkler|irrigation|water|drip line|drip irrigation|water pump|hose|water valve} {in|for|on} the {field}{for}{end}
{please}{run|activate|switch on|open} the {sprinklers|irrigation|drip|water valve|water pump} {in|for|on} the {field}{for}
the {field} {is|are|look|looks} {dry|thirsty}, water {it|them}{for}
the {field} {need|needs} water{for}{end}
{please}water the {field} with {{n} litres|the drip line|the sprinkler}
{give the {field} some water|the soil is dry, start the sprinklers|water everything in the {field}}{end}
i {need|want} the {field} {watered|irrigated|sprinkled}{for}{end}
{please}{schedule|start|set up|run} {a watering run|the watering|the irrigation cycle|the misting system|the sprinkler system} for the {field}{for}{end}`,
  lights_on: `{please}turn on the {lights}{when}{end}
{please}turn the {lights} on{when}{end}
{please}switch on the {lights}{when}{end}
{please}switch the {lights} on{end}
{please}turn on the {lights} in the {room}{end}
{please}{light up|brighten} the {room}{end}
{please}{activate|enable|power up|put on} the {lights}{when}
{it's too dark in the {room}|it is dark in the {room}|i need light in the {room}|i can't see anything in the {room}|{lights} on|{room} lights on|give me some light in the {room}|let there be light}{end}
i {need|want} the {lights} {on|turned on|switched on}{end}
{please}make the {room} {bright|brighter}{end}`,
  lights_off: `{please}turn off the {lights}{when}{end}
{please}turn the {lights} off{when}{end}
{please}switch off the {lights}{when}{end}
{please}switch the {lights} off{end}
{please}turn off {the|all the|every} {light|lights} in the {room}{when}{end}
{please}{shut off|kill|deactivate|disable|cut|put out|shut down} the {lights}{end}
{{lights} off|{room} lights off|lights out|make the {room} dark|it's too bright in the {room}, turn the lights off|no more light in the {room}}{end}
i {need|want} the {lights} {off|turned off|switched off}{end}`,
  call_help: `{please}{call|phone|ring|contact|get|alert} {who}{end}
{please}{call|send|get|bring} {a nurse|the nurse|a doctor|the doctor|an ambulance|someone|help} to {care}{end}
i need {a nurse|a doctor|an ambulance|help|medical help}{| in {care}| now| quickly}
{help me, i fell|i have fallen|i fell down in {care}|i feel dizzy, call {who}|i can't breathe, call {who}|my chest hurts, get {who}|emergency, call {who}}
{please}{tell|ask} {who} to come{| to {care}| here| quickly}
{please}{let {who} know i need help|dial {who}|dial the emergency number|give {who} a call|make a call to {who}}
{please}{call|phone|contact|get in touch with|reach} {who} and {tell|ask} them {i am fine|to come|i fell|to call me back|i need my medicine|to visit me}{end}
{i need to|i want to|i would like to|let me} {speak|talk} {with|to} {who}{end}
i {feel faint|have chest pain|am having trouble breathing|think i broke my hip|am bleeding|hurt my back|feel very ill}, {please |}{call {who}|send {who}|get {who}}{end}
{please}{arrange for|request|ask for|send for} {who} to {come|visit me|check my blood pressure|help me|see me today}{end}
{please}{connect me to|put me through to|get me} {who}{end}`,
  bring_item: `{please}{bring|get|fetch|carry|deliver} {me|us} the {thing}{end}
{please}{bring|fetch|get|take|carry|move|deliver} the {thing} from {shelf}{end}
{please}{bring|take|carry|move|deliver} the {thing} from {shelf} to {spot}{end}
{please}{bring|take|carry|move|deliver|send} {the|a|that} {thing} to {spot}{end}
{please}{pick up|grab|collect|retrieve|fetch} the {thing} {from|on} {shelf}{end}
{please}{pick up|grab|collect|retrieve|fetch|take} the {thing} {from|on} {shelf} and {bring it to {spot}|take it to {spot}|give it to {person}|hand it to {person}|drop it at {spot}}
{please}{give|hand|bring} {person} the {thing}{| from {shelf}}
{i need the {thing} from {shelf}|where is my {thing}, bring it|we are out of {thing}, get more from {shelf}}
i {need|want} the {thing} {brought|taken|delivered|moved} to {spot}{end}
{please}{fetch|bring|take|carry|move|deliver|retrieve} the {thing} from {shelf} and {place|put|leave|set} it {at|by|in|on} {spot}{end}`,
  place_part: `{please}{put|place|insert|drop|set|load|fit|lay|deposit|slide|push} the {part} {in|into|on|onto|inside} the {bin}{end}
{please}{put|place|insert|fit|mount|attach|screw|install} the {part} {in|into|on|onto|to} the {bin}{end}
{please}{put|place} {part} {n} {in|into|on} the {bin}{end}
{please}{pick up the {part} and {put|place|drop} it {in|into|on} the {bin}|move the {part} into the {bin}|stack the {part} on the {bin}}{end}
i {need|want} the {part} {placed|put|fitted|inserted} {in|into|on|onto} the {bin}{end}
{please}{position|align|attach|add|guide|seat|press} the {part} {in|into|on|onto} the {bin}{end}`,
  stop_machine: `{please}{stop|halt|pause|freeze} the {machine}{end}
{please}{stop|halt|shut down|power down|shut off|turn off|switch off} the {machine}{end}
{please}{bring the {machine} to a stop|cut the power to the {machine}|kill the {machine}|hit the emergency stop on the {machine}|stop everything|stop all machines|make the {machine} stop}{end}
{emergency stop|stop now|stop the {machine}, someone is too close|something is stuck, stop the {machine}|turn the {machine} off|shut the {machine} down|stop, stop the {machine}}{end}
{we|i} {need|want} the {machine} {stopped|shut down|turned off|halted|to stop}{end}
{please}{cease|end|terminate|interrupt|deactivate|disable|stop} the {machine|operation of the {machine}}{end}`,
  start_machine: `{please}{start|restart|run|resume|reboot|start up|fire up|power up|begin} the {machine}{end}
{please}{turn on|switch on|activate|engage|launch|boot up} the {machine}{end}
{please}{turn the {machine} on|switch the {machine} on|start the {machine} again|get the {machine} running|get the {machine} going again|bring the {machine} back online|bring the {machine} back up|set the {machine} running}{end}
{start the {machine} at {n} am|the {machine} is clear, start it|everyone is clear, restart the {machine}}
{we|i} {need|want} the {machine} {started|running|turned on|restarted|online}{end}
{please}{initiate|begin|start} the {start-up|startup sequence|warm-up|start sequence|restart} {of|for} the {machine}{end}
{please}get the {machine} up and running{end}`,
  open_gate: `{please}{open|unlock|raise|lift} the {gate}{end}
{please}{open|unlock|raise} the {gate} for {guest}{end}
{please}let {guest} {in|through|in through the {gate}|into the garage|through the {gate}}{end}
{please}{open up the {gate}|open the {gate} to {guest}|swing the {gate} open|roll up the {gate}|slide the {gate} open|buzz {guest} in}{end}
{{guest} is here, open the {gate}|{guest} is waiting at the {gate}, let them in|{guest} is outside, open up}
{i need|we need|may i have|can we have|i would like} the {gate} {opened|open|unlocked} for {guest}{end}
{can|could|may} the {gate} be {opened|unlocked} for {guest}{end}
{please}{allow|give|grant} {{guest} {in|through the {gate}|to enter}|access to the {gate} for {guest}|entry through the {gate} to {guest}}{end}`,
  close_gate: `{please}{close|shut|lock|secure|bolt|latch|seal} the {gate}{when}{end}
{please}{lock up the {gate}|pull the {gate} shut|make sure the {gate} is {locked|closed|shut}|close the {gate} behind {guest}|lower the {gate}|roll down the {gate}|lock all the doors|close and lock the {gate}}{when}{end}
{{guest} has left, close the {gate}|keep the {gate} closed|the {gate} is open, please close it}
{i need|we need|i want} the {gate} {closed|shut|locked}{end}
{please}{make sure|ensure|check that} the {gate} is {locked|closed|shut}{end}
{can|could} the {gate} be {closed|locked}{end}`,
  inspect_field: `{please}{inspect|scan|survey|examine|patrol|monitor|check|look over|map|photograph} the {land}{end}
{please}{inspect|scan|survey|examine|check|search} the {land} for {sign}{end}
{please}{send|launch|fly|deploy} {the|a} drone {over|to|around|above} the {land}{| and look for {sign}| to check for {sign}| to look for {sign}}{end}
{please}{fly over the {land}|take pictures of the {land} from above|do a survey of the {land}|run a scan of the {land}|start a scan of the {land}|have the drone check the {land}|look for {sign} in the {land}|find {sign} in the {land}}{end}
{we need|i need|i want} {the|a} drone to {fly over|check|map|look over|scan|inspect} the {land}{| for {sign}}{end}
{please}{do|make|run} a drone {pass|flyover|sweep|scan|flight} {over|of} the {land}{| to spot {sign}| to see if there are {sign}}{end}
{can|could} the drone {check|scan|fly over|look at} the {land}{| for {sign}}{end}`,
  set_temperature: `{please}{set|change|adjust|turn|bring} the {fridge} to {deg}{unit}{end}
{please}{set|change|adjust|lower|raise|drop} the {temperature of the {fridge}|{fridge} temperature|temperature in the {fridge}} to {deg}{unit}{end}
{please}{keep|hold|maintain|put|set|make} the {fridge} at {deg}{unit}{end}
{please}{make the {fridge} {deg}{unit}|cool the {fridge} to {deg}{unit}|turn the {fridge} down to {deg}{unit}|set the temperature to {deg}{unit}|make the {fridge} colder|turn down the {fridge}|warm the {fridge} to {deg}{unit}}{end}
{the {fridge} should be at {deg}{unit}|the vaccines need {deg}{unit}, set the {fridge}}
{we need|i need|i want|i would like} the {fridge} {at|to be at|set to|cooled to|kept at} {deg}{unit}{end}
{please}{set|keep|make|get|adjust} the {fridge} in the {area} {to|at|stay at} {deg}{unit}{end}`,
  clean_area: `{please}{clean|mop|sweep|wash|disinfect|scrub|sanitize|wipe down|wipe|vacuum} {ward}{with}{when}{end}
{please}{clean|mop|sweep|wash|disinfect|scrub|sanitize|wipe|vacuum} the floor {in|of} {ward}{with}{when}{end}
{please}{start|begin} {cleaning|mopping|disinfecting} {ward}{with}{end}
{please}{give {ward} a {clean|quick mop|deep clean|wipe}|do a deep clean of {ward}|make {ward} spotless|clean up the {spill|mess} in {ward}|clean up {ward}}{when}{end}
{there is a spill in {ward}, clean it|someone spilled coffee in {ward}, mop it up|{ward} is dirty, clean it}
{we need|i need|i want|i would like} {ward} {cleaned|mopped|swept|disinfected|sanitized}{with}{end}
{please}{make sure|ensure} {ward} is {cleaned|clean|disinfected|swept|mopped|wiped down}{end}
{please}{clean|wipe|disinfect|sanitize|vacuum|tidy up} the {beds|door handles|carpet|windows|tables|carts|equipment|chairs} in {ward}{end}`,
  click_item: `{please}{click|tap|press|hit|select|push} the {icon}{end}
{please}{click|tap|press} on the {icon}{end}
{please}{click|press|hit|tap} {button}{end}
{please}{double click|double-click|right click|right-click|left click} {|on }the {icon}{end}
{please}{choose the {icon}|follow the {icon}|push the {button} button|give the {icon} a click|click on {button}|move the mouse to the {icon} and click}{end}
{please}{click|press|tap|hit|select|open} the {icon} {at the top|in the corner|in the footer|on the left|in the menu|next to the name|on the page|at the bottom}{end}
i {need|want} you to {click|press|tap} the {icon}{end}`,
  scroll_page: `{please}scroll {down|up}{| a bit| a little| more| slowly| further| again| one page| two pages| {n} lines}{end}
{please}scroll {to|down to|up to|back to} the {top|bottom|end|start|footer|comments|header|next section|contact section|pricing section|middle}{| of the page| of the article| of the document}{end}
{please}{go|move|jump|take me|get me|bring me} {to|back to|back up to|down to} the {top|bottom|end|start} of {the page|this page|the article|the list|the document|the website}{end}
{please}{move the page {down|up}|page {down|up}|go {down|up} a {bit|little|page}|show me the {bottom|top|rest} of the page|scroll the page {down|up}|scroll the list {down|up}|keep scrolling|go to the {top|bottom}|back to the top|go further down}{end}
i {need|want} {the page to scroll|to scroll|you to scroll} {down|up}{end}
{please}{move|shift|push} the {page|screen|view} {down|up}{| a few lines| to the {top|bottom|next section|contacts}}{end}
{please}scroll {down|up} {until you see|until you reach|to} the {footer|header|comments|next heading|pictures|line {n}|form}{end}`,
  type_text: `{please}{type|enter|write|put|fill in|key in} {words} {in|into} the {box}{end}
{please}{type|write} {words}{end}
{please}{type|enter|write} the words {words} {in|into} the {box}{end}
{please}{fill {words} into the {box}|fill the {box} with {words}|fill in the {box} with {words}|paste {words} into the {box}|input {words} in the {box}|write {words} in the {box}|enter {words} as the {name|title|city|subject}|search for {words} in the {box}|add {words} to the {box}}{end}
{please}{type|enter|put|insert|write} "{words}" {in|into} the {box} on the {form|page|left}{end}
i {need|want} {words} {typed|entered|written} in the {box}{end}`,
  change_slide: `{please}{go|move|jump|switch|skip|advance} to the {slide}{end}
{please}{go|move|jump|switch|skip|take me|go back} to slide {n}{end}
{please}{show|show me|open|bring up|display|give me} the {slide}{end}
{please}{next slide|previous slide|slide {n}|next slide|go one slide back|go back a slide|back one slide|go forward one slide|advance the slide|advance the presentation|next one in the deck|start the slideshow|skip this slide|one slide forward|flip to the next slide}{end}
{please}{show|open|bring up|display} {the {slide}|slide {n}|the following slide}{end}
i {need|want} {the {slide}|to see the {slide}|to see slide {n}|to go to slide {n}}{end}`,
  other: `{please}{raise|lower|turn up|turn down|turn off|mute|increase|set} the {volume|music|sound|speakers|radio|tv|brightness|podcast}{end}
{raise|lower} volume
{please}{open|start|stop|play|close} {spotify|my playlist|the song|the podcast|the music|the news|a game|my calendar|my email}{end}
{hey, |{name}, |robot, |well, |okay, }{i already {fixed|cleaned|opened|closed|stopped|called|moved|typed|watered} {it|that}|i am {going home|reading|waiting|back}|you did well|that looks good}{ before {event}| for me| in the {area}| right away|}
i {need|want|would like} {a coffee|a break|to sleep|a holiday|to know the weather|to hear some music|a new phone}{end}
is the {gate} {open|closed|locked}
{are|why are} the {lights} {on|off}
{who|when did someone} {opened|closed|locked|left open} the {gate}
how {warm|cold} is the {fridge}
what is the temperature {of|in} the {fridge}
{is|are} the {field} {wet|dry} enough
when was the {field} last watered
who watered the {field} {yesterday|today|this morning}
why did the {machine} stop
{is the {machine} running|how fast is the {machine}|how old is the {machine}|who started the {machine}|what does the {machine} do|is the {machine} safe}
did {anyone|someone|the robot} clean {ward}{| today| yesterday}
who cleaned {ward}{| yesterday}
{where is|who took|how much is|how heavy is|do we have} the {thing}
the {thing} {is|was} {heavy|on {shelf}|late|broken|already here|lost}
what does the {icon} do
{is there a|where is the|why is there no} {icon}{| on this page}
{what is on|what does|who made} the {slide}{| say}
how long is {this page|this article|the document|the presentation}
{is {who} here|when is {who} coming|who is my doctor|did {who} call|is {who} busy today|what time does {who} arrive}
the {gate} {was|is} {open|closed|broken|stuck|very old|noisy}{| again| yesterday}
the {machine} {stopped|started|broke down|made a noise|runs well|is loud|was repaired}{| yesterday| again| this morning}
i {opened|closed|locked|painted|fixed} the {gate} {yesterday|already|this morning}
i already {watered|cleaned|checked|scanned} {the {field}|{ward}|the {land}}
the {lights} {were|was|look|flickered|broke} {nice|last night|again|yesterday}
{the {field} look healthy|the {land} belongs to {guest}|how big is the {land}|how many {sign} are there|did the drone find {sign}|what is a drone|are there {sign} in the {land}}
the {part} {is|was} {missing|too big|broken|in the {bin}|made of steel}
{how many {part}s are in the {bin}|what is in the {bin}|which {part} fits the {bin}}
{ward} {is|was|looks} {clean|quiet|full|busy|empty}{| today}
{i clicked the {icon} and nothing happened|i typed {words} already|he scrolled past it|she wrote {words} on the wall|nice font on the {slide}|the presentation went well|the page is slow}
{good morning|how are you|thank you|well done|that was great|what can you do|who are you|tell me a joke|what time is it|i like robots|the weather is lovely|never mind|okay|hello|see you later|you are funny|i am hungry|it was a long day|what a beautiful day|do you like music}`,
}

/** The same numbers every time, so everyone gets the same skill. */
function dice(seed: number) {
  return (sides: number) => {
    seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff
    return (seed >> 8) % sides
  }
}

/** Replaces the innermost {list} or {a|b} with one of its choices until none is left. */
function fill(pattern: string, roll: (sides: number) => number): string {
  let text = pattern
  while (/\{[^{}]*\}/.test(text)) {
    text = text.replace(/\{([^{}]*)\}/, (_, inside: string) => {
      const choices = (LISTS[inside] ?? inside).split('|')
      return choices[roll(choices.length)]!
    })
  }
  return text.replace(/\s+/g, ' ').trim()
}

/** `count` different sentences for each tool, and more for `other`. */
export function makeSentences(count: number, seed = 7): Record<string, string[]> {
  const roll = dice(seed)
  return Object.fromEntries(Object.entries(PATTERNS).map(([name, lines]) => {
    const patterns = lines.split('\n')
    const sentences = new Set<string>()
    const wanted = name === 'other' ? count * 6 : count
    for (let i = 0; sentences.size < wanted && i < wanted * 20; i++) sentences.add(fill(patterns[i % patterns.length]!, roll))
    return [name, [...sentences]]
  }))
}
