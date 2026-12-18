#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    vector<vector<int>> wall(n, vector<int>(n)), dist(n, vector<int>(n, -1));
    unsigned x = 3;
    for (auto& row : wall) for (auto& w : row) { x ^= x << 13; x ^= x >> 17; x ^= x << 5; w = x % 10 < 3; }
    wall[0][0] = 0;
    deque<pair<int, int>> q{{0, 0}};
    dist[0][0] = 0;
    int dr[] = {1, -1, 0, 0}, dc[] = {0, 0, 1, -1};
    long long total = 0;
    while (!q.empty()) {
        auto [r, c] = q.front();
        q.pop_front();
        total += dist[r][c];
        for (int d = 0; d < 4; d++) {
            int nr = r + dr[d], nc = c + dc[d];
            if (nr < 0 || nc < 0 || nr >= n || nc >= n || wall[nr][nc] || dist[nr][nc] >= 0) continue;
            dist[nr][nc] = dist[r][c] + 1;
            q.push_back({nr, nc});
        }
    }
    cout << total << '\n';
}
