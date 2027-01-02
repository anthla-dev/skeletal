#include <bits/stdc++.h>
using namespace std;

#define int long long
#define endl '\n'
#define all(x) (x).begin(), (x).end()
#define rep(i, n) for (int i = 0; i < (n); ++i)
#define per(i, n) for (int i = (n) - 1; i >= 0; --i)

template <class T> bool chmin(T& a, const T& b) { return b < a ? a = b, true : false; }
template <class T> bool chmax(T& a, const T& b) { return a < b ? a = b, true : false; }
template <class T> istream& operator>>(istream& in, vector<T>& v) {
    for (auto& x : v) in >> x;
    return in;
}
template <class T> ostream& operator<<(ostream& out, const vector<T>& v) {
    rep(i, (int)v.size()) out << (i ? " " : "") << v[i];
    return out;
}

const int MOD = 998244353;

struct Mint {
    int v;
    Mint(int x = 0) : v((x % MOD + MOD) % MOD) {}
    Mint& operator+=(Mint o) { return v = (v + o.v) % MOD, *this; }
    Mint& operator-=(Mint o) { return v = (v + MOD - o.v) % MOD, *this; }
    Mint& operator*=(Mint o) { return v = v * o.v % MOD, *this; }
    Mint& operator/=(Mint o) { return *this *= o.power(MOD - 2); }
    friend Mint operator+(Mint a, Mint b) { return a += b; }
    friend Mint operator-(Mint a, Mint b) { return a -= b; }
    friend Mint operator*(Mint a, Mint b) { return a *= b; }
    friend Mint operator/(Mint a, Mint b) { return a /= b; }
    friend ostream& operator<<(ostream& out, Mint m) { return out << m.v; }
    bool operator==(const Mint& o) const { return v == o.v; }
    Mint power(int e) const {
        Mint base = *this, result = 1;
        for (; e > 0; e /= 2, base *= base)
            if (e % 2 == 1) result *= base;
        return result;
    }
};

using Matrix = vector<vector<Mint>>;
Matrix operator*(const Matrix& a, const Matrix& b) {
    Matrix c(a.size(), vector<Mint>(b[0].size()));
    rep(i, (int)a.size()) rep(k, (int)b.size()) rep(j, (int)b[0].size()) c[i][j] += a[i][k] * b[k][j];
    return c;
}

void transform(vector<Mint>& a, bool is_back) {
    int n = a.size();
    for (int i = 1, j = 0; i < n; i++) {
        int bit = n >> 1;
        for (; j & bit; bit >>= 1) j ^= bit;
        j ^= bit;
        if (i < j) swap(a[i], a[j]);
    }
    for (int length = 2; length <= n; length <<= 1) {
        Mint root = Mint(3).power((MOD - 1) / length);
        if (is_back) root = Mint(1) / root;
        for (int i = 0; i < n; i += length) {
            Mint w = 1;
            for (int j = 0; j < length / 2; j++) {
                Mint u = a[i + j], v = a[i + j + length / 2] * w;
                a[i + j] = u + v;
                a[i + j + length / 2] = u - v;
                w *= root;
            }
        }
    }
    if (is_back)
        for (auto& x : a) x /= n;
}

vector<Mint> multiplied(vector<Mint> a, vector<Mint> b) {
    int need = a.size() + b.size() - 1, n = 1;
    while (n < need) n *= 2;
    a.resize(n), b.resize(n);
    transform(a, false), transform(b, false);
    rep(i, n) a[i] *= b[i];
    transform(a, true);
    a.resize(need);
    return a;
}

string digits;
int known[20][180][2][2];
int count_with_sum(int at, int sum, bool is_tight, bool has_started) {
    if (at == (int)digits.size()) return has_started && sum % 7 == 0;
    int& answer = known[at][sum][is_tight][has_started];
    if (answer != -1) return answer;
    answer = 0;
    for (char d = '0'; d <= (is_tight ? digits[at] : '9'); d++) answer += count_with_sum(at + 1, sum + d - '0', is_tight && d == digits[at], has_started || d != '0');
    return answer;
}

string in_base(int n, int base) {
    if (n == 0) return "0";
    string s;
    while (n) {
        int d = n % base;
        s += d < 10 ? char('0' + d) : char('A' + d - 10);
        n /= base;
    }
    reverse(all(s));
    return s;
}

string added(string a, string b) {
    string c;
    int carry = 0;
    for (int i = a.size() - 1, j = b.size() - 1; i >= 0 || j >= 0 || carry; i--, j--) {
        if (i >= 0) carry += a[i] - '0';
        if (j >= 0) carry += b[j] - '0';
        c.push_back(carry % 10 + '0');
        carry /= 10;
    }
    return string(c.rbegin(), c.rend());
}

signed main() {
    ios::sync_with_stdio(0);
    cin.tie(0);
    int t = 1;
    cin >> t;
    while (t--) {
        int n, k;
        cin >> n >> k;
        vector<int> a(n);
        cin >> a;
        digits = to_string(k);
        memset(known, -1, sizeof(known));
        cout << count_with_sum(0, 0, true, false) << endl;

        Matrix step = {{1, 1}, {1, 0}}, result = {{1, 0}, {0, 1}};
        for (int e = k; e; e >>= 1, step = step * step)
            if (e & 1) result = result * step;
        cout << result[0][1] << endl;
        cout << multiplied(vector<Mint>(all(a)), {1, 2, 3}) << endl;

        vector<int> grundy(k % 1000 + 1);
        rep(i, (int)grundy.size()) {
            set<int> reached;
            for (int x : a)
                if (x > 0 && x <= i) reached.insert(grundy[i - x]);
            while (reached.count(grundy[i])) grundy[i]++;
        }
        cout << (grundy.back() ? "First" : "Second") << endl;

        bitset<100001> sums;
        sums[0] = 1;
        for (int x : a) sums |= sums << x;
        int total = accumulate(all(a), 0LL), best = total;
        rep(i, min<int>(total, 100000) + 1) if (sums[i]) chmin(best, abs(total - 2 * i));
        cout << best << ' ' << sums.count() << endl;

        vector<vector<int>> cost(n + 1, vector<int>(n + 1)), prefix(1, vector<int>(n + 1));
        rep(i, n) prefix[0][i + 1] = prefix[0][i] + a[i];
        for (int length = 2; length <= n; length++)
            for (int l = 0; l + length <= n; l++) {
                int r = l + length;
                cost[l][r] = LLONG_MAX;
                for (int m = l + 1; m < r; m++) chmin(cost[l][r], cost[l][m] + cost[m][r] + prefix[0][r] - prefix[0][l]);
            }
        cout << cost[0][n] << endl;

        string first = in_base(k, 2), second = in_base(k, 16), joined = added(to_string(k), first);
        vector<vector<int>> common(first.size() + 1, vector<int>(joined.size() + 1)), edits = common;
        rep(i, (int)first.size() + 1) rep(j, (int)joined.size() + 1) {
            if (!i || !j) {
                edits[i][j] = i + j;
                continue;
            }
            common[i][j] = first[i - 1] == joined[j - 1] ? common[i - 1][j - 1] + 1 : max(common[i - 1][j], common[i][j - 1]);
            edits[i][j] = min({edits[i - 1][j] + 1, edits[i][j - 1] + 1, edits[i - 1][j - 1] + (first[i - 1] != joined[j - 1])});
        }
        string shared;
        for (int i = first.size(), j = joined.size(); i && j;) {
            if (first[i - 1] == joined[j - 1]) shared += first[i - 1], i--, j--;
            else if (common[i - 1][j] >= common[i][j - 1]) i--;
            else j--;
        }
        reverse(all(shared));
        cout << shared << ' ' << edits[first.size()][joined.size()] << ' ' << second << ' ' << stoll(first, nullptr, 2) << endl;

        int most = 0, now = 0;
        per(i, n) now = max(0LL, now + a[i]), chmax(most, now);
        vector<int> order(n);
        iota(all(order), 0);
        sort(all(order), [&](int x, int y) { return a[x] != a[y] ? a[x] > a[y] : x < y; });
        nth_element(a.begin(), a.begin() + n / 2, a.end());
        cout << most << ' ' << a[n / 2] << ' ' << order << endl;
    }
}
