#include <bits/stdc++.h>
using namespace std;
int main() {
    int n;
    cin >> n;
    vector<long long> a(n);
    for (auto& x : a) cin >> x;
    string word, line;
    cin >> word;
    getline(cin, line);
    cout << "[" << line << "]\n";
    getline(cin, line);
    cout << line.size() << ' ' << word << ' ' << accumulate(a.begin(), a.end(), 0LL) << endl;
    double d;
    char c;
    while (cin >> d >> c) cout << d << c << ' ';
    cout << (cin.eof() ? "eof" : "bad") << '\n';
}
