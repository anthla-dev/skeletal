#include <bits/stdc++.h>
using namespace std;
int main() {
    double pi = acos(-1.0);
    cout << pi << ' ' << fixed << pi << ' ' << setprecision(10) << pi << ' ' << setprecision(0) << pi << '\n';
    cout << scientific << setprecision(4) << pi * 1e10 << ' ' << defaultfloat << setprecision(6) << 1e6 << ' ' << 1e5 << ' ' << 123456789.0 << ' ' << 0.0001 << ' ' << 0.00001 << '\n';
    cout << setw(8) << 42 << '|' << left << setw(8) << 42 << '|' << right << setfill('0') << setw(8) << 42 << '|' << setfill(' ') << '\n';
    cout << hex << 255 << ' ' << uppercase << 255 << ' ' << showbase << 255 << ' ' << oct << 8 << dec << noshowbase << nouppercase << '\n';
    cout << boolalpha << true << ' ' << false << noboolalpha << ' ' << true << ' ' << showpos << 5 << noshowpos << '\n';
    cout << 0.1f + 0.2f << ' ' << 0.1 + 0.2 << ' ' << setprecision(17) << 0.1 + 0.2 << ' ' << 1.0 / 0.0 << ' ' << -1.0 / 0.0 << '\n';
    cout << 'a' << (char)98 << (int)'c' << "text" << string(3, '-') << '\n';
}
