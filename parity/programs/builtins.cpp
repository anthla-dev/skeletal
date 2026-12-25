#include <bits/stdc++.h>
using namespace std;
int main() {
    unsigned long long x = 0xF0F0ULL << 20;
    cout << __builtin_popcountll(x) << ' ' << __builtin_clzll(x) << ' ' << __builtin_ctzll(x) << ' ' << __builtin_parityll(x) << ' ' << __builtin_ffsll(x) << '\n';
    cout << popcount(x) << ' ' << bit_width(x) << ' ' << countl_zero(x) << ' ' << countr_zero(x) << ' ' << has_single_bit(64u) << ' ' << bit_ceil(100u) << '\n';
    int product;
    long long wide;
    cout << __builtin_mul_overflow(100000, 100000, &product) << __builtin_add_overflow(1LL << 62, 1LL << 61, &wide) << ' ' << wide << '\n';
}
