#pragma once
#include <stdlib.h>
#include <stddef.h>
#define MALLOC_CAP_DMA 0
#define MALLOC_CAP_8BIT 0
#define MALLOC_CAP_INTERNAL 0
#define MALLOC_CAP_SPIRAM 0
static inline void *heap_caps_malloc(size_t s, int caps) { (void)caps; return malloc(s); }
static inline void *heap_caps_calloc(size_t n, size_t s, int caps) { (void)caps; return calloc(n, s); }
static inline size_t esp_get_free_heap_size(void) { return 200000; }
static inline size_t esp_get_minimum_free_heap_size(void) { return 180000; }
