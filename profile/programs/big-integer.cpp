#include <bits/stdc++.h>
using namespace std;
struct bigint {
    static const int BASE = 1000000000;
    vector<int> digits;
    int sign = 1;
    bigint() {}
    bigint(long long v) { *this = v; }
    bigint(const string& s) { read(s); }
    void operator=(long long v) {
        sign = v < 0 ? -1 : 1;
        digits.clear();
        for (v = abs(v); v > 0; v /= BASE) digits.push_back(v % BASE);
    }
    bool isZero() const { return digits.empty(); }
    void trim() {
        while (!digits.empty() && digits.back() == 0) digits.pop_back();
        if (digits.empty()) sign = 1;
    }
    void read(const string& s) {
        sign = 1;
        digits.clear();
        int pos = 0;
        while (pos < (int)s.size() && (s[pos] == '-' || s[pos] == '+')) {
            if (s[pos] == '-') sign = -sign;
            ++pos;
        }
        for (int i = s.size() - 1; i >= pos; i -= 9) {
            int x = 0;
            for (int j = max(pos, i - 8); j <= i; j++) x = x * 10 + s[j] - '0';
            digits.push_back(x);
        }
        trim();
    }
    friend istream& operator>>(istream& in, bigint& v) {
        string s;
        in >> s;
        v.read(s);
        return in;
    }
    friend ostream& operator<<(ostream& out, const bigint& v) {
        if (v.sign == -1) out << '-';
        out << (v.digits.empty() ? 0 : v.digits.back());
        for (int i = (int)v.digits.size() - 2; i >= 0; --i) out << setw(9) << setfill('0') << v.digits[i];
        return out;
    }
    bool operator<(const bigint& v) const {
        if (sign != v.sign) return sign < v.sign;
        if (digits.size() != v.digits.size()) return digits.size() * sign < v.digits.size() * v.sign;
        for (int i = digits.size() - 1; i >= 0; i--)
            if (digits[i] != v.digits[i]) return digits[i] * sign < v.digits[i] * sign;
        return false;
    }
    bool operator>=(const bigint& v) const { return !(*this < v); }
    bigint operator-() const {
        bigint r = *this;
        r.sign = -sign;
        return r;
    }
    bigint operator+(const bigint& v) const {
        if (sign != v.sign) return *this - (-v);
        bigint r = v;
        for (int i = 0, carry = 0; i < (int)max(digits.size(), v.digits.size()) || carry; ++i) {
            if (i == (int)r.digits.size()) r.digits.push_back(0);
            r.digits[i] += carry + (i < (int)digits.size() ? digits[i] : 0);
            carry = r.digits[i] >= BASE;
            if (carry) r.digits[i] -= BASE;
        }
        return r;
    }
    bigint operator-(const bigint& v) const {
        if (sign != v.sign) return *this + (-v);
        bool less = digits.size() != v.digits.size() ? digits.size() < v.digits.size()
                                                     : lexicographical_compare(digits.rbegin(), digits.rend(),
                                                           v.digits.rbegin(), v.digits.rend());
        if (less) return -(v - *this);
        bigint r = *this;
        for (int i = 0, carry = 0; i < (int)v.digits.size() || carry; ++i) {
            r.digits[i] -= carry + (i < (int)v.digits.size() ? v.digits[i] : 0);
            carry = r.digits[i] < 0;
            if (carry) r.digits[i] += BASE;
        }
        r.trim();
        return r;
    }
    bigint operator*(const bigint& v) const {
        bigint r;
        r.sign = sign * v.sign;
        r.digits.resize(digits.size() + v.digits.size());
        for (size_t i = 0; i < digits.size(); i++)
            for (size_t j = 0, carry = 0; j < v.digits.size() || carry; j++) {
                long long now =
                    r.digits[i + j] + digits[i] * 1LL * (j < v.digits.size() ? v.digits[j] : 0) + carry;
                r.digits[i + j] = now % BASE;
                carry = now / BASE;
            }
        r.trim();
        return r;
    }
    pair<bigint, int> divmod(int v) const {
        bigint q = *this;
        long long rest = 0;
        for (int i = digits.size() - 1; i >= 0; i--) {
            long long now = q.digits[i] + rest * BASE;
            q.digits[i] = now / v;
            rest = now % v;
        }
        q.trim();
        return {q, rest};
    }
};
int main() {
    bigint a, b;
    while (cin >> a >> b) {
        cout << a + b << '\n' << a - b << '\n' << a * b << '\n';
        auto [q, r] = a.divmod(97);
        cout << q << ' ' << r << ' ' << (a < b ? "less" : "not less") << '\n';
    }
    bigint f = 1;
    for (int i = 2; i <= 100; i++) f = f * i;
    cout << f << endl;
}
