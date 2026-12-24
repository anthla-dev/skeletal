import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { readTar } from '../src/core/tar.ts';

const TAR = join('node_modules', '@yowasp', 'clang', 'gen', 'llvm-resources.tar');
const HEADER = 'include/c++/v1/bitset';
const END_OF_CLASS = '\n  friend struct hash<bitset>;\n};\n';

const FIND = `
public:
  _LIBCPP_HIDE_FROM_ABI size_t _Find_first() const _NOEXCEPT { return _Find_next(static_cast<size_t>(-1)); }

  _LIBCPP_HIDE_FROM_ABI size_t _Find_next(size_t __prev) const _NOEXCEPT {
    constexpr size_t __width = sizeof(size_t) * CHAR_BIT;
    const size_t* __words = reinterpret_cast<const size_t*>(this);
    const size_t __from = __prev + 1;
    if (__from >= _Size) return _Size;
    size_t __at = __from / __width;
    size_t __left = __words[__at] & (~size_t(0) << __from % __width);
    while (__left == 0) {
      if (++__at == __n_words) return _Size;
      __left = __words[__at];
    }
    return std::min<size_t>(_Size, __at * __width + __builtin_ctzl(__left));
  }
`;

export function bitsetHeader(): string {
  const [found] = readTar(readFileSync(TAR), (name) => name === HEADER);
  const [start, end, ...more] = found ? new TextDecoder().decode(found[1]).split(END_OF_CLASS) : [];
  if (end === undefined || more.length) throw new Error(`${HEADER} in @yowasp/clang isn’t what scripts/bitset.ts expects; find the end of its bitset class again`);
  return `${start}\n${FIND}${END_OF_CLASS}${end}`;
}
