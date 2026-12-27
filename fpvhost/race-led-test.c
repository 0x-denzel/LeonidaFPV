/* Offline checks of leds.h and race_state.h. From the project root:
 * gcc -O2 -Wall -Wextra -o build/fpvhost/race-led-test.exe fpvhost/race-led-test.c -Irefs/libfpv/include */
#include "leds.h"
#include "race_state.h"
#include <stdio.h>

static int g_bad, g_checks;
#define CHECK(c) do { g_checks++; if (!(c)) { g_bad++; printf("FAIL line %d: %s\n", __LINE__, #c); } } while (0)

static void leds(void) {
    static fpv_frame f;
    LedLights l;
    for (int m = 0; m < 4; m++) {
        f.motors[m].position[0] = m & 1 ? 0.08f : -0.08f;
        f.motors[m].position[1] = m & 2 ? 0.08f : -0.08f;
    }
    CHECK(led_choice(0) == 0 && led_choice(1) == LED_PINK && led_choice(8) == 8 && led_choice(9) == LED_PINK);
    led_lights(&f, LED_OFF, &l);
    CHECK(l.count == 0);
    led_lights(&f, 3, &l);
    CHECK(l.count == 4 && l.rgb[0] == 0x00FFFF);
    CHECK(l.at[0][0] < 0 && l.at[0][1] > 0 && l.at[3][0] > 0 && l.at[3][1] < 0); /* front left, rear right */
    f.led_count = 3;
    f.led_grid[0][0] = 0; f.led_grid[0][1] = 0; f.led_rgb[0][0] = 200;
    f.led_grid[1][0] = 1; f.led_grid[1][1] = 0; f.led_rgb[1][2] = 100;
    f.led_grid[2][0] = 15; f.led_grid[2][1] = 15; /* dark */
    led_lights(&f, LED_PINK, &l);
    CHECK(l.count == 1 && l.rgb[0] == 0xC80063);
    led_lights(&f, 7, &l); /* red keeps the strip's brightness */
    CHECK(l.count == 1 && l.rgb[0] == 0xC80000);
    f.led_count = 1000; /* never past the array */
    led_lights(&f, LED_PINK, &l);
    CHECK(l.count <= 4);
    f.flags = FPV_DRONE_CHUPITO;
    led_lights(&f, LED_PINK, &l);
    CHECK(l.count == 0);
}

static void race(void) {
    static uint64_t record[16], program[4], van_record[4], van_class[4], obj[128];
    uint8_t *image = VirtualAlloc(NULL, 0xABD0000, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    uint64_t *heap = VirtualAlloc(NULL, 4 << 20, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
    RaceScratch *t = malloc(sizeof *t);
    volatile LONG run = 1;
    RaceSample s;
    memset(&s, 0, sizeof s);
    CHECK(!race_search((uint64_t)(uintptr_t)image, 0, t, &run, &s)); /* no heaps yet */
    *(uint64_t *)(image + RACE_HEAPS[0]) = *(uint64_t *)(image + RACE_HEAPS[1]) = (uint64_t)(uintptr_t)heap;
    CHECK(!race_search((uint64_t)(uintptr_t)image, 0, t, &run, &s)); /* no race in them */
    record[2] = RACE_CLASS;
    record[10] = (uint64_t)(uintptr_t)program;
    program[2] = RACE_PROGRAM;
    van_record[2] = 0x4D310D3DC9D1FEFBull; /* Vice Beach */
    (void)van_class;
    obj[0] = (uint64_t)(uintptr_t)van_record | 0x2500000000000000ull;
    *(int *)((char *)obj + 0x238) = 2;
    *(int *)((char *)obj + 0x29C) = 95123;
    uint64_t *old = heap + 1000, *live = heap + 300000; /* past the first chunk */
    old[0] = live[0] = (uint64_t)(uintptr_t)record | 0x1700000000000000ull;
    old[1] = live[1] = (uint64_t)(uintptr_t)obj;
    *(int *)(old + 2) = 3;
    *(int *)(live + 2) = 4;
    LARGE_INTEGER a, b, f;
    QueryPerformanceFrequency(&f);
    QueryPerformanceCounter(&a);
    CHECK(race_search((uint64_t)(uintptr_t)image, 0, t, &run, &s));
    QueryPerformanceCounter(&b);
    printf("search of 4 MB: %.1f ms\n", (b.QuadPart - a.QuadPart) * 1000.0 / f.QuadPart);
    CHECK(s.object == (uint64_t)(uintptr_t)live && s.state == RACE_RACING && s.route == 2 && s.time_ms == 95123);
    CHECK(race_target_ms(s.van, s.route) == 101000);
    CHECK(race_target_ms(s.van, 0) == 0 && race_target_ms(1, 1) == 0);
    CHECK(race_search((uint64_t)(uintptr_t)image, (uint64_t)(uintptr_t)old, t, &run, &s) && s.state == 3); /* keeps the known one */
    *(int *)(old + 2) = 77; /* nonsense */
    CHECK(!race_sample((uint64_t)(uintptr_t)old, s.record, &s));
    VirtualFree(heap, 0, MEM_RELEASE); /* freed under the reader: no crash */
    CHECK(!race_sample((uint64_t)(uintptr_t)live, (uint64_t)(uintptr_t)record, &s));
    CHECK(!race_search((uint64_t)(uintptr_t)image, 0, t, &run, &s));
}

int main(void) {
    leds();
    race();
    printf("%s (%d checks, %d failed)\n", g_bad ? "FAIL" : "PASS", g_checks, g_bad);
    return g_bad != 0;
}
