#include <bits/stdc++.h>
using namespace std;
int main() {
    int n, q;
    cin >> n >> q;
    const int L = 18;
    vector<array<int, L>> up(n + 1);
    vector<int> dep(n + 1);
    for (int i = 2; i <= n; i++) {
        cin >> up[i][0];
        dep[i] = dep[up[i][0]] + 1;
    }
    up[1][0] = 1;
    for (int j = 1; j < L; j++)
        for (int i = 1; i <= n; i++) up[i][j] = up[up[i][j - 1]][j - 1];
    auto lca = [&](int a, int b) {
        if (dep[a] < dep[b]) swap(a, b);
        for (int j = L - 1; j >= 0; j--)
            if (dep[a] - (1 << j) >= dep[b]) a = up[a][j];
        if (a == b) return a;
        for (int j = L - 1; j >= 0; j--)
            if (up[a][j] != up[b][j]) a = up[a][j], b = up[b][j];
        return up[a][0];
    };
    while (q--) {
        int a, b;
        cin >> a >> b;
        cout << lca(a, b) << "\n";
    }
}
