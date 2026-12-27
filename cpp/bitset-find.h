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
