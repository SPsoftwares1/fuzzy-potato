#include "grave_core.h"
#include <cassert>
#include <atomic>
#include <cstdint>
#include <vector>
static void increment(void* p){static_cast<std::atomic<int>*>(p)->fetch_add(1);}
int main(){
 uint8_t frame[]={0,0,0,3,0,0xff,0x42},out[3]={};
 assert(grave_core_decode_frame(frame,sizeof(frame),out,sizeof(out))==3);
 assert(out[0]==0&&out[1]==0xff&&out[2]==0x42);
 uint8_t zero[]={0,0,0,0};assert(grave_core_decode_frame(zero,4,nullptr,0)==0);
 assert(grave_core_decode_frame(frame,6,out,3)==-1);
 assert(grave_core_decode_frame(frame,7,out,2)==-2);
 assert(grave_core_decode_frame(nullptr,0,out,3)==-1);
 grave_pool* p=grave_pool_create(4,32);assert(p);
 std::atomic<int> count{0};
 for(int i=0;i<1000;++i)assert(grave_pool_submit(p,increment,&count)==0);
 grave_pool_shutdown(p);assert(count.load()==1000);
 assert(grave_pool_submit(p,increment,&count)==-1);grave_pool_destroy(p);
 assert(grave_pool_create(0,2)==nullptr);assert(grave_pool_create(2,0)==nullptr);
}
