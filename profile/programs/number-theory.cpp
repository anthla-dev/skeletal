#include <bits/stdc++.h>
using namespace std;

typedef long long ll;
typedef unsigned long long ull;

ll times(ll a, ll b, ll m) { return (__int128)a * b % m; }

ll power(ll a, ll e, ll m) {
    ll result = 1;
    for (a %= m; e; e >>= 1, a = times(a, a, m))
        if (e & 1) result = times(result, a, m);
    return result;
}

bool is_prime(ll n) {
    if (n < 2) return false;
    for (ll p : {2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37})
        if (n % p == 0) return n == p;
    ll d = n - 1;
    int s = __builtin_ctzll(d);
    d >>= s;
    for (ll a : {2, 325, 9375, 28178, 450775, 9780504, 1795265022}) {
        ll x = power(a, d, n);
        if (x == 0 || x == 1 || x == n - 1) continue;
        bool is_composite = true;
        for (int r = 1; r < s && is_composite; r++) {
            x = times(x, x, n);
            if (x == n - 1) is_composite = false;
        }
        if (is_composite) return false;
    }
    return true;
}

ll divisor(ll n) {
    if (n % 2 == 0) return 2;
    ll x = 2, y = 2, d = 1, c = rand() % (n - 1) + 1;
    while (d == 1) {
        x = (times(x, x, n) + c) % n;
        for (int twice = 0; twice < 2; twice++) y = (times(y, y, n) + c) % n;
        if (x >= y) d = __gcd(x - y, n);
        else d = __gcd(y - x, n);
    }
    return d == n ? divisor(n) : d;
}

void factor(ll n, map<ll, int>& primes) {
    if (n == 1) return;
    if (is_prime(n)) {
        primes[n]++;
        return;
    }
    ll d = divisor(n);
    factor(d, primes);
    factor(n / d, primes);
}

ll extended_gcd(ll a, ll b, ll& x, ll& y) {
    if (b == 0) {
        x = 1, y = 0;
        return a;
    }
    ll g = extended_gcd(b, a % b, y, x);
    y -= a / b * x;
    return g;
}

pair<ll, ll> chinese(const vector<pair<ll, ll>>& rules) {
    ll r = 0, m = 1;
    for (auto [r2, m2] : rules) {
        ll x, y, g = extended_gcd(m, m2, x, y);
        if ((r2 - r) % g != 0) return {-1, -1};
        ll step = m2 / g;
        r += m * ((r2 - r) / g % step * x % step);
        m *= step;
        r = (r % m + m) % m;
    }
    return {r, m};
}

ll discrete_log(ll a, ll b, ll m) {
    int n = sqrt(m) + 1;
    unordered_map<ll, int> steps;
    ll now = b;
    for (int i = 0; i <= n; i++, now = now * a % m) steps[now] = i;
    ll jump = power(a, n, m);
    now = 1;
    for (int i = 1; i <= n; i++) {
        now = now * jump % m;
        auto found = steps.find(now);
        if (found != steps.end()) return 1LL * n * i - found->second;
    }
    return -1;
}

const int MOST = 1000000;
int smallest[MOST + 1], totient[MOST + 1], mobius[MOST + 1];
vector<int> primes, divisors[1001];

void sieve() {
    totient[1] = mobius[1] = 1;
    for (int i = 2; i <= MOST; i++) {
        if (!smallest[i]) smallest[i] = i, totient[i] = i - 1, mobius[i] = -1, primes.push_back(i);
        for (int p : primes) {
            if (p > smallest[i] || (ll)i * p > MOST) break;
            smallest[i * p] = p;
            totient[i * p] = totient[i] * (i % p ? p - 1 : p);
            mobius[i * p] = i % p ? -mobius[i] : 0;
        }
    }
    for (int d = 1; d <= 1000; d++)
        for (int multiple = d; multiple <= 1000; multiple += d) divisors[multiple].push_back(d);
}

int main() {
    srand(time(NULL));
    sieve();
    ll n;
    while (scanf("%lld", &n) == 1 && n) {
        map<ll, int> found;
        factor(n, found);
        ll count = 1, sum = 1, phi = n;
        for (auto& [p, e] : found) {
            count *= e + 1;
            ll powers = 1;
            for (int i = 0; i <= e; i++) powers = powers * p + 1;
            sum *= (powers - 1) / (p - 1);
            phi = phi / p * (p - 1);
            printf("%lld^%d ", p, e);
        }
        ll x, y;
        printf("\n%lld %lld %lld %lld %lld\n", count, sum, phi, extended_gcd(n, 30, x, y), x);
        ll squarefree = 0, coprime = 0;
        for (ll i = 1; i * i <= n && i <= MOST; i++) squarefree += mobius[i] * (n / (i * i));
        for (int i = 1; i <= min<ll>(n, MOST); i++) coprime += totient[i];
        ll blocks = 0;
        for (ll l = 1, r; l <= n && l < 1000; l = r + 1) {
            r = n / (n / l);
            blocks += (r - l + 1) * (n / l);
        }
        ull hash = n;
        for (int i = 0; i < 64; i += 7) hash = (hash ^ (n >> i & 127)) * 1099511628211ULL;
        auto [r, m] = chinese({{2, 3}, {3, 5}, {2, 7}});
        printf("%lld %lld %lld %llu %lld %lld %lld\n", squarefree, coprime, blocks, hash, r, m, discrete_log(3, n % 97, 97));
        printf("%d %d %d\n", (int)divisors[n % 1000].size(), __builtin_popcountll(n), (int)log10((double)n));
    }
}
