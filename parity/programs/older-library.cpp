#include <bits/stdc++.h>
using namespace std;
struct Less : binary_function<int, int, bool> { bool operator()(int a, int b) const { return a < b; } };
int main() {
    vector<int> v{3, 1, 2};
    random_shuffle(v.begin(), v.end());
    sort(v.begin(), v.end(), ptr_fun<int, int, bool>([](int a, int b) { return a < b; }));
    cout << count_if(v.begin(), v.end(), bind2nd(less<int>(), 3)) << '\n';
}
