#include <bits/stdc++.h>
using namespace std;
struct Parser {
    string_view text;
    size_t at = 0;
    char peek() {
        while (at < text.size() && isspace(text[at])) at++;
        return at < text.size() ? text[at] : '\0';
    }
    bool accept(char c) {
        if (peek() != c) return false;
        at++;
        return true;
    }
    optional<double> sum() {
        auto left = product();
        while (left) {
            if (accept('+')) {
                auto right = product();
                if (!right) return nullopt;
                *left += *right;
            } else if (accept('-')) {
                auto right = product();
                if (!right) return nullopt;
                *left -= *right;
            } else
                break;
        }
        return left;
    }
    optional<double> product() {
        auto left = value();
        while (left && (peek() == '*' || peek() == '/')) {
            char op = text[at++];
            auto right = value();
            if (!right || (op == '/' && *right == 0)) return {};
            left = op == '*' ? *left * *right : *left / *right;
        }
        return left;
    }
    optional<double> value() {
        if (accept('(')) {
            auto inner = sum();
            return accept(')') ? inner : nullopt;
        }
        if (accept('-')) {
            auto v = value();
            return v ? optional(-*v) : v;
        }
        if (!isdigit(peek())) return nullopt;
        double v = 0, scale = 1;
        for (; isdigit(peek()); at++) v = v * 10 + text[at] - '0';
        if (accept('.'))
            for (; isdigit(peek()); at++) v += (text[at] - '0') * (scale /= 10);
        return v;
    }
};
using Token = variant<int, char>;
template <class... Ts> struct overloaded : Ts... {
    using Ts::operator()...;
};
long long shunting(const vector<Token>& tokens) {
    stack<long long> values;
    stack<char> ops;
    auto rank = [](char c) { return c == '*' ? 2 : c == '+' || c == '-' ? 1 : 0; };
    auto apply = [&] {
        long long b = values.top();
        values.pop();
        long long a = values.top();
        values.pop();
        char op = ops.top();
        ops.pop();
        values.push(op == '+' ? a + b : op == '-' ? a - b : a * b);
    };
    for (const Token& token : tokens)
        visit(overloaded{
                  [&](int v) { values.push(v); },
                  [&](char c) {
                      while (!ops.empty() && rank(ops.top()) >= rank(c)) apply();
                      ops.push(c);
                  },
              },
            token);
    while (!ops.empty()) apply();
    return values.top();
}
int main() {
    string line;
    while (getline(cin, line)) {
        Parser parser{line};
        auto result = parser.sum();
        if (result && parser.peek() == '\0')
            cout << line << " = " << *result << '\n';
        else
            cout << "error at " << parser.at << '\n';
    }
    cout << shunting({2, '+', 3, '*', 4, '-', 5}) << '\n';
}
