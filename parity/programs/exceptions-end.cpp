#include <bits/stdc++.h>
using namespace std;

struct Told {
    const char* name;
    ~Told() { cout << "~" << name << endl; }
};

struct Early {
    int kind;
    Early() {
        cin >> kind;
        if (kind == 19) throw runtime_error("before main");
        if (kind == 20) {
            try {
                throw 1;
            } catch (int) {
                cout << "caught before main" << endl;
            }
        }
    }
    ~Early() { cout << "the end" << endl; }
} early;

struct Thrower {
    ~Thrower() noexcept(false) { throw 2; }
};

volatile int zero = 0;

void promised() noexcept { throw 1; }

int endless(vector<int>& seen, int x) {
    seen.push_back(x);
    int below = endless(seen, x + 1);
    seen.pop_back();
    return below + 1;
}

void leave(int code) {
    Told local{"leave"};
    exit(code);
}

void act(int kind) {
    Told local{"act"};
    static Told lasting{"static"};
    switch (kind) {
        case 0: return;
        case 1: leave(0);
        case 2: leave(3);
        case 3: throw 5;
        case 4: throw runtime_error("nobody catches this");
        case 5: cout << vector<int>(3).at(3) << endl; return;
        case 6: promised(); return;
        case 7: assert(zero); return;
        case 8: cout << 7 / zero << endl; return;
        case 9: { Thrower t; throw 1; }
        case 10: throw;
        case 11: cout << "leaving" << endl; _Exit(0);
        case 12: abort();
        case 13: { vector<int> seen; cout << endless(seen, 0) << endl; return; }
        case 14: terminate();
        case 15: atexit([] { cout << "atexit" << endl; }); leave(0);
        case 16: *(volatile int*)-8 = 1; return;
        default: return;
    }
}

int main() {
    int kind = early.kind;
    bool all = kind != 3 && kind != 4 && kind != 5;
    if (!all) {
        act(kind);
        return 0;
    }
    try {
        try {
            act(kind);
        } catch (const logic_error&) {
            cout << "a logic_error" << endl;
        }
        cout << "back in main" << endl;
    } catch (...) {
        cout << "caught everything" << endl;
    }
    if (kind == 17) {
        try {
            throw 1;
        } catch (int) {
            leave(0);
        }
    }
    if (kind == 18) {
        try {
            throw 1;
        } catch (int) {
            return 0;
        }
    }
    cout << "done" << endl;
}
