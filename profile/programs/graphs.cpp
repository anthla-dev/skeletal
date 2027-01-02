#include <bits/stdc++.h>
using namespace std;

const int N = 200005;
const long long INF = LLONG_MAX / 4;
vector<pair<int, long long>> g[N];
vector<int> reversed_g[N], order, component_nodes[N];
bool visited[N];
int component[N], entry[N], low[N], timer, color[N], parent_of[N];
set<pair<int, int>> bridges;
set<int> cut_nodes;

void order_by_exit(int u) {
    visited[u] = true;
    for (auto [v, w] : g[u])
        if (!visited[v]) order_by_exit(v);
    order.push_back(u);
}

void collect(int u, int id) {
    component[u] = id;
    component_nodes[id].push_back(u);
    for (int v : reversed_g[u])
        if (!component[v]) collect(v, id);
}

void find_bridges(int u, int from) {
    entry[u] = low[u] = ++timer;
    int children = 0;
    for (auto& edge : g[u]) {
        int v = edge.first;
        if (v == from) continue;
        if (entry[v]) {
            low[u] = min(low[u], entry[v]);
            continue;
        }
        children++;
        find_bridges(v, u);
        low[u] = min(low[u], low[v]);
        if (low[v] > entry[u]) bridges.insert(minmax(u, v));
        if (low[v] >= entry[u] && from != -1) cut_nodes.insert(u);
    }
    if (from == -1 && children > 1) cut_nodes.insert(u);
}

bool find_cycle(int u) {
    color[u] = 1;
    for (auto [v, w] : g[u]) {
        if (color[v] == 1) {
            vector<int> cycle = {v};
            for (int x = u; x != v; x = parent_of[x]) cycle.push_back(x);
            cycle.push_back(v);
            reverse(cycle.begin(), cycle.end());
            for (size_t i = 0; i < cycle.size(); i++) cout << cycle[i] << (i + 1 == cycle.size() ? '\n' : ' ');
            return true;
        }
        if (color[v] == 0) {
            parent_of[v] = u;
            if (find_cycle(v)) return true;
        }
    }
    color[u] = 2;
    return false;
}

vector<long long> distances(int start, int n) {
    vector<long long> d(n + 1, INF);
    priority_queue<pair<long long, int>, vector<pair<long long, int>>, greater<pair<long long, int>>> q;
    q.push({d[start] = 0, start});
    while (!q.empty()) {
        long long du = q.top().first;
        int u = q.top().second;
        q.pop();
        if (du != d[u]) continue;
        for (auto [v, w] : g[u])
            if (d[v] > du + w) q.push({d[v] = du + w, v});
    }
    return d;
}

struct Choices {
    int n;
    vector<vector<int>> implied;
    vector<int> number, lowest, group;
    stack<int> open;
    int numbers = 0, groups = 0;
    Choices(int n) : n(n), implied(2 * n), number(2 * n), lowest(2 * n), group(2 * n, -1) {}
    void either(int a, int b) {
        implied[a ^ 1].push_back(b);
        implied[b ^ 1].push_back(a);
    }
    void visit(int u) {
        number[u] = lowest[u] = ++numbers;
        open.push(u);
        for (int v : implied[u]) {
            if (!number[v]) visit(v), lowest[u] = min(lowest[u], lowest[v]);
            else if (group[v] == -1) lowest[u] = min(lowest[u], number[v]);
        }
        if (lowest[u] == number[u]) {
            int v;
            do {
                v = open.top();
                open.pop();
                group[v] = groups;
            } while (v != u);
            groups++;
        }
    }
    bool solve(vector<bool>& answer) {
        for (int i = 0; i < 2 * n; i++)
            if (!number[i]) visit(i);
        for (int i = 0; i < n; i++) {
            if (group[2 * i] == group[2 * i + 1]) return false;
            answer[i] = group[2 * i] < group[2 * i + 1];
        }
        return true;
    }
};

vector<int> walk_every_edge(int start, vector<multiset<int>> edges) {
    vector<int> path, todo = {start};
    while (!todo.empty()) {
        int u = todo.back();
        if (edges[u].empty()) path.push_back(u), todo.pop_back();
        else {
            int v = *edges[u].begin();
            edges[u].erase(edges[u].begin());
            edges[v].erase(edges[v].find(u));
            todo.push_back(v);
        }
    }
    return path;
}

int main() {
    int n, m;
    scanf("%d %d", &n, &m);
    vector<array<long long, 3>> edges;
    vector<multiset<int>> both(n + 1);
    vector<int> incoming(n + 1);
    for (int i = 0; i < m; i++) {
        int a, b, w;
        scanf("%d%d%d", &a, &b, &w);
        g[a].push_back({b, w});
        reversed_g[b].push_back(a);
        both[a].insert(b), both[b].insert(a);
        edges.push_back({a, b, w});
        incoming[b]++;
    }
    for (int i = 1; i <= n; i++)
        if (!visited[i]) order_by_exit(i);
    int id = 0;
    for (auto it = order.rbegin(); it != order.rend(); ++it)
        if (!component[*it]) collect(*it, ++id);
    printf("%d components, the largest has %zu\n", id, max_element(component_nodes + 1, component_nodes + id + 1, [](auto& a, auto& b) { return a.size() < b.size(); })->size());
    for (int i = 1; i <= n; i++)
        if (!entry[i]) find_bridges(i, -1);
    for (auto [a, b] : bridges) printf("%d-%d ", a, b);
    for (int u : cut_nodes) printf("%d ", u);
    bool has_cycle = false;
    for (int i = 1; i <= n && !has_cycle; i++)
        if (!color[i]) has_cycle = find_cycle(i);
    auto d = distances(1, n);
    for (int i = 1; i <= n; i++) printf("%lld%c", d[i] >= INF ? -1 : d[i], " \n"[i == n]);

    vector<long long> bellman(n + 1, INF);
    bellman[1] = 0;
    int changed = -1;
    for (int round = 0; round < n; round++) {
        changed = -1;
        for (auto& [a, b, w] : edges)
            if (bellman[a] < INF && bellman[b] > bellman[a] + w) bellman[b] = max(-INF, bellman[a] + w), changed = b;
    }
    puts(changed == -1 ? "no negative cycle" : "negative cycle");

    queue<int> ready;
    for (int i = 1; i <= n; i++)
        if (incoming[i] == 0) ready.push(i);
    vector<int> topological;
    while (!ready.empty()) {
        int u = ready.front();
        ready.pop();
        topological.emplace_back(u);
        for (auto& [v, w] : g[u])
            if (!--incoming[v]) ready.push(v);
    }
    cout << boolalpha << (topological.size() == n) << endl;

    if (n <= 400) {
        static long long all[405][405];
        for (int i = 1; i <= n; i++)
            for (int j = 1; j <= n; j++) all[i][j] = i == j ? 0 : INF;
        for (auto [a, b, w] : edges) all[a][b] = min(all[a][b], w);
        for (int k = 1; k <= n; k++)
            for (int i = 1; i <= n; i++)
                for (int j = 1; j <= n; j++)
                    if (all[i][k] < INF && all[k][j] < INF) all[i][j] = min(all[i][j], all[i][k] + all[k][j]);
        long long widest = 0;
        for (int i = 1; i <= n; i++) widest = max(widest, *max_element(all[i] + 1, all[i] + n + 1));
        cout << widest << endl;
    }

    Choices choices(n);
    for (auto [a, b, w] : edges) choices.either(2 * (a - 1) + (w & 1), 2 * (b - 1) + (w >> 1 & 1));
    vector<bool> answer(n);
    if (choices.solve(answer))
        for (bool b : answer) cout << (b ? '+' : '-');
    bool is_even = all_of(both.begin(), both.end(), [](const multiset<int>& s) { return s.size() % 2 == 0; });
    if (is_even)
        for (int u : walk_every_edge(1, both)) cout << ' ' << u;
    cout << endl;
}
