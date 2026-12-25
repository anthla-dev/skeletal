#include <bits/stdc++.h>
using namespace std;

int main() {
    for (string s : {"x", "99999999999"}) {
        try {
            cout << stoi(s) << '\n';
        } catch (const exception& e) {
            cout << e.what() << '\n';
        }
    }
}
