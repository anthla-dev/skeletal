#include <bits/stdc++.h>
using namespace std;
int main() {
    println("{} {:>5} {:<5}| {:05d} {:.3f} {:x}", 1, 2, 3, 42, 3.14159, 255);
    print("{:^9}|{:*^9}|{:+}\n", "mid", "mid", 7);
    cout << format("{0} {1} {0}", "a", 2) << ' ' << format("{:b}", 10) << '\n';
    println("{}", vector<int>{1, 2, 3}.size());
}
