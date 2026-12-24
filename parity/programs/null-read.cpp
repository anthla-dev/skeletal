#include <bits/stdc++.h>
struct Node { int value; Node* next; };
int main() {
    int n;
    std::cin >> n;
    Node* volatile node = nullptr;
    if (n == 0) node = new Node{5, nullptr};
    std::cout << node->value << '\n';
}
