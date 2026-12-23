#include <bits/stdc++.h>
using namespace std;
int d[1005][1005];
__attribute__((noinline)) void relax(int n, int k) {
    for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) d[i][j] = min(d[i][j], d[i][k] + d[k][j]);
}
int main() {
    int n; cin >> n;
    unsigned s = 12345;
    for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) { s = s * 1103515245u + 12345u; d[i][j] = i == j ? 0 : (int)((s >> 8) % 1000) + 1; }
    for (int k = 0; k < n; k++) relax(n, k);
    long long sum = 0;
    for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) sum += d[i][j];
    cout << sum << '\n';
}
