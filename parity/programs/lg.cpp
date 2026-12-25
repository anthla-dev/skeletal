#include <bits/stdc++.h>
using namespace std;
int main() {
    for (int n : {1, 2, 3, 1000, 1 << 30}) cout << __lg(n) << ' ';
    cout << __lg(1LL << 40) << '\n';
}
