#include <bits/stdc++.h>
using namespace std;

vector<vector<int>> next_to(1e5 + 1);
vector<int> longest(1e5 + 1, -1);
vector<vector<int>> small_tree = {{1, 2}, {3, 4}, {5}, {}, {6, 7, 8}, {9}, {}, {10}, {}, {11, 12}, {}, {13}, {}, {}};
long long ways[1001][10001];
int mirrors[20], damage[1 << 20], memo[1 << 20], n;

int path(int from) {
    if (longest[from] != -1) return longest[from];
    int value = 0;
    for (auto to : next_to[from]) value = max(value, 1 + path(to));
    return longest[from] = value;
}

int solve(int mask) {
    if (mask == (1 << n) - 1) return 0;
    if (memo[mask] != -1) return memo[mask];
    int best = INT_MAX;
    for (int i = 0; i < n; ++i) {
        bool is_valid = false;
        for (int j = 0; j < 3; ++j)
            if ((mask & (1 << ((i + j) % n))) == 0) is_valid = true;
        if (!is_valid) continue;
        int next = mask;
        for (int j = 0; j < 3; ++j) next |= 1 << ((i + j) % n);
        best = min(best, solve(next) + damage[next]);
    }
    return memo[mask] = best;
}

int main() {
    unsigned int nodes, edges;
    cin >> nodes >> edges;
    int degree[nodes + 1], dp[nodes + 1];
    for (int i = 0; i <= nodes; i++) degree[i] = dp[i] = 0;
    for (int i = 0; i < edges; i++) {
        int from, to;
        cin >> from >> to;
        next_to[from].push_back(to);
        degree[to]++;
    }
    int best = -1;
    for (int i = 1; i <= nodes; i++) best = max(best, path(i));
    cout << best << '\n';

    int items, room;
    cin >> items >> room;
    int weight[items], value[items];
    for (int i = 0; i < items; i++) cin >> weight[i] >> value[i];
    long long most = accumulate(value, value + items, 0LL);
    vector<long long> lightest(most + 1, LLONG_MAX / 2);
    lightest[0] = 0;
    for (int i = 0; i < items; i++)
        for (int v = most; v >= value[i]; v--) lightest[v] = min(lightest[v], lightest[v - value[i]] + weight[i]);
    for (int v = most; v >= 0; v--)
        if (lightest[v] <= room) {
            cout << v << '\n';
            break;
        }

    int children, candies;
    cin >> children >> candies;
    vector<int> share(children);
    for (int& x : share) cin >> x;
    const int mod = 1e9 + 7;
    vector<long long> now(candies + 1);
    now[0] = 1;
    for (int i = 0; i < children; i++) {
        vector<long long> sums(candies + 2);
        for (int j = 0; j <= candies; j++) sums[j + 1] = (sums[j] + now[j]) % mod;
        for (int j = 0; j <= candies; j++) now[j] = (sums[j + 1] - sums[max(0, j - share[i])] + mod) % mod;
    }
    cout << now[candies] << '\n';

    int days;
    cin >> days;
    int fun[days][3], happy[days][3];
    for (int i = 0; i < days; i++)
        for (int j = 0; j < 3; j++) cin >> fun[i][j];
    for (int j = 0; j < 3; j++) happy[0][j] = fun[0][j];
    for (int i = 1; i < days; i++)
        for (int j = 0; j < 3; j++) happy[i][j] = fun[i][j] + max(happy[i - 1][(j + 1) % 3], happy[i - 1][(j + 2) % 3]);
    cout << max({happy[days - 1][0], happy[days - 1][1], happy[days - 1][2]}) << '\n';

    ways[0][0] = 1;
    for (int i = 1; i <= items; i++)
        for (int j = 0; j <= room; j++) ways[i][j] = ways[i - 1][j] + (j >= weight[i - 1] ? ways[i][j - weight[i - 1]] : 0);
    cout << ways[items][room] << '\n';

    cin >> n;
    for (int i = 0; i < n; i++) cin >> mirrors[i];
    memset(memo, -1, sizeof memo);
    for (int mask = 0; mask < 1 << n; ++mask)
        for (int i = 0; i < n; ++i)
            if (!(mask & (1 << i))) damage[mask] += mirrors[i];
    cout << solve(0) << small_tree.size() << '\n';
}
