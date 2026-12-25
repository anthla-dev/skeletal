#include <bits/stdc++.h>
#include <ext/pb_ds/assoc_container.hpp>
#include <ext/pb_ds/tree_policy.hpp>
using namespace std;
using namespace __gnu_pbds;
using ordered_set = tree<int, null_type, less<int>, rb_tree_tag, tree_order_statistics_node_update>;
int main() {
    ordered_set s;
    for (int x : {5, 1, 9, 3, 7}) s.insert(x);
    s.erase(3);
    cout << s.order_of_key(6) << ' ' << *s.find_by_order(1) << ' ' << s.size() << '\n';
    gp_hash_table<long long, int> table;
    for (long long i = 0; i < 1000; i++) table[i * i % 97]++;
    cout << table.size() << ' ' << table[1] << '\n';
}
