#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    vector<int> next(n, -1);
    for (int i = 0; i + 1 < n; i++) next[i] = i + 1;
    function<long long(int)> walk = [&](int at) -> long long { return next[at] < 0 ? at : walk(next[at]) + 1; };
    cout << walk(0) << '\n';
}
