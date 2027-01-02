/*
  Ask and wait, for Dhatu in C++. When something is unclear, it asks a question, waits for the answer, and
  goes on with the first request. MIT, github.com/manugopinath-dev/Dhatu

  You don't need this file for one sentence at a time: dhatu.h does that on its own.

    dhatu::Talk talk(brain, NAMES);
    talk.needNumber(START_PUMP, "For how many minutes?");
    talk.say("start the pump");  // ASK, question: "For how many minutes?"
    talk.say("ten");             // CALL, START_PUMP, value(0) is 10

  It follows src/talk.ts, but finds what a tool needs in a simpler way, because the C++ reads no roles:
  a number, one of the choices that you list, or the whole answer as text.
*/
#pragma once
#include "dhatu.h"

namespace dhatu {

enum About { NOTHING_ASKED, ABOUT_REQUEST, ABOUT_TOOL, ABOUT_NEED, ABOUT_INSTEAD };

struct Turn {
  Action action;
  int tool;              // -1 for none
  About about;           // What the question is about
  const char *question;  // To show or speak when the action is ASK. It is there until the next say().
};

class Talk {
 public:
  static const int MAX_NEEDS = 16, MAX_PER_TOOL = 4, MAX_TEXT = 100, MAX_QUESTION = 160;

  // `names` has a name for each tool, such as "start the pump". The names have to stay in memory.
  Talk(const Brain &brain, const char *const *names) : brain(brain), names(names) {}

  // What a tool can't work without, in the order in which to ask. False if there is no room for more.
  bool needNumber(int tool, const char *question) { return need(tool, NUMBER, question, nullptr); }
  // Choices are written with a line between them: "north|south|the garden".
  bool needChoice(int tool, const char *question, const char *choices) { return need(tool, CHOICE, question, choices); }
  bool needText(int tool, const char *question) { return need(tool, TEXT, question, nullptr); }

  // Takes a new request, or the answer to the question that is waiting.
  Turn say(const char *text) {
    if (tool < 0) return start(text);
    if (isCancel(text)) return stop();
    const char *rest = text;
    Reply reply = replyOf(text, &rest);
    if (instead[0]) {
      if (reply == YES) {
        char next[MAX_TEXT];
        copy(next, instead);
        return start(next);
      }
      if (reply == NO) instead[0] = 0;
      return askAgain();
    }
    return asked < 0 ? confirm(text, reply, rest) : fill(text, reply, rest);
  }

  // Asks about one need of the last call, when your tool finds a doubt in the middle of its work.
  Turn ask(int index, const char *question) {
    if (tool >= 0) return askAgain();  // Something else waits already
    if (last < 0 || !needOf(last, index)) return {NONE, -1, NOTHING_ASKED, ""};
    tool = last;
    values[index].isKnown = false;
    asked = index;
    own = question;
    return askAgain();
  }

  // What was found for a need of the tool: its number, or the index of the choice. -1 if it isn't known.
  int value(int index) const { return isIndex(index) && values[index].isKnown ? values[index].number : -1; }
  // The words of a needText.
  const char *text(int index) const { return isIndex(index) && values[index].isKnown ? values[index].text : ""; }

  bool isWaiting() const { return tool >= 0; }
  // Drops the request that waits, for example after a minute of silence.
  void forget() { tool = -1; asked = -1; own = nullptr; instead[0] = 0; }

 private:
  enum Kind { NUMBER, CHOICE, TEXT };
  enum Reply { OTHER, YES, NO };
  struct Need { int tool; Kind kind; const char *question, *choices; };
  struct Value { bool isKnown; int number; char text[MAX_TEXT]; };

  const Brain &brain;
  const char *const *names;
  Need needs[MAX_NEEDS] = {};
  int needCount = 0;
  Value values[MAX_PER_TOOL] = {};
  int tool = -1, asked = -1, last = -1;  // The request that waits, the need that the question is about, the last call
  const char *own = nullptr;             // The question of a tool that asked by itself
  char instead[MAX_TEXT] = "";           // What sounds like a new request
  char question[MAX_QUESTION] = "";

  bool need(int tool, Kind kind, const char *question, const char *choices) {
    int count = 0;
    while (needOf(tool, count)) count++;
    if (needCount == MAX_NEEDS || count == MAX_PER_TOOL) return false;
    needs[needCount++] = {tool, kind, question, choices};
    return true;
  }
  const Need *needOf(int tool, int index) const {
    for (int i = 0; i < needCount; i++) if (needs[i].tool == tool && index-- == 0) return &needs[i];
    return nullptr;
  }
  static bool isIndex(int i) { return i >= 0 && i < MAX_PER_TOOL; }

  // A new request
  Turn start(const char *text) {
    forget();
    Decision d = brain.decide(text);
    // "Never mind" or "yes" when nothing waits. "Stop" can still be a request, and so can the verb of a tool.
    bool isSure = d.action == CALL && hasVerb(text);
    if (d.action == NONE || (!isSure && isOnlyReply(text))) return {NONE, -1, NOTHING_ASKED, ""};
    // Not sure what, but the person said not to. A question could turn a yes into the opposite.
    if (d.isNegated) return {STOP, d.tool, NOTHING_ASKED, ""};
    if (d.action == ASK && d.tool < 0) {
      copy(question, "Sorry, can you say that in another way?");
      return {ASK, -1, ABOUT_REQUEST, question};
    }
    tool = d.tool;
    for (Value &v : values) v.isKnown = false;
    find(text);
    return d.action == ASK ? askAgain() : goOn();
  }

  // Calls the tool, or asks for the first thing that it still needs
  Turn goOn() {
    own = nullptr;
    for (asked = 0; needOf(tool, asked); asked++) if (!values[asked].isKnown) return askAgain();
    last = tool;
    forget();
    return {CALL, last, NOTHING_ASKED, ""};
  }

  Turn stop() {
    int stopped = tool;
    forget();
    return {STOP, stopped, NOTHING_ASKED, ""};
  }

  Turn askAgain() {
    question[0] = 0;
    if (instead[0]) {
      add("Shall I leave that, and ");
      add(names[brain.decide(instead).tool]);
      add(" now?");
      return {ASK, tool, ABOUT_INSTEAD, question};
    }
    if (asked < 0) {
      add("Do you mean \"");
      add(names[tool]);
      add("\"?");
      return {ASK, tool, ABOUT_TOOL, question};
    }
    add(own ? own : needOf(tool, asked)->question);
    return {ASK, tool, ABOUT_NEED, question};
  }

  // The answer to "Do you mean this?"
  Turn confirm(const char *text, Reply reply, const char *rest) {
    if (reply == YES) {
      find(rest);
      return goOn();
    }
    if (reply == NO) return *rest ? start(rest) : stop();
    Decision d = brain.decide(text);
    // Only a clear request takes the place of the first one.
    if (d.action == CALL || (d.tool >= 0 && hasVerb(text))) return start(text);
    return askAgain();
  }

  // The answer to a question about one need
  Turn fill(const char *text, Reply reply, const char *rest) {
    if (reply == NO && !*rest) return stop();
    if (reply == YES && !*rest) return askAgain();
    const char *answer = reply == OTHER ? text : rest;
    Decision d = brain.decide(answer);
    bool isRequest = hasVerb(answer);
    if (d.isNegated && isRequest && d.tool == tool) return stop();
    if (d.action == CALL && d.tool != tool && isRequest) {
      copy(instead, answer);
      return askAgain();
    }
    values[asked].isKnown = false;
    find(answer);
    if (!values[asked].isKnown && needOf(tool, asked)->kind == TEXT && isAnswer(answer)) {
      values[asked].isKnown = true;
      copyAnswer(values[asked].text, answer);
    }
    return values[asked].isKnown ? goOn() : askAgain();
  }

  // Looks for the numbers and choices that are still open. The one that was asked about comes first.
  void find(const char *text) {
    Words w(text);
    bool isNumberUsed = false;
    for (int turn = -1; turn < MAX_PER_TOOL; turn++) {
      int i = turn < 0 ? asked : turn;
      const Need *need = i < 0 ? nullptr : needOf(tool, i);
      if (!need || values[i].isKnown || need->kind == TEXT) continue;
      if (need->kind == NUMBER && isNumberUsed) continue;
      int found = need->kind == NUMBER ? numberIn(w) : choiceIn(w, need->choices);
      if (found < 0) continue;
      isNumberUsed = isNumberUsed || need->kind == NUMBER;
      values[i].isKnown = true;
      values[i].number = found;
      values[i].text[0] = 0;
    }
  }

  // The first number: "10", "ten", "twenty five" or "a hundred". -1 if there is none.
  static int numberIn(const Words &w) {
    static const char *const SMALL[] = {"zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
      "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"};
    static const char *const TENS[] = {"twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"};
    bool isOne = false;  // "The north one for ten minutes" is about ten
    for (int i = 0; i < w.count; i++) {
      const uint16_t *a = w.text + w.word[i].at;
      int size = w.word[i].length, number = 0, k = 0;
      while (k < size && k < 6 && a[k] >= '0' && a[k] <= '9') number = number * 10 + (a[k++] - '0');
      if (k) return number;
      number = -1;
      for (int n = 0; n < 20; n++) if (w.is(i, SMALL[n])) number = n;
      for (int t = 0; t < 8; t++)
        if (w.is(i, TENS[t])) {
          number = (t + 2) * 10;
          for (int n = 1; n < 10; n++) if (i + 1 < w.count && w.is(i + 1, SMALL[n])) { number += n; i++; break; }
        }
      if (number < 0 && w.is(i, "hundred")) return 100;
      if (number > 0 && i + 1 < w.count && w.is(i + 1, "hundred")) return number * 100;
      if (number == 1) isOne = true;
      else if (number >= 0) return number;
    }
    return isOne ? 1 : -1;
  }

  // The index of the only choice that the sentence names. -1 for none, or for two: then it is better to ask.
  static int choiceIn(const Words &w, const char *choices) {
    int found = -1, index = 0;
    for (const char *c = choices; *c; index++) {
      const char *end = c;
      while (*end && *end != '|') end++;
      for (int i = 0; i < w.count; i++) {
        if (!startsAt(w, i, c, end)) continue;
        if (found >= 0 && found != index) return -1;
        found = index;
      }
      c = *end ? end + 1 : end;
    }
    return found;
  }
  // True if the words of the choice stand here, one after the other. Choices are written in small letters.
  static bool startsAt(const Words &w, int i, const char *c, const char *end) {
    while (c < end) {
      if (i == w.count) return false;
      const uint16_t *a = w.text + w.word[i].at;
      int k = 0;
      while (c < end && *c != ' ') if (k == w.word[i].length || a[k++] != (uint8_t)*c++) return false;
      if (k != w.word[i].length) return false;
      while (c < end && *c == ' ') c++;
      i++;
    }
    return true;
  }

  static bool hasVerb(const char *text) {
    Words w(text);
    return Brain::verbIn(w) < w.count;
  }

  // Yes or no at the start, and what comes after it
  static Reply replyOf(const char *text, const char **rest) {
    static const char *const YES_WORDS[] = {"yes", "yeah", "yep", "yup", "sure", "ok", "okay", "correct", "right", "exactly", "हाँ", "हां"};
    static const char *const YES_PAIRS[][2] = {{"go", "ahead"}, {"do", "it"}, {"please", "do"}, {"that's", "right"}};
    static const char *const NO_WORDS[] = {"no", "nope", "nah", "नहीं"};
    Words w(text);
    if (!w.count) return OTHER;
    int used = 0;
    Reply reply = OTHER;
    for (const char *yes : YES_WORDS) if (isWord(w, 0, yes)) { reply = YES; used = 1; }
    for (auto &yes : YES_PAIRS) if (w.count > 1 && w.is(0, yes[0]) && w.is(1, yes[1])) { reply = YES; used = 2; }
    for (const char *no : NO_WORDS) if (isWord(w, 0, no)) { reply = NO; used = 1; }
    if (reply == OTHER) return OTHER;
    while (used < w.count && (w.is(used, "please") || w.is(used, "thanks") || (reply == YES && w.is(used, "do")) || (reply == YES && w.is(used, "it")))) used++;
    *rest = after(text, used);
    return reply;
  }
  static bool isWord(const Words &w, int i, const char *utf8) {
    const uint16_t *a = w.text + w.word[i].at;
    int k = 0;
    for (const uint8_t *s = (const uint8_t *)utf8; *s; k++) {
      uint16_t c = *s++;
      if (c >= 0x80) {
        int more = c >= 0xE0 ? 2 : 1;
        c &= 0x3F >> more;
        while (more--) c = c << 6 | (*s++ & 0x3F);
      }
      if (k == w.word[i].length || a[k] != c) return false;
    }
    return k == w.word[i].length;
  }
  // The text without its first words, and without the signs between them
  static const char *after(const char *text, int words) {
    auto isPart = [](const char *at) { char c = *at; return ((c & 0x80) && !signAt(at)) || c == '\'' || (c >= '0' && c <= '9') || ((c | 32) >= 'a' && (c | 32) <= 'z'); };
    for (; *text; words--) {
      while (*text && !isPart(text)) text += signAt(text) ? signAt(text) : 1;
      if (!words) break;
      while (*text && isPart(text)) text++;
    }
    return text;
  }

  // "Cancel", "never mind", "no, forget it please"
  static bool isCancel(const char *text) {
    static const char *const FIRST[] = {"cancel", "stop", "nevermind", "forget", "leave", "drop", "don't", "never", "do", "not"};
    static const char *const SECOND[] = {"it", "that", "this", "about", "mind", "not", "now", "do", "please", "thanks"};
    Words w(text);
    int i = 0;
    while (i < w.count && (w.is(i, "no") || w.is(i, "ok") || w.is(i, "okay") || w.is(i, "please"))) i++;
    if (i == w.count) return false;
    int first = -1;
    for (int k = 0; k < 10; k++) if (w.is(i, FIRST[k])) first = k;
    if (first < 0 || (first >= 7 && i + 1 == w.count)) return false;
    // These need the right second word: "never mind", "do not", "not now"
    const char *const PARTNER[] = {"mind", "not", "now"};
    if (first >= 7 && !w.is(i + 1, PARTNER[first - 7])) return false;
    for (int k = i + 1; k < w.count; k++) {
      bool isSmall = false;
      for (const char *s : SECOND) isSmall = isSmall || w.is(k, s);
      if (!isSmall) return false;
    }
    return true;
  }

  static bool isOnlyReply(const char *text) {
    const char *rest = text;
    if (replyOf(text, &rest) != OTHER && !*rest) return true;
    Words w(text);
    for (int i = 0; i < w.count; i++) if (w.is(i, "stop")) return false;
    return isCancel(text);
  }

  // "What do you mean?" and "I don't know" are no answer.
  static bool isAnswer(const char *text) {
    static const char *const ASKING[] = {"what", "who", "whom", "why", "how", "when", "where", "which"};
    Words w(text);
    if (!w.count) return false;
    for (const char *a : ASKING) if (w.is(0, a)) return false;
    bool isHum = w.count == 1 && (w.is(0, "hmm") || w.is(0, "hm") || w.is(0, "um"));
    bool isUnsure = (w.count > 1 && w.is(0, "not") && w.is(1, "sure")) || (w.count > 1 && w.is(0, "no") && w.is(1, "idea"))
      || (w.count > 2 && w.is(0, "i") && w.is(1, "don't") && w.is(2, "know")) || (w.count > 2 && w.is(0, "i'm") && w.is(1, "not") && w.is(2, "sure"));
    return !isHum && !isUnsure;
  }

  // The length of a full stop, comma, quote or other sign that stands here, in any script. 0 if there is none.
  static int signAt(const char *text) {
    static const char *const SIGNS[] = {".", ",", "!", "?", ";", ":", "\"", "।", "॥", "。", "｡", "۔", "…", "！", "？", "؟", "；", "؛", "，", "、", "､", "،", "：", "．",
      "“", "”", "„", "«", "»", "「", "」", "『", "』", "\u200B", "\u200E", "\u200F", "\u2060", "\uFEFF"};
    for (const char *sign : SIGNS) {
      int n = 0;
      while (sign[n] && text[n] == sign[n]) n++;
      if (!sign[n]) return n;
    }
    return 0;
  }
  static bool isSpace(char c) { return c == ' ' || (c >= '\t' && c <= '\r'); }

  // The answer without the signs and spaces around it: "Asha।" is Asha
  template <int SIZE> static void copyAnswer(char (&to)[SIZE], const char *from) {
    while (isSpace(*from) || signAt(from)) from += isSpace(*from) ? 1 : signAt(from);
    copy(to, from);
    int end = 0;
    for (int i = 0; to[i];) {
      int sign = signAt(to + i);
      if (!sign && !isSpace(to[i])) end = i + 1;
      i += sign ? sign : 1;
    }
    to[end] = 0;
  }

  void add(const char *text) {
    int n = 0;
    while (question[n]) n++;
    while (*text && n < MAX_QUESTION - 1) question[n++] = *text++;
    question[n] = 0;
  }
  template <int SIZE> static void copy(char (&to)[SIZE], const char *from) {
    int n = 0;
    while (from[n] && n < SIZE - 1) { to[n] = from[n]; n++; }
    // Not in the middle of a letter
    if (from[n]) while (n && (from[n] & 0xC0) == 0x80) n--;
    to[n] = 0;
  }
};

}  // namespace dhatu
