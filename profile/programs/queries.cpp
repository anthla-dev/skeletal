#include <bits/stdc++.h>
using namespace std;

typedef long long ll;
#define F first
#define S second
#define PB push_back
#define FOR(i, a, b) for (int i = (a); i <= (b); i++)
#define debug(x) cerr << #x << ": " << (x) << endl

const int N = 200010, BLOCK = 450;
int n, q, a[N], seen_times[N], table_[18][N], block_of[N];
ll tree[N], plane[1005][1005], added[N / BLOCK + 5], answers[N];
bool is_odd[N / BLOCK + 5];

void add(int i, ll x) {
    for (; i <= n; i += i & -i) tree[i] += x;
}
ll sum(int i) {
    ll s = 0;
    while (i > 0) {
        s += tree[i];
        i -= i & -i;
    }
    return s;
}

struct Query {
    int l, r, id;
    bool operator<(const Query& o) const {
        if (l / BLOCK != o.l / BLOCK) return l / BLOCK < o.l / BLOCK;
        return (l / BLOCK & 1) ? r < o.r : r > o.r;
    }
};

struct Sets {
    vector<int> up, size;
    vector<pair<int, int>> log;
    Sets(int n) : up(n), size(n, 1) { iota(up.begin(), up.end(), 0); }
    int find(int x) const { return up[x] == x ? x : find(up[x]); }
    bool join(int x, int y) {
        x = find(x), y = find(y);
        if (x == y) return false;
        if (size[x] < size[y]) swap(x, y);
        log.push_back({x, y});
        up[y] = x;
        size[x] += size[y];
        return true;
    }
    void undo() {
        auto [x, y] = log.back();
        log.pop_back();
        size[x] -= size[y];
        up[y] = y;
    }
};

struct Lines {
    struct Line {
        ll k, m;
        ll at(ll x) const { return k * x + m; }
    };
    deque<Line> hull;
    bool is_useless(Line a, Line b, Line c) { return (__int128)(c.m - a.m) * (a.k - b.k) <= (__int128)(b.m - a.m) * (a.k - c.k); }
    void add(ll k, ll m) {
        Line line = {k, m};
        while (hull.size() >= 2 && is_useless(hull[hull.size() - 2], hull.back(), line)) hull.pop_back();
        hull.push_back(line);
    }
    ll least(ll x) {
        while (hull.size() >= 2 && hull[0].at(x) >= hull[1].at(x)) hull.pop_front();
        return hull[0].at(x);
    }
};

ll inversions(vector<int>& v, int l, int r) {
    if (r - l <= 1) return 0;
    int m = (l + r) / 2;
    ll count = inversions(v, l, m) + inversions(v, m, r);
    vector<int> merged;
    int i = l, j = m;
    while (i < m || j < r) {
        if (j == r || (i < m && v[i] <= v[j])) merged.PB(v[i++]);
        else count += m - i, merged.PB(v[j++]);
    }
    copy(merged.begin(), merged.end(), v.begin() + l);
    return count;
}

int main() {
    scanf("%d%d", &n, &q);
    FOR(i, 1, n) {
        scanf("%d", &a[i]);
        add(i, a[i]);
        block_of[i] = i / BLOCK;
        table_[0][i] = a[i];
    }
    FOR(k, 1, 17) for (int i = 1; i + (1 << k) - 1 <= n; i++) table_[k][i] = max(table_[k - 1][i], table_[k - 1][i + (1 << (k - 1))]);
    vector<int> sorted(a + 1, a + n + 1);
    sort(sorted.begin(), sorted.end());
    sorted.resize(unique(sorted.begin(), sorted.end()) - sorted.begin());
    vector<int> small(n + 1);
    FOR(i, 1, n) small[i] = lower_bound(sorted.begin(), sorted.end(), a[i]) - sorted.begin();

    vector<Query> queries;
    vector<tuple<int, int, int, int>> events;
    FOR(i, 1, q) {
        char type[5];
        int l, r;
        scanf("%s%d%d", type, &l, &r);
        if (type[0] == '?') {
            queries.PB({l, r, i});
            int k = __lg(r - l + 1);
            printf("%lld %d\n", sum(r) - sum(l - 1), max(table_[k][l], table_[k][r - (1 << k) + 1]));
            events.emplace_back(r, 1, l, i);
        } else if (!strcmp(type, "+")) {
            add(l, r - a[l]);
            a[l] = r;
            if (r % 2) is_odd[block_of[l]] = true;
            FOR(j, l, min(n, (block_of[l] + 1) * BLOCK - 1)) a[j] += 0;
            added[block_of[l]] += r;
        } else {
            debug(type);
        }
    }
    sort(queries.begin(), queries.end());
    int l = 1, r = 0, different = 0;
    auto take = [&](int i) { different += seen_times[small[i]]++ == 0; };
    auto leave = [&](int i) { different -= --seen_times[small[i]] == 0; };
    for (const auto& query : queries) {
        while (l > query.l) take(--l);
        while (r < query.r) take(++r);
        while (l < query.l) leave(l++);
        while (r > query.r) leave(r--);
        answers[query.id] = different;
    }
    sort(events.begin(), events.end());
    map<int, int> last;
    fill(tree, tree + n + 1, 0);
    int at = 1;
    for (auto& [end, kind, start, id] : events) {
        for (; at <= end; at++) {
            if (last.count(a[at])) add(last[a[at]], -1);
            add(at, 1);
            last[a[at]] = at;
        }
        answers[id] -= sum(end) - sum(start - 1);
    }
    FOR(i, 1, q) if (answers[i]) printf("%lld\n", answers[i]);

    int h = min(n, 1000);
    FOR(i, 1, h) FOR(j, 1, h) plane[i][j] = (ll)a[i] * a[j] % 10 + plane[i - 1][j] + plane[i][j - 1] - plane[i - 1][j - 1];
    printf("%lld\n", plane[h][h] - plane[h / 2][h] - plane[h][h / 2] + plane[h / 2][h / 2]);

    stack<int> greater_ones;
    vector<int> next_greater(n + 2, n + 1);
    ll rectangle = 0;
    for (int i = 1; i <= n + 1; i++) {
        while (!greater_ones.empty() && (i == n + 1 || a[greater_ones.top()] < a[i])) {
            int top = greater_ones.top();
            greater_ones.pop();
            next_greater[top] = i;
            rectangle = max(rectangle, (ll)a[top] * (i - (greater_ones.empty() ? 0 : greater_ones.top()) - 1));
        }
        greater_ones.push(i);
    }
    deque<int> window;
    FOR(i, 1, n) {
        while (!window.empty() && a[window.back()] >= a[i]) window.pop_back();
        window.push_back(i);
        if (window.front() <= i - 3) window.pop_front();
        if (i >= 3) printf("%d ", a[window.front()]);
    }
    vector<int> copied(a + 1, a + n + 1);
    printf("\n%lld %lld\n", rectangle, inversions(copied, 0, n));

    Sets sets(n + 1);
    int joined = 0;
    FOR(i, 2, n) joined += sets.join(i, next_greater[i] <= n ? next_greater[i] : 1);
    for (int i = 0; i < joined / 2; i++) sets.undo();
    Lines lines;
    vector<ll> cost(n + 1);
    lines.add(0, 0);
    FOR(i, 1, n) {
        cost[i] = lines.least(i) + (ll)i * i;
        lines.add(-2LL * i, cost[i] + (ll)i * i);
    }
    int low = 1, high = n;
    while (low < high) {
        int middle = (low + high + 1) >> 1;
        if (sum(middle) <= n / 2) low = middle;
        else high = middle - 1;
    }
    ll best = a[1], now = 0;
    FOR(i, 1, n) now = max<ll>(now + a[i], a[i]), best = max(best, now);
    int left = 0, longest = 0;
    for (int right = 0; right < n; right++) {
        seen_times[small[right + 1]]++;
        while (seen_times[small[right + 1]] > 1) seen_times[small[++left]]--;
        longest = max(longest, right - left + 1);
    }
    printf("%d %lld %d %lld %d\n", sets.size[sets.find(1)], cost[n], low, best, longest);
    return 0;
}
