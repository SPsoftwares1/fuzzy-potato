#pragma once
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct grave_pool grave_pool;
typedef void (*grave_task_fn)(void*);
/* Create a bounded pool. Returns null for invalid dimensions or allocation failure. */
grave_pool* grave_pool_create(size_t workers, size_t capacity);
/* Submit; blocks until admission or pool closure. Returns 0 on success. */
int grave_pool_submit(grave_pool*, grave_task_fn, void*);
/* Drain and join; safe to call once. */
void grave_pool_shutdown(grave_pool*);
void grave_pool_destroy(grave_pool*);
/* Decode Null Gate frame: 4-byte big-endian length followed by binary payload.
   Returns payload size on success, -1 invalid/truncated, -2 insufficient output.
   Zero-length payload is valid. */
int64_t grave_core_decode_frame(const uint8_t* input, size_t input_size,
                               uint8_t* output, size_t output_capacity);
#ifdef __cplusplus
}
#endif
