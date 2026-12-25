#include <bits/stdc++.h>
using namespace std;
const int N = 1000005;
vector<int> graph[N];
int seen[N], low[N], timer_, found;
void dfs(int at, int parent) {
    seen[at] = low[at] = ++timer_;
    for (int next : graph[at]) {
        if (next == parent) continue;
        if (seen[next]) low[at] = min(low[at], seen[next]);
        else {
            dfs(next, at);
            low[at] = min(low[at], low[next]);
            found += low[next] > seen[at];
        }
    }
}
int main() {
    int n;
    scanf("%d", &n);
    for (int i = 1; i < n; i++) graph[i].push_back(i + 1), graph[i + 1].push_back(i);
    dfs(1, 0);
    printf("%d %d\n", found, low[n]);
}
