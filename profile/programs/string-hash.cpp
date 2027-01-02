#include <bits/stdc++.h>
using namespace std;
using ull = unsigned long long;
using i128 = __int128;
const ull M = (1ULL << 61) - 1;
ull mul(ull a, ull b) {
    i128 r = (i128)a * b;
    ull x = (r & M) + (r >> 61);
    return x >= M ? x - M : x;
}
int main() {
    string s, p;
    cin >> s >> p;
    mt19937_64 rng(chrono::steady_clock::now().time_since_epoch().count());
    ull B = rng() % (M - 1000) + 500;
    vector<ull> h(s.size() + 1), w(s.size() + 1, 1);
    for (size_t i = 0; i < s.size(); i++) {
        h[i + 1] = (mul(h[i], B) + s[i]) % M;
        w[i + 1] = mul(w[i], B);
    }
    ull hp = 0;
    for (char c : p) hp = (mul(hp, B) + c) % M;
    int ans = 0;
    for (size_t i = 0; i + p.size() <= s.size(); i++)
        ans += (h[i + p.size()] + M - mul(h[i], w[p.size()])) % M == hp;
    cout << ans << '\n';
}
