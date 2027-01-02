#include <bits/stdc++.h>
using namespace std;

using ll = long long;
const ll INF = 1e18;

struct MaxFlow {
    struct Edge {
        int to, back;
        ll room;
    };
    vector<vector<Edge>> edges;
    vector<int> level, next;
    MaxFlow(int n) : edges(n), level(n), next(n) {}
    void connect(int a, int b, ll room, ll back = 0) {
        edges[a].push_back({b, int(edges[b].size()), room});
        edges[b].push_back({a, int(edges[a].size()) - 1, back});
    }
    bool reaches(int s, int t) {
        fill(level.begin(), level.end(), -1);
        queue<int> q({s});
        level[s] = 0;
        while (!q.empty()) {
            int u = q.front();
            q.pop();
            for (const Edge& e : edges[u])
                if (e.room && level[e.to] == -1) level[e.to] = level[u] + 1, q.push(e.to);
        }
        return level[t] != -1;
    }
    ll push(int u, int t, ll most) {
        if (u == t) return most;
        for (int& i = next[u]; i < (int)edges[u].size(); ++i) {
            Edge& e = edges[u][i];
            if (!e.room || level[e.to] != level[u] + 1) continue;
            if (ll sent = push(e.to, t, min(most, e.room))) {
                e.room -= sent;
                edges[e.to][e.back].room += sent;
                return sent;
            }
        }
        return 0;
    }
    ll flow(int s, int t) {
        ll total = 0;
        while (reaches(s, t)) {
            fill(next.begin(), next.end(), 0);
            while (ll sent = push(s, t, INF)) total += sent;
        }
        return total;
    }
};

struct CheapFlow {
    struct Edge {
        int from, to;
        ll room, cost;
    };
    int n;
    vector<Edge> edges;
    vector<vector<int>> at;
    explicit CheapFlow(int n) : n(n), at(n) {}
    void connect(int a, int b, ll room, ll cost) {
        at[a].push_back(edges.size());
        edges.push_back({a, b, room, cost});
        at[b].push_back(edges.size());
        edges.push_back({b, a, 0, -cost});
    }
    pair<ll, ll> flow(int s, int t) {
        ll total = 0, cost = 0;
        while (true) {
            vector<ll> distance(n, INF);
            vector<int> used(n, -1);
            vector<bool> waits(n);
            deque<int> q{s};
            distance[s] = 0;
            while (q.size()) {
                int u = q.front();
                q.pop_front();
                waits[u] = false;
                for (int i : at[u]) {
                    auto [from, to, room, price] = edges[i];
                    if (room > 0 && distance[to] > distance[u] + price) {
                        distance[to] = distance[u] + price;
                        used[to] = i;
                        if (!waits[to]) waits[to] = true, q.push_back(to);
                    }
                }
            }
            if (distance[t] == INF) break;
            ll sent = INF;
            for (int u = t; u != s; u = edges[used[u]].from) sent = min(sent, edges[used[u]].room);
            for (int u = t; u != s; u = edges[used[u]].from) {
                edges[used[u]].room -= sent;
                edges[used[u] ^ 1].room += sent;
            }
            total += sent;
            cost += sent * distance[t];
        }
        return make_pair(total, cost);
    }
};

vector<int> partner, seen;
vector<vector<int>> likes;
bool finds_partner(int u, int round) {
    for (int v : likes[u]) {
        if (seen[v] == round) continue;
        seen[v] = round;
        if (partner[v] < 0 || finds_partner(partner[v], round)) {
            partner[v] = u;
            return true;
        }
    }
    return false;
}

double assignment(const vector<vector<double>>& cost) {
    int n = cost.size(), m = cost[0].size();
    vector<double> row(n + 1), column(m + 1);
    vector<int> of(m + 1), before(m + 1);
    for (int i = 1; i <= n; i++) {
        of[0] = i;
        int j = 0;
        vector<double> slack(m + 1, 1e100);
        vector<char> done(m + 1);
        do {
            done[j] = true;
            int next = 0;
            double delta = 1e100;
            for (int k = 1; k <= m; k++) {
                if (done[k]) continue;
                double reduced = cost[of[j] - 1][k - 1] - row[of[j]] - column[k];
                if (reduced < slack[k]) slack[k] = reduced, before[k] = j;
                if (slack[k] < delta) delta = slack[k], next = k;
            }
            for (int k = 0; k <= m; k++) {
                if (done[k]) row[of[k]] += delta, column[k] -= delta;
                else slack[k] -= delta;
            }
            j = next;
        } while (of[j] != 0);
        while (j) {
            of[j] = of[before[j]];
            j = before[j];
        }
    }
    return -column[0];
}

int main() {
    int n, m;
    cin >> n >> m;
    MaxFlow network(n + 2);
    CheapFlow cheap(n);
    likes.resize(n);
    partner.assign(n, -1);
    seen.assign(n, -1);
    vector<vector<double>> cost(n, vector<double>(n, 1e3));
    for (int i = 0; i < m; i++) {
        int a, b;
        ll room, price;
        cin >> a >> b >> room >> price;
        a--, b--;
        network.connect(a, b, room);
        cheap.connect(a, b, room, price);
        likes[a].push_back(b);
        cost[a][b] = min(cost[a][b], double(price));
    }
    cout << network.flow(0, n - 1) << '\n';
    for (int i = 0; i < n; i++)
        if (network.level[i] >= 0) cout << i + 1 << ' ';
    auto [total, price] = cheap.flow(0, n - 1);
    cout << '\n' << total << ' ' << price << '\n';
    int pairs = 0;
    for (int i = 0; i < n; i++) pairs += finds_partner(i, i);
    cout << pairs << ' ' << fixed << setprecision(3) << assignment(cost) << '\n';
}
