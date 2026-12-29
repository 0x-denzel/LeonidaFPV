/* The steady camera, offline: a game that takes the lens at a different while into every frame.
 * Build like camera_step_test.c. */
#include "fpvhost.c"

#define REQUIRE(expr) do { if (!(expr)) { \
    fprintf(stderr, "line %d failed: %s\n", __LINE__, #expr); exit(1); \
} } while (0)

static float next01(unsigned *seed) {
    *seed = *seed * 1664525u + 1013904223u;
    return (float)(*seed >> 8) / 16777216.0f;
}

static void flight(double t, float speed, float w, fpv_camera *c, fpv_frame *f) {
    memset(c, 0, sizeof *c);
    memset(f, 0, sizeof *f);
    float a = (float)(w * t), r = w ? speed / w : 0;
    c->position[0] = w ? -r * sinf(a) : (float)(speed * t);
    c->position[1] = w ? -r * cosf(a) : 0;
    c->position[2] = 50;
    f->velocity[0] = w ? -speed * cosf(a) : speed;
    f->velocity[1] = w ? speed * sinf(a) : 0;
    c->forward[0] = w ? sinf(a) : 1;
    c->forward[1] = w ? cosf(a) : 0;
    c->right[0] = w ? cosf(a) : 0;
    c->right[1] = w ? -sinf(a) : -1;
    c->up[2] = 1;
    c->fov_y_degrees = 100;
    f->flags = FPV_DRONE_ARMED;
}

/* The unevenness of the pictures' travel against the game's frame times, rms in ms, and the
 * furthest an orbit's centre leaves the middle, in pixels. */
static float fly(int steady, float speed, float w, float frame_ms, float vary_ms, float *centre, float *lag) {
    unsigned seed = 11;
    double t = 1.0, sum = 0, late = 0;
    float last[3] = {0}, frame_before = 0;
    int n = 0;
    *centre = 0;
    memset(&g_clock, 0, sizeof g_clock);
    memset(&g_camera_step, 0, sizeof g_camera_step);
    g_steady_camera = steady;
    for (int i = 0; i < 400; i++) {
        float dt = (frame_ms + vary_ms * (2 * next01(&seed) - 1)) * 0.001f;
        double take = t + 0.004 + (dt - 0.006) * next01(&seed);
        g_world_us = (uint64_t)(t * 1e6);
        g_camera_step.seconds = frame_before;
        fpv_camera shot = {0}, c;
        fpv_frame f;
        for (double now = t + 0.003; now < t + dt; now += 0.001) {
            flight(now, speed, w, &c, &f);
            int did = steady_lens(&c, &f, now * 1e6);
            if (i > 1) REQUIRE(did == steady);
            REQUIRE(finite3(c.position) && fabsf(dot3(c.forward, c.forward) - 1) < 1e-3f && fabsf(dot3(c.forward, c.right)) < 1e-3f);
            if (now <= take) shot = c;
        }
        if (i > 20) {
            float d[3] = {shot.position[0] - last[0], shot.position[1] - last[1], 0};
            float off = sqrtf(dot3(d, d)) / speed - frame_before;
            sum += off * off, ++n;
            if (w) {
                float to[3] = {-shot.position[0], -shot.position[1], 0};
                *centre = fmaxf(*centre, fabsf(453.0f * dot3(to, shot.right) / dot3(to, shot.forward)));
            } else {
                late += take - shot.position[0] / speed;
            }
        }
        memcpy(last, shot.position, sizeof last);
        frame_before = dt;
        t += dt;
    }
    *lag = w ? 0 : (float)(late / n * 1000);
    return sqrtf((float)(sum / n)) * 1000;
}

int main(void) {
    g_bridge.state = STATE_FLYING;
    g_bridge.game_alive = 1;
    g_have_world = 1;
    static const float CASES[][4] = {{13.3f, 0, 46, 5}, {19, 0, 42, 8}, {19, 0, 33, 3}, {25, 0, 17, 3}, {5, 0.7f, 46, 5}, {2, 0.2f, 42, 8}, {10, 0.4f, 33, 3}};
    for (unsigned i = 0; i < sizeof CASES / sizeof *CASES; i++) {
        const float *k = CASES[i];
        float c0, c1, l0, l1;
        float off = fly(0, k[0], k[1], k[2], k[3], &c0, &l0), on = fly(1, k[0], k[1], k[2], k[3], &c1, &l1);
        printf("%4.1f m/s %s, %.0f +-%.0f ms: uneven by %.1f ms off, %.1f ms on; centre %.2f and %.2f px; behind by %.1f and %.1f ms\n",
               k[0], k[1] ? "orbit   " : "straight", k[2], k[3], off, on, c0, c1, l0, l1);
        REQUIRE(on < off * 0.35f && on < 2.5f && c1 < 0.5f);
    }

    /* A cut: the live lens at once, never a slide between the two places. */
    fpv_camera c, live;
    fpv_frame f;
    flight(1.0, 10, 0, &live, &f);
    live.position[0] += 500;
    c = live;
    REQUIRE(!steady_lens(&c, &f, g_clock.pass_us + 1000) && !memcmp(&c, &live, sizeof c));
    /* A game that stops: the live lens again. */
    g_world_us = (uint64_t)g_clock.pass_us;
    double t = g_clock.pass_us;
    c = live;
    REQUIRE(steady_lens(&c, &f, t + 1000));
    for (int i = 2; i < 400; i++) {
        c = live;
        int did = steady_lens(&c, &f, t + 1000.0 * i);
        if (i != 250) REQUIRE(did == (i < 250));
    }
#define LIVE(change, back) do { change; c = live; t = g_clock.pass_us + 1000; g_world_us = (uint64_t)t; REQUIRE(!steady_lens(&c, &f, t) && !memcmp(&c, &live, sizeof c)); back; } while (0)
    LIVE(g_bridge.view = 1, g_bridge.view = 0);
    LIVE(g_parked = 1, g_parked = 0);
    LIVE(g_bridge.game_alive = 0, g_bridge.game_alive = 1);
    LIVE(g_have_world = 0, g_have_world = 1);
    puts("PASS steady camera");
    return 0;
}
