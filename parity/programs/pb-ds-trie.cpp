#include <bits/stdc++.h>
#include <ext/pb_ds/assoc_container.hpp>
#include <ext/pb_ds/trie_policy.hpp>
#include <ext/pb_ds/tree_policy.hpp>
using namespace std;
using namespace __gnu_pbds;
using Words = trie<string, null_type, trie_string_access_traits<>, pat_trie_tag, trie_prefix_search_node_update>;
template <class NodePtr, class NodeIt, class Less, class Alloc> struct Sums {
    using metadata_type = long long;
    void operator()(NodeIt at, NodePtr end) const {
        long long sum = (*at)->second;
        if (at.get_l_child() != end) sum += at.get_l_child().get_metadata();
        if (at.get_r_child() != end) sum += at.get_r_child().get_metadata();
        const_cast<long long&>(at.get_metadata()) = sum;
    }
    long long upTo(int key) const {
        long long sum = 0;
        for (auto at = node_begin(); at != node_end();) {
            if ((*at)->first > key) at = at.get_l_child();
            else {
                sum += (*at)->second;
                if (at.get_l_child() != node_end()) sum += at.get_l_child().get_metadata();
                at = at.get_r_child();
            }
        }
        return sum;
    }
    virtual NodePtr node_begin() const = 0;
    virtual NodePtr node_end() const = 0;
    virtual ~Sums() {}
};
int main() {
    Words words;
    for (string w : {"sun", "sunday", "monday", "sung", "su", "moon"}) words.insert(w);
    auto [from, to] = words.prefix_range("sun");
    for (auto it = from; it != to; ++it) cout << *it << ' ';
    cout << words.size() << '\n';
    tree<int, int, less<int>, rb_tree_tag, Sums> sums;
    for (int k = 1; k <= 1000; k++) sums.insert({k * 37 % 1009, k});
    cout << sums.upTo(0) << ' ' << sums.upTo(500) << ' ' << sums.upTo(2000) << '\n';
}
