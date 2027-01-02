#include <bits/stdc++.h>
using namespace std;
using ll = long long;
using ull = unsigned long long;
using ld = long double;
#define ALONE __attribute__((noinline))
template <class T> ALONE T divisions(T x) {
    return x / 3 + x / 7 + x / 10 + x / 16 + x / 1000 + x % 2 + x % 10 + x % 64 + x % 997;
}
template <class T> ALONE T shifts(T x, int by) {
    return (x << by) ^ (x >> by) ^ (x << 3) ^ (x >> 1) ^ (x * 5) ^ (x * 8) ^ (x * 127) ^ (x + x) ^ -x ^ ~x;
}
template <class T> ALONE T bits(T x) {
    return (x & 0xF) | (x >> 4 & 0x3) | (x & (x - 1)) ^ (x & -x) ^ (x | 1) ^ (x ^ x >> 1);
}
template <class T> ALONE int compares(T a, T b) {
    return (a < b) + 2 * (a <= b) + 4 * (a == b) + 8 * (a != b) + 16 * (a > 0) + 32 * (b >= 1) +
           64 * (a < 0 && b < 0) + 128 * (!a || !b);
}
template <class T> ALONE T choices(T a, T b, T c) {
    return max(a, b) - min(b, c) + (a > b ? a : c) + clamp(a, b < c ? b : c, b < c ? c : b) +
           (a == b ? 1 : 2) + max({a, b, c});
}
template <class T> ALONE T mixed(T a, T b) {
    return b == 0 ? a : (a / b) * b + a % b - (a * b - b * a) + (a + b) * (a - b);
}
template <class T> ALONE ld conversions(T x) {
    return ld(double(x)) + float(x) + int(x) + short(x) + (signed char)(x) + unsigned(x) + ll(x) +
           (unsigned char)(x) + (x ? 1 : 0);
}
template <class T> ALONE T roots(T x) {
    return sqrt(abs(x)) + fabs(x) + floor(x) + ceil(x) + trunc(x) + round(x) + nearbyint(x) + fmod(x, T(3)) +
           pow(x, 2) + pow(x, 3) + hypot(x, T(1)) + cbrt(x) + copysign(T(1), x) + fmin(x, T(2)) +
           fmax(x, T(1));
}
template <class T> ALONE T curves(T x) {
    return sin(x) + cos(x) + tan(x) + atan(x) + atan2(x, T(2)) + exp(x / 10) + log(x * x + 1) +
           log2(x * x + 1) + log10(x * x + 1) + sinh(x / 9) + tanh(x) + asin(x / 100) + acos(x / 100);
}
template <class T> ALONE int kinds(T x) {
    return isnan(x) + 2 * isinf(x) + 4 * signbit(x) + 8 * isfinite(x) + 16 * (x != x) + 32 * (x > 1e18) +
           64 * (x < -1e18);
}
ALONE ll counted(ull x) {
    return __builtin_popcountll(x) + __builtin_clzll(x | 1) + __builtin_ctzll(x | 1) + __builtin_ffsll(x) +
           __builtin_parityll(x) + __builtin_popcount(x) + __builtin_clz(unsigned(x) | 1) +
           __builtin_ctz(unsigned(x) | 1) + __lg(x | 1) + countl_one(x) + countr_zero(x | 8) +
           has_single_bit(x) + bit_floor(x) % 7;
}
ALONE ull swapped(ull x) {
    return __builtin_bswap64(x) ^ __builtin_bswap32(x) ^ rotl(x, 13) ^ rotr(unsigned(x), 7) ^
           rotl(uint8_t(x), 3) ^ (x << 32 | x >> 32);
}
ALONE ll product(ll a, ll b, ll m) { return (__int128)a * b % m; }
ALONE ull high(ull a, ull b) { return ((unsigned __int128)a * b) >> 64; }
ALONE bool overflows(ll a, ll b) {
    ll r;
    int s;
    return __builtin_add_overflow(a, b, &r) | __builtin_mul_overflow(a, b, &r) |
           __builtin_sub_overflow(a, b, &r) | __builtin_add_overflow(a, b, &s) |
           __builtin_mul_overflow(int(a), int(b), &s);
}
ALONE ll power(ll b, ll e, ll m) {
    ll r = 1 % m;
    for (b %= m; e; e >>= 1, b = b * b % m)
        if (e & 1) r = r * b % m;
    return r;
}
ALONE double rounded(double x) {
    return int(x + 0.5) + ll(x * 100) / 100.0 + unsigned(fabs(x)) + lround(x) + llrint(x) + (x - floor(x)) +
           int(x * 1e-3) + float(x) * 0.5f;
}
ALONE int classes(char c) {
    return isdigit(c)               ? c - '0'
           : islower(c)             ? c - 'a' + 10
           : isupper(c)             ? tolower(c) - 'a' + 36
           : isspace(c)             ? -1
           : ispunct(c)             ? -2
           : c == '\n' || c == '\t' ? -3
                                    : -4;
}
ALONE int dense(int x) {
    switch (x) {
        case 0: return 7;
        case 1: return 1;
        case 2: return 9;
        case 3: return 4;
        case 4: return 4;
        case 5: return 2;
        case 6: return 8;
        case 7: return 0;
        default: return -1;
    }
}
ALONE int sparse(int x) {
    switch (x) {
        case 1: return 10;
        case 50: return 20;
        case 1000: return 30;
        case -7: return 40;
        case 100000: return 50;
    }
    return x / 2;
}
ALONE void acts(char c, int& x, int& y) {
    switch (c) {
        case 'U':
        case 'N': y++; break;
        case 'D': y--; break;
        case 'L': x--; [[fallthrough]];
        case 'W': x--; break;
        case 'R': x++; break;
        default: x = y = 0;
    }
}
ALONE ld longs(ld x) {
    return sqrtl(fabsl(x)) + floorl(x) + powl(x, 1.5L) + x * x / 3 - (x > 1 ? x : 1 / (x + 2)) + int(x) +
           ll(x) + double(x) + acosl(-1) + expl(1) + logl(x * x + 1);
}
ALONE int gcds(int a, int b) {
    return gcd(a, b) + lcm(a % 1000, b % 1000) + __gcd(a, b) + midpoint(a, b) + abs(a - b) +
           div(a, b | 1).rem;
}
template <class T> void integers(ll x, ll y) {
    T a = x, b = y;
    cout << +divisions(a) << ' ' << +shifts(a, 2) << ' ' << +bits(a) << ' ' << compares(a, b) << ' '
         << +choices(a, b, T(5)) << ' ' << +mixed(a, b) << ' ' << conversions(a) << '\n';
}
template <class T> void reals(double x, double y) {
    T a = x, b = y;
    cout << compares(a, b) << ' ' << choices(a, b, T(5)) << ' ' << conversions(a) << ' ' << roots(a) << ' '
         << curves(a) << ' ' << kinds(a) << '\n';
}
int main() {
    ll x, y;
    double u, v;
    while (cin >> x >> y >> u >> v) {
        integers<int>(x, y), integers<ll>(x, y), integers<unsigned>(x, y), integers<ull>(x, y),
            integers<short>(x, y), integers<unsigned char>(x, y), integers<signed char>(x, y),
            integers<uint16_t>(x, y);
        reals<double>(u, v), reals<float>(u, v), reals<ld>(u, v);
        cout << counted(x) << ' ' << swapped(x) << ' ' << product(x, y, 1e9 + 7) << ' ' << high(x, y) << ' '
             << overflows(x, y) << ' ' << power(3, abs(x), 998244353) << ' ' << rounded(u) << '\n';
        int a = x, b = y;
        for (char c : to_string(x) + "UDLRx, Z") acts(c, a, b), cout << classes(c) << ' ';
        cout << dense(a & 7) << ' ' << sparse(b) << ' ' << longs(u) << ' ' << gcds(a, b) << ' ' << a << ' '
             << b << endl;
    }
}
