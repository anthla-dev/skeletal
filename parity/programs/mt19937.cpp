#include <bits/stdc++.h>
using namespace std;
int main() {
    mt19937 a(5489);
    mt19937_64 b(1);
    unsigned long long x = 0;
    for (int i = 0; i < 10000; i++) x ^= a() ^ b();
    cout << a() << ' ' << b() << ' ' << x << '\n';
}
