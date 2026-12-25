#include <bits/stdc++.h>
using namespace std;
int main() {
    int a, b;
    cin >> a;
    scanf("%d", &b);
    cout << a << ' ';
    printf("%d ", b);
    cin >> a;
    cout << a << endl;
    char buffer[100];
    scanf(" %99[^\n]", buffer);
    puts(buffer);
}
