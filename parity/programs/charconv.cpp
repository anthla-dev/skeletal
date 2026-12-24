#include <bits/stdc++.h>
using namespace std;
int main() {
    string s = "123 -45 2.75";
    int a = 0;
    double d = 0;
    auto [end, error] = from_chars(s.data(), s.data() + s.size(), a);
    from_chars(s.data() + 8, s.data() + s.size(), d);
    char buffer[32];
    auto written = to_chars(buffer, buffer + 32, 0.1 + 0.2);
    cout << a << ' ' << (end - s.data()) << ' ' << (error == errc()) << ' ' << d << ' ' << string(buffer, written.ptr) << '\n';
}
