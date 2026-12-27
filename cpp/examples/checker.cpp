#include "testlib.h"

int main(int argc, char* argv[]) {
  registerTestlibCmd(argc, argv);
  int n = inf.readInt();
  int a = ouf.readInt(1, n);
  int b = ouf.readInt(1, n);
  if (a + b != n) quitf(_wa, "%d + %d is not %d", a, b, n);
  quitf(_ok, "%d + %d is %d", a, b, n);
}
