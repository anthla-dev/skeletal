#include <bits/stdc++.h>
using namespace std;
int main() {
    volatile double zero = 0;
    double x = zero / zero;
    cout << x << ' ' << isnan(x) << ' ' << sqrt(-1.0 - zero) << '\n';
}
