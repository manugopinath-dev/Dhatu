/*
  Dhatu in C++, for small devices such as an ESP32. It learns from example sentences and decides what
  a sentence asks for, without a network, with whole numbers only. MIT, github.com/manugopinath-dev/Dhatu

  It gives the same tool, the same lead and the same "sure from" as src/index.ts. test/cpp.test.ts
  compares the two, so change both together. dhatu_tables.h is written from src by `npm run build`.

  Left out: Sanskrit, the roles and the time, the root of a tool, and packed skills.

  Limits: 399 letters or 60 words in a sentence, 40 tools, and letters from Latin to the Indian alphabets.
*/
#pragma once
#include <stddef.h>
#include <stdint.h>
#include "dhatu_tables.h"

namespace dhatu {

enum Action { ASK, CALL, NONE, STOP };  // Not sure, do it, nothing fits, told not to do it

struct Decision {
  Action action;
  int tool;   // Best guess, or -1 for none
  int lead;   // How far ahead it is, in hundredths per feature
  bool isNegated;  // "Don't do it". Look at this if you act on a lead below "sure from".
};

const int MAX_LETTERS = 400, MAX_WORDS = 60, MAX_FEATURES = 1200;

inline bool isLetter(uint16_t c) {
  int low = 0, high = sizeof(LETTERS) / sizeof(LETTERS[0]) - 1;
  while (low <= high) {
    int mid = (low + high) / 2;
    if (c < LETTERS[mid].from) high = mid - 1;
    else if (c > LETTERS[mid].to) low = mid + 1;
    else return true;
  }
  return false;
}
inline uint16_t lower(uint16_t c) {
  if (c < 0x80) return c >= 'A' && c <= 'Z' ? c + 32 : c;
  for (const Lower &l : LOWER)
    if (c >= l.from && c <= l.last && (c - l.from) % l.step == 0) return l.to + (c - l.from);
  return c;
}

// A sentence as lowercase words.
class Words {
 public:
  int count = 0;
  uint16_t text[MAX_LETTERS];
  struct { int16_t at, length; } word[MAX_WORDS];

  explicit Words(const char *utf8) {
    const uint8_t *s = (const uint8_t *)utf8;
    int n = 0, start = 0;
    uint16_t before = 0;
    while (true) {
      uint32_t c = *s;
      if (c) s++;
      if (c >= 0x80) {
        int more = c >= 0xF0 ? 3 : c >= 0xE0 ? 2 : c >= 0xC0 ? 1 : 0;
        c &= 0x3F >> more;
        while (more-- && (*s & 0xC0) == 0x80) c = c << 6 | (*s++ & 0x3F);
      }
      // Nobody sees these, but copied text has them
      if (c == 0x200B || c == 0x200E || c == 0x200F || c == 0x2060 || c == 0xFEFF) continue;
      if (c == 0x2019) c = '\'';
      if (c > 0xFFFF) c = ' ';  // Emoji
      uint16_t second = 0;
      for (const Three &t : SPLIT) if (c == t.a) { c = t.b; second = t.c; break; }
      // A letter and its mark may arrive apart or as one. Make them the same.
      if (c >= 0x300 && before && n > start) {
        bool joined = false;
        for (const Three &t : JOIN)
          if (t.a == before && t.b == c) { before = t.c; text[n - 1] = lower(before); joined = true; break; }
        if (joined) continue;
      }
      if (c && isLetter(c) && n < MAX_LETTERS - 1) {
        before = c;
        text[n++] = lower(c);
        if (second && n < MAX_LETTERS - 1) { text[n++] = second; before = second; }
        continue;
      }
      before = 0;
      if (n > start && count < MAX_WORDS) {
        word[count].at = start;
        word[count++].length = n - start;
      }
      start = n;
      if (!c) return;
    }
  }

  bool sameAs(const Words &other) const {
    if (count != other.count) return false;
    for (int i = 0; i < count; i++) {
      if (word[i].length != other.word[i].length) return false;
      for (int k = 0; k < word[i].length; k++) if (text[word[i].at + k] != other.text[other.word[i].at + k]) return false;
    }
    return true;
  }
  bool is(int i, const char *ascii) const { return same(text + word[i].at, word[i].length, ascii); }
  static bool same(const uint16_t *w, int length, const char *ascii) {
    for (int k = 0; k < length; k++) if (!ascii[k] || w[k] != (uint8_t)ascii[k]) return false;
    return !ascii[length];
  }
};

// The root of an English verb, which may be two words long: "light up". Null if it is not a verb we know.
class Roots {
 public:
  // `next` is the second word, if there is one. Usually that is the word after it.
  static const char16_t *find(const Words &w, int i, int *length = nullptr) { return find(w, i, i + 1, length); }
  static const char16_t *find(const Words &w, int i, int next, int *length) {
    uint16_t forms[20][40];
    int sizes[20], n = 0;
    const uint16_t *word = w.text + w.word[i].at;
    int size = w.word[i].length;
    if (size > 36) return nullptr;
    auto add = [&](const uint16_t *from, int count, char end) {
      if (n >= 20) return;
      for (int k = 0; k < count; k++) forms[n][k] = from[k];
      if (end) forms[n][count++] = end;
      sizes[n++] = count;
    };
    add(word, size, 0);
    for (auto &pair : IRREGULAR)
      if (w.is(i, pair.form)) {
        uint16_t base[12];
        int count = 0;
        while (pair.verb[count]) { base[count] = pair.verb[count]; count++; }
        add(base, count, 0);
      }
    for (const char *ending : ENDINGS) {
      int cut = 0;
      while (ending[cut]) cut++;
      if (size - cut < 2 || !Words::same(word + size - cut, cut, ending)) continue;
      int stem = size - cut;
      add(word, stem, 0);
      add(word, stem, 'e');
      if (word[stem - 1] == word[stem - 2]) add(word, stem - 1, 0);
    }
    if (next < w.count)
      for (int f = 0; f < n; f++)
        if (const char16_t *root = look(forms[f], sizes[f], w.text + w.word[next].at, w.word[next].length)) {
          if (length) *length = 2;
          return root;
        }
    for (int f = 0; f < n; f++)
      if (const char16_t *root = look(forms[f], sizes[f], nullptr, 0)) {
        if (length) *length = 1;
        return root;
      }
    return nullptr;
  }

 private:
  static const char16_t *look(const uint16_t *a, int na, const uint16_t *b, int nb) {
    for (const Verb &v : VERBS) {
      int k = 0;
      while (k < na && v.verb[k] && a[k] == (uint8_t)v.verb[k]) k++;
      if (k < na) continue;
      if (!b) {
        if (!v.verb[k]) return v.root;
      } else if (v.verb[k] == ' ' && Words::same(b, nb, v.verb + k + 1)) {
        return v.root;
      }
    }
    return nullptr;
  }
};

// What the model looks at: words, verb roots, pairs of neighbours, and short pieces that survive typos.
// Each one is kept as a 64-bit number made from its letters.
class Features {
 public:
  int count = 0;
  uint64_t *list;

  // It needs room for MAX_FEATURES numbers. That is too much for the stack of a small chip.
  Features(const Words &w, uint64_t *room) : list(room) {
    for (int i = 0; i < w.count; i++) {
      const uint16_t *a = w.text + w.word[i].at;
      int size = w.word[i].length;
      put(letters(START, a, size));
      if (i + 1 < w.count) put(letters(letter(letters(START, a, size), ' '), w.text + w.word[i + 1].at, w.word[i + 1].length));
      if (const char16_t *root = Roots::find(w, i)) {
        uint64_t h = letter(START, 0x221A);
        while (*root) h = letter(h, *root++);
        put(h);
      }
      auto at = [&](int k) -> uint16_t { return k == 0 ? '^' : k == size + 1 ? '$' : a[k - 1]; };
      for (int piece = 3; piece <= 4; piece++)
        for (int k = 0; k + piece <= size + 2; k++) {
          uint64_t h = letter(START, '#');
          for (int j = 0; j < piece; j++) h = letter(h, at(k + j));
          put(h);
        }
    }
  }

 private:
  static const uint64_t START = 1469598103934665603ull;
  static uint64_t letter(uint64_t h, uint16_t c) { return (h ^ c) * 1099511628211ull; }
  static uint64_t letters(uint64_t h, const uint16_t *a, int n) { while (n--) h = letter(h, *a++); return h; }
  void put(uint64_t h) {
    if (!h) h = 1;
    for (int i = 0; i < count; i++) if (list[i] == h) return;
    if (count < MAX_FEATURES) list[count++] = h;
  }
};

// Learns and decides. It lives in one block of memory that you give it, and never asks for more.
class Brain {
 public:
  int tools = 0, samples = 0, sureFrom = 1;
  bool full = false;  // The memory was too small for all examples

  // The more examples and tools, the more memory. README.md has a table.
  void begin(void *memory, size_t bytes, int toolCount) {
    start = (uint8_t *)(((uintptr_t)memory + 7) & ~(uintptr_t)7);
    end = align((uint8_t *)memory + bytes);
    size_t space = MAX_FEATURES * sizeof(uint64_t);
    if (!memory || bytes < space + 1024) {
      end = start;
      scratch = nullptr;
      tools = 0;
      return clear();
    }
    end -= space;
    scratch = (uint64_t *)end;
    tools = toolCount < MAX_TOOLS ? toolCount : MAX_TOOLS;
    clear();
  }
  void clear() { samples = 0; used = start; slots = 0; full = end == start; }

  // Teach one sentence. tool -1 means: none of the tools fits this. Call learn() after the last one.
  bool example(const char *text, int tool) {
    if (!scratch) return false;
    Words w(text);
    Features f(w, scratch);
    size_t need = f.count * sizeof(uint64_t);
    // Sentences grow from the front. The list of where they are grows from the back.
    slots = 0;  // The table of what was learned gives its place to new sentences
    uint8_t *last = end - samples * sizeof(Sample);
    if (used + need + sizeof(Sample) * 2 > last) { full = true; return false; }
    Sample *s = &sample(samples);
    s->features = (uint64_t *)used;
    s->count = f.count;
    s->label = tool < 0 || tool >= tools ? tools : tool;
    for (int i = 0; i < f.count; i++) s->features[i] = f.list[i];
    used += need;
    samples++;
    return true;
  }

  // Averaged perceptron: 6 rounds, only adding and taking away. Then it finds out how sure it must be.
  bool learn() {
    if (!samples || !room()) return false;
    sureFrom = findSure();
    uint16_t *order = orderA;
    for (int i = 0; i < samples; i++) order[i] = i;
    train(order, samples);
    return true;
  }

  Decision decide(const char *text) const {
    Words w(text);
    if (!scratch) return {ASK, -1, 0, isNot(w)};
    Features f(w, scratch);
    int lead = 0, label = slots ? rank(f.list, f.count, &lead) : tools;
    int tool = label == tools ? -1 : label;
    bool isNegated = isNot(w);
    if (!slots || lead < sureFrom) return {ASK, tool, lead, isNegated};
    if (tool < 0) return {NONE, -1, lead, isNegated};
    return {isNegated ? STOP : CALL, tool, lead, isNegated};
  }

  // Where the verb stands, or `count` if there is none that we know
  static int verbIn(const Words &w) {
    int verb = 0;
    for (; verb < w.count; verb++) {
      // "The order" is a thing and "order it" is an action.
      if (verb && isDeterminer(w, verb - 1)) continue;
      // The first word of these is no verb here.
      if (pair(w, verb, "do", "not") || pair(w, verb, "make", "sure") || pair(w, verb, "go", "ahead")) continue;
      if (Roots::find(w, verb) || isSplit(w, verb)) break;
    }
    return verb;
  }

  size_t memoryUsed() const { return used - start + slots * rowBytes() + samples * (sizeof(Sample) + 6 + sizeof(Result)); }

 private:
  struct alignas(8) Sample { uint64_t *features; int32_t count, label; };
  struct Result { int32_t lead; int32_t right; };
  uint8_t *start = nullptr, *end = nullptr, *used = nullptr;
  uint64_t *keys = nullptr, *scratch = nullptr;
  int32_t *rows = nullptr, *sums = nullptr;
  uint16_t *orderA = nullptr, *orderB = nullptr, *orderC = nullptr;
  Result *results = nullptr;
  uint32_t slots = 0;

  int size() const { return tools + 1; }
  size_t rowBytes() const { return sizeof(uint64_t) + 2 * size() * sizeof(int32_t); }
  static uint8_t *align(uint8_t *p) { return (uint8_t *)((uintptr_t)p & ~(uintptr_t)7); }
  Sample &sample(int i) const { return ((Sample *)end)[-1 - i]; }

  // Shares the memory between the sentences and one hash table.
  bool room() {
    size_t lists = samples * (3 * sizeof(uint16_t) + sizeof(Result)) + 16;
    uint8_t *top = end - (samples + 1) * sizeof(Sample) - lists;
    if (top <= used) { full = true; return false; }
    size_t fit = (top - used) / rowBytes(), want = 64;
    while (want * 2 <= fit) want *= 2;
    if (want > fit) { full = true; return false; }
    slots = want;
    keys = (uint64_t *)used;
    rows = (int32_t *)(keys + slots);
    sums = rows + slots * size();
    results = (Result *)align(top);
    orderA = (uint16_t *)(results + samples);
    orderB = orderA + samples;
    orderC = orderB + samples;
    // Every feature must fit, with space left over to find it quickly.
    if (!table(nullptr, samples)) { slots = 0; full = true; return false; }
    return true;
  }

  int find(uint64_t key) const {
    uint32_t i = (uint32_t)(key ^ (key >> 32)) & (slots - 1);
    while (keys[i] && keys[i] != key) i = (i + 1) & (slots - 1);
    return i;
  }
  bool table(const uint16_t *pick, int n) {
    for (uint32_t i = 0; i < slots; i++) keys[i] = 0;
    for (uint32_t i = 0; i < slots * 2 * size(); i++) rows[i] = 0;
    uint32_t filled = 0;
    for (int k = 0; k < n; k++) {
      Sample &s = sample(pick ? pick[k] : k);
      for (int f = 0; f < s.count; f++) {
        int i = find(s.features[f]);
        if (keys[i]) continue;
        if (++filled > slots - slots / 8) return false;
        keys[i] = s.features[f];
      }
    }
    return true;
  }

  static int best(const int32_t *scores, int size, int except = -1) {
    int top = except == 0 ? 1 : 0;
    for (int i = top + 1; i < size; i++) if (i != except && scores[i] > scores[top]) top = i;
    return top;
  }
  void score(const int32_t *table, const uint64_t *features, int count, int32_t *scores) const {
    for (int i = 0; i < size(); i++) scores[i] = 0;
    for (int f = 0; f < count; f++) {
      int at = find(features[f]);
      if (!keys[at]) continue;
      const int32_t *row = table + at * size();
      for (int i = 0; i < size(); i++) scores[i] += row[i];
    }
  }
  int rank(const uint64_t *features, int count, int *lead) const {
    int32_t scores[MAX_TOOLS + 1] = {};
    score(sums, features, count, scores);
    int label = best(scores, size());
    *lead = (int)(((int64_t)scores[label] - scores[best(scores, size(), label)]) * 100 / (count > 1 ? count : 1));
    return label;
  }

  static void shuffle(uint16_t *list, int n) {
    uint32_t seed = 7;
    for (int i = n - 1; i > 0; i--) {
      seed = (seed * 1103515245u + 12345u) & 0x7fffffff;
      int j = seed % (i + 1);
      uint16_t hold = list[i];
      list[i] = list[j];
      list[j] = hold;
    }
  }

  void train(const uint16_t *pick, int n) {
    table(pick, n);
    uint16_t *order = orderC;
    for (int i = 0; i < n; i++) order[i] = pick[i];
    shuffle(order, n);
    int steps = ROUNDS * n, bits = 0;
    while (steps >> bits) bits++;
    int shift = bits > 10 ? bits - 10 : 0;
    int32_t scores[MAX_TOOLS + 1] = {};
    for (int round = 0, step = 0; round < ROUNDS; round++) {
      for (int k = 0; k < n; k++, step++) {
        const Sample &s = sample(order[round % 2 ? n - 1 - k : k]);
        score(rows, s.features, s.count, scores);
        int rival = best(scores, size(), s.label);
        if (scores[s.label] - scores[rival] >= s.count) continue;
        int32_t weight = (steps - step) >> shift;
        for (int f = 0; f < s.count; f++) {
          int at = find(s.features[f]) * size();
          rows[at + s.label]++;
          rows[at + rival]--;
          sums[at + s.label] += weight;
          sums[at + rival] -= weight;
        }
      }
    }
  }

  // Tests on sentences it did not learn from, and finds the lead from which 97 of 100 answers are right.
  int findSure() {
    uint16_t *mixed = orderA, *part = orderB;
    for (int i = 0; i < samples; i++) mixed[i] = i;
    shuffle(mixed, samples);
    int found = 0, folds = samples > 3000 ? 1 : 5;
    for (int fold = 0; fold < folds; fold++) {
      int n = 0;
      for (int i = 0; i < samples; i++) if (i % 5 != fold) part[n++] = mixed[i];
      if (n) train(part, n);
      else table(part, 0);
      for (int i = fold; i < samples; i += 5) {
        const Sample &s = sample(mixed[i]);
        int lead, label = rank(s.features, s.count, &lead);
        // Keep the list sorted, the largest lead first
        int at = found++;
        while (at > 0 && results[at - 1].lead < lead) { results[at] = results[at - 1]; at--; }
        results[at] = {lead, label == s.label};
      }
    }
    int right = 0, sure = results[0].lead + 1;
    for (int i = 0; i < found; i++) {
      right += results[i].right;
      if (right * 100 >= TARGET * (i + 1) && (i + 1 == found || results[i + 1].lead != results[i].lead)) sure = results[i].lead;
    }
    return sure > 1 ? sure : 1;
  }

  // "Don't play a story": a word for "not" that comes before the verb. The same rules as in src/english.ts.
  // A no at the start of a sentence whose verb we don't know, as in "don't feed the cat"
  static bool opensWithNo(const Words &w) {
    static const char *const BEFORE[] = {"please", "no", "ok", "okay", "hey", "and", "but", "you", "we", "let's"};
    int i = 0;
    for (bool isBefore = true; isBefore && i < w.count;) {
      isBefore = false;
      for (const char *b : BEFORE) isBefore = isBefore || w.is(i, b);
      if (i + 2 < w.count && pair(w, i, "no", "need") && w.is(i + 2, "to")) return i + 3 < w.count && !isForget(w, i + 3);
      if (isBefore) i++;
    }
    if (i >= w.count) return false;
    int next = i + 1;
    if (i + 1 < w.count && (pair(w, i, "do", "not") || pair(w, i, "must", "not") || pair(w, i, "should", "not"))) next = i + 2;
    else if (!(w.is(i, "don't") || w.is(i, "dont") || w.is(i, "not") || w.is(i, "never") || w.is(i, "shouldn't") || w.is(i, "avoid"))) return false;
    return next < w.count && !isForget(w, next);
  }
  static bool isForget(const Words &w, int i) { return w.is(i, "forget") || w.is(i, "mind"); }
  static bool isNot(const Words &w) {
    int verb = verbIn(w);
    if (verb == w.count) return opensWithNo(w);
    for (int i = 0; i < verb; i++) {
      bool isShort = w.is(i, "don't") || w.is(i, "dont") || w.is(i, "never");
      bool isLong = i + 1 < verb && (pair(w, i, "do", "not") || pair(w, i, "must", "not") || pair(w, i, "should", "not"));
      int next = i + (isLong ? 2 : 1);
      if (isShort || isLong) {
        if (w.is(next, "forget")) { i = next; continue; }
        // "Why don't you play it" is a yes
        if (!isLong && !w.is(i, "never") && i && w.is(i - 1, "why") && (w.is(next, "you") || w.is(next, "we"))) continue;
        return true;
      }
      if (w.is(i, "won't") && !w.is(next, "you")) return true;
      if (w.is(i, "shouldn't") || w.is(i, "stop")) return true;
      if (i + 1 < verb && pair(w, i, "not", "to")) return true;
      if (i + 2 < verb && pair(w, i, "no", "need") && w.is(i + 2, "to")) return true;
    }
    int last = verb - 1;
    if (last > 0 && (w.is(last, "double") || w.is(last, "right"))) last--;  // "Double-click" is one verb
    if (last < 0 || (last && w.is(last - 1, "why"))) return false;
    return w.is(last, "not") || w.is(last, "can't") || w.is(last, "cannot") || w.is(last, "avoid");
  }
  // "Turn the light off": the second half of the verb can come later.
  static bool isSplit(const Words &w, int i) {
    for (int k = i + 2; k < i + 7 && k < w.count; k++) {
      int length = 0;
      if ((w.is(k, "on") || w.is(k, "off") || w.is(k, "up") || w.is(k, "down")) && Roots::find(w, i, k, &length) && length == 2) return true;
    }
    return false;
  }
  static bool pair(const Words &w, int i, const char *a, const char *b) { return i + 1 < w.count && w.is(i, a) && w.is(i + 1, b); }
  static bool isDeterminer(const Words &w, int i) {
    for (const char *d : DETERMINERS) if (w.is(i, d)) return true;
    return false;
  }

 public:
  static const int MAX_TOOLS = 40;
};

}  // namespace dhatu
