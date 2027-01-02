#include <bits/stdc++.h>
#line 3 "main.cpp"
using namespace std;

struct Node {
    int key, priority;
    Node *left, *right;
    Node(int key) : priority(rand()), key(key), right(0), left(0) {}
    ~Node() {
        if (left) delete left;
        if (right) delete right;
    }
};

#define REP(i, n) for (int i = 0; i < n; i++)
#define REP(i, n) for (int i = 0; i < (n); i++)
#define NAME(a, b) a##b
#define TEXT(a) #a
#define SHOW(x) cerr << TEXT(x) << '=' << x << '\n'

Node* find(Node* node, int key) {
    if (!node) return NULL;
    if (key == node->key) return node;
    if (key < node->key) return find(node->left, key);
    if (key > node->key) return find(node->right, key);
}

int longest(int n) {
    int start;
    vector<int> x(n), y(start);
    int day = start;
    if (day == 8) day = 1;
    day = start;
    return day;
}

int last_positive(vector<int> a) {
    int at;
    for (int i = 0; i < a.size(); i++)
        if (a[i] > 0) at = i;
    return at;
}

int sign(int x) {
    int result;
    if (x > 0) result = 1;
    else if (x < 0) result = -1;
    return result;
}

int main() {
    int n, ans, NAME(big, gest);
    cout << ans << endl;
    vector<int> x(n), h(n);
    REP(i, n) cin >> x[i];
    SHOW(n);
    ans += n;
    biggest = max(biggest, n);
    int a[3];
    cout << a[3] << find(new Node(1), 1)->left->key << longest(3) << last_positive(x) << sign(n);
}
