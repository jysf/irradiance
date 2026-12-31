// Black-box timing of LibRaw's public API: open_buffer + unpack, single process, best/median of 7.
#include <libraw/libraw.h>
#include <chrono>
#include <fstream>
#include <vector>
#include <algorithm>
#include <cstdio>
int main(int c, char** v) { for (int i = 1; i < c; i++) { std::ifstream f(v[i], std::ios::binary); std::vector<char> b((std::istreambuf_iterator<char>(f)), {}); std::vector<double> o, u;
  for (int k = 0; k < 8; k++) { LibRaw r; auto t0 = std::chrono::steady_clock::now(); if (r.open_buffer(b.data(), b.size())) { puts("open fail"); break; } auto t1 = std::chrono::steady_clock::now(); if (r.unpack()) { puts("unpack fail"); break; } auto t2 = std::chrono::steady_clock::now(); if (k) { o.push_back(std::chrono::duration<double, std::milli>(t1 - t0).count()); u.push_back(std::chrono::duration<double, std::milli>(t2 - t1).count()); } }
  std::sort(o.begin(), o.end()); std::sort(u.begin(), u.end()); printf("%s open median %.2f ms, unpack best %.1f median %.1f ms\n", v[i], o[3], u[0], u[3]); } }
