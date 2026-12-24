#pragma once
#include <limits>
namespace __gnu_cxx {
template <class T>
struct __numeric_traits {
  static constexpr T __min = std::numeric_limits<T>::min();
  static constexpr T __max = std::numeric_limits<T>::max();
};
}
