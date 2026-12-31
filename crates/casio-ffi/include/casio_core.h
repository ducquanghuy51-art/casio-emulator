#ifndef CASIO_CORE_H
#define CASIO_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct CasioHandle CasioHandle;

/** Allocates a new Casio fx-580VN X headless engine handle. */
CasioHandle* casio_new(void);

/** Frees a handle previously returned by casio_new (no-op on NULL). */
void casio_free(CasioHandle* handle);

/** Equivalent to SHIFT + 9 -> 3: Initialize All. */
void casio_reset_all(CasioHandle* handle);

/** Dispatches a UTF-8 JSON command; caller must release returned string with casio_string_free. */
char* casio_dispatch_json(CasioHandle* handle, const char* req_json);

/** Releases any string allocated by casio_dispatch_json or casio_version (no-op on NULL). */
void casio_string_free(char* ptr);

/** Returns engine SemVer string; caller must release with casio_string_free. */
char* casio_version(void);

#ifdef __cplusplus
}
#endif

#endif /* CASIO_CORE_H */
