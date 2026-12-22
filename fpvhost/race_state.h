/* The state of the game's own drone race, read (never written) from its script memory: which
 * route, whether it counts down, runs or is over, and the time. Ported from Vice City FPV
 * (bwcon, GPL-3.0; racestate.cpp), whose offsets are for game build 1.0.2.1: the only build the
 * loader starts this mod in. Included by fpvhost.c and by race-led-test.c. */
#ifndef LEONIDA_RACE_STATE_H
#define LEONIDA_RACE_STATE_H

#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

enum { RACE_UNKNOWN = -1, RACE_SETUP = 0, RACE_RACING = 4, RACE_RESET = 5, RACE_OVER = 9 };

static const uint64_t RACE_HEAPS[2] = {0xABCE178, 0xABCE1E8}; /* script heaps, young and old */
#define RACE_HEADER 0x00FFFFFFFFFFFFFFull                     /* the top byte is the collector's */
#define RACE_CLASS 0x0FFC4C49525B977Aull                      /* the race's state machine */
#define RACE_PROGRAM 0x77F08DCAu                              /* joaat("dronerace") */

/* Each van's target times for route A, B and C (s), by the class of its race object. */
static const struct { uint64_t type; short seconds[3]; } RACE_VANS[] = {
    {0x6C2188A05FA0A044ull, {123, 122, 115}}, {0xD5BE09F301A81AB1ull, {89, 87, 68}},
    {0xB93CDD5E1F0EC88Dull, {84, 100, 108}},  {0x46B157D69AFABFD4ull, {110, 111, 121}},
    {0x83D82C8ECAF3A03Bull, {113, 76, 102}},  {0x1C572D096876CBE6ull, {107, 121, 90}},
    {0x14E5C0C3D4B603D2ull, {109, 104, 111}}, {0x1D737D095EB139ACull, {91, 86, 124}},
    {0x57ADCA37790F4AC7ull, {91, 128, 125}},  {0xDE991AE3530B49D1ull, {63, 81, 59}},
    {0x376FE7E284AC2F16ull, {88, 72, 99}},    {0x4D310D3DC9D1FEFBull, {90, 101, 120}},
    {0x04B7F63EEB2908D9ull, {99, 117, 112}},  {0xE4431DEE7B3BD18Full, {87, 94, 77}},
};

typedef struct {
    uint64_t object, record, van;
    int state, route, time_ms;
} RaceSample;

/* Fails instead of faulting on memory the game has let go of. */
static int race_read(uint64_t at, void *out, size_t n) {
    SIZE_T got = 0;
    return ReadProcessMemory(GetCurrentProcess(), (const void *)(uintptr_t)at, out, n, &got) && got == n;
}
static uint64_t race_u64(uint64_t at) { uint64_t v = 0; race_read(at, &v, sizeof v); return v; }
static int race_i32(uint64_t at) { int v = 0; race_read(at, &v, sizeof v); return v; }

static int race_target_ms(uint64_t van, int route) {
    for (size_t i = 0; i < sizeof RACE_VANS / sizeof *RACE_VANS; i++)
        if (RACE_VANS[i].type == van && route >= 1 && route <= 3) return RACE_VANS[i].seconds[route - 1] * 1000;
    return 0;
}

/* The object at `at`, if it is the race's state machine in a state that makes sense. */
static int race_sample(uint64_t at, uint64_t record, RaceSample *s) {
    if ((race_u64(at) & RACE_HEADER) != record) return 0;
    int state = race_i32(at + 0x10);
    uint64_t race = race_u64(at + 0x08) & RACE_HEADER;
    int route = race ? race_i32(race + 0x238) : -1;
    if (state < RACE_SETUP || state > RACE_OVER || route < 0 || route > 3) return 0;
    s->object = at;
    s->record = record;
    s->state = state;
    s->route = route;
    s->time_ms = race_i32(race + 0x29C);
    s->van = race_u64((race_u64(race) & RACE_HEADER) + 0x10);
    return 1;
}

/* Type records seen in one search and whether each is the race's: most words of a heap repeat a
 * few thousand of them. A full table only means a record is looked up again. */
enum { RACE_KNOWN = 1 << 15, RACE_CHUNK = 1 << 20 };
typedef struct { uint64_t record[RACE_KNOWN]; uint8_t race[RACE_KNOWN]; uint64_t words[RACE_CHUNK / 8]; } RaceScratch;

static int race_is_record(RaceScratch *t, uint64_t rec) {
    uint32_t i = (uint32_t)((rec >> 3) * 0x9E3779B1u) >> 17;
    for (int k = 0; k < 16; k++, i = (i + 1) & (RACE_KNOWN - 1)) {
        if (t->record[i] == rec) return t->race[i];
        if (t->record[i]) continue;
        t->record[i] = rec;
        return t->race[i] = race_u64(rec + 0x10) == RACE_CLASS &&
                            (uint32_t)race_i32(race_u64(rec + 0x50) + 0x10) == RACE_PROGRAM;
    }
    return race_u64(rec + 0x10) == RACE_CLASS && (uint32_t)race_i32(race_u64(rec + 0x50) + 0x10) == RACE_PROGRAM;
}

/* The race in the script heaps. The collector moves objects and leaves old copies behind: `last`
 * (0: none) wins while it is still one of them, else the last in the heap. */
static int race_search(uint64_t image, uint64_t last, RaceScratch *t, const volatile LONG *run, RaceSample *out) {
    int found = 0;
    uint64_t seen = 0;
    memset(t->record, 0, sizeof t->record);
    for (int h = 0; h < 2; h++) {
        MEMORY_BASIC_INFORMATION mi;
        uint64_t heap = race_u64(image + RACE_HEAPS[h]);
        if (!heap || !VirtualQuery((void *)(uintptr_t)heap, &mi, sizeof mi) || !mi.AllocationBase) continue;
        void *block = mi.AllocationBase;
        if (seen == (uint64_t)(uintptr_t)block) continue; /* both heaps are in one block */
        seen = (uint64_t)(uintptr_t)block;
        uint64_t end = seen; /* type records are outside the block: most words point into it */
        while (VirtualQuery((void *)(uintptr_t)end, &mi, sizeof mi) && mi.AllocationBase == block) end += mi.RegionSize;
        for (uint64_t at = seen; *run && at < end && VirtualQuery((void *)(uintptr_t)at, &mi, sizeof mi); at += mi.RegionSize) {
            if (mi.State != MEM_COMMIT || !(mi.Protect & (PAGE_READWRITE | PAGE_EXECUTE_READWRITE)) || mi.RegionSize > (1ull << 30)) continue;
            for (uint64_t part = 0; part < mi.RegionSize && *run; part += RACE_CHUNK) {
                size_t n = mi.RegionSize - part < RACE_CHUNK ? (size_t)(mi.RegionSize - part) : (size_t)RACE_CHUNK;
                if (!race_read(at + part, t->words, n)) continue;
                for (size_t i = 0; i < n / 8; i++) {
                    uint64_t rec = t->words[i] & RACE_HEADER;
                    if (rec < 0x10000 || rec > 0x7FFFFFFFFFFFull || rec % 8 || (rec >= seen && rec < end)) continue;
                    RaceSample s;
                    if (!race_is_record(t, rec) || !race_sample(at + part + i * 8, rec, &s)) continue;
                    if (!found || out->object != last) *out = s;
                    found = 1;
                }
            }
        }
    }
    return found;
}

#endif
