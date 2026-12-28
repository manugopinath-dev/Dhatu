/*
  A water pump that asks back, on an ESP32: type a sentence in the Serial Monitor. When something is missing or
  unclear, it asks, waits for your answer, and goes on. It learns on the chip when it starts, without Wi-Fi.

  Put dhatu.h, dhatu_talk.h and dhatu_tables.h from the folder above next to this file.
*/
#include "dhatu_talk.h"

// Relays: the pump, and a valve for each field. An LED with a 220 ohm resistor to GND shows it too.
const int PUMP = 2, VALVES[] = {4, 5};
const char *const FIELDS[] = {"north", "south"};

enum Tool { NOTHING = -1, START, STOP_PUMP, TOOLS };
const char *const NAMES[] = {"start the pump", "stop the pump"};
struct Example { int tool; const char *text; };
const Example EXAMPLES[] = {
  {START, "start the pump"}, {START, "turn on the pump"}, {START, "water the field"}, {START, "water the north field for 5 minutes"},
  {START, "give the plants some water"}, {START, "run the pump in the south"}, {START, "irrigate the field"}, {START, "the tomatoes look dry"},
  {STOP_PUMP, "stop the pump"}, {STOP_PUMP, "turn off the pump"}, {STOP_PUMP, "switch the water off"}, {STOP_PUMP, "no more water"},
  {STOP_PUMP, "shut the pump down"}, {STOP_PUMP, "that is enough water"}, {STOP_PUMP, "stop watering"}, {STOP_PUMP, "the field is wet now"},
  {NOTHING, "what is the time"}, {NOTHING, "tell me a joke"}, {NOTHING, "how are you"}, {NOTHING, "play some music"},
  {NOTHING, "call my brother"}, {NOTHING, "the soil is red"}, {NOTHING, "is it raining"}, {NOTHING, "good morning"},
};

const size_t MEMORY = 80 * 1024;
dhatu::Brain brain;
dhatu::Talk talk(brain, NAMES);
String line;
uint32_t stopAt = 0;

// Put your own level sensor here.
int minutesInTank() { return 20; }

void pump(bool isOn, int field) {
  for (int i = 0; i < 2; i++) digitalWrite(VALVES[i], isOn && i == field);
  digitalWrite(PUMP, isOn);
}

void answer(const char *text) {
  dhatu::Turn turn = talk.say(text);
  // A doubt in the middle of the work: there is less water than this needs.
  if (turn.action == dhatu::CALL && turn.tool == START && talk.value(1) > minutesInTank())
    turn = talk.ask(1, "The tank has water for 20 minutes. How long shall I run?");

  if (turn.action == dhatu::ASK) {
    Serial.println(turn.question);
  } else if (turn.action == dhatu::STOP) {
    Serial.println("Okay, I will leave it.");
  } else if (turn.action == dhatu::NONE) {
    Serial.println("That is not about the pump.");
  } else if (turn.tool == START) {
    int field = talk.value(0), minutes = talk.value(1);
    pump(true, field);
    stopAt = millis() + minutes * 60000UL;
    Serial.printf("Watering the %s field for %d minutes.\n", FIELDS[field], minutes);
  } else {
    pump(false, 0);
    stopAt = 0;
    Serial.println("The pump is off.");
  }
}

void setup() {
  Serial.begin(115200);
  delay(1000);
  pinMode(PUMP, OUTPUT);
  for (int pin : VALVES) pinMode(pin, OUTPUT);

  brain.begin(malloc(MEMORY), MEMORY, TOOLS);
  for (const Example &e : EXAMPLES) brain.example(e.text, e.tool);
  if (!brain.learn()) {
    Serial.println("There is not enough memory for these examples.");
    while (true) delay(1000);
  }
  talk.needChoice(START, "Which field, north or south?", "north|south");
  talk.needNumber(START, "For how many minutes?");
  Serial.println("Ready. Try: start the pump");
}

void loop() {
  if (stopAt && (int32_t)(millis() - stopAt) >= 0) {
    pump(false, 0);
    stopAt = 0;
    Serial.println("Done. The pump is off.");
  }
  while (Serial.available()) {
    char c = Serial.read();
    if (c != '\n' && c != '\r') {
      if (line.length() < 400) line += c;
    } else if (line.length()) {
      Serial.printf("> %s\n", line.c_str());
      answer(line.c_str());
      line = "";
    }
  }
  delay(5);
}
