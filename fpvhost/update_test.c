/* update.h: which answers mean a newer version.
 *   gcc -O2 -o build\fpvhost\update-test.exe fpvhost\update_test.c <the flags in BUILDING.md>
 * With "live" it also asks GitHub. */
#include "fpvhost.c"

#define CHECK(x) do { if (!(x)) { printf("FAIL line %d: %s\n", __LINE__, #x); return 1; } } while (0)

int main(int argc, char **argv) {
    CHECK(version_pack("v1.2.0") == 0x010200 && version_pack("1.10.3") == 0x010A03);
    CHECK(!version_pack("latest") && !version_pack("1.2") && !version_pack(""));
    CHECK(update_verdict("{\"tag_name\": \"v1.3.0\",\"x\":1}", "1.2.0") == 0x010300);
    CHECK(update_verdict("{\"tag_name\":\"v1.10.0\"}", "1.9.9") == 0x010A00);
    CHECK(update_verdict("{\"tag_name\":\"v1.2.0\"}", "1.2.0") == UPDATE_LATEST);
    CHECK(update_verdict("{\"tag_name\":\"v1.1.9\"}", "1.2.0") == UPDATE_LATEST); /* a test build ahead of the release */
    CHECK(update_verdict("{\"message\":\"rate limit\"}", "1.2.0") == UPDATE_FAILED);
    CHECK(update_verdict("{\"tag_name\":", "1.2.0") == UPDATE_FAILED && update_verdict("", "1.2.0") == UPDATE_FAILED);
    if (argc > 1 && !strcmp(argv[1], "live")) {
        uint32_t v = update_ask();
        printf("live: 0x%06x\n", v);
        CHECK(v != UPDATE_FAILED);
    }
    puts("PASS update");
    return 0;
}
