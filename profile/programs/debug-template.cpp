#include <bits/stdc++.h>
using namespace std;
template <typename A, typename B> string to_string(pair<A, B> p);
string to_string(const string& s) { return '"' + s + '"'; }
string to_string(const char* s) { return to_string((string)s); }
string to_string(bool b) { return (b ? "true" : "false"); }
template <typename A> string to_string(A v) {
    bool first = true;
    string res = "{";
    for (const auto& x : v) {
        if (!first) res += ", ";
        first = false;
        res += to_string(x);
    }
    res += "}";
    return res;
}
template <typename A, typename B> string to_string(pair<A, B> p) {
    return "(" + to_string(p.first) + ", " + to_string(p.second) + ")";
}
void debug_out() { cerr << endl; }
template <typename Head, typename... Tail> void debug_out(Head H, Tail... T) {
    cerr << " " << to_string(H);
    debug_out(T...);
}
#define dbg(...) cerr << "[" << #__VA_ARGS__ << "]:", debug_out(__VA_ARGS__)
#define FOR(i, a, b) for (int i = (a); i < (b); i++)
#define F0R(i, a) FOR(i, 0, a)
#define trav(a, x) for (auto& a : x)
#define f first
#define s second
#define pb push_back
#define mp make_pair
template <class T> bool ckmin(T& a, const T& b) { return b < a ? a = b, 1 : 0; }
template <class T, class... Ts> void read(T& t, Ts&... ts) {
    cin >> t;
    if constexpr (sizeof...(ts)) read(ts...);
}
template <class... Ts> auto sum(Ts... ts) { return (ts + ...); }
int main() {
    ios_base::sync_with_stdio(false);
    cin.tie(NULL);
    int n, k;
    read(n, k);
    vector<pair<int, string>> people;
    map<string, vector<int>> by;
    F0R(i, n) {
        int age;
        string name;
        read(age, name);
        people.pb(mp(age, name));
        by[name].pb(age);
    }
    dbg(n, k, people, by, n > k);
    int best = INT_MAX;
    trav(p, people) ckmin(best, abs(p.f - k));
    FOR(i, 1, n) if (people[i].f < people[i - 1].f) swap(people[i], people[i - 1]);
    cout << best << ' ' << sum(1, 2L, 3.5) << ' ' << people.back().s << "\n";
}
