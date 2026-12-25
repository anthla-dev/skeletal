#include <bits/stdc++.h>
using namespace std;

struct Shape { virtual ~Shape() = default; };
struct Circle : Shape {};
struct Square : Shape {};

struct Costly {
    static inline int copies = 0;
    int value;
    explicit Costly(int v) : value(v) {}
    Costly(const Costly& o) : value(o.value) {
        if (++copies == 3) throw runtime_error("no more copies");
    }
    Costly& operator=(const Costly&) = default;
};

template <class E, class F>
void expect(const char* name, F f) {
    try {
        f();
        cout << name << ": nothing\n";
    } catch (const E&) {
        cout << name << ": as expected\n";
    } catch (const exception&) {
        cout << name << ": another exception\n";
    }
}

int main() {
    vector<int> v{1, 2, 3};
    string s = "hello";
    map<string, int> m{{"a", 1}};
    unordered_map<int, int> u;
    array<int, 2> a{};
    deque<int> d{1};
    expect<out_of_range>("vector", [&] { v.at(3)++; });
    expect<out_of_range>("vector, fine", [&] { v.at(2)++; });
    expect<out_of_range>("string", [&] { s.at(5) = 'x'; });
    expect<out_of_range>("substr", [&] { s = s.substr(6); });
    expect<out_of_range>("substr at the end", [&] { s = s.substr(5) + "again"; });
    expect<out_of_range>("map", [&] { m.at("b")++; });
    expect<out_of_range>("unordered_map", [&] { u.at(7)++; });
    expect<out_of_range>("array", [&] { a.at(2)++; });
    expect<out_of_range>("deque", [&] { d.at(1)++; });
    expect<out_of_range>("bitset", [&] { bitset<8>().set(8); });
    expect<invalid_argument>("bitset text", [&] { bitset<8>("0120"); });
    expect<overflow_error>("bitset number", [&] { cout << bitset<100>().set().to_ullong(); });
    expect<invalid_argument>("stoi", [] { cout << stoi("abc"); });
    expect<out_of_range>("stoll", [] { cout << stoll("99999999999999999999"); });
    expect<out_of_range>("stod", [] { cout << stod("1e999"); });
    expect<bad_optional_access>("optional", [] { cout << optional<int>().value(); });
    expect<bad_variant_access>("variant", [] { cout << get<string>(variant<int, string>(1)); });
    expect<bad_any_cast>("any", [] { cout << any_cast<int>(any(2.5)); });
    expect<bad_function_call>("function", [] { function<void()>()(); });
    expect<bad_cast>("dynamic_cast", [] {
        Circle c;
        Shape& shape = c;
        (void)dynamic_cast<Square&>(shape);
    });
    expect<bad_typeid>("typeid", [] {
        Shape* none = nullptr;
        cout << typeid(*none).name();
    });
    expect<bad_weak_ptr>("weak_ptr", [] { shared_ptr<int> p(weak_ptr<int>{}); });
    expect<length_error>("reserve", [&] { v.reserve(v.max_size() + 1); });
    expect<regex_error>("regex", [] { regex r("(unclosed"); });
    expect<system_error>("system_error", [] { throw system_error(make_error_code(errc::invalid_argument)); });

    vector<Costly> costly;
    costly.reserve(2);
    costly.emplace_back(1);
    costly.emplace_back(2);
    expect<runtime_error>("growing", [&] {
        for (int i = 3; i < 10; i++) costly.push_back(Costly(i));
    });
    cout << costly.size() << ' ' << costly[0].value << ' ' << costly[1].value << '\n';

    istringstream in("1 2 x 3");
    in.exceptions(ios::failbit);
    int x, total = 0;
    try {
        while (in >> x) total += x;
        cout << "ended without an exception\n";
    } catch (const ios::failure&) {
        cout << "failure after " << total << ' ' << in.fail() << in.eof() << '\n';
    }

    int read = 0;
    long long sum = 0;
    cin.exceptions(ios::failbit | ios::badbit);
    try {
        for (;;) {
            cin >> x;
            sum += x;
            read++;
        }
    } catch (const ios_base::failure&) {
        cout << read << ' ' << sum << ' ' << cin.eof() << '\n';
    }
    cin.exceptions(ios::goodbit);
    cin.clear();
    string rest;
    cin >> rest;
    cout << '[' << rest << "]\n";
}
