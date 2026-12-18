#include <bits/stdc++.h>
using namespace std;
static int dp[5001][5001];
int main() {
    int n; cin >> n;
    string a(n, 'a'), b(n, 'a');
    unsigned s = 7;
    for (int i = 0; i < n; i++) { s = s * 1103515245u + 12345u; a[i] = 'a' + (s >> 16) % 4; s = s * 1103515245u + 12345u; b[i] = 'a' + (s >> 16) % 4; }
    for (int i = 1; i <= n; i++) for (int j = 1; j <= n; j++)
        dp[i][j] = a[i - 1] == b[j - 1] ? dp[i - 1][j - 1] + 1 : max(dp[i - 1][j], dp[i][j - 1]);
    cout << dp[n][n] << '\n';
}
