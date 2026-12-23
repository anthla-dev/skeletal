#include <cerrno>
#include <cstdio>
#include <cstdlib>
#include <iostream>
#include <limits>
#include <new>
#include <stdio_ext.h>
#include <streambuf>
#include <string>
#include <unistd.h>

namespace {

using Traits = std::char_traits<char>;

class StdioIn final : public std::streambuf {
protected:
  int_type underflow() override {
    int c = std::getc(stdin);
    if (c == EOF) return Traits::eof();
    std::ungetc(c, stdin);
    return c;
  }
  int_type uflow() override {
    int c = std::getc(stdin);
    return c == EOF ? Traits::eof() : c;
  }
  int_type pbackfail(int_type c) override {
    if (Traits::eq_int_type(c, Traits::eof())) return Traits::eof();
    return std::ungetc(c, stdin) == EOF ? Traits::eof() : c;
  }
  std::streamsize xsgetn(char* s, std::streamsize n) override {
    return static_cast<std::streamsize>(std::fread(s, 1, static_cast<std::size_t>(n), stdin));
  }
};

class StdioOut final : public std::streambuf {
protected:
  int_type overflow(int_type c) override {
    if (Traits::eq_int_type(c, Traits::eof())) return Traits::not_eof(c);
    return std::putc(c, stdout) == EOF ? Traits::eof() : c;
  }
  std::streamsize xsputn(const char* s, std::streamsize n) override {
    return static_cast<std::streamsize>(std::fwrite(s, 1, static_cast<std::size_t>(n), stdout));
  }
  int sync() override { return std::fflush(stdout); }
};

class FdIn final : public std::streambuf {
  char buffer[1 << 16];

protected:
  int_type underflow() override {
    std::size_t held = 0;
    const char* pending = __freadahead(stdin) ? __freadptr(stdin, &held) : nullptr;
    std::size_t got = 0;
    if (pending && held) {
      got = held < sizeof buffer ? held : sizeof buffer;
      Traits::copy(buffer, pending, got);
      __freadptrinc(stdin, got);
    } else {
      ssize_t n = read(0, buffer, sizeof buffer);
      if (n <= 0) return Traits::eof();
      got = static_cast<std::size_t>(n);
    }
    setg(buffer, buffer, buffer + got);
    return Traits::to_int_type(*gptr());
  }
};

class FdOut final : public std::streambuf {
  char buffer[1 << 16];

  bool drain() {
    for (char* p = pbase(); p < pptr();) {
      ssize_t n = write(1, p, static_cast<std::size_t>(pptr() - p));
      if (n <= 0) return false;
      p += n;
    }
    setp(buffer, buffer + sizeof buffer);
    return true;
  }

protected:
  int_type overflow(int_type c) override {
    if (!drain()) return Traits::eof();
    if (!Traits::eq_int_type(c, Traits::eof())) {
      *pptr() = Traits::to_char_type(c);
      pbump(1);
    }
    return Traits::not_eof(c);
  }
  std::streamsize xsputn(const char* s, std::streamsize n) override {
    if (n > epptr() - pptr()) {
      if (!drain()) return 0;
      if (n > epptr() - pptr()) {
        for (std::streamsize done = 0; done < n;) {
          ssize_t wrote = write(1, s + done, static_cast<std::size_t>(n - done));
          if (wrote <= 0) return done;
          done += wrote;
        }
        return n;
      }
    }
    Traits::copy(pptr(), s, static_cast<std::size_t>(n));
    pbump(static_cast<int>(n));
    return n;
  }
  int sync() override { return drain() ? 0 : -1; }

public:
  FdOut() { setp(buffer, buffer + sizeof buffer); }
};

template <class T>
T& forever() {
  alignas(T) static unsigned char storage[sizeof(T)];
  static T* object = new (storage) T();
  return *object;
}

bool unsynced = false;

__attribute__((constructor(200))) void useStdio() {
  std::cin.rdbuf(&forever<StdioIn>());
  std::cout.rdbuf(&forever<StdioOut>());
}

bool isSpace(int c) { return c == ' ' || (c >= '\t' && c <= '\r'); }

bool plainInput(const std::istream& is) { return (is.flags() & std::ios_base::basefield) == std::ios_base::dec; }

bool plainOutput(const std::ostream& os) {
  constexpr auto shape = std::ios_base::basefield | std::ios_base::showpos | std::ios_base::showbase;
  return (os.flags() & shape) == std::ios_base::dec && os.width() == 0;
}

int skipSpace(std::istream& is, std::streambuf* in) {
  int c = in->sgetc();
  if (is.flags() & std::ios_base::skipws) {
    while (isSpace(c)) c = in->snextc();
  }
  return c;
}

template <class T>
std::istream& readInteger(std::istream& is, T& value) {
  std::istream::sentry guard(is, true);
  if (!guard) return is;
  std::streambuf* in = is.rdbuf();
  int c = skipSpace(is, in);
  if (c == EOF && (is.flags() & std::ios_base::skipws)) {
    is.setstate(std::ios_base::eofbit | std::ios_base::failbit);
    return is;
  }
  bool negative = false;
  if (c == '-' || c == '+') {
    negative = c == '-';
    c = in->snextc();
  }
  unsigned long long magnitude = 0;
  bool digits = false;
  bool overflow = false;
  while (c >= '0' && c <= '9') {
    digits = true;
    auto digit = static_cast<unsigned long long>(c - '0');
    if (magnitude > (std::numeric_limits<unsigned long long>::max() - digit) / 10) overflow = true;
    else magnitude = magnitude * 10 + digit;
    c = in->snextc();
  }
  std::ios_base::iostate state = c == EOF ? std::ios_base::eofbit : std::ios_base::goodbit;
  using Limits = std::numeric_limits<T>;
  if (!digits) {
    value = 0;
    state |= std::ios_base::failbit;
  } else if constexpr (Limits::is_signed) {
    auto most = static_cast<unsigned long long>(Limits::max()) + (negative ? 1 : 0);
    if (overflow || magnitude > most) {
      value = negative ? Limits::min() : Limits::max();
      state |= std::ios_base::failbit;
    } else {
      value = negative ? static_cast<T>(0 - magnitude) : static_cast<T>(magnitude);
    }
  } else {
    if (overflow || magnitude > Limits::max()) {
      value = Limits::max();
      state |= std::ios_base::failbit;
    } else {
      value = negative ? static_cast<T>(0 - magnitude) : static_cast<T>(magnitude);
    }
  }
  if (state) is.setstate(state);
  return is;
}

constexpr char FLOAT_ATOMS[] = "0123456789abcdefABCDEFxX+-pP";

char upper(char c) { return c >= 'a' && c <= 'z' ? static_cast<char>(c - 'a' + 'A') : c; }

char lower(char c) { return c >= 'A' && c <= 'Z' ? static_cast<char>(c - 'A' + 'a') : c; }

bool startsNumber(char c) { return (c >= '0' && c <= '9') || c == '.'; }

bool takeFloatChar(std::string& text, char ch, bool& inUnits, char& exponent) {
  if (ch == '.') {
    if (!inUnits) return false;
    inUnits = false;
  } else if (!Traits::find(FLOAT_ATOMS, sizeof FLOAT_ATOMS - 1, ch)) {
    return false;
  } else if (ch == '-' || ch == '+') {
    if (!text.empty() && upper(text.back()) != upper(exponent)) return false;
  } else if (ch == 'x' || ch == 'X') {
    exponent = 'P';
  } else if (upper(ch) == exponent) {
    exponent = lower(exponent);
    inUnits = false;
  }
  text.push_back(ch);
  return true;
}

bool badStart(const std::string& text) {
  bool signed_ = !text.empty() && (text[0] == '-' || text[0] == '+');
  if (!signed_) return !text.empty() && !startsNumber(text[0]);
  return text.size() >= 2 && !startsNumber(text[1]);
}

std::istream& readDouble(std::istream& is, double& value) {
  std::istream::sentry guard(is, true);
  if (!guard) return is;
  std::streambuf* in = is.rdbuf();
  int c = skipSpace(is, in);
  if (c == EOF && (is.flags() & std::ios_base::skipws)) {
    is.setstate(std::ios_base::eofbit | std::ios_base::failbit);
    return is;
  }
  std::string text;
  bool inUnits = true;
  bool started = false;
  char exponent = 'E';
  for (; c != EOF; c = in->snextc()) {
    if (!takeFloatChar(text, static_cast<char>(c), inUnits, exponent)) break;
    if (!started) {
      if (badStart(text)) break;
      started = text.size() >= (text[0] == '-' || text[0] == '+' ? 2u : 1u);
    }
  }
  std::ios_base::iostate state = std::ios_base::goodbit;
  if (text.empty()) {
    value = 0;
    state = std::ios_base::failbit;
  } else {
    int saved = errno;
    errno = 0;
    char* end = nullptr;
    double parsed = std::strtod(text.c_str(), &end);
    int error = errno;
    if (error == 0) errno = saved;
    if (end != text.c_str() + text.size()) {
      value = 0;
      state = std::ios_base::failbit;
    } else {
      value = parsed;
      if (error == ERANGE) state = std::ios_base::failbit;
    }
  }
  if (c == EOF) state |= std::ios_base::eofbit;
  if (state) is.setstate(state);
  return is;
}

template <class T>
std::ostream& writeInteger(std::ostream& os, T value) {
  std::ostream::sentry guard(os);
  if (!guard) return os;
  char buffer[24];
  char* end = buffer + sizeof buffer;
  char* p = end;
  bool negative = false;
  unsigned long long magnitude = 0;
  if constexpr (std::numeric_limits<T>::is_signed) {
    negative = value < 0;
    magnitude = negative ? 0 - static_cast<unsigned long long>(value) : static_cast<unsigned long long>(value);
  } else {
    magnitude = value;
  }
  do {
    *--p = static_cast<char>('0' + magnitude % 10);
    magnitude /= 10;
  } while (magnitude);
  if (negative) *--p = '-';
  if (os.rdbuf()->sputn(p, end - p) != end - p) os.setstate(std::ios_base::badbit);
  return os;
}

const char* floatFormat(std::ios_base::fmtflags flags, bool longDouble) {
  if (flags & (std::ios_base::showpos | std::ios_base::showpoint | std::ios_base::uppercase)) return nullptr;
  auto field = flags & std::ios_base::floatfield;
  if (field == std::ios_base::fixed) return longDouble ? "%.*Lf" : "%.*f";
  if (field == std::ios_base::scientific) return longDouble ? "%.*Le" : "%.*e";
  if (field == std::ios_base::fmtflags{}) return longDouble ? "%.*Lg" : "%.*g";
  return nullptr;
}

template <class T>
bool writeFloat(std::ostream& os, T value) {
  const char* format = os.width() == 0 ? floatFormat(os.flags(), sizeof(T) > sizeof(double)) : nullptr;
  if (!format || os.precision() > 100) return false;
  char text[512];
  int n = std::snprintf(text, sizeof text, format, static_cast<int>(os.precision()), value);
  if (n < 0 || n >= static_cast<int>(sizeof text)) return false;
  std::ostream::sentry guard(os);
  if (guard && os.rdbuf()->sputn(text, n) != n) os.setstate(std::ios_base::badbit);
  return true;
}

}

#define SKELETAL_READ(Type, symbol)                                                      \
  std::istream& realRead_##symbol(std::istream&, Type&) __asm__("__real_" #symbol);     \
  __attribute__((used)) std::istream& wrapRead_##symbol(std::istream& is, Type& value) \
      __asm__("__wrap_" #symbol);                                                       \
  std::istream& wrapRead_##symbol(std::istream& is, Type& value) {                      \
    return plainInput(is) ? readInteger(is, value) : realRead_##symbol(is, value);      \
  }

#define SKELETAL_WRITE(Type, symbol)                                                    \
  std::ostream& realWrite_##symbol(std::ostream&, Type) __asm__("__real_" #symbol);    \
  __attribute__((used)) std::ostream& wrapWrite_##symbol(std::ostream& os, Type value) \
      __asm__("__wrap_" #symbol);                                                      \
  std::ostream& wrapWrite_##symbol(std::ostream& os, Type value) {                     \
    return plainOutput(os) ? writeInteger(os, value) : realWrite_##symbol(os, value);  \
  }

#define SKELETAL_WRITE_FLOAT(Type, Shown, symbol)                                         \
  std::ostream& realWrite_##symbol(std::ostream&, Type) __asm__("__real_" #symbol);      \
  __attribute__((used)) std::ostream& wrapWrite_##symbol(std::ostream& os, Type value)   \
      __asm__("__wrap_" #symbol);                                                        \
  std::ostream& wrapWrite_##symbol(std::ostream& os, Type value) {                       \
    return writeFloat(os, static_cast<Shown>(value)) ? os : realWrite_##symbol(os, value); \
  }

SKELETAL_READ(short, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERs)
SKELETAL_READ(unsigned short, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERt)
SKELETAL_READ(int, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERi)
SKELETAL_READ(unsigned, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERj)
SKELETAL_READ(long, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERl)
SKELETAL_READ(unsigned long, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERm)
SKELETAL_READ(long long, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERx)
SKELETAL_READ(unsigned long long, _ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERy)

SKELETAL_WRITE(short, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEs)
SKELETAL_WRITE(unsigned short, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEt)
SKELETAL_WRITE(int, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEi)
SKELETAL_WRITE(unsigned, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEj)
SKELETAL_WRITE(long, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEl)
SKELETAL_WRITE(unsigned long, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEm)
SKELETAL_WRITE(long long, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEx)
SKELETAL_WRITE(unsigned long long, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEy)

SKELETAL_WRITE_FLOAT(float, double, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEf)
SKELETAL_WRITE_FLOAT(double, double, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEd)
SKELETAL_WRITE_FLOAT(long double, long double, _ZNSt3__213basic_ostreamIcNS_11char_traitsIcEEElsEe)

__attribute__((used)) std::istream& wrapReadDouble(std::istream& is, double& value)
    __asm__("__wrap__ZNSt3__213basic_istreamIcNS_11char_traitsIcEEErsERd");
std::istream& wrapReadDouble(std::istream& is, double& value) { return readDouble(is, value); }

bool realSyncWithStdio(bool) __asm__("__real__ZNSt3__28ios_base15sync_with_stdioEb");
__attribute__((used)) bool wrapSyncWithStdio(bool sync) __asm__("__wrap__ZNSt3__28ios_base15sync_with_stdioEb");
bool wrapSyncWithStdio(bool sync) {
  if (!sync && !unsynced) {
    std::cout.flush();
    std::fflush(stdout);
    std::cin.rdbuf(&forever<FdIn>());
    std::cout.rdbuf(&forever<FdOut>());
    unsynced = true;
  }
  return realSyncWithStdio(sync);
}
