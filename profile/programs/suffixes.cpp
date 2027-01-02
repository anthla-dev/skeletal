#include <bits/stdc++.h>
using namespace std;

vector<int> sorted_suffixes(const string& s) {
    int n = s.size();
    vector<int> order(n), rank(n), next(n);
    iota(order.begin(), order.end(), 0);
    for (int i = 0; i < n; i++) rank[i] = s[i];
    for (int k = 1;; k *= 2) {
        auto key = [&](int i) { return make_pair(rank[i], i + k < n ? rank[i + k] : -1); };
        sort(order.begin(), order.end(), [&](int a, int b) { return key(a) < key(b); });
        next[order[0]] = 0;
        for (int i = 1; i < n; i++) next[order[i]] = next[order[i - 1]] + (key(order[i - 1]) < key(order[i]));
        rank = next;
        if (rank[order[n - 1]] == n - 1) return order;
    }
}

vector<int> counted_suffixes(string s) {
    s += '$';
    int n = s.size(), classes = 256;
    vector<int> p(n), c(s.begin(), s.end()), count(max(n, classes)), pn(n), cn(n);
    for (int h = 0; (1 << h) < 2 * n; h++) {
        int shift = h ? 1 << (h - 1) : 0;
        for (int i = 0; i < n; i++) pn[i] = h ? (p[i] - shift + n) % n : i;
        fill(count.begin(), count.begin() + classes, 0);
        for (int i = 0; i < n; i++) count[c[pn[i]]]++;
        for (int i = 1; i < classes; i++) count[i] += count[i - 1];
        for (int i = n - 1; i >= 0; i--) p[--count[c[pn[i]]]] = pn[i];
        cn[p[0]] = 0;
        classes = 1;
        for (int i = 1; i < n; i++) {
            bool is_same = c[p[i]] == c[p[i - 1]] && c[(p[i] + shift) % n] == c[(p[i - 1] + shift) % n];
            cn[p[i]] = is_same ? classes - 1 : classes++;
        }
        c.swap(cn);
    }
    p.erase(p.begin());
    return p;
}

vector<int> common_prefixes(const string& s, const vector<int>& order) {
    int n = s.size(), same = 0;
    vector<int> rank(n), common(n);
    for (int i = 0; i < n; i++) rank[order[i]] = i;
    for (int i = 0; i < n; i++) {
        if (rank[i] == n - 1) {
            same = 0;
            continue;
        }
        int j = order[rank[i] + 1];
        while (i + same < n && j + same < n && s[i + same] == s[j + same]) same++;
        common[rank[i]] = same;
        if (same) same--;
    }
    return common;
}

vector<int> matching_prefixes(const string& s) {
    int n = s.length();
    vector<int> z(n, 0);
    for (int i = 1, l = 0, r = 0; i < n; ++i) {
        if (i <= r) z[i] = min(r - i + 1, z[i - l]);
        while (i + z[i] < n && s[z[i]] == s[i + z[i]]) ++z[i];
        if (i + z[i] - 1 > r) l = i, r = i + z[i] - 1;
    }
    return z;
}

vector<int> borders(const string& s) {
    vector<int> border(s.size());
    for (size_t i = 1; i < s.size(); i++) {
        int j = border[i - 1];
        while (j > 0 && s[i] != s[j]) j = border[j - 1];
        border[i] = j + (s[i] == s[j]);
    }
    return border;
}

string longest_palindrome(const string& s) {
    string t = "|";
    for (char c : s) t += c, t += '|';
    vector<int> reach(t.size());
    int middle = 0, right = 0, best = 0;
    for (int i = 1; i < (int)t.size(); i++) {
        if (i < right) reach[i] = min(right - i, reach[2 * middle - i]);
        while (i - reach[i] - 1 >= 0 && i + reach[i] + 1 < (int)t.size() && t[i - reach[i] - 1] == t[i + reach[i] + 1]) reach[i]++;
        if (i + reach[i] > right) middle = i, right = i + reach[i];
        if (reach[i] > reach[best]) best = i;
    }
    return s.substr((best - reach[best]) / 2, reach[best]);
}

struct Automaton {
    struct State {
        int length = 0, link = -1;
        long long count = 0;
        map<char, int> next;
    };
    vector<State> states;
    int last = 0;
    Automaton() { states.emplace_back(); }
    void add(char c) {
        int now = states.size();
        states.push_back({states[last].length + 1, 0, 1, {}});
        int p = last;
        for (; p != -1 && !states[p].next.count(c); p = states[p].link) states[p].next[c] = now;
        if (p != -1) {
            int q = states[p].next[c];
            if (states[p].length + 1 == states[q].length) states[now].link = q;
            else {
                int copy = states.size();
                State twin = states[q];
                twin.length = states[p].length + 1;
                twin.count = 0;
                states.push_back(twin);
                for (; p != -1 && states[p].next[c] == q; p = states[p].link) states[p].next[c] = copy;
                states[q].link = states[now].link = copy;
            }
        }
        last = now;
    }
};

int main() {
    ios::sync_with_stdio(false);
    cin.tie(0);
    string s, pattern;
    while (cin >> s >> pattern) {
        transform(s.begin(), s.end(), s.begin(), ::tolower);
        auto order = sorted_suffixes(s);
        assert(order == counted_suffixes(s));
        auto common = common_prefixes(s, order);
        long long different = 1LL * s.size() * (s.size() + 1) / 2 - accumulate(common.begin(), common.end(), 0LL);
        int longest = max_element(common.begin(), common.end()) - common.begin();
        cout << different << ' ' << s.substr(order[longest], common[longest]) << ' ' << longest_palindrome(s) << '\n';
        string joined = pattern + '#' + s;
        auto z = matching_prefixes(joined), border = borders(joined);
        for (int i = pattern.size() + 1; i < (int)joined.size(); i++)
            if (z[i] == (int)pattern.size()) cout << i - pattern.size() << ' ';
        cout << count(border.begin(), border.end(), (int)pattern.size()) << '\n';
        auto from = lower_bound(order.begin(), order.end(), pattern, [&](int i, const string& p) { return s.compare(i, p.size(), p) < 0; });
        cout << (from == order.end() ? -1 : *from) << '\n';
        Automaton automaton;
        for (char c : s) automaton.add(c);
        vector<int> by_length(automaton.states.size());
        iota(by_length.begin(), by_length.end(), 0);
        sort(by_length.rbegin(), by_length.rend(), [&](int a, int b) { return automaton.states[a].length < automaton.states[b].length; });
        long long best = 0;
        for (int i : by_length) {
            auto& [length, link, count, next] = automaton.states[i];
            if (link >= 0) automaton.states[link].count += count;
            best = max(best, length * count);
        }
        string smallest = s + s;
        size_t start = 0;
        for (size_t i = 1; i < s.size(); i++)
            if (smallest.substr(i, s.size()) < smallest.substr(start, s.size())) start = i;
        cout << best << ' ' << smallest.substr(start, s.size()) << ' ' << string(s.rbegin(), s.rend()) << '\n';
    }
}
