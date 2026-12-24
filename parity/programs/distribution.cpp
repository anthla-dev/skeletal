#include <bits/stdc++.h>
using namespace std;
int main() {
    mt19937 rng(42);
    uniform_int_distribution<int> dice(1, 6);
    for (int i = 0; i < 20; i++) cout << dice(rng);
    cout << '\n';
}
