// Runs dhatu.h for test/cpp.test.ts. Each line is a command, a tab, a number, a tab and a sentence.
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <memory>
#include <string>
#include <vector>
#include "dhatu_talk.h"

static const char *const ACTIONS[] = {"ask", "call", "none", "stop"};

int main() {
  std::vector<uint8_t> memory(32 << 20);
  dhatu::Brain brain;
  std::vector<std::string> kept;  // Names, questions and choices, which the talk only points to
  kept.reserve(100);
  std::vector<const char *> names;
  std::unique_ptr<dhatu::Talk> talk;
  auto keep = [&](const std::string &words) { kept.push_back(words); return kept.back().c_str(); };
  for (std::string line; std::getline(std::cin, line);) {
    size_t tab = line.find('\t', 2);
    int number = atoi(line.c_str() + 2);
    const char *text = line.c_str() + tab + 1;
    if (line[0] == 'b') brain.begin(memory.data(), memory.size(), number);
    if (line[0] == 'e' && !brain.example(text, number)) return 1;
    if (line[0] == 'l') printf("%d\n", brain.learn() ? brain.sureFrom : -1);
    if (line[0] == 'd') {
      dhatu::Decision d = brain.decide(text);
      printf("%s %d %d %d\n", ACTIONS[d.action], d.tool, d.lead, d.isNegated);
    }
    // A talk: the names of the tools, a start, what a tool needs, and what the person says
    if (line[0] == 'n') names.push_back(keep(text));
    if (line[0] == 't') talk.reset(new dhatu::Talk(brain, names.data()));
    if (line[0] == '#') talk->needNumber(number, keep(text));
    if (line[0] == 'w') talk->needText(number, keep(text));
    if (line[0] == '|') {
      std::string words = text;
      size_t split = words.find('\t');
      talk->needChoice(number, keep(words.substr(0, split)), keep(words.substr(split + 1)));
    }
    if (line[0] == 's' || line[0] == 'a') {
      dhatu::Turn t = line[0] == 's' ? talk->say(text) : talk->ask(number, keep(text));
      printf("%s\t%d\t%s\t%d\t%d\t%s\t%d\n", ACTIONS[t.action], t.tool, t.question, talk->value(0), talk->value(1), talk->text(0), talk->isWaiting());
    }
  }
}
