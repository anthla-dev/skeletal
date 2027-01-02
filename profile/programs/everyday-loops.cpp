#include <bits/stdc++.h>
using namespace std;

using ll = long long;

bool is_prime(ll n) {
    for (ll i = 2; i <= ll(sqrt(n)); i++)
        if (n % i == 0) return false;
    return n > 1;
}

bool is_square(ll n) { return ll(sqrt(n)) * ll(sqrt(n)) == n; }

ll sum_of_digits(ll n) {
    ll sum = 0;
    while (n) {
        sum += n % 10;
        n /= 10;
    }
    return sum;
}

vector<ll> in_both(vector<ll> a, vector<ll> b) {
    vector<ll> both;
    for (ll x : a)
        if (find(b.begin(), b.end(), x) != b.end()) both.push_back(x);
    return both;
}

int after_i(string s) {
    int count = 0;
    for (int i = 0; i < s.size() - 1; ++i) {
        if (s[i] == 'i') {
            if (s[i - 1] != 'i') ++count;
        }
    }
    return count;
}

int keys(string s) {
    int count = 0;
    for (int i = 0; i < s.size(); ++i) {
        if (i + 1 < (int)s.size() && s[i] == s[i + 1] && s[i] == '0') ++i;
        ++count;
    }
    return count;
}

int first_match(string s, string t) {
    for (int i = 0; i + t.size() <= s.size(); i++)
        if (s.substr(i, t.size()) == t) return i;
    return -1;
}

void letters(string s, string t) {
    int n = s.length(), m = t.length();
    int best = INT_MAX, left = -1, right = -1;
    for (int c = 0; c < 26; c++) {
        int l = -1, r = -1;
        for (int j = 1; j < n; j++)
            if (s[j] - 'a' == c) {
                l = j;
                break;
            }
        for (int j = m - 2; j >= 0; j--)
            if (t[j] - 'a' == c) r = j;
        if (l != -1 && r != -1 && l + m - r < best) best = l + m - r, left = l, right = r;
    }
    if (left == -1) cout << -1;
    for (int i = 0; i < left; i++) cout << s[i];
    for (int i = right; i < m && right >= 0; i++) cout << t[i];
    cout << '\n';
}

int main() {
    int n, d;
    cin >> n >> d;
    vector<int> v(n);
    for (int i = 0; i < n; i++) cin >> v[i];

    int steps = 0, previous = 0;
    for (int i = 0; i < n; i++) {
        steps += (v[i] - previous) / d;
        previous = v[i];
    }
    int least = 1e9;
    for (int i = 0; i < n - 1; i++) least = min(least, max(v[i], v[i + 1]));
    cout << steps << least - 1 << '\n';
    double mean = (double)accumulate(v.begin(), v.end(), 0) / n;
    if (mean - floor(mean) >= 0.5) mean = ceil(mean);
    else mean = floor(mean);
    ll tired = 0;
    for (int x : v) tired += (x - (int)mean) * (x - (int)mean);
    cout << tired << is_square(tired) << '\n';

    unsigned short chores, hard, x;
    cin >> chores >> hard >> x;
    int time = 0;
    for (unsigned short i = 0; i < chores; ++i)
        if (i >= chores - hard) time += x;
    cout << time << '\n';

    int product_days = 0;
    for (int i = 1; i <= n; i++)
        for (int j = 22; j <= d; j++)
            if (j % 10 >= 2 && i == (j / 10) * (j % 10)) product_days++;
    cout << product_days << '\n';

    int parties, strikes[100], lost = 0;
    scanf("%d", &parties);
    for (int i = 0; i < parties; ++i) scanf("%d", &strikes[i]);
    for (int day = 1; day <= n; ++day) {
        bool found = false;
        for (int j = 0; j < parties; ++j)
            if (day % strikes[j] == 0) found = true;
        if (found && day % 7 != 6 && day % 7 != 0) ++lost;
    }
    printf("%d\n", lost);

    const ll limit = 1000000000000LL;
    set<ll> repunits;
    for (ll base = 2;; ++base) {
        ll number = base * base + base + 1;
        if (number >= limit) break;
        while (number < limit) {
            repunits.insert(number);
            number = number * base + 1;
        }
        if (base > 1000) break;
    }
    cout << accumulate(repunits.begin(), repunits.end(), 1LL) << '\n';

    int h, w;
    cin >> h >> w;
    vector<string> grid(h);
    for (auto& row : grid) cin >> row;
    vector<int> keep_row(h, 1), keep_column(w, 1);
    for (int i = 0; i < w; i++) {
        bool is_empty = true;
        for (int j = 0; j < h; j++)
            if (grid[j][i] == '#') is_empty = false;
        if (is_empty) keep_column[i] = 0;
    }
    for (int i = 0; i < h; i++) keep_row[i] = count(grid[i].begin(), grid[i].end(), '#') > 0;
    for (int i = 0; i < h; i++) {
        if (!keep_row[i]) continue;
        for (int j = 0; j < w; j++)
            if (keep_column[j]) cout << grid[i][j];
        cout << '\n';
    }

    string s, t;
    cin >> s >> t;
    letters(s, t);
    cout << after_i(s) << keys(s) << first_match(s, t) << is_prime(n) << sum_of_digits(n) << '\n';
    cout << in_both({1, 2, 3}, {2, 3, 4}).size() << bitset<10>(n).to_string() << '\n';
}
