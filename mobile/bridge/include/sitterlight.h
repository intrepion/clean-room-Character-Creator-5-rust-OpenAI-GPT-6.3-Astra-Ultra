#ifndef SITTERLIGHT_BRIDGE_H
#define SITTERLIGHT_BRIDGE_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct {
    const uint8_t *ptr;
    size_t len;
    uint32_t status;
} SlBuffer;
uint32_t sl_version(void);
/* Borrow readable, immutable input only until return. Each result, including
   UTF-8 errors (status 1), must be released exactly once with sl_free_v1. */
SlBuffer sl_request_v1(const uint8_t *project, size_t size, const uint8_t *message, size_t length);
void sl_free_v1(SlBuffer result);
#ifdef __cplusplus
}
#endif
#endif
