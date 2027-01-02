#include <bits/stdc++.h>
using namespace std;
template <int N> constexpr auto sieve() {
    array<bool, N + 1> composite{};
    for (int i = 2; i * i <= N; i++)
        if (!composite[i])
            for (int j = i * i; j <= N; j += i) composite[j] = true;
    return composite;
}
constexpr auto COMPOSITE = sieve<1000>();
static_assert(!COMPOSITE[997] && COMPOSITE[999]);
template <unsigned N> struct Fibonacci {
    static constexpr unsigned long long value = Fibonacci<N - 1>::value + Fibonacci<N - 2>::value;
};
template <> struct Fibonacci<0> {
    static constexpr unsigned long long value = 0;
};
template <> struct Fibonacci<1> {
    static constexpr unsigned long long value = 1;
};
template <typename T>
concept Number = is_arithmetic_v<T>;
template <Number T> T gcd_of(T a, T b) { return b == 0 ? a : gcd_of(b, a % b); }
template <typename T> auto describe(const T& value) {
    if constexpr (is_same_v<T, string>)
        return "text of " + to_string(value.size());
    else if constexpr (requires { value.begin(); })
        return "list of " + to_string(distance(value.begin(), value.end()));
    else
        return "number " + to_string(value);
}
consteval int cube(int x) { return x * x * x; }
template <size_t... I> constexpr auto squares(index_sequence<I...>) { return array{(I * I)...}; }
template <class T, size_t N, size_t M> using Table = array<array<T, M>, N>;
struct Version {
    int major, minor;
    auto operator<=>(const Version&) const = default;
};
int main() {
    int primes = 0;
    for (int i = 2; i <= 1000; i++) primes += !COMPOSITE[i];
    cout << primes << ' ' << Fibonacci<90>::value << ' ' << cube(7) << ' ' << gcd_of(84LL, 36LL) << '\n';
    cout << describe(string("abc")) << ", " << describe(vector{1, 2, 3}) << ", " << describe(2.5) << '\n';
    constexpr auto table = squares(make_index_sequence<12>{});
    cout << accumulate(table.begin(), table.end(), size_t{}) << '\n';
    Table<int, 3, 4> t{};
    for (auto& row : t) iota(row.begin(), row.end(), &row - &t[0]);
    cout << t[2][3] << ' ' << (Version{1, 2} < Version{1, 10}) << ' ' << numeric_limits<long long>::max()
         << '\n';
    tuple<int, string, double> all{1, "two", 3.0};
    apply([](auto&&... part) { ((cout << part << ' '), ...); }, all);
    auto [a, b, c] = all;
    cout << a + c << b << ' ' << get<1>(all).size() << '\n';
}
