cmake_minimum_required(VERSION 3.20)
project(null_knight_scheduler LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(null_knight_scheduler INTERFACE)
target_include_directories(null_knight_scheduler INTERFACE ${CMAKE_CURRENT_SOURCE_DIR}/include)

include(CTest)
if(BUILD_TESTING)
  add_executable(scheduler_tests tests/scheduler_tests.cpp)
  target_link_libraries(scheduler_tests PRIVATE null_knight_scheduler)
  target_compile_options(scheduler_tests PRIVATE -Wall -Wextra -Werror)
  add_test(NAME scheduler_tests COMMAND scheduler_tests)
endif()

add_executable(scheduler_bench benchmarks/scheduler_bench.cpp)
target_link_libraries(scheduler_bench PRIVATE null_knight_scheduler)
target_compile_options(scheduler_bench PRIVATE -Wall -Wextra -Werror)
