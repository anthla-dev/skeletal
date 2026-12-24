#pragma once
#include <cstddef>
#include <cstdlib>
#define _GLIBCXX_VISIBILITY(V)
#define _GLIBCXX_BEGIN_NAMESPACE_VERSION
#define _GLIBCXX_END_NAMESPACE_VERSION
#define _GLIBCXX_NODISCARD [[nodiscard]]
#define _GLIBCXX_STD_C std
#define _GLIBCXX_THROW_OR_ABORT(exception) std::abort()
#define __N(text) text
#define __try if (true)
#define __catch(exception) if (false)
#define __throw_exception_again
#define _GLIBCXX_DEBUG_ASSERT(condition)
#define _GLIBCXX_DEBUG_ONLY(statement)
