#include <bits/stdc++.h>
using namespace std;
const long long MOD = 1'000'000'007;
int main() {
    int n;
    cin >> n;
    vector<vector<long long>> a(n, vector<long long>(n)), b(a), c(n, vector<long long>(n));
    for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) { a[i][j] = (i * 31 + j) % MOD; b[i][j] = (j * 17 + i) % MOD; }
    for (int i = 0; i < n; i++)
        for (int k = 0; k < n; k++) {
            long long x = a[i][k];
            for (int j = 0; j < n; j++) c[i][j] = (c[i][j] + x * b[k][j]) % MOD;
        }
    long long h = 0;
    for (int i = 0; i < n; i++) h = (h * 131 + c[i][i]) % MOD;
    cout << h << '\n';
}
