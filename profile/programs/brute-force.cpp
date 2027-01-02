#include <bits/stdc++.h>
using namespace std;
typedef long long ll;
#define rep(i, n) for (int i = 0; i < (n); i++)
#define range(i, a, b) for (int i = (a); i < (b); ++i)

int n, m, equations[305][305];

ll floored(ll a, ll b) { return a / b - ((a ^ b) < 0 && a % b != 0); }
ll rounded_up(ll a, ll b) { return a / b + ((a ^ b) > 0 && a % b); }
ll rounded_to_zero_or_up(ll a, ll b) { return a / b + (a % b ? !((a > 0) ^ (b > 0)) : 0); }

ll best_gates(const vector<ll>& homes, const vector<ll>& offices) {
    ll n = homes.size(), best = 1e18;
    rep(i, n) rep(j, n) {
        ll in = homes[i], out = offices[j], total = 0;
        rep(k, n) total += abs(homes[k] - in) + abs(out - in) + abs(offices[k] - out);
        best = min(best, total);
    }
    return best;
}

int tours_of(const vector<vector<ll>>& roads, ll length) {
    ll n = roads.size(), count = 0;
    vector<vector<ll>> orders;
    vector<ll> order(n - 1);
    iota(order.begin(), order.end(), 1);
    do orders.push_back(order);
    while (next_permutation(order.begin(), order.end()));
    for (const auto& stops : orders) {
        ll total = roads[0][stops[0]] + roads[stops[n - 2]][0];
        for (ll i = 0; i < n - 2; i++) total += roads[stops[i]][stops[i + 1]];
        if (total == length) count++;
    }
    return count;
}

ll fifth_powers(ll n) {
    ll sum = 0;
    for (ll x = 1; x * x * x * x * x <= n; x++) sum += x * x * x * x * x % 7;
    return sum;
}

int solve_weekdays() {
    int rank = 0;
    for (int column = 0; column < n && rank < m; ++column) {
        int pivot = -1;
        for (int i = rank; i < m && pivot == -1; ++i)
            if (equations[i][column] != 0) pivot = i;
        if (pivot == -1) continue;
        for (int j = column; j <= n; ++j) swap(equations[pivot][j], equations[rank][j]);
        int inverse = 1;
        while (equations[rank][column] * inverse % 7 != 1) ++inverse;
        for (int j = column; j <= n; ++j) equations[rank][j] = equations[rank][j] * inverse % 7;
        for (int i = 0; i < m; ++i) {
            if (i == rank || equations[i][column] == 0) continue;
            int times = equations[i][column];
            for (int j = column; j <= n; ++j) equations[i][j] = ((equations[i][j] - times * equations[rank][j]) % 7 + 7) % 7;
        }
        ++rank;
    }
    for (int i = rank; i < m; ++i) {
        bool is_zero = true;
        for (int j = 0; j < n; ++j) is_zero &= equations[i][j] == 0;
        if (is_zero && equations[i][n] != 0) return -1;
    }
    return rank;
}

void solve() {
    cin >> n >> m;
    vector<int> a(n);
    vector<ll> b(n);
    rep(i, n) cin >> a[i];
    rep(i, n) cin >> b[i];

    int widest = 0;
    rep(l, n) {
        int lowest = INT_MAX;
        range(r, l, n) {
            lowest = min(lowest, a[r]);
            widest = max(widest, lowest * (r - l + 1));
        }
    }
    ll nearest = LLONG_MAX;
    rep(i, n) {
        rep(j, n) {
            ll far = 0;
            rep(k, n) far += abs(a[k] - a[i]) + abs(b[k] - b[j]) + abs(a[i] - b[j]);
            nearest = min(nearest, far);
        }
    }
    cout << widest << ' ' << nearest << '\n';

    vector<int> from_left(n), from_right(n);
    for (int i = 0; i < n; i++) from_left[i] = max(a[i] + n - i, i ? from_left[i - 1] : 0);
    for (int i = n - 1; i >= 0; i--) {
        from_right[i] = a[i] + i;
        if (i + 1 < n) from_right[i] = max(from_right[i], from_right[i + 1]);
    }
    int least = INT_MAX;
    for (int i = 0; i < n; i++) {
        int now = a[i];
        if (i == 0) now = max(now, from_right[1] - 1);
        else if (i == n - 1) now = max(now, from_left[n - 2] - 1);
        else now = max({now, from_left[i - 1] - n + i, from_right[i + 1] - i});
        least = min(least, now);
    }
    cout << least << '\n';

    int k, limit;
    cin >> k >> limit;
    int groups = min({n / (k + 1), n - limit * k, k});
    vector<int> colors(n, -1);
    rep(i, groups) for (int j = i; j < n; j += k) colors[j] = i;
    rep(i, n) cout << colors[i] << " \n"[i == n - 1];

    int triples = 0, pairs = 0, longest = 1, run = 1;
    rep(i, n) range(j, i + 1, n) {
        if ((a[i] + a[j]) % k == 0) pairs++;
        range(l, j + 1, n) triples += a[i] + a[j] > a[l] && a[j] + a[l] > a[i] && a[i] + a[l] > a[j];
    }
    range(i, 1, n) {
        run = a[i] > a[i - 1] ? run + 1 : 1;
        longest = max(longest, run);
    }
    bool is_sorted_twice = true;
    for (int round = 0; round < n; round++)
        for (int i = 0; i + 1 < n - round; i++)
            if (a[i] > a[i + 1]) swap(a[i], a[i + 1]), is_sorted_twice = false;
    cout << pairs << ' ' << triples << ' ' << longest << ' ' << is_sorted_twice << '\n';

    memset(equations, 0, sizeof(equations));
    rep(i, m) {
        int days;
        cin >> days;
        rep(j, days) {
            int kind;
            cin >> kind;
            equations[i][(kind - 1) % n]++;
        }
        cin >> equations[i][n];
        rep(j, n + 1) equations[i][j] %= 7;
    }
    int rank = solve_weekdays();
    if (rank < 0) cout << "Inconsistent\n";
    else if (rank < n) cout << "Many\n";
    else rep(i, n) cout << equations[i][n] + (equations[i][n] < 3 ? 7 : 0) << ' ';

    ll low = -1e12, high = 1e12;
    while (high - low > 1) {
        ll middle = floored(low + high, 2), needed = 0;
        rep(i, n) needed += max(0LL, rounded_up(b[i] - middle, a[i]));
        if (needed <= m) high = middle;
        else low = middle;
    }
    cout << high << ' ' << floored(-high, 3) << ' ' << rounded_to_zero_or_up(high, k) << '\n';
    cout << best_gates(b, vector<ll>(a.begin(), a.end())) << ' ' << fifth_powers(high) << '\n';

    rep(mask, 1 << min(n, 16)) {
        ll sum = 0;
        rep(i, min(n, 16)) if (mask >> i & 1) sum += b[i];
        if (sum == m) {
            rep(i, 16) if (mask & (1 << i)) cout << i + 1 << ' ';
            break;
        }
    }
    do nearest = min<ll>(nearest, abs(a[0] * b[n - 1] - a[n - 1] * b[0]));
    while (next_permutation(a.begin(), a.begin() + min(n, 6)));
    vector<vector<ll>> roads(min(n, 8), vector<ll>(min(n, 8)));
    for (auto& row : roads)
        for (auto& length : row) cin >> length;
    cout << nearest << ' ' << (n > 1 ? tours_of(roads, m) : 0) << endl;
}

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);
    int t = 1;
    cin >> t;
    for (int i = 1; i <= t; i++) {
        cout << "Case #" << i << ": ";
        solve();
    }
}
