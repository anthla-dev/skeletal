#include <bits/stdc++.h>
using namespace std;

int main() {
  ifstream input("input.txt");
  int secret;
  input >> secret;
  for (int guess, turn = 0; turn < 20 && cin >> guess; turn++) {
    if (guess == secret) {
      cout << "found" << endl;
      return 0;
    }
    cout << (guess < secret ? "higher" : "lower") << endl;
  }
  cerr << "The number was not found in 20 guesses.\n";
  return 1;
}
