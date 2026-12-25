#include <bits/stdc++.h>
using namespace std;
template <class T> void read(const string& line) {
    istringstream in(line);
    T value = 77;
    in >> value;
    cout << +value << ' ' << in.good() << in.eof() << in.fail() << in.bad();
    in.clear();
    string rest;
    getline(in, rest);
    cout << '[' << rest << "] ";
}
int main() {
    string line;
    while (getline(cin, line)) {
        read<short>(line), read<unsigned short>(line), read<int>(line), read<unsigned>(line), read<long long>(line), read<unsigned long long>(line), read<double>(line);
        cout << '\n';
    }
    cin.clear();
}
