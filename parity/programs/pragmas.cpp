#include <bits/stdc++.h>
#pragma GCC optimize("O3,unroll-loops")
#pragma GCC target("avx2,bmi,bmi2,lzcnt,popcnt")
using namespace std;
int main() {
    int n = 1000;
    vector<int> a(n), b(n), c(n);
    for (int i = 0; i < n; i++) a[i] = i, b[i] = i * 3;
    for (int i = 0; i < n; i++) c[i] = a[i] ^ b[i];
    cout << accumulate(c.begin(), c.end(), 0LL) << '\n';
}
