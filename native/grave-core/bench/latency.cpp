#include "grave_core.h"
#include <algorithm>
#include <chrono>
#include <cstdio>
#include <vector>
#include <cstdint>
static void noop(void*){}
int main(){
 constexpr size_t samples=20000;
 grave_pool* p=grave_pool_create(4,256);if(!p)return 1;
 std::vector<double> ns;ns.reserve(samples);
 for(size_t i=0;i<samples;++i){
  auto start=std::chrono::steady_clock::now();
  if(grave_pool_submit(p,noop,nullptr)!=0){grave_pool_destroy(p);return 2;}
  auto end=std::chrono::steady_clock::now();
  ns.push_back(std::chrono::duration<double,std::nano>(end-start).count());
 }
 grave_pool_shutdown(p);grave_pool_destroy(p);std::sort(ns.begin(),ns.end());
 const auto p50=ns[samples*50/100],p99=ns[samples*99/100];
 std::printf("samples=%zu admission_latency_ns p50=%.0f p99=%.0f\n",samples,p50,p99);
 return 0;
}
