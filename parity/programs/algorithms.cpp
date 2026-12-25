#include <bits/stdc++.h>
using namespace std;
int main() {
    vector<int> a{5, 3, 8, 1, 9, 2, 7};
    nth_element(a.begin(), a.begin() + 3, a.end());
    cout << a[3] << ' ';
    sort(a.rbegin(), a.rend());
    cout << a[0] << ' ' << (lower_bound(a.begin(), a.end(), 7, greater<int>()) - a.begin()) << ' ' << binary_search(a.rbegin(), a.rend(), 8) << '\n';
    vector<int> p(4);
    iota(p.begin(), p.end(), 1);
    int count = 0;
    do count += p[0] < p[3]; while (next_permutation(p.begin(), p.end()));
    cout << count << ' ' << is_sorted(p.begin(), p.end()) << ' ' << inner_product(p.begin(), p.end(), p.begin(), 0) << '\n';
    vector<pair<int, char>> v{{2, 'a'}, {1, 'b'}, {2, 'c'}, {1, 'd'}};
    stable_sort(v.begin(), v.end(), [](auto& x, auto& y) { return x.first < y.first; });
    for (auto [x, c] : v) cout << x << c;
    vector<int> u{1, 1, 2, 2, 2, 3};
    u.erase(unique(u.begin(), u.end()), u.end());
    partial_sum(u.begin(), u.end(), u.begin());
    cout << ' ' << u.back() << ' ' << __gcd(12, 18) << gcd(8, 12) << lcm(4, 6) << ' ' << *max_element(u.begin(), u.end()) << ' ' << clamp(15, 0, 9) << ' ' << midpoint(1, 4) << '\n';
}
