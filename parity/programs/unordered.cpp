#include <bits/stdc++.h>
using namespace std;
struct Hash {
    size_t operator()(uint64_t x) const {
        x += 0x9e3779b97f4a7c15;
        x = (x ^ (x >> 30)) * 0xbf58476d1ce4e5b9;
        x = (x ^ (x >> 27)) * 0x94d049bb133111eb;
        return x ^ (x >> 31);
    }
};
int main() {
    unordered_map<long long, int, Hash> count;
    count.reserve(1 << 12);
    for (long long i = 0; i < 100000; i++) count[i * i % 1009]++;
    vector<pair<long long, int>> sorted(count.begin(), count.end());
    sort(sorted.begin(), sorted.end());
    cout << sorted.size() << ' ' << sorted[3].first << ' ' << sorted[3].second << ' ' << count.contains(5) << '\n';
}
