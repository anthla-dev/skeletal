#include <bits/stdc++.h>
using namespace std;
long long fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
int main() {
    int n;
    cin >> n;
    cout << fib(n) << '\n';
}
