#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    vector<vector<int>> graph(n);
    for (int i = 1; i < n; i++) graph[i - 1].push_back(i), graph[i].push_back(i - 1);
    vector<int> size(n), depth(n);
    auto dfs = [&](auto&& self, int at, int parent) -> void {
        size[at] = 1;
        for (int next : graph[at]) {
            if (next == parent) continue;
            depth[next] = depth[at] + 1;
            self(self, next, at);
            size[at] += size[next];
        }
    };
    dfs(dfs, 0, -1);
    cout << size[0] << ' ' << depth[n - 1] << ' ' << accumulate(size.begin(), size.end(), 0LL) << '\n';
}
