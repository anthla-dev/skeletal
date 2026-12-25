#include <bits/stdc++.h>
using namespace std;
template <size_t N> void walk(initializer_list<size_t> on) {
    bitset<N> b;
    for (size_t i : on) b[i] = 1;
    cout << N << ':';
    for (size_t i = b._Find_first(); i < b.size(); i = b._Find_next(i)) cout << ' ' << i;
    cout << " end " << b._Find_first() << ' ' << b._Find_next(N - 1) << ' ' << b._Find_next(N) << ' ' << b._Find_next(N + 100) << '\n';
}
int main() {
    walk<1>({0});
    walk<1>({});
    walk<31>({0, 30});
    walk<32>({31});
    walk<33>({31, 32});
    walk<64>({0, 31, 32, 63});
    walk<65>({64});
    walk<1000>({5, 64, 999});
    walk<1000>({});
    walk<4096>({4095});
    bitset<100000> sieve;
    sieve.set();
    sieve[0] = sieve[1] = 0;
    for (size_t p = sieve._Find_first(); p * p < sieve.size(); p = sieve._Find_next(p))
        for (size_t m = p * p; m < sieve.size(); m += p) sieve[m] = 0;
    size_t last = 0, count = 0;
    for (size_t p = sieve._Find_first(); p < sieve.size(); p = sieve._Find_next(p)) last = p, count++;
    cout << count << ' ' << last << '\n';
}
