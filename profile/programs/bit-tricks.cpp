#include <bits/stdc++.h>
using namespace std;
typedef unsigned long long ull;
struct Basis {
    array<ull, 64> b{};
    int rank = 0;
    bool add(ull x) {
        for (int i = 63; i >= 0 && x; i--) {
            if (!(x >> i & 1)) continue;
            if (!b[i]) {
                b[i] = x;
                rank++;
                return true;
            }
            x ^= b[i];
        }
        return false;
    }
    ull largest() const {
        ull r = 0;
        for (int i = 63; i >= 0; i--) r = max(r, r ^ b[i]);
        return r;
    }
};
union Bits {
    float value;
    unsigned raw;
};
struct Packed {
    unsigned kind : 3, count : 13;
    bool used : 1;
};
int main() {
    int n;
    cin >> n;
    vector<ull> a(n);
    Basis basis;
    for (auto& x : a) cin >> x, basis.add(x);
    cout << basis.rank << ' ' << basis.largest() << '\n';
    ull all = 0;
    for (ull x : a) all ^= x;
    cout << __builtin_popcountll(all) << ' ' << (all ? __builtin_clzll(all) : 64) << ' '
         << (all ? __builtin_ctzll(all) : 64) << ' ' << __builtin_parityll(all) << '\n';
    int mask = 0b101101, subsets = 0;
    for (int s = mask; s; s = (s - 1) & mask) subsets += s % 3 == 0;
    for (int i = 0; i < 8; i++) cout << (i ^ i >> 1) << " \n"[i == 7];
    unsigned low = mask & -mask, next = mask + low;
    next |= ((mask ^ next) / low) >> 2;
    cout << subsets << ' ' << next << ' ' << bit_ceil(37u) << ' ' << popcount(255u) << ' ' << rotl(1u, 31)
         << ' ' << bit_width(1000u) << '\n';
    Bits bits{.value = 1.5f};
    Packed packed{5, 8000, true};
    packed.count += 200;
    cout << hex << showbase << bits.raw << dec << ' ' << packed.kind << ' ' << packed.count << ' '
         << sizeof(packed) << '\n';
    vector<int> f(1 << 10);
    for (int i = 0; i < 1 << 10; i++) f[i] = i * 7 % 11;
    for (int b = 0; b < 10; b++)
        for (int m = 0; m < 1 << 10; m++)
            if (m & 1 << b) f[m] += f[m ^ 1 << b];
    cout << f.back() << ' ' << bitset<16>(mask) << ' ' << bitset<16>("1010").to_ulong() << '\n';
}
