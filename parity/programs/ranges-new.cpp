#include <bits/stdc++.h>
using namespace std;
int main() {
    vector<string> v{"x", "y", "z"};
    for (auto [i, s] : views::enumerate(v)) cout << i << s << ' ';
    for (auto part : views::iota(1, 8) | views::chunk(3)) cout << ranges::distance(part);
    cout << '\n';
}
