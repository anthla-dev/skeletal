#include <ext/pb_ds/assoc_container.hpp>
#include <bits/stdc++.h>
using namespace std;
using namespace __gnu_pbds;
struct Mix {
    size_t operator()(long long x) const {
        unsigned long long z = x + 0x9e3779b97f4a7c15ULL;
        z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ULL;
        return (z ^ (z >> 27)) & 0x7fffffff;
    }
};
template <class Table> void count(const char* name, Table& table) {
    mt19937 rng(3);
    for (int i = 0; i < 300000; i++) table[(long long)(rng() % 50000) * 1000003]++;
    long long most = 0, sum = 0;
    for (auto& [key, times] : table) most = max<long long>(most, times), sum += times * (key % 1009);
    cout << name << ' ' << table.size() << ' ' << most << ' ' << sum << ' ' << (table.find(17) == table.end()) << '\n';
}
int main() {
    gp_hash_table<long long, int, Mix> probing;
    cc_hash_table<long long, int, Mix> chaining;
    count("gp", probing), count("cc", chaining);
    gp_hash_table<int, int> small;
    for (int i = 0; i < 10; i++) small[i * 5] = i;
    small.erase(20), small.erase(21);
    cout << small.size() << ' ' << small[15] << ' ' << small[16] << ' ' << small.size() << '\n';
    for (auto& [key, value] : small) cout << key << '=' << value << ' ';
    cc_hash_table<long long, int> wide;
    for (long long i = -9; i < 9; i++) wide[i * 123456789012] = i;
    for (auto& [key, value] : wide) cout << value << ' ';
    cout << '\n';
    gp_hash_table<int, null_type> seen;
    for (int x : {3, 1, 3, 2}) cout << seen.insert(x).second;
    cout << ' ' << (seen.find(2) != seen.end()) << '\n';
    gp_hash_table<int, int, hash<int>, equal_to<int>, direct_mask_range_hashing<>, linear_probe_fn<>,
        hash_standard_resize_policy<hash_exponential_size_policy<>, hash_load_check_resize_trigger<true>, true>> sized;
    sized.resize(1 << 12);
    for (int i = 0; i < 1000; i++) sized[i] = i * i;
    cout << sized.get_actual_size() << ' ' << sized.size() << ' ' << sized[31] << '\n';
    gp_hash_table<string, int> words;
    for (string w : {"to", "be", "or", "not", "to", "be"}) words[w]++;
    cout << words["to"] << words["be"] << words["or"] << ' ' << words.size() << '\n';
}
