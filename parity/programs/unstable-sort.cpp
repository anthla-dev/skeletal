#include <bits/stdc++.h>
using namespace std;
int main() {
    vector<pair<int, int>> v;
    for (int i = 0; i < 60; i++) v.push_back({i * 7 % 3, i});
    sort(v.begin(), v.end(), [](auto& a, auto& b) { return a.first < b.first; });
    for (auto [key, i] : v) cout << i << ' ';
    cout << '\n';
}
