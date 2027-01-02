#include <bits/stdc++.h>
using namespace std;
using ll = long long;
int main() {
    int n, k;
    cin >> n >> k;
    vector<vector<pair<int, int>>> g(n);
    for (int i = 0; i + 1 < n; ++i) {
        int a, b, w;
        cin >> a >> b >> w;
        g[--a].emplace_back(--b, w);
        g[b].emplace_back(a, w);
    }
    vector<int> size(n);
    vector<bool> gone(n);
    auto measure = [&](auto self, int u, int p) -> int {
        size[u] = 1;
        for (auto [v, w] : g[u])
            if (v != p && !gone[v]) size[u] += self(self, v, u);
        return size[u];
    };
    ll pairs = 0;
    unordered_map<int, int> depths;
    vector<int> order;
    auto walk = [&](auto self, int u, int p, int depth, vector<int>& out) -> void {
        out.push_back(depth);
        for (auto [v, w] : g[u])
            if (v != p && !gone[v]) self(self, v, u, depth + w, out);
    };
    function<void(int)> decompose = [&](int root) {
        int all = measure(measure, root, -1), u = root, p = -1;
        for (bool moved = true; moved;) {
            moved = false;
            for (auto [v, w] : g[u])
                if (v != p && !gone[v] && size[v] * 2 > all) {
                    p = u, u = v, moved = true;
                    break;
                }
        }
        order.push_back(u);
        gone[u] = true;
        depths.clear();
        depths[0] = 1;
        for (auto [v, w] : g[u]) {
            if (gone[v]) continue;
            vector<int> found;
            walk(walk, v, u, w, found);
            for (int d : found)
                if (auto it = depths.find(k - d); it != depths.end()) pairs += it->second;
            for (int d : found) ++depths[d];
        }
        for (auto [v, w] : g[u])
            if (!gone[v]) decompose(v);
    };
    decompose(0);
    cout << pairs << '\n';
    vector<pair<ll, int>> events;
    for (int i = 0; i < n; i++) events.emplace_back(1LL * order[i] * 7919 % 1009, i);
    ranges::sort(events, greater{}, &pair<ll, int>::first);
    partial_sort(order.begin(), order.begin() + min(n, 5), order.end());
    nth_element(events.begin(), events.begin() + n / 2, events.end());
    cout << events[n / 2].first << ' ' << order[0] << '\n';
}
