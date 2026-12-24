#include <bits/stdc++.h>
using namespace std;
int main() {
    bitset<1000> b;
    b[5] = b[64] = b[999] = 1;
    for (size_t i = b._Find_first(); i < b.size(); i = b._Find_next(i)) cout << i << ' ';
    cout << '\n';
}
