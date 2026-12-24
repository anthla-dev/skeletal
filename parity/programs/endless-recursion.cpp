#include <bits/stdc++.h>
using namespace std;
int depth(int x) {
    volatile int keep[8] = {x};
    if (x < 0) return 0;
    int below = depth(keep[0] & 1023 ? keep[0] + 1 : 1);
    return below + keep[1];
}
int main() {
    int n;
    cin >> n;
    cout << depth(n) << '\n';
}
