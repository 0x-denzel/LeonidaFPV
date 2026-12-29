/* Test builds only (-DLEONIDA_JITTER_TEST=1, with the mod's `jitter-test` feature): B turns the
 * steady camera (camera_clock.h) off and on in flight. Off is the camera of v1.3.0 with the orbit
 * fix. The log says how evenly the lens the game really drew moved, in milliseconds of flight. */
static void jitter_test_set(int off) {
    g_steady_camera = !off;
    logf_("jitter test: steady camera %s", off ? "OFF" : "ON");
}

/* Every pass of the host's loop, also on foot: says when this thread stood still. */
static void jitter_test_stall(void) {
    static LARGE_INTEGER freq, last;
    LARGE_INTEGER now;
    if (!freq.QuadPart) QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&now);
    double ms = last.QuadPart ? (double)(now.QuadPart - last.QuadPart) * 1000.0 / (double)freq.QuadPart : 0;
    last = now;
    if (ms > 35.0) logf_("host stall: %.0f ms", ms);
}
/* Once a pass, with the lens as it is written. */
static void jitter_test_pass(const fpv_camera *written, float speed, double now_us) {
    enum { KEPT = 512 };
    static struct { double us; float at[3]; } kept[KEPT];
    static unsigned newest, uneven_n, taken_n;
    static uint32_t sets;
    static uint64_t set_us, set_before_us;
    static float last[3], fastest;
    static double travel_before, uneven, taken, taken2, said;
    static int have_last, have_travel;
    if (g_world_sets != sets) { /* this set tells the lens of the draw before it */
        const CameraStep *s = &g_camera_step;
        float v = sqrtf(dot3(s->velocity, s->velocity));
        sets = g_world_sets;
        if (s->seconds > 0.0f && v > 3.0f && finite3(s->last_lens)) {
            float best = 0.05f;
            double at = 0;
            for (int i = 0; i < KEPT; ++i) {
                float e[3] = {kept[i].at[0] - s->last_lens[0], kept[i].at[1] - s->last_lens[1], kept[i].at[2] - s->last_lens[2]};
                float away = sqrtf(dot3(e, e));
                if (kept[i].us > 0 && away < best) best = away, at = kept[i].us;
            }
            if (at > 0 && set_us) {
                double ms = (at - (double)set_us) * 0.001;
                taken += ms, taken2 += ms * ms, ++taken_n;
            }
            if (have_last) {
                float d[3] = {s->last_lens[0] - last[0], s->last_lens[1] - last[1], s->last_lens[2] - last[2]};
                /* How much longer or shorter the lens flew than the game's frame says. */
                double travel = dot3(d, s->velocity) / (v * v) * 1000.0 - (double)(set_us - set_before_us) * 0.001;
                if (have_travel && fabs(travel) < 60.0) uneven += (travel - travel_before) * (travel - travel_before), ++uneven_n;
                travel_before = travel;
                have_travel = 1;
            }
            memcpy(last, s->last_lens, sizeof last);
            have_last = 1;
        } else {
            have_last = have_travel = 0;
        }
        set_before_us = set_us;
        set_us = g_world_us;
    }
    newest = (newest + 1) % KEPT;
    kept[newest].us = now_us;
    memcpy(kept[newest].at, written->position, sizeof kept[newest].at);
    if (speed > fastest) fastest = speed;
    double now_s = GetTickCount64() * 0.001;
    if (now_s - said < 2.5) return;
    if (said > 0 && uneven_n > 5 && fastest > 1.0f) {
        double mean = taken_n ? taken / taken_n : 0, spread = taken_n ? sqrt(fmax(0, taken2 / taken_n - mean * mean)) : 0;
        logf_("jitter test: steady %s, up to %.0f m/s, %u frames, uneven by %.1f ms, lens taken %.1f +-%.1f ms after the scripts",
              g_steady_camera ? "ON" : "OFF", fastest, uneven_n, sqrt(uneven / uneven_n), mean, spread);
    }
    said = now_s;
    uneven = taken = taken2 = 0;
    uneven_n = taken_n = 0;
    fastest = 0;
}
