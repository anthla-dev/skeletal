#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    set<int> s;
    unsigned x = 7;
    long long found = 0;
    for (int i = 0; i < n; i++) {
        x ^= x << 13; x ^= x >> 17; x ^= x << 5;
        int v = x % (n / 2);
        if (i % 3 == 2) found += s.erase(v); else s.insert(v);
    }
    cout << s.size() << ' ' << found << '\n';
}
