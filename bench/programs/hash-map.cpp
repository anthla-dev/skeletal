#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    unordered_map<int, int> m;
    m.reserve(n);
    unsigned x = 11;
    long long sum = 0;
    for (int i = 0; i < n; i++) {
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        int k = x % n;
        sum += m[k]++;
    }
    cout << m.size() << ' ' << sum << '\n';
}
