#include <bits/stdc++.h>
using namespace std;

struct Noisy {
    string name;
    explicit Noisy(string n) : name(move(n)) { cout << "+" << name << ' '; }
    Noisy(const Noisy& o) : name(o.name + "'") { cout << "+" << name << ' '; }
    ~Noisy() { cout << "-" << name << ' '; }
};

struct Base : exception {
    int code;
    explicit Base(int c) : code(c) {}
    const char* what() const noexcept override { return "base"; }
};

struct Derived : Base {
    string text;
    explicit Derived(int c) : Base(c), text("derived " + to_string(c)) {}
    const char* what() const noexcept override { return text.c_str(); }
};

struct Member {
    Noisy first{"first"};
    Noisy second{"second"};
    explicit Member(bool fail) {
        if (fail) throw runtime_error("the constructor");
    }
};

struct Tried {
    Noisy part;
    explicit Tried(int x) try : part("part" + to_string(x)) {
        if (x > 1) throw x;
    } catch (int thrown) {
        cout << "function-try " << thrown << ' ';
    }
};

int choose(int kind) {
    Noisy local("local" + to_string(kind));
    switch (kind) {
        case 0: return 1;
        case 1: throw 42;
        case 2: throw string("text");
        case 3: throw Derived(7);
        case 4: throw Base(8);
        case 5: throw "literal";
        case 6: throw 2.5;
        case 7: throw make_pair(1, 'x');
        case 8: throw vector<int>{1, 2, 3};
        default: throw 'c';
    }
}

string caught(int kind) {
    try {
        return "returned " + to_string(choose(kind));
    } catch (int x) {
        return "int " + to_string(x);
    } catch (const string& s) {
        return "string " + s;
    } catch (const Derived& e) {
        return string("Derived ") + e.what() + ' ' + to_string(e.code);
    } catch (const exception& e) {
        return string("exception ") + e.what();
    } catch (const char* s) {
        return string("chars ") + s;
    } catch (double d) {
        return "double " + to_string(d);
    } catch (const pair<int, char>& p) {
        return "pair " + to_string(p.first) + p.second;
    } catch (const vector<int>& v) {
        return "vector " + to_string(v.size());
    } catch (...) {
        return "something else";
    }
}

void rethrown(int depth) {
    Noisy n(to_string(depth));
    try {
        if (depth == 0) throw Derived(3);
        rethrown(depth - 1);
    } catch (Base& e) {
        e.code *= 2;
        throw;
    }
}

int parse(const string& s) {
    try {
        return stoi(s);
    } catch (const invalid_argument&) {
        return -1;
    } catch (const out_of_range&) {
        return -2;
    }
}

long long sum(const vector<int>& v, size_t upTo) {
    long long total = 0;
    try {
        for (size_t i = 0; i < upTo; i++) total += v.at(i);
    } catch (const out_of_range&) {
        total = -total;
    }
    return total;
}

int main() {
    for (int kind = 0; kind < 10; kind++) cout << caught(kind) << '\n';

    try {
        rethrown(4);
    } catch (const Base& e) {
        cout << e.what() << ' ' << e.code << '\n';
    }

    for (bool fail : {false, true}) {
        try {
            Member m(fail);
            cout << "made ";
        } catch (const runtime_error& e) {
            cout << e.what();
        }
        cout << '\n';
    }

    for (int x : {1, 2}) {
        try {
            Tried t(x);
            cout << "tried ";
        } catch (int thrown) {
            cout << "again " << thrown;
        }
        cout << '\n';
    }

    for (string s : {"12", "x", "99999999999", "-5 tail"}) cout << parse(s) << ' ';
    cout << sum({1, 2, 3}, 3) << ' ' << sum({1, 2, 3}, 4) << '\n';

    exception_ptr kept;
    try {
        throw Derived(9);
    } catch (...) {
        kept = current_exception();
    }
    for (int i = 0; i < 2; i++) {
        try {
            rethrow_exception(kept);
        } catch (const Derived& e) {
            cout << "kept " << e.what() << ' ';
        }
    }
    cout << (current_exception() == nullptr) << ' ' << uncaught_exceptions() << '\n';

    try {
        try {
            throw runtime_error("inner");
        } catch (...) {
            throw_with_nested(logic_error("outer"));
        }
    } catch (const exception& e) {
        cout << e.what() << " <- ";
        try {
            rethrow_if_nested(e);
        } catch (const exception& nested) {
            cout << nested.what() << '\n';
        }
    }

    vector<int> v(1000);
    iota(v.rbegin(), v.rend(), 0);
    int comparisons = 0;
    try {
        sort(v.begin(), v.end(), [&](int a, int b) {
            if (++comparisons == 500) throw comparisons;
            return a < b;
        });
    } catch (int at) {
        cout << "stopped sorting at " << at << '\n';
    }

    function<int(int)> fact = [&](int n) -> int {
        if (n < 0) throw domain_error("negative");
        return n ? n * fact(n - 1) : 1;
    };
    for (int n : {5, -1}) {
        try {
            cout << fact(n) << ' ';
        } catch (const domain_error& e) {
            cout << e.what() << '\n';
        }
    }

    int loops = 0;
    for (int i = 0; i < 20; i++) {
        try {
            if (i % 3 == 0) continue;
            if (i == 17) break;
            if (i % 2) throw i;
            loops++;
        } catch (int odd) {
            loops += odd;
        }
    }
    cout << loops << '\n';

    long long thrown = 0;
    for (int i = 0; i < 100000; i++) {
        try {
            if (i % 2) throw i;
            thrown += 1;
        } catch (int x) {
            thrown += x;
        }
    }
    cout << thrown << endl;
}
