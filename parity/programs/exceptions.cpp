#include <bits/stdc++.h>
using namespace std;
int main() {
    for (string s : {"12", "x", "99999999999"}) {
        try {
            cout << stoi(s) << ' ';
        } catch (const invalid_argument&) {
            cout << "invalid ";
        } catch (const exception& e) {
            cout << e.what() << ' ';
        }
    }
    cout << '\n';
}
