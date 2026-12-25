#include <bits/stdc++.h>
using namespace std;
string text(__int128 x) {
    if (x == 0) return "0";
    bool negative = x < 0;
    string s;
    for (; x; x /= 10) s += char('0' + abs((int)(x % 10)));
    if (negative) s += '-';
    return {s.rbegin(), s.rend()};
}
int main() {
    long long a = 999999999999999989, m = 1000000000000000003;
    __int128 product = (__int128)a * m;
    cout << text(product) << ' ' << text(-product) << ' ' << (long long)(product % 1000000007) << '\n';
    unsigned __int128 big = ~(unsigned __int128)0;
    cout << (unsigned long long)(big >> 64) << ' ' << (unsigned long long)(big % 1000003) << '\n';
}
