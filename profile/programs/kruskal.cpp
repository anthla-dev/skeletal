#include <bits/stdc++.h>
using namespace std;
struct DSU {
    vector<int> p, s;
    DSU(int n) : p(n), s(n, 1) { iota(p.begin(), p.end(), 0); }
    int find(int x) { return p[x] == x ? x : p[x] = find(p[x]); }
    bool unite(int a, int b) {
        a = find(a);
        b = find(b);
        if (a == b) return false;
        if (s[a] < s[b]) swap(a, b);
        p[b] = a;
        s[a] += s[b];
        return true;
    }
};
int main() {
    int n, m;
    cin >> n >> m;
    vector<tuple<int, int, int>> e(m);
    for (auto& [w, a, b] : e) {
        cin >> a >> b >> w;
        a--;
        b--;
    }
    sort(e.begin(), e.end());
    DSU d(n);
    long long total = 0;
    int used = 0;
    for (auto [w, a, b] : e)
        if (d.unite(a, b)) total += w, used++;
    if (used == n - 1)
        cout << total << endl;
    else
        cout << "IMPOSSIBLE" << endl;
}
