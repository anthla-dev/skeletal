#include <bits/stdc++.h>
using namespace std;

mt19937 rng(chrono::steady_clock::now().time_since_epoch().count());

struct Node {
    int value, size = 1;
    unsigned priority = rng();
    long long sum;
    bool is_reversed = false;
    Node *left = nullptr, *right = nullptr;
    Node(int value) : value(value), sum(value) {}
};

int size_of(Node* node) { return node ? node->size : 0; }
long long sum_of(Node* node) { return node ? node->sum : 0; }

void push(Node* node) {
    if (!node || !node->is_reversed) return;
    swap(node->left, node->right);
    for (Node* child : {node->left, node->right})
        if (child) child->is_reversed ^= true;
    node->is_reversed = false;
}

Node* updated(Node* node) {
    node->size = size_of(node->left) + 1 + size_of(node->right);
    node->sum = sum_of(node->left) + node->value + sum_of(node->right);
    return node;
}

pair<Node*, Node*> split(Node* node, int count) {
    if (!node) return {nullptr, nullptr};
    push(node);
    if (size_of(node->left) >= count) {
        auto [a, b] = split(node->left, count);
        node->left = b;
        return {a, updated(node)};
    }
    auto [a, b] = split(node->right, count - size_of(node->left) - 1);
    node->right = a;
    return {updated(node), b};
}

Node* merge(Node* a, Node* b) {
    if (!a || !b) return a ? a : b;
    if (a->priority > b->priority) {
        push(a);
        a->right = merge(a->right, b);
        return updated(a);
    }
    push(b);
    b->left = merge(a, b->left);
    return updated(b);
}

void show(Node* node, ostream& out) {
    if (!node) return;
    push(node);
    show(node->left, out);
    out << node->value << ' ';
    show(node->right, out);
}

template <typename T, typename Combine = plus<T>>
class Tree {
    int n;
    T nothing;
    vector<T> nodes;
    Combine combine;

public:
    Tree(int n, T nothing = T(), Combine combine = Combine()) : n(n), nothing(nothing), nodes(2 * n, nothing), combine(combine) {}
    void set(int i, const T& value) {
        nodes[i += n] = value;
        while (i >>= 1) nodes[i] = combine(nodes[2 * i], nodes[2 * i + 1]);
    }
    T get(int l, int r) const {
        T left = nothing, right = nothing;
        for (l += n, r += n; l < r; l /= 2, r /= 2) {
            if (l % 2) left = combine(left, nodes[l++]);
            if (r % 2) right = combine(nodes[--r], right);
        }
        return combine(left, right);
    }
};

struct Chains {
    vector<vector<int>> tree;
    vector<int> parent, depth, heavy, head, position, last;
    int next = 0;
    Chains(int n) : tree(n), parent(n, -1), depth(n), heavy(n, -1), head(n), position(n), last(n) {}
    int measure(int u) {
        int size = 1, largest = 0;
        for (int v : tree[u]) {
            if (v == parent[u]) continue;
            parent[v] = u, depth[v] = depth[u] + 1;
            int below = measure(v);
            size += below;
            if (below > largest) largest = below, heavy[u] = v;
        }
        return size;
    }
    void decompose(int u, int h) {
        head[u] = h, position[u] = next++;
        if (heavy[u] != -1) decompose(heavy[u], h);
        for (int v : tree[u])
            if (v != parent[u] && v != heavy[u]) decompose(v, v);
        last[u] = next;
    }
    template <class Visit>
    void path(int a, int b, Visit visit) {
        for (; head[a] != head[b]; b = parent[head[b]]) {
            if (depth[head[a]] > depth[head[b]]) swap(a, b);
            visit(position[head[b]], position[b] + 1);
        }
        if (depth[a] > depth[b]) swap(a, b);
        visit(position[a], position[b] + 1);
    }
};

struct Trie {
    array<unique_ptr<Trie>, 26> next{};
    int ends = 0;
    void add(string_view word) {
        if (word.empty()) ends++;
        else {
            auto& child = next[word[0] - 'a'];
            if (!child) child = make_unique<Trie>();
            child->add(word.substr(1));
        }
    }
    int count(const string& word, size_t i = 0) const {
        if (i == word.size()) return ends;
        const auto& child = next[word[i] - 'a'];
        return child ? child->count(word, i + 1) : 0;
    }
};

struct Bits {
    vector<array<int, 2>> next{{0, 0}};
    void add(int x) {
        int at = 0;
        for (int i = 29; i >= 0; i--) {
            int bit = x >> i & 1;
            if (!next[at][bit]) next[at][bit] = next.size(), next.push_back({});
            at = next[at][bit];
        }
    }
    int best(int x) const {
        int at = 0, result = 0;
        for (int i = 29; i >= 0; i--) {
            int bit = x >> i & 1;
            if (next[at][bit ^ 1]) result |= 1 << i, at = next[at][bit ^ 1];
            else at = next[at][bit];
        }
        return result;
    }
};

int main() {
    ios_base::sync_with_stdio(0), cin.tie(0), cout.tie(0);
    int n, q;
    cin >> n >> q;
    Chains chains(n);
    Node* row = nullptr;
    Tree<long long> sums(n);
    Tree<pair<int, int>, function<pair<int, int>(pair<int, int>, pair<int, int>)>> least(n, {INT_MAX, -1}, [](auto a, auto b) { return min(a, b); });
    Bits bits;
    vector<int> values(n);
    for (int i = 0; i < n; i++) {
        cin >> values[i];
        row = merge(row, new Node(values[i]));
        bits.add(values[i]);
    }
    for (int i = 1; i < n; i++) {
        int a, b;
        cin >> a >> b;
        chains.tree[--a].push_back(--b);
        chains.tree[b].push_back(a);
    }
    chains.measure(0);
    chains.decompose(0, 0);
    for (int i = 0; i < n; i++) {
        sums.set(chains.position[i], values[i]);
        least.set(chains.position[i], {values[i], i});
    }
    vector<int> in_subtree(n), farthest(n);
    function<void(int, int)> walk = [&](int u, int from) {
        in_subtree[u] = 1;
        for (int v : chains.tree[u]) {
            if (v == from) continue;
            walk(v, u);
            in_subtree[u] += in_subtree[v];
            farthest[u] = max(farthest[u], farthest[v] + 1);
        }
    };
    walk(0, -1);
    while (q--) {
        string kind;
        int a, b;
        cin >> kind >> a >> b;
        --a, --b;
        if (kind == "path") {
            long long total = 0;
            auto smallest = make_pair(INT_MAX, -1);
            chains.path(a, b, [&](int l, int r) { total += sums.get(l, r), smallest = min(smallest, least.get(l, r)); });
            cout << total << ' ' << smallest.first << ' ' << smallest.second + 1 << "\n";
        } else if (kind == "reverse") {
            auto [front, others] = split(row, a);
            auto [middle, back] = split(others, b - a + 1);
            if (middle) middle->is_reversed ^= 1;
            cout << sum_of(middle) << "\n";
            row = merge(merge(front, middle), back);
        } else {
            cout << sums.get(chains.position[a], chains.last[a]) << ' ' << bits.best(b) << "\n";
        }
    }
    show(row, cout);
    cout << "\n" << *max_element(farthest.begin(), farthest.end()) << ' ' << in_subtree[n / 2] << "\n";
    Trie trie;
    string word;
    while (cin >> word) trie.add(word), cout << trie.count(word) << (word > "m" ? '>' : '<');
}
