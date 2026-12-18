#include <bits/stdc++.h>
using namespace std;
static bool composite[20000001];
int main() {
    int n; cin >> n;
    long long sum = 0;
    for (int rep = 0; rep < 8; rep++) {
        memset(composite, 0, sizeof composite);
        for (long long i = 2; i <= n; i++) {
            if (composite[i]) continue;
            sum += i;
            for (long long j = i * i; j <= n; j += i) composite[j] = 1;
        }
    }
    cout << sum << '\n';
}
