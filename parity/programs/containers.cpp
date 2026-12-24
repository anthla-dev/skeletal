#include <bits/stdc++.h>
using namespace std;
int main() {
    map<string, vector<int>> m;
    m["b"].push_back(2);
    m["a"].push_back(1);
    m["b"].push_back(3);
    for (auto& [key, values] : m) cout << key << values.size() << ' ';
    multiset<int> s{5, 1, 5, 3};
    s.erase(s.find(5));
    cout << s.size() << *s.rbegin() << *s.lower_bound(2) << s.count(5) << '\n';
    priority_queue<pair<int, int>, vector<pair<int, int>>, greater<>> q;
    for (int i = 0; i < 5; i++) q.emplace((i * 7) % 5, i);
    while (!q.empty()) cout << q.top().first << q.top().second << ' ', q.pop();
    deque<int> d{1, 2, 3};
    d.push_front(0);
    d.pop_back();
    rotate(d.begin(), d.begin() + 1, d.end());
    for (int x : d) cout << x;
    list<int> l{3, 1, 2};
    l.sort();
    l.splice(l.begin(), l, prev(l.end()));
    for (int x : l) cout << x;
    bitset<100> b;
    b[3] = b[70] = 1;
    b |= b << 5;
    cout << ' ' << b.count() << b.test(75) << (b >> 70).to_ullong() << '\n';
    map<int, int> range{{1, 10}, {5, 50}, {9, 90}};
    auto it = range.upper_bound(5);
    cout << it->first << prev(it)->second << range.contains(4) << (range.lower_bound(10) == range.end()) << '\n';
    set<int> left{1, 2, 3}, right{2, 3, 4};
    vector<int> both;
    ranges::set_intersection(left, right, back_inserter(both));
    left.merge(right);
    cout << both.size() << left.size() << right.size() << '\n';
}
