#include <bits/stdc++.h>
using namespace std;
struct Point { int x = 0, y = 0; auto operator<=>(const Point&) const = default; };
template <class T> concept Number = is_arithmetic_v<T>;
template <Number T> T twice(T x) { return x * 2; }
constexpr int cube(int x) { return x * x * x; }
int main() {
    int n;
    cin >> n;
    int row[n];
    for (int i = 0; i < n; i++) row[i] = cube(i);
    Point p{.y = 3}, q{1, 2};
    auto [x, y] = max(p, q);
    cout << row[n - 1] << ' ' << (p < q) << x << y << ' ' << twice(2.5) << twice(4) << '\n';
    auto fib = [memo = map<int, long long>{}](this auto&& self, int k) -> long long { return k < 2 ? k : memo.contains(k) ? memo[k] : memo[k] = self(k - 1) + self(k - 2); };
    cout << fib(80) << '\n';
    variant<int, string> v = "text";
    optional<int> none;
    cout << v.index() << none.value_or(7) << get<string>(v) << '\n';
}
