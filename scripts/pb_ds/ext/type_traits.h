#pragma once
#include <type_traits>
namespace __gnu_cxx {
template <bool choice, class First, class Second>
struct __conditional_type {
  using __type = std::conditional_t<choice, First, Second>;
};
}
