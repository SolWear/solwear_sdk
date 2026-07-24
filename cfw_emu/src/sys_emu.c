// Host shim for the ESP-IDF runtime the C firmware relies on: FreeRTOS tasks +
// queues, tick/timer, and logging. Backed by Win32.
#include "compat.h"
#include <windows.h>
#include <process.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <stdint.h>

#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "freertos/queue.h"

// ---- monotonic time ------------------------------------------------------
static LARGE_INTEGER s_freq, s_start;
static void time_init(void) {
    if (s_freq.QuadPart == 0) {
        QueryPerformanceFrequency(&s_freq);
        QueryPerformanceCounter(&s_start);
    }
}
int64_t esp_timer_get_time(void) {
    time_init();
    LARGE_INTEGER now;
    QueryPerformanceCounter(&now);
    return (int64_t)((now.QuadPart - s_start.QuadPart) * 1000000 / s_freq.QuadPart);
}
TickType_t xTaskGetTickCount(void) { return (TickType_t)(esp_timer_get_time() / 1000); }

// ---- tasks ---------------------------------------------------------------
typedef struct { TaskFunction_t fn; void *arg; } task_ctx_t;
static unsigned __stdcall task_trampoline(void *p) {
    task_ctx_t *c = (task_ctx_t *)p;
    TaskFunction_t fn = c->fn; void *arg = c->arg;
    free(c);
    fn(arg);
    return 0;
}
BaseType_t xTaskCreate(TaskFunction_t fn, const char *name, uint32_t stack,
                       void *arg, UBaseType_t prio, TaskHandle_t *handle) {
    (void)name; (void)stack; (void)prio;
    task_ctx_t *c = (task_ctx_t *)malloc(sizeof(task_ctx_t));
    c->fn = fn; c->arg = arg;
    uintptr_t h = _beginthreadex(NULL, 0, task_trampoline, c, 0, NULL);
    if (handle) *handle = (TaskHandle_t)h;
    return h ? pdPASS : pdFAIL;
}
void vTaskDelay(TickType_t ticks) { Sleep((DWORD)ticks); }
void vTaskDelete(TaskHandle_t h) { if (h) CloseHandle((HANDLE)h); }

// ---- queues --------------------------------------------------------------
typedef struct {
    char *buf;
    UBaseType_t len, item, head, tail, count;
    CRITICAL_SECTION cs;
} queue_t;

QueueHandle_t xQueueCreate(UBaseType_t length, UBaseType_t item_size) {
    queue_t *q = (queue_t *)calloc(1, sizeof(queue_t));
    q->buf = (char *)malloc((size_t)length * item_size);
    q->len = length; q->item = item_size;
    InitializeCriticalSection(&q->cs);
    return (QueueHandle_t)q;
}
static BaseType_t queue_push(queue_t *q, const void *item) {
    BaseType_t ok = pdFALSE;
    EnterCriticalSection(&q->cs);
    if (q->count < q->len) {
        memcpy(q->buf + (size_t)q->tail * q->item, item, q->item);
        q->tail = (q->tail + 1) % q->len;
        q->count++;
        ok = pdTRUE;
    }
    LeaveCriticalSection(&q->cs);
    return ok;
}
BaseType_t xQueueSend(QueueHandle_t qh, const void *item, TickType_t timeout) {
    (void)timeout;
    return queue_push((queue_t *)qh, item);
}
BaseType_t xQueueSendFromISR(QueueHandle_t qh, const void *item, BaseType_t *woken) {
    if (woken) *woken = pdFALSE;
    return queue_push((queue_t *)qh, item);
}
BaseType_t xQueueReceive(QueueHandle_t qh, void *out, TickType_t timeout) {
    queue_t *q = (queue_t *)qh;
    TickType_t waited = 0;
    for (;;) {
        BaseType_t got = pdFALSE;
        EnterCriticalSection(&q->cs);
        if (q->count > 0) {
            memcpy(out, q->buf + (size_t)q->head * q->item, q->item);
            q->head = (q->head + 1) % q->len;
            q->count--;
            got = pdTRUE;
        }
        LeaveCriticalSection(&q->cs);
        if (got) return pdTRUE;
        if (timeout == 0) return pdFALSE;
        Sleep(1);
        if (timeout != portMAX_DELAY && ++waited >= timeout) return pdFALSE;
    }
}
UBaseType_t uxQueueMessagesWaiting(QueueHandle_t qh) {
    queue_t *q = (queue_t *)qh;
    EnterCriticalSection(&q->cs);
    UBaseType_t n = q->count;
    LeaveCriticalSection(&q->cs);
    return n;
}

// ---- logging -------------------------------------------------------------
// The emulator sets a sink to mirror firmware logs into its console.
static void (*s_log_sink)(const char *line) = NULL;
void csw_set_log_sink(void (*sink)(const char *line)) { s_log_sink = sink; }

void csw_log(const char *level, const char *tag, const char *fmt, ...) {
    char body[512];
    va_list ap; va_start(ap, fmt);
    vsnprintf(body, sizeof(body), fmt, ap);
    va_end(ap);
    char line[600];
    snprintf(line, sizeof(line), "%s %s: %s", level, tag, body);
    printf("%s\n", line);
    if (s_log_sink) s_log_sink(line);
}
