#include "grave_core.h"
#include <condition_variable>
#include <deque>
#include <mutex>
#include <thread>
#include <vector>
#include <new>
#include <utility>
struct grave_pool {
 std::mutex mutex; std::condition_variable not_empty,not_full;
 std::deque<std::pair<grave_task_fn,void*>> queue; size_t capacity;
 bool closed=false; std::vector<std::thread> workers;
 explicit grave_pool(size_t n,size_t c):capacity(c) {
  workers.reserve(n);
  for(size_t i=0;i<n;++i) workers.emplace_back([this] {
   for(;;) {
    std::pair<grave_task_fn,void*> task;
    { std::unique_lock<std::mutex> lock(mutex);
      not_empty.wait(lock,[this]{return closed||!queue.empty();});
      if(queue.empty()&&closed)return;
      task=queue.front();queue.pop_front();not_full.notify_one();
    }
    task.first(task.second);
   }
  });
 }
 void shutdown() {
  {std::lock_guard<std::mutex> lock(mutex);closed=true;}
  not_empty.notify_all();not_full.notify_all();
  for(auto& t:workers)if(t.joinable())t.join();
  workers.clear();
 }
 ~grave_pool(){shutdown();}
};
extern "C" grave_pool* grave_pool_create(size_t workers,size_t capacity){
 if(workers==0||capacity==0)return nullptr;
 try{return new grave_pool(workers,capacity);}catch(...){return nullptr;}
}
extern "C" int grave_pool_submit(grave_pool* p,grave_task_fn fn,void* arg){
 if(!p||!fn)return -1;
 std::unique_lock<std::mutex> lock(p->mutex);
 p->not_full.wait(lock,[p]{return p->closed||p->queue.size()<p->capacity;});
 if(p->closed)return -1;
 p->queue.emplace_back(fn,arg);p->not_empty.notify_one();return 0;
}
extern "C" void grave_pool_shutdown(grave_pool* p){if(p)p->shutdown();}
extern "C" void grave_pool_destroy(grave_pool* p){delete p;}
extern "C" int64_t grave_core_decode_frame(const uint8_t* input,size_t size,uint8_t* output,size_t cap){
 if(!input||size<4)return -1;
 const uint32_t n=(static_cast<uint32_t>(input[0])<<24)|(static_cast<uint32_t>(input[1])<<16)|(static_cast<uint32_t>(input[2])<<8)|static_cast<uint32_t>(input[3]);
 if(static_cast<size_t>(n)!=size-4)return -1;
 if(static_cast<size_t>(n)>cap|| (n>0&&!output))return -2;
 for(uint32_t i=0;i<n;++i)output[i]=input[4+i];
 return static_cast<int64_t>(n);
}
