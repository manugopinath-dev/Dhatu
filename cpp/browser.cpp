/*
  Runs the ESP32 sketch in a browser, with a small stand-in for the board. The sketch itself is not changed:

    clang --target=wasm32 -std=c++17 -Oz -nostdlib -fno-exceptions -fno-rtti -Icpp -Icpp/browser \
      -Wl,--no-entry -Wl,--strip-all -Wl,-z,stack-size=32768 -o pump.wasm cpp/browser.cpp
*/
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>

#define EXPORT(name) extern "C" __attribute__((export_name(name)))
#define IMPORT(name) extern "C" __attribute__((import_module("board"), import_name(name)))

IMPORT("write") void boardWrite(const char *text, int length);
IMPORT("pin") void boardPin(int pin, int isOn);
IMPORT("millis") uint32_t boardMillis();

extern "C" void *memset(void *to, int value, size_t n) { for (size_t i = 0; i < n; i++) ((volatile uint8_t *)to)[i] = value; return to; }
extern "C" void *memcpy(void *to, const void *from, size_t n) { for (size_t i = 0; i < n; i++) ((volatile uint8_t *)to)[i] = ((const uint8_t *)from)[i]; return to; }

// What the sketch uses of Arduino
const int OUTPUT = 1;
inline void pinMode(int, int) {}
inline void digitalWrite(int pin, int isOn) { boardPin(pin, isOn); }
inline uint32_t millis() { return boardMillis(); }
inline void delay(int) {}
inline void *malloc(size_t bytes) {
  alignas(8) static uint8_t room[96 * 1024];
  return bytes <= sizeof(room) ? room : nullptr;
}

class String {
 public:
  size_t length() const { return size; }
  const char *c_str() const { return text; }
  String &operator+=(char c) {
    if (size < sizeof(text) - 1) text[size++] = c;
    text[size] = 0;
    return *this;
  }
  String &operator=(const char *from) {
    size = 0;
    text[0] = 0;
    while (*from) *this += *from++;
    return *this;
  }

 private:
  char text[402] = "";
  size_t size = 0;
};

static char typed[512];
static int typedLength = 0, typedAt = 0;

struct {
  void begin(int) {}
  int available() { return typedLength - typedAt; }
  char read() { return typed[typedAt++]; }
  void print(const char *text) {
    int n = 0;
    while (text[n]) n++;
    boardWrite(text, n);
  }
  void println(const char *text) { print(text); print("\n"); }
  // Only %s and %d
  void printf(const char *format, ...) {
    va_list list;
    va_start(list, format);
    for (const char *f = format; *f; f++) {
      if (*f != '%') {
        boardWrite(f, 1);
      } else if (*++f == 's') {
        print(va_arg(list, const char *));
      } else {
        int number = va_arg(list, int);
        char digits[12];
        int at = 12;
        unsigned rest = number < 0 ? -(unsigned)number : number;
        do digits[--at] = '0' + rest % 10; while (rest /= 10);
        if (number < 0) digits[--at] = '-';
        boardWrite(digits + at, 12 - at);
      }
    }
    va_end(list);
  }
} Serial;

#include "esp32_pump/esp32_pump.ino"

extern "C" void __wasm_call_ctors();
EXPORT("setup") void boardSetup() {
  __wasm_call_ctors();
  setup();
}
EXPORT("loop") void boardLoop() { loop(); }
// Where to put the typed text, as UTF-8 with a line end
EXPORT("typed") char *boardTyped(int length) {
  typedAt = 0;
  typedLength = length < (int)sizeof(typed) ? length : sizeof(typed);
  return typed;
}
