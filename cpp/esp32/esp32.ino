/*
  Dhatu on an ESP32: type a sentence in the Serial Monitor, and it switches an LED.
  It learns when it starts, on the chip, without Wi-Fi.

  Put dhatu.h and dhatu_tables.h from the folder above next to this file.
*/
#include "dhatu.h"

const int LED = 2;  // An LED with a 220 ohm resistor to GND. Many ESP32 boards have one on pin 2 already.

// The numbers are the tools: 0 is on, 1 is off. -1 is for sentences that ask for neither.
enum Tool { NOTHING = -1, LIGHT_ON, LIGHT_OFF, TOOLS };
struct Example { int tool; const char *text; };
const Example EXAMPLES[] = {
  {LIGHT_ON, "turn on the light"}, {LIGHT_ON, "turn the light on"}, {LIGHT_ON, "switch on the lamp"}, {LIGHT_ON, "switch the lamp on"},
  {LIGHT_ON, "light on"}, {LIGHT_ON, "lights on please"}, {LIGHT_ON, "put the light on"}, {LIGHT_ON, "it is too dark in here"},
  {LIGHT_ON, "light up the room"}, {LIGHT_ON, "बत्ती जलाओ"},
  {LIGHT_OFF, "turn off the light"}, {LIGHT_OFF, "turn the light off"}, {LIGHT_OFF, "switch off the lamp"}, {LIGHT_OFF, "switch the lamp off"},
  {LIGHT_OFF, "light off"}, {LIGHT_OFF, "lights off please"}, {LIGHT_OFF, "put the light off"}, {LIGHT_OFF, "it is too bright in here"},
  {LIGHT_OFF, "make the room dark"}, {LIGHT_OFF, "बत्ती बंद करो"},
  {NOTHING, "what is the time"}, {NOTHING, "tell me a story"}, {NOTHING, "how are you"}, {NOTHING, "play some music"},
  {NOTHING, "the train is late"}, {NOTHING, "call my brother"}, {NOTHING, "is it raining"}, {NOTHING, "the light is broken"},
};

const size_t MEMORY = 80 * 1024;
dhatu::Brain brain;
String line;

void answer(const char *text) {
  dhatu::Decision d = brain.decide(text);
  const char *names[] = {"light on", "light off"};
  const char *best = d.tool < 0 ? "nothing" : names[d.tool];
  if (d.isNegated && d.tool >= 0) {
    Serial.printf("Okay, not this: %s\n", best);
  } else if (d.action == dhatu::CALL) {
    digitalWrite(LED, d.tool == LIGHT_ON);
    Serial.printf("Done: %s\n", best);
  } else if (d.action == dhatu::ASK) {
    Serial.printf("Not sure. Did you mean: %s?\n", best);
  } else {
    Serial.println("That is not about the light.");
  }
}

void setup() {
  Serial.begin(115200);
  delay(1000);
  pinMode(LED, OUTPUT);

  void *memory = psramFound() ? ps_malloc(MEMORY) : malloc(MEMORY);
  brain.begin(memory, MEMORY, TOOLS);
  for (const Example &e : EXAMPLES) brain.example(e.text, e.tool);
  uint32_t start = millis();
  if (!brain.learn()) {
    Serial.println("There is not enough memory for these examples.");
    while (true) delay(1000);
  }
  Serial.printf("Learned %d examples in %u ms. Type a sentence.\n", brain.samples, (unsigned)(millis() - start));
}

void loop() {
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
