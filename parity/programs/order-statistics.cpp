#include <bits/stdc++.h>
#include <ext/pb_ds/assoc_container.hpp>
#include <ext/pb_ds/tree_policy.hpp>
using namespace std;
using namespace __gnu_pbds;
template <class T, class Less = less<T>, class Tag = rb_tree_tag>
using ordered_set = tree<T, null_type, Less, Tag, tree_order_statistics_node_update>;
template <class Key, class Value>
using ordered_map = tree<Key, Value, greater<Key>, rb_tree_tag, tree_order_statistics_node_update>;
template <class Set> void show(const char* name, const Set& set) {
    cout << name << ' ' << set.size() << ':';
    for (auto& x : set) cout << ' ' << x;
    cout << '\n';
}
int main() {
    ordered_set<int> s;
    for (int x : {5, 1, 9, 3, 3}) s.insert(x);
    cout << s.order_of_key(6) << ' ' << *s.find_by_order(1) << ' ' << (s.find_by_order(4) == s.end()) << ' ' << s.erase(9) << s.erase(8) << '\n';
    show("set", s);
    cout << *s.lower_bound(2) << ' ' << *s.upper_bound(3) << ' ' << (s.find(4) == s.end()) << '\n';

    ordered_set<int, less_equal<int>> many;
    for (int x : {4, 2, 4, 4, 7}) many.insert(x);
    cout << many.order_of_key(4) << ' ' << many.order_of_key(5) << ' ' << *many.find_by_order(2) << '\n';
    many.erase(many.find_by_order(many.order_of_key(4)));
    show("many", many);

    ordered_map<string, int> scores;
    scores["b"] = 2, scores["a"] = 1, scores["c"] = 3;
    cout << scores.find_by_order(0)->first << ' ' << scores.order_of_key("a") << ' ' << scores.begin()->second << '\n';

    ordered_set<int> right;
    s.split(3, right);
    show("left", s), show("right", right);
    s.join(right);
    show("joined", s);

    ordered_set<int, less<int>, splay_tree_tag> splay;
    ordered_set<int, less<int>, ov_tree_tag> flat;
    for (int i = 0; i < 1000; i++) splay.insert(i * 7 % 1000), flat.insert(i * 3 % 1000);
    cout << *splay.find_by_order(500) << ' ' << flat.order_of_key(250) << '\n';

    mt19937 rng(7);
    ordered_set<pair<int, int>> big;
    long long sum = 0;
    for (int i = 0; i < 200000; i++) {
        big.insert({(int)(rng() % 1000000), i});
        if (i % 3 == 2) big.erase(big.find_by_order(rng() % big.size()));
        sum += big.find_by_order(big.size() / 2)->first;
    }
    cout << big.size() << ' ' << sum << ' ' << big.order_of_key({500000, 0}) << '\n';
}
