#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "casio_core.h"

static void assert_contains(const char* label, const char* haystack, const char* needle) {
    if (haystack == NULL || strstr(haystack, needle) == NULL) {
        fprintf(stderr, "[FAIL] %s: expected substring \"%s\", got: %s\n",
                label, needle, haystack ? haystack : "(null)");
        exit(1);
    }
}

int main(void) {
    /* 1. Version & null resilience */
    char* ver = casio_version();
    assert_contains("version", ver, "0.1.0");
    casio_string_free(ver);
    casio_string_free(NULL);
    casio_reset_all(NULL);
    casio_free(NULL);

    char* null_disp = casio_dispatch_json(NULL, "{\"cmd\":\"ping\"}");
    assert_contains("null_handle_dispatch", null_disp, "Argument ERROR");
    casio_string_free(null_disp);

    char* null_pk = casio_press_key(NULL, 0);
    assert_contains("null_handle_press_key", null_pk, "Argument ERROR");
    casio_string_free(null_pk);

    /* 2. Allocate handle & verify SSOT summary */
    CasioHandle* h = casio_new();
    if (!h) {
        fprintf(stderr, "[FAIL] casio_new returned NULL\n");
        return 1;
    }

    char* null_req = casio_dispatch_json(h, NULL);
    assert_contains("null_req", null_req, "Argument ERROR");
    casio_string_free(null_req);

    char* ping = casio_dispatch_json(h, "{\"cmd\":\"ping\"}");
    assert_contains("ping", ping, "Casio fx-580VN X");
    casio_string_free(ping);

    char* ssot = casio_dispatch_json(h, "{\"cmd\":\"ssot_summary\"}");
    assert_contains("ssot_keys", ssot, "\"keys\":50");
    assert_contains("ssot_modes", ssot, "\"modes\":12");
    assert_contains("ssot_consts", ssot, "\"constants\":47");
    assert_contains("ssot_convs", ssot, "\"conversions\":40");
    casio_string_free(ssot);

    /* 3. Evaluate mathematical expressions (Calculate & exact MathO) */
    char* r1 = casio_dispatch_json(h, "{\"cmd\":\"evaluate\",\"expression\":\"6÷2(1+2)\"}");
    assert_contains("implied_mul", r1, "\"display\":\"1\"");
    casio_string_free(r1);

    char* r1b = casio_dispatch_json(h, "{\"cmd\":\"evaluate\",\"expression\":\"6/2(1+2)\"}");
    assert_contains("fraction_precedence", r1b, "\"display\":\"9\"");
    casio_string_free(r1b);

    char* r2 = casio_dispatch_json(h, "{\"cmd\":\"evaluate\",\"expression\":\"√(2)+√(8)\"}");
    assert_contains("surd_exact", r2, "3√2");
    casio_string_free(r2);

    char* r3 = casio_dispatch_json(h, "{\"cmd\":\"evaluate\",\"expression\":\"0^0\"}");
    assert_contains("zero_pow_zero", r3, "Math ERROR");
    casio_string_free(r3);

    /* 4. Keystroke sequence via JSON + hot-path casio_press_key */
    casio_reset_all(h);
    char* ks = casio_dispatch_json(
        h,
        "{\"cmd\":\"run_keystrokes\",\"keystrokes\":[\"KEY_2\",\"KEY_PLUS\",\"KEY_3\",\"KEY_EQ\"]}"
    );
    assert_contains("keystrokes_2_plus_3", ks, "\"display\":\"5\"");
    casio_string_free(ks);

    /* Press KEY_SHIFT (code 0) and out-of-range key code (255) */
    char* pk0 = casio_press_key(h, 0);
    assert_contains("press_key_0", pk0, "\"status\":\"ok\"");
    assert_contains("press_key_0_ind", pk0, "IND_S");
    casio_string_free(pk0);

    char* pk_bad = casio_press_key(h, 255);
    assert_contains("press_key_invalid", pk_bad, "Argument ERROR");
    casio_string_free(pk_bad);

    /* 5. Stress loop to verify zero memory leaks under valgrind */
    for (int i = 0; i < 100; ++i) {
        char* out = casio_dispatch_json(
            h,
            "{\"cmd\":\"evaluate\",\"expression\":\"sin(30)+cos(60)\"}"
        );
        assert_contains("stress_trig", out, "\"display\":\"1\"");
        casio_string_free(out);
    }

    casio_reset_all(h);
    casio_free(h);

    printf("[PASS] C ABI smoke test completed (0 errors).\n");
    return 0;
}
