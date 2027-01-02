#include <bits/stdc++.h>
using namespace std;
int answer(int n);
extern int limit;
struct Solver {
    void run();
    static int runs;
};
int main() {
    int n;
    cin >> n;
    Solver solver;
    solver.run();
    cout << answer(n) + limit + Solver::runs << endl;
}
