#include "Bridge.h"
#include <assert.h>
#include <string.h>
int main(void) {
    const char *req = "{\"op\":\"analyze\",\"input\":\"tests/fixtures/windows-x86_64.exe\"}";
    ConverterJob *job = cv1_create();
    char *report = cv1_request(job, (const uint8_t *)req, strlen(req));
    assert(report && strstr(report, "MessageBoxA"));
    assert(cv1_files(job) == 1 && cv1_bytes(job) > 0);
    cv1_free(report);
    cv1_cancel(job);
    report = cv1_request(job, (const uint8_t *)req, strlen(req));
    assert(report && strstr(report, "cancelled"));
    cv1_free(report);
    cv1_drop(job);
    return 0;
}
