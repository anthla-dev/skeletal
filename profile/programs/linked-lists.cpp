#include <bits/stdc++.h>
using namespace std;
template <typename T> class LinkedList {
    struct Node {
        T data;
        Node* next;
    };
    Node* head = nullptr;
    int length = 0;

  public:
    LinkedList() = default;
    LinkedList(const LinkedList& other) {
        for (Node* n = other.head; n; n = n->next) push_back(n->data);
    }
    LinkedList(LinkedList&& other) noexcept
        : head(exchange(other.head, nullptr)), length(exchange(other.length, 0)) {}
    ~LinkedList() {
        while (head) {
            Node* next = head->next;
            delete head;
            head = next;
        }
    }
    void push_front(const T& x) { head = new Node{x, head}, length++; }
    void push_back(const T& x) {
        Node** at = &head;
        while (*at) at = &(*at)->next;
        *at = new Node{x, nullptr};
        length++;
    }
    void reverse() {
        Node *previous = nullptr, *now = head;
        while (now) {
            Node* next = now->next;
            now->next = previous;
            previous = now;
            now = next;
        }
        head = previous;
    }
    bool remove(const T& x) {
        for (Node** at = &head; *at; at = &(*at)->next) {
            if ((*at)->data != x) continue;
            Node* gone = *at;
            *at = gone->next;
            delete gone;
            length--;
            return true;
        }
        return false;
    }
    int size() const { return length; }
    friend ostream& operator<<(ostream& out, const LinkedList& l) {
        for (Node* n = l.head; n; n = n->next) out << n->data << (n->next ? " -> " : "");
        return out;
    }
};
struct LRU {
    size_t most;
    list<pair<int, int>> items;
    unordered_map<int, list<pair<int, int>>::iterator> where;
    int get(int key) {
        auto it = where.find(key);
        if (it == where.end()) return -1;
        items.splice(items.begin(), items, it->second);
        return it->second->second;
    }
    void put(int key, int value) {
        if (get(key) != -1) {
            items.front().second = value;
            return;
        }
        if (items.size() == most) where.erase(items.back().first), items.pop_back();
        items.push_front({key, value});
        where[key] = items.begin();
    }
};
int main() {
    LinkedList<int> numbers;
    LinkedList<string> words;
    for (int i = 0; i < 5; i++) numbers.push_back(i * i), words.push_front(string(i + 1, 'a' + i));
    numbers.reverse();
    numbers.remove(4);
    LinkedList<int> copy = numbers, moved = std::move(numbers);
    cout << copy << "\n" << words << "\n" << moved.size() << " " << numbers.size() << endl;
    LRU cache{2, {}, {}};
    cache.put(1, 10), cache.put(2, 20), cache.get(1), cache.put(3, 30);
    cout << cache.get(1) << ' ' << cache.get(2) << ' ' << cache.get(3) << endl;
    list<int> l{5, 3, 8, 1};
    l.sort();
    l.remove_if([](int x) { return x % 2 == 0; });
    forward_list<int> f(l.begin(), l.end());
    f.reverse();
    for (int x : f) cout << x << ' ';
    int people = 7, k = 3, last = 0;
    for (int i = 2; i <= people; i++) last = (last + k) % i;
    cout << last + 1 << endl;
}
