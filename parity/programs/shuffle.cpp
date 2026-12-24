#include <bits/stdc++.h>
using namespace std;
int main() {
    vector<int> v(20);
    iota(v.begin(), v.end(), 0);
    shuffle(v.begin(), v.end(), mt19937(7));
    for (int x : v) cout << x << ' ';
    cout << '\n';
}
