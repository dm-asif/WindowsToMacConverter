#pragma once
#include <stdint.h>
#include <stddef.h>
// ABI 1. Job pointers and returned UTF-8 strings belong to Rust.
// A job has one synchronous worker. Progress reads and cancel are concurrent.
// Caller must join all uses before releasing the job.
typedef struct ConverterJob ConverterJob;
ConverterJob *cv1_create(void);
void cv1_drop(ConverterJob *);
void cv1_cancel(const ConverterJob *);
uint64_t cv1_bytes(const ConverterJob *);
uint64_t cv1_files(const ConverterJob *);
char *cv1_request(const ConverterJob *, const uint8_t *, size_t);
char *cv1_launch_confirmed(const ConverterJob *, const char *bundle, const char *support);
void cv1_free(char *);
char *cv2_launch_action(const ConverterJob *, const char *bundle, const char *support, const uint8_t *, size_t);
