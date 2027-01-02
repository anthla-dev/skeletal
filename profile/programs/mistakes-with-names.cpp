#include <bits/stdc++.h>
using namespace std;

int count = 0, next[100], prev[100];
vector<int> rank;
map<string, int> data;
long long distance = 0, left = 1, right;
bool hash[1000];

struct node {
    int key;
    node* next;
};

void plus(int a, int b) { cout << a + b; }
int y1, j0;

int main() {
    int n, n;
    cin >> n;
    for (int i = 0; i < n; i++) {
        cin >> next[i];
        prev[next[i]] = i;
        count++;
    }
    rank.push_back(1);
    data["one"] = 1;
    distance += left - right;
    hash[n] = true;
    plus(1, 2);
    y1 = 5;
    int max = 3;
    cout << max(n, 2);
    node* head = new node;
    head.key = 1;
    head->nxt = nullptr;
    string int = "a";
}
