// Runs dhatu.h for test/cpp.test.ts. Each line is a command, a tab, a number, a tab and a sentence.
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <string>
#include <vector>
#include "dhatu.h"

int main() {
  std::vector<uint8_t> memory(32 << 20);
  dhatu::Brain brain;
  for (std::string line; std::getline(std::cin, line);) {
    size_t tab = line.find('\t', 2);
    int number = atoi(line.c_str() + 2);
    const char *text = line.c_str() + tab + 1;
    if (line[0] == 'b') brain.begin(memory.data(), memory.size(), number);
    if (line[0] == 'e' && !brain.example(text, number)) return 1;
    if (line[0] == 'l') printf("%d\n", brain.learn() ? brain.sureFrom : -1);
    if (line[0] == 'd') {
      static const char *const ACTIONS[] = {"ask", "call", "none", "stop"};
      dhatu::Decision d = brain.decide(text);
      printf("%s %d %d %d\n", ACTIONS[d.action], d.tool, d.lead, d.isNegated);
    }
  }
}
