#include <bits/stdc++.h>
using namespace std;
long long sum(int depth) {
    long long row[1024];
    for (int i = 0; i < 1024; i++) row[i] = depth ^ i;
    if (depth == 0) return row[5];
    long long below = sum(depth - 1);
    return below + row[depth % 1024];
}
int main() {
    int n;
    cin >> n;
    cout << sum(n) << '\n';
}
