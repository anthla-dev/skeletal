#include <bits/stdc++.h>
using namespace std;
using cd = complex<double>;
void fft(vector<cd>& a, bool invert) {
    int n = a.size();
    if (n == 1) return;
    vector<cd> even(n / 2), odd(n / 2);
    for (int i = 0; i < n / 2; i++) even[i] = a[2 * i], odd[i] = a[2 * i + 1];
    fft(even, invert);
    fft(odd, invert);
    double angle = 2 * acos(-1) / n * (invert ? -1 : 1);
    cd w(1), step(cos(angle), sin(angle));
    for (int i = 0; i < n / 2; i++, w *= step) {
        a[i] = even[i] + w * odd[i];
        a[i + n / 2] = even[i] - w * odd[i];
        if (invert) a[i] /= 2, a[i + n / 2] /= 2;
    }
}
int main() {
    int n = 1 << 15;
    vector<cd> a(n), b(n);
    for (int i = 0; i < n / 2; i++) a[i] = i % 10, b[i] = i * 7 % 10;
    fft(a, false);
    fft(b, false);
    for (int i = 0; i < n; i++) a[i] *= b[i];
    fft(a, true);
    long long sum = 0;
    for (int i = 0; i < n; i++) sum = (sum * 31 + llround(a[i].real())) % 1000000007;
    cout << sum << ' ' << llround(a[12345].real()) << '\n';
}
