/* Included by fpvhost.c, after camera_step.h. One moment for the lens per game frame.
 *
 * The host writes the live lens 1000 times a second, and the game takes it at a different while
 * into every frame (3 ms either way), so the flight was a little uneven from picture to picture. Every pass until the next
 * world set writes the lens of the SAME moment: predicted until it comes, then held. The moments
 * follow the game's own frame times, like traffic does, and are pulled gently to the real clock. */

/* The game takes the lens this far into the frame (measured: 20 +-3 ms of 45). Aiming there adds no lag. */
#define CLOCK_LEAD 0.45
#define CLOCK_LEAD_MIN_US 6000.0
#define CLOCK_LEAD_MAX_US 22000.0
#define CLOCK_PULL 0.10       /* of the difference from the real clock, each frame */
#define CLOCK_SLACK_US 15000.0
#define CLOCK_STALL_US 250000.0

static int g_steady_camera = 1;

static struct {
    int running, held;
    uint64_t set_us;     /* the world set this moment is for */
    double moment_us;
    double pass_us;      /* the last pass, and its live lens */
    fpv_camera live, shown;
} g_clock;

/* The live lens moved on by `s` seconds along `v`, turning by `turn` (rad/s). */
static void lens_ahead(fpv_camera *c, const float v[3], const float turn[3], float s) {
    for (int i = 0; i < 3; ++i) c->position[i] += v[i] * s;
    float rate = sqrtf(dot3(turn, turn));
    if (rate < 0.001f) return;
    float axis[3] = {turn[0] / rate, turn[1] / rate, turn[2] / rate};
    turn_axis(c->right, axis, rate * s);
    turn_axis(c->forward, axis, rate * s);
    turn_axis(c->up, axis, rate * s);
}

/* Moves the moment on for a new world set. */
static void clock_next(void) {
    double gap = (double)(g_world_us - g_clock.set_us), frame = g_camera_step.seconds * 1e6;
    if (!(frame >= 5000.0 && frame < 150000.0)) frame = gap;
    double lead = frame * CLOCK_LEAD;
    if (!(lead > CLOCK_LEAD_MIN_US)) lead = CLOCK_LEAD_MIN_US;
    if (lead > CLOCK_LEAD_MAX_US) lead = CLOCK_LEAD_MAX_US;
    double now = (double)g_world_us + lead;
    if (!g_clock.running || g_world_us <= g_clock.set_us || gap > CLOCK_STALL_US) {
        g_clock.moment_us = now;
    } else {
        double to = g_clock.moment_us + frame;
        to += (now - to) * CLOCK_PULL;
        if (to < now - CLOCK_SLACK_US) to = now - CLOCK_SLACK_US;
        if (to > now + CLOCK_SLACK_US) to = now + CLOCK_SLACK_US;
        g_clock.moment_us = to;
    }
    g_clock.set_us = g_world_us;
    g_clock.running = 1;
    g_clock.held = 0;
}

/* Replaces the live lens in `c` by the one for this frame. 0: the live lens stays. */
static int steady_lens(fpv_camera *c, const fpv_frame *frame, double now_us) {
    float turn[3];
    lens_turn(c, now_us, turn);
    fpv_camera live = *c, before = g_clock.live;
    double before_us = g_clock.pass_us;
    g_clock.live = live;
    g_clock.pass_us = now_us;

    float d[3] = {live.position[0] - before.position[0], live.position[1] - before.position[1], live.position[2] - before.position[2]};
    /* A respawn, another view or another quad's lens is a cut, not a flight. */
    int cut = now_us <= before_us || now_us - before_us > 50000.0 || !(dot3(d, d) < 1.0f) || dot3(before.forward, live.forward) < 0.9f;
    if (cut || !g_steady_camera || !g_have_world || !g_world_us || !g_bridge.game_alive || g_bridge.view ||
        g_bridge.state != STATE_FLYING || g_parked || !finite3(live.position) || !finite3(frame->velocity) ||
        now_us - (double)g_world_us > CLOCK_STALL_US) {
        g_clock.running = 0;
        return 0;
    }
    if (!g_clock.running || g_world_us != g_clock.set_us) clock_next();
    if (!g_clock.held) {
        double ahead = g_clock.moment_us - now_us;
        g_clock.shown = live;
        lens_ahead(&g_clock.shown, frame->velocity, turn, (float)(ahead * 1e-6));
        g_clock.held = ahead <= 0.0; /* it has come: the same lens until the next set */
    }
    memcpy(c->position, g_clock.shown.position, sizeof c->position);
    memcpy(c->right, g_clock.shown.right, sizeof c->right);
    memcpy(c->forward, g_clock.shown.forward, sizeof c->forward);
    memcpy(c->up, g_clock.shown.up, sizeof c->up);
    return 1;
}
