#include <bits/stdc++.h>
using namespace std;
using ll = long long;
#define ALONE __attribute__((noinline))
const int N = 1 << 12;
int ints[N], others[N], table[64][64];
ll longs[N];
double reals[N];
float floats[N];
char bytes[N];
bool flags[N];
short small[N];
struct Triple {
    int a;
    ll b;
    double c;
} triples[N];
struct Large {
    int values[40];
    string name;
} large[4];
template <class T> ALONE ll sum(const T* a, int n) {
    ll s = 0;
    for (int i = 0; i < n; i++) s += a[i];
    return s;
}
template <class T> ALONE T largest(const T* a, int n) {
    T m = a[0];
    for (int i = 1; i < n; i++)
        if (a[i] > m) m = a[i];
    return m;
}
template <class T> ALONE int where(const T* a, int n, T x) {
    for (int i = 0; i < n; i++)
        if (a[i] == x) return i;
    return -1;
}
template <class T> ALONE void add(T* a, const T* b, int n) {
    for (int i = 0; i < n; i++) a[i] += b[i];
}
template <class T> ALONE void fillWith(T* a, int n, T x) {
    for (int i = 0; i < n; i++) a[i] = x;
}
template <class T> ALONE void copyTo(T* a, const T* b, int n) {
    while (n--) *a++ = *b++;
}
template <class T> ALONE void backwards(T* a, int n) {
    for (int i = 0, j = n - 1; i < j; i++, j--) swap(a[i], a[j]);
}
template <class T> ALONE void prefix(T* a, int n) {
    for (int i = 1; i < n; i++) a[i] += a[i - 1];
}
ALONE ll dot(const int* a, const int* b, int n) {
    ll s = 0;
    for (int i = 0; i < n; i++) s += 1LL * a[i] * b[i];
    return s;
}
ALONE double dot(const double* a, const float* b, int n) {
    double s = 0;
    for (int i = 0; i < n; i++) s += a[i] * b[i];
    return s;
}
ALONE int countIf(const int* a, int n, int x) {
    int c = 0;
    for (int i = 0; i < n; i++) c += a[i] < x;
    return c;
}
ALONE int countTrue(const bool* a, int n) {
    int c = 0;
    for (int i = 0; i < n; i++)
        if (a[i]) c++;
    return c;
}
ALONE ll strided(const int* a, int n, int step) {
    ll s = 0;
    for (int i = 0; i < n; i += step) s ^= a[i] * (i & 1 ? 3 : 5);
    return s;
}
ALONE void square(int n) {
    for (int i = 0; i < n; i++)
        for (int j = 0; j < n; j++) table[i][j] = (i * j + i) % 17;
    for (int i = 0; i < n; i++)
        for (int j = i + 1; j < n; j++) swap(table[i][j], table[j][i]);
}
ALONE void floyd(int n) {
    for (int k = 0; k < n; k++)
        for (int i = 0; i < n; i++)
            for (int j = 0; j < n; j++)
                if (table[i][k] + table[k][j] < table[i][j]) table[i][j] = table[i][k] + table[k][j];
}
ALONE int collatz(ll x) {
    int steps = 0;
    while (x != 1) {
        x = x % 2 ? 3 * x + 1 : x / 2;
        if (++steps > 500) break;
    }
    return steps;
}
ALONE int digits(ll x) {
    int s = 0;
    do s += x % 10;
    while (x /= 10);
    return s;
}
ALONE int halves(const int* a, int n, int x) {
    int l = -1, r = n;
    while (r - l > 1) {
        int m = l + (r - l) / 2;
        (a[m] >= x ? r : l) = m;
    }
    return r;
}
ALONE ll windows(const int* a, int n, int k) {
    ll s = 0, best = LLONG_MIN;
    for (int i = 0; i < n; i++) {
        s += a[i];
        if (i >= k) s -= a[i - k];
        if (i >= k - 1) best = max(best, s);
    }
    return best;
}
ALONE int twoPointers(const int* a, int n, ll most) {
    int best = 0;
    ll s = 0;
    for (int l = 0, r = 0; r < n; r++) {
        s += a[r];
        while (s > most && l <= r) s -= a[l++];
        best = max(best, r - l + 1);
    }
    return best;
}
ALONE void bubble(int* a, int n) {
    bool again = true;
    for (int k = n; again && k > 1; k--) {
        again = false;
        for (int i = 1; i < k; i++)
            if (a[i] < a[i - 1]) {
                int t = a[i];
                a[i] = a[i - 1];
                a[i - 1] = t;
                again = true;
            }
    }
}
ALONE void insertion(short* a, int n) {
    for (int i = 1; i < n; i++) {
        short x = a[i];
        int j = i;
        for (; j > 0 && a[j - 1] > x; j--) a[j] = a[j - 1];
        a[j] = x;
    }
}
ALONE void histogram(const char* s, int (&count)[256]) {
    for (; *s; s++) count[(unsigned char)*s]++;
}
ALONE int nested(int n) {
    int c = 0;
    for (int i = 1; i <= n; i++) {
        if (i % 15 == 0) continue;
        for (int j = i; j <= n; j += i) {
            if (j % 7 == 3) continue;
            if (c > 1e6) goto done;
            c += i ^ j;
        }
    }
done:
    return c;
}
ALONE Triple changed(Triple t, const Triple& by) {
    t.a += by.a;
    t.b *= by.a;
    t.c = t.c / 2 + by.c;
    return t;
}
ALONE Large copied(const Large& l) {
    Large r = l;
    r.values[3]++;
    r.name += "!";
    return r;
}
ALONE int tail(int n, int all) { return n == 0 ? all : tail(n - 1, all + n * n); }
ALONE int ackermann(int m, int n) {
    return m == 0 ? n + 1 : ackermann(m - 1, n == 0 ? 1 : ackermann(m, n - 1));
}
ALONE int applied(int (*f)(ll), int n) {
    int s = 0;
    for (int i = 1; i <= n; i++) s += f(i);
    return s;
}
ALONE double horner(const double* c, int n, double x) {
    double r = 0;
    for (int i = n - 1; i >= 0; i--) r = r * x + c[i];
    return r;
}
ALONE double newton(double x) {
    double r = x;
    for (int i = 0; i < 40; i++) {
        double next = (r + x / r) / 2;
        if (fabs(next - r) < 1e-12) break;
        r = next;
    }
    return r;
}
ALONE unsigned noise(unsigned& s) {
    s ^= s << 13;
    s ^= s >> 17;
    return s ^= s << 5;
}
ALONE int lengths(const char* const* words, int n) {
    int s = 0;
    for (int i = 0; i < n; i++)
        s += strlen(words[i]) * (strcmp(words[i], "two") == 0 ? 10 : 1) + (strchr(words[i], 'e') != nullptr);
    return s;
}
int once() {
    static int calls = 0;
    static vector<int> kept(5, 1);
    kept.push_back(++calls);
    return kept.size();
}
volatile int seen;
int main() {
    int n;
    unsigned s = 2463534242;
    cin >> n;
    n = min(n, N);
    for (int i = 0; i < n; i++)
        ints[i] = noise(s) % 1000, others[i] = i, longs[i] = ints[i] * 1000000007LL, reals[i] = ints[i] / 7.0,
        floats[i] = reals[i], bytes[i] = 'a' + ints[i] % 26, flags[i] = ints[i] & 1, small[i] = ints[i],
        triples[i] = {i, 2 * i, .5 * i};
    bytes[N - 1] = 0;
    cout << sum(ints, n) << ' ' << sum(longs, n) << ' ' << sum(reals, n) << ' ' << sum(bytes, n) << ' '
         << sum(small, n) << ' ' << largest(ints, n) << ' ' << largest(longs, n) << ' ' << largest(reals, n)
         << ' ' << largest(floats, n) << ' ' << where(ints, n, 77) << ' ' << where(bytes, n, 'z') << '\n';
    add(ints, others, n), add(longs, longs, n), add(reals, reals, n), fillWith(others, n, 0),
        fillWith(others, n, 3), fillWith(floats, n, 1.5f), copyTo(longs, longs + 1, n - 1),
        backwards(ints, n), backwards(small, n), prefix(others, n), prefix(reals, n);
    cout << dot(ints, others, n) << ' ' << dot(reals, floats, n) << ' ' << countIf(ints, n, 500) << ' '
         << countTrue(flags, n) << ' ' << strided(ints, n, 3) << ' ' << collatz(27) << ' '
         << digits(987654321012LL) << '\n';
    square(40), floyd(40), bubble(ints, min(n, 200)), insertion(small, min(n, 200));
    int count[256] = {};
    histogram(bytes, count);
    cout << table[3][9] << ' ' << halves(others, n, 30) << ' ' << windows(ints, n, 5) << ' '
         << twoPointers(ints, n, 2000) << ' ' << count['e'] << ' ' << nested(100) << ' ' << tail(100, 0)
         << ' ' << ackermann(2, 3) << ' ' << applied(digits, 50) << ' ' << applied(collatz, 50) << '\n';
    Triple t = changed(triples[3], triples[n / 2]);
    large[0].name = "large", large[1] = copied(large[0]), large[2] = std::move(large[1]);
    const char* words[] = {"one", "two", "three"};
    cout << t.a << ' ' << t.b << ' ' << t.c << ' ' << large[2].name << ' ' << large[2].values[3] << ' '
         << horner(reals, 5, .5) << ' ' << newton(2) << ' ' << lengths(words, 3) << ' ' << once() + once()
         << '\n';
    memset(ints, 0x3f, sizeof ints), memmove(others + 1, others, 100), memcpy(others, ints, 16),
        sort(ints, ints + n), sort(reals, reals + n, greater<double>()),
        stable_sort(
            triples, triples + n, [](const Triple& a, const Triple& b) { return a.a % 10 < b.a % 10; });
    seen = ints[0];
    cout << memcmp(ints, others, 8) << ' ' << seen + triples[1].a << ' '
         << accumulate(others, others + n, 0LL) << ' ' << inner_product(others, others + 9, ints, 0LL)
         << endl;
}
