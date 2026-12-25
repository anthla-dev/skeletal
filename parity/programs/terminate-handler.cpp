#include <bits/stdc++.h>
using namespace std;

struct Told {
    ~Told() { cout << "destroyed" << endl; }
};

int main() {
    set_terminate([] {
        cout << "nothing catches it" << endl;
        _Exit(0);
    });
    Told local;
    throw 1;
}
