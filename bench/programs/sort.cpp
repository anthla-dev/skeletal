#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    vector<unsigned> a(n);
    unsigned s = 1;
    for (auto& x : a) { s ^= s << 13; s ^= s >> 17; s ^= s << 5; x = s; }
    sort(a.begin(), a.end());
    unsigned long long h = 0;
    for (int i = 0; i < n; i += 1000) h = h * 31 + a[i];
    cout << h << '\n';
}
