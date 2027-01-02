#include <bits/stdc++.h>
using namespace std;

void sort_all(int n, int a[]) { sort(a, a + n); }

int largest(int n) {
    int a[n];
    for (int i = 0; i < n; i++) cin >> a[i];
    return *max_element(a, a + n);
}

int main() {
    int t;
    cin >> t;
    while (t--) {
        int n, m;
        cin >> n >> m;
        int a[n], grid[n][m];
        for (int i = 0; i < n; i++) cin >> a[i];
        for (int i = 0; i < n; i++)
            for (int j = 0; j < m; j++) cin >> grid[i][j];
        sort_all(n, a);
        long long sums[n + 1];
        memset(sums, 0, sizeof sums);
        for (int i = 1; i <= n; i++) sums[i] = sums[i - 1] + a[i - 1];
        if (sums[n] < 0) continue;
        vector<int> next[n + 1];
        string names[n];
        for (int i = 0; i < n; i++) {
            next[i].push_back(i);
            cin >> names[i];
        }
        sort(names, names + n);
        for (auto x : a) cout << x << ' ';
        cout << largest(n) << sums[n] << names[0] << next[0].size() << grid[n - 1][0] << endl;
    }
}
