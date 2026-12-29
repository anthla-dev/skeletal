#include <bits/stdc++.h>
using namespace std;

int main() {
    int n;
    cin >> n;
    vector<vector<int>> path(n);
    for (int i = 1; i < n; i++) {
        path[i - 1].push_back(i);
        path[i].push_back(i - 1);
    }
    vector<int> below(n);
    auto visit = [&](auto&& self, int at, int from) -> void {
        below[at] = 1;
        for (int next : path[at]) {
            if (next == from) continue;
            self(self, next, at);
            below[at] += below[next];
        }
    };
    for (int turn = 0; turn < 5; turn++) visit(visit, 0, -1);
    cout << below[0] << '\n';
}
