#include <bits/stdc++.h>
using namespace std;
int main() {
    int kind;
    cin >> kind;
    cout << "start" << endl;
    volatile int zero = 0;
    vector<int> v(3);
    if (kind == 0) return 0;
    if (kind == 1) return 3;
    if (kind == 2) exit(1);
    if (kind == 3) abort();
    if (kind == 4) assert(kind == 5);
    if (kind == 5) cout << 7 / zero << endl;
    if (kind == 6) cout << 7 % zero << endl;
    if (kind == 7) cout << v.at(kind) << endl;
    if (kind == 8) { volatile int* wild = (int*)0x7ffffff0; cout << *wild << endl; }
    if (kind == 9) for (;;) zero = zero + 1;
    if (kind == 10) quick_exit(0);
    cout << "end" << endl;
}
