/* Included by fpvhost.c. The thread already owns the coherent world snapshot.
 * No separate clock, additional camera writer or reads of traffic entities.
 *
 * Script tick k sees the lens used on draw k-1. A frame later the camera and
 * traffic will have travelled for the interval reported on tick k. Use that
 * distance along the flight path, allowing a bounded return to the live lens.
 * Recompute from the SAME anchor on every host pass until the next snapshot.
 * Integrating on every host pass would advance a whole frame at 1 kHz. */

static int lens_near_surface(const float pos[3], float reach) {
    if (g_has_water && pos[2] <= g_water + reach) return 1;
    for (uint32_t i = 0; i < g_plane_count; ++i) {
        const WorldPlane *p = &g_planes[i];
        float d[3] = {pos[0] - p->point[0], pos[1] - p->point[1], pos[2] - p->point[2]};
        float h = dot3(d, p->normal);
        if (fabsf(h) > reach) continue;
        float radius = p->radius + reach;
        if (dot3(d, d) - h*h <= radius*radius) return 1;
    }
    return 0;
}

/* How the shown picture turns, radians a second, from the last few passes. */
#define TURN_SAMPLES 16
static void lens_turn(const fpv_camera *c, double now_us, float turn[3]) {
    static struct { double us; float axes[3][3]; } seen[TURN_SAMPLES];
    static int count, newest;
    memset(turn, 0, 3 * sizeof *turn);
    if (count && (now_us < seen[newest].us || now_us - seen[newest].us > 20000.0)) count = 0;
    for (int back = count - 1; back >= 0; --back) { /* the oldest of the last 10 ms */
        int i = (newest + TURN_SAMPLES - back) % TURN_SAMPLES;
        double age = now_us - seen[i].us;
        if (age > 10000.0) continue;
        if (age < 2000.0) break;
        const float *now[3] = {c->right, c->forward, c->up};
        float sum[3] = {0};
        for (int k = 0; k < 3; ++k) {
            const float *a = seen[i].axes[k], *b = now[k];
            sum[0] += a[1] * b[2] - a[2] * b[1];
            sum[1] += a[2] * b[0] - a[0] * b[2];
            sum[2] += a[0] * b[1] - a[1] * b[0];
        }
        float angle = 0.5f * sqrtf(dot3(sum, sum));
        if (angle < 0.2f) /* more is a cut to another view, not a turn */
            for (int k = 0; k < 3; ++k) turn[k] = 0.5f * sum[k] / (float)(age * 1e-6);
        break;
    }
    newest = (newest + 1) % TURN_SAMPLES;
    if (count < TURN_SAMPLES) ++count;
    seen[newest].us = now_us;
    memcpy(seen[newest].axes[0], c->right, sizeof c->right);
    memcpy(seen[newest].axes[1], c->forward, sizeof c->forward);
    memcpy(seen[newest].axes[2], c->up, sizeof c->up);
}

static void turn_axis(float v[3], const float axis[3], float angle) {
    float s = sinf(angle), c = cosf(angle), along = dot3(axis, v) * (1.0f - c);
    float x[3] = {axis[1] * v[2] - axis[2] * v[1], axis[2] * v[0] - axis[0] * v[2], axis[0] * v[1] - axis[1] * v[0]};
    for (int i = 0; i < 3; ++i) v[i] = v[i] * c + x[i] * s + axis[i] * along;
}

static int adjust_display_lens(fpv_camera *display, const fpv_frame *frame, double now_us) {
    const CameraStep *s = &g_camera_step;
    float turn[3];
    lens_turn(display, now_us, turn);
    const float dt = s->seconds;
    if (!(dt >= 0.005f && dt < 0.080f) || !g_have_world || !g_world_us ||
        now_us < (double)g_world_us || now_us - (double)g_world_us > dt * 1e6 ||
        !g_bridge.game_alive || g_bridge.view || (g_bridge.overlay_open & 1) ||
        g_bridge.state != STATE_FLYING || g_parked || !(frame->flags & FPV_DRONE_ARMED) ||
        (frame->flags & FPV_DRONE_TURTLE) || frame->impact_count) return 0;

    /* Keep the current lens during discontinuities, hard turns and camera changes.
     * Only the projection onto the direction of travel is ever corrected. */
    const float *v = s->velocity;
    float *pos = display->position;
    if (!finite3(pos) || !finite3(s->last_lens) || !finite3(v) || !finite3(frame->velocity) ||
        !(dot3(s->forward, display->forward) >= 0.98f) ||
        !(fabsf(s->fov - display->fov_y_degrees) < 0.1f)) return 0;
    float vv = dot3(v, v);
    if (!(vv > 9.0f && vv < 8100.0f)) return 0;
    float speed = sqrtf(vv);
    float delta_v[3], error[3];
    for (int i = 0; i < 3; ++i) {
        delta_v[i] = frame->velocity[i] - v[i];
        error[i] = (pos[i] - s->last_lens[i]) - dt * v[i];
    }
    float limit = fmaxf(0.16f, speed * 0.018f);
    if (dot3(delta_v, delta_v) > fmaxf(2.25f, vv * 0.04f) ||
        !(dot3(error, error) < limit * limit)) return 0;

    /* At most 8 ms of travel or 12 cm. Bypass the adjustment wherever it
     * could interfere with the normal camera clearance pass, which runs last. */
    float cap = fminf(0.12f, speed * 0.008f);
    if (lens_near_surface(pos, CAMERA_CLEARANCE + cap + 0.02f)) return 0;
    float shift = dot3(error, v) / speed * expf(-dt / 0.16f);
    shift = fminf(cap, fmaxf(-cap, shift));
    if (fabsf(shift) < 0.0001f) return 0;
    float scale = shift / speed;
    for (int i = 0; i < 3; ++i) pos[i] -= scale * v[i];
    /* The lens is now where it was `scale` seconds ago, so it looks where it looked then. Moved
     * without that, whatever an orbit circles shook sideways in the picture. */
    float rate = sqrtf(dot3(turn, turn));
    if (rate > 0.001f) {
        float axis[3] = {turn[0] / rate, turn[1] / rate, turn[2] / rate};
        turn_axis(display->right, axis, -rate * scale);
        turn_axis(display->forward, axis, -rate * scale);
        turn_axis(display->up, axis, -rate * scale);
    }
    return 1;
}
