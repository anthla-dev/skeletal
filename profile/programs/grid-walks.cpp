#include <bits/stdc++.h>
using namespace std;
int n, m;
vector<string> grid;
bool seen[1005][1005];
int dist[1005][1005];
const int dx[] = {1, -1, 0, 0}, dy[] = {0, 0, 1, -1};
const string names = "DURL";
bool inside(int x, int y) { return x >= 0 && y >= 0 && x < n && y < m; }
int fill(int x, int y) {
    if (!inside(x, y) || seen[x][y] || grid[x][y] == '#') return 0;
    seen[x][y] = true;
    return 1 + fill(x + 1, y) + fill(x - 1, y) + fill(x, y + 1) + fill(x, y - 1);
}
int main() {
    cin >> n >> m;
    grid.resize(n);
    for (auto& row : grid) cin >> row;
    int rooms = 0, largest = 0;
    for (int i = 0; i < n; i++)
        for (int j = 0; j < m; j++)
            if (int size = fill(i, j); size > 0) rooms++, largest = max(largest, size);
    cout << rooms << " " << largest << endl;
    pair<int, int> from{-1, -1}, to{-1, -1};
    for (int i = 0; i < n; i++) {
        size_t a = grid[i].find('A'), b = grid[i].find('B');
        if (a != string::npos) from = {i, a};
        if (b != string::npos) to = {i, (int)b};
    }
    if (from.first < 0 || to.first < 0) return 0;
    memset(dist, -1, sizeof dist);
    map<pair<int, int>, int> came;
    queue<pair<int, int>> q;
    q.push(from);
    dist[from.first][from.second] = 0;
    while (!q.empty()) {
        auto [x, y] = q.front();
        q.pop();
        for (int d = 0; d < 4; d++) {
            int a = x + dx[d], b = y + dy[d];
            if (!inside(a, b) || grid[a][b] == '#' || dist[a][b] != -1) continue;
            dist[a][b] = dist[x][y] + 1;
            came[{a, b}] = d;
            q.emplace(a, b);
        }
    }
    if (dist[to.first][to.second] == -1) {
        cout << "NO\n";
        return 0;
    }
    string path;
    for (auto at = to; at != from;) {
        int d = came[at];
        path += names[d];
        at.first -= dx[d], at.second -= dy[d];
    }
    reverse(path.begin(), path.end());
    cout << "YES\n" << path.size() << "\n" << path << "\n";
    deque<array<int, 3>> around{{from.first, from.second, 0}};
    vector<vector<int>> walls(n, vector<int>(m, INT_MAX));
    walls[from.first][from.second] = 0;
    while (!around.empty()) {
        auto [x, y, w] = around.front();
        around.pop_front();
        if (w > walls[x][y]) continue;
        for (int d = 0; d < 4; d++) {
            int a = x + dx[d], b = y + dy[d];
            if (!inside(a, b)) continue;
            int next = w + (grid[a][b] == '#');
            if (next >= walls[a][b]) continue;
            walls[a][b] = next;
            if (next == w)
                around.push_front({a, b, next});
            else
                around.push_back({a, b, next});
        }
    }
    for (auto& row : walls) {
        for (int x : row) cout << setw(3) << x;
        cout << '\n';
    }
}
