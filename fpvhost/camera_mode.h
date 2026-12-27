/* Included by fpvhost.c. Camera mode: the sticks ask for a speed instead of an angle, like a DJI
 * camera drone, and the picture stays level.
 *
 * The drone is still flown by Betaflight in Angle mode. This works out the four stick positions
 * that give the wanted movement and hands them to libfpv as an assist (fpv_input_set_assist), so
 * arming, every switch and the radio failsafe remain the pilot's own. Let go of the sticks and it
 * brakes, then holds its place and height, against the wind too.
 *
 * Headings here are compass-like: 0 looks along +Y and they grow clockwise, as a yaw stick does. */

typedef struct CameraSpeed {
    const char *name;
    float speed, climb, yaw;    /* m/s, m/s, deg/s at full stick */
    float accel, tilt;          /* m/s^2 while the sticks change, the steepest lean in degrees */
} CameraSpeed;

static const CameraSpeed CAMERA_SPEEDS[3] = {
    {"Cine", 5.0f, 2.0f, 40.0f, 2.5f, 25.0f},
    {"Normal", 10.0f, 4.0f, 80.0f, 5.0f, 38.0f},
    {"Sport", 16.0f, 7.0f, 130.0f, 8.0f, 55.0f},
};

#define CAMERA_G 9.81f
#define CAMERA_STEEPEST 55.0f

static int g_cam_mode;          /* the pilot's choice, saved */
static char g_cam_prev[128];    /* the pilot's own quad while camera mode has its own, saved */
static char g_cam_prev_shown[128]; /* and its name in the menu */
static void camera_quad_keep(void);
static int g_cam_speed = 1;
static int g_cam_driving;       /* the assist flew the last tick */
static float g_cam_tilt;        /* degrees from the horizon, as shown (smoothed) */
static float g_cam_saved_tilt;
static int g_pad_triggers = 1;  /* the pad's triggers tilt in Camera mode, ini pad_triggers_tilt */
#define CAMERA_ZOOM_MOST 10.0f
static float g_cam_zoom = 1.0f, g_cam_zoom_to = 1.0f; /* as shown (smoothed), and where it goes */
static float g_cam_dial;        /* the tilt last seen: what the gimbal dial moves it from */
static void apply_option(int i, int changed);
static void publish_menu(void);
static struct {
    int flying;                 /* off the ground, or told to leave it */
    float heading, yaw_rate;    /* radians, radians a second */
    float fwd, right, climb;    /* the wanted speeds, smoothed */
    float lean[2];              /* world x and y acceleration that cancels the wind, learned */
    float drag;                 /* acceleration lost per m/s of its own speed, learned */
    float hold[3];
    int hold_xy, hold_z;
    float hover;                /* the throttle that carries the drone, learned */
    float air_s, ground_s;
} g_cam;

static float clampf(float v, float lo, float hi) { return v < lo ? lo : v > hi ? hi : v; }
static float wrap_pi(float a) { return a - 6.2831853f * floorf((a + 3.1415927f) / 6.2831853f); }
static float toward(float from, float to, float step) { return from + clampf(to - from, -step, step); }

/* Betaflight's own stick curve (rc.c), so a wanted turn rate or lean becomes the stick position
 * that gives it whatever rates the quad flies. Angle mode leans by the curve's fraction too. */
static float camera_stick_rate(int axis, float x) {
    float rc = (float)g_bridge.bf_rc_rate[axis], sr = (float)g_bridge.bf_srate[axis];
    float e = g_bridge.bf_expo[axis] * 0.01f, x3 = x * x * x, r;
    switch (g_bridge.bf_rates_type) {
    case 1:
        r = 10.0f * rc * ((1.0f + e * (x * x - 1.0f)) * x) * (1.0f + x * sr * 0.01f);
        break;
    case 2:
        r = 2000.0f / clampf(1.0f - x * sr * 0.01f, 0.01f, 1.0f) * (x3 * e + x * (1.0f - e)) * rc * 0.001f;
        break;
    case 3: {
        float centre = rc * 10.0f;
        r = x * centre + fmaxf(0.0f, sr * 10.0f - centre) * x * (x3 * x * x * e + x * (1.0f - e));
        break;
    }
    case 4: {
        float base = fmaxf(1.0f, rc * 2.0f), top = fmaxf(sr * 10.0f, base);
        r = x * base / clampf(1.0f - (x3 * e + x * (1.0f - e)) * (1.0f - base / top), 0.01f, 1.0f);
        break;
    }
    default: {
        float k = rc * 0.01f;
        if (k > 2.0f) k += 14.54f * (k - 2.0f);
        r = 200.0f * k * (x * x3 * e + x * (1.0f - e)) / clampf(1.0f - x * sr * 0.01f, 0.01f, 1.0f);
        break;
    }
    }
    float limit = (float)g_bridge.bf_limit[axis];
    return limit > 0.0f && r > limit ? limit : r;
}

/* The stick for `want`: degrees a second, or with `whole` the fraction of full stick's effect. */
static float camera_stick(int axis, float want, int whole) {
    float full = g_bridge.rates_valid ? camera_stick_rate(axis, 1.0f) : 0.0f;
    float size = fabsf(want);
    if (!(full > 1.0f)) return clampf(whole ? want : want / 600.0f, -1.0f, 1.0f);
    if (whole) size *= full;
    if (size >= full) return want < 0.0f ? -1.0f : 1.0f;
    float lo = 0.0f, hi = 1.0f;
    for (int i = 0; i < 14; i++) {
        float mid = 0.5f * (lo + hi);
        if (camera_stick_rate(axis, mid) < size) lo = mid;
        else hi = mid;
    }
    float x = 0.5f * (lo + hi);
    return want < 0.0f ? -x : x;
}

/* A small dead centre, then gentle near it: small stick movements make slow, filmable ones. */
static float camera_shape(float s) {
    float a = fabsf(s);
    if (!(a > 0.06f)) return 0.0f;
    a = fminf(1.0f, (a - 0.06f) / 0.94f);
    a = a * (0.45f + 0.55f * a * a);
    return s < 0.0f ? -a : a;
}

/* A radio's throttle stays where it is left, so the middle has to be easy to find: twice the dead
 * centre, or the drone creeps up or down while the pilot thinks it holds. */
static float camera_climb(float s) {
    float a = fabsf(s);
    return a > 0.12f ? camera_shape(copysignf(0.06f + (a - 0.12f) * 0.94f / 0.88f, s)) : 0.0f;
}

static float frame_heading(const fpv_frame *f, float fallback) {
    static const float F0[3] = {0.0f, 1.0f, 0.0f};
    float v[3];
    rotate(f->rotation, F0, v);
    return v[0] * v[0] + v[1] * v[1] > 0.01f ? atan2f(v[0], v[1]) : fallback;
}

/* Metres down to the nearest known floor under the drone (large when none is known). */
static float camera_floor(const float at[3]) {
    float best = 1000.0f;
    for (uint32_t i = 0; i < g_plane_count; i++) {
        const WorldPlane *p = &g_planes[i];
        if (p->normal[2] < 0.7f) continue;
        float dx = at[0] - p->point[0], dy = at[1] - p->point[1];
        if (dx * dx + dy * dy > p->radius * p->radius) continue;
        float z = p->point[2] - (dx * p->normal[0] + dy * p->normal[1]) / p->normal[2];
        if (at[2] >= z - 0.1f && at[2] - z < best) best = at[2] - z;
    }
    return best;
}

/* Another quad was put in place in the air: the same assist holds it there until the pilot's own
 * throttle is about where it carries the drone, so taking over neither drops nor launches it. */
static int g_swap_hold;         /* 1: raise the throttle to take over, 2: lower it */
static float g_swap_s, g_swap_side;
static void swap_hold_end(const char *why);
static void sync_radio_flags_bridge(void);

/* F2 in the air: the pilot is on foot and the same assist keeps the drone where it is. The host's
 * channels fly it, so neither the arm switch nor the pad, which is the character's now, reaches it. */
static int g_hover;
static int g_hover_after = -1; /* MODE_... the pilot's quad goes back to */
static float g_cam_out[4];     /* the last sticks sent */
static void assist_fly(const float sticks[4]) {
    memcpy(g_cam_out, sticks, sizeof g_cam_out);
    if (g_hover) {
        float ch[10] = {sticks[0], sticks[1], sticks[2], sticks[3], 1.0f, 1.0f, -1.0f, -1.0f, 1.0f, -1.0f};
        fpv_input_set_channels(ch, 10);
    } else {
        fpv_input_set_assist(sticks);
    }
}

static float pilot_throttle(float climb) { /* 0..1; the gamepad's is the upper half of its stick */
    int mode = fpv_input_get_pilot_mode();
    return mode >= 0 && mode >> 1 == FPV_INPUT_SOURCE_GAMEPAD ? fmaxf(0.0f, climb) : 0.5f * (climb + 1.0f);
}

static void swap_hold_watch(float throttle, float dt) {
    int mode = fpv_input_get_pilot_mode();
    float side = throttle - g_cam.hover;
    g_swap_s += dt;
    if (g_swap_s > 0.6f) { /* it has settled */
        if (!g_cam.flying) swap_hold_end("on the ground");
        else if (mode >= 0 && mode >> 1 == FPV_INPUT_SOURCE_KEYBOARD) swap_hold_end("the keyboard holds height itself");
        else if (fabsf(side) < 0.04f || side * g_swap_side < 0.0f) swap_hold_end("throttle at hover");
    }
    g_swap_side = side;
    int say = !g_swap_hold ? 0 : side < 0.0f ? 1 : 2;
    if (say != g_swap_hold) {
        g_swap_hold = say;
        sync_radio_flags_bridge();
    }
}

static void camera_release(void) {
    if (!g_cam_driving) return;
    g_cam_driving = 0;
    fpv_input_clear_assist();
}

/* An action of the pilot's other than zoom and tilt has this control: the six switches, Return home,
 * record, flip upright or the gimbal dial. */
static int bind_elsewhere(const int32_t *aux_kind, const int32_t *aux_index, int kind, int index) {
    for (int k = 0; k < 6; k++)
        if (aux_kind[k] == kind && aux_index[k] == index) return 1;
    const HostBind *own[2] = {&g_rth_bind[g_pad_flies], &g_rec_bind[g_pad_flies]};
    for (int k = 0; k < 2; k++)
        if (own[k]->kind == kind && own[k]->index == index) return 1;
    if (!g_pad_flies) return kind == 1 && index == g_bridge.gimbal_axis;
    return kind == 2 && index == g_pad_flip;
}

static void hold_use_binding(void) {
    uint32_t flags = 0;
    for (int i = 0; i < HOLDS; i++) {
        const HostBind *b = &g_hold_bind[i][g_pad_flies];
        (i < 2 ? g_bridge.zoom_kind : g_bridge.tilt_kind)[i & 1] = b->kind;
        (i < 2 ? g_bridge.zoom_index : g_bridge.tilt_index)[i & 1] = b->index;
        flags |= (b->flags & 1u) << i;
    }
    g_bridge.hold_flags = flags;
}
static void hold_bind(int which, int kind, int index, uint32_t flags) {
    g_hold_bind[which][g_pad_flies] = (HostBind){kind, index, flags & 1u};
    hold_use_binding();
    save_settings();
    logf_("%ls binding: kind %d idx %d%s", HOLD_NAMES[which], kind, index, flags & 1u ? ", the other way" : "");
}

static int hold_held(const fpv_raw_radio *rr, const HostBind *b) {
    if (!b->kind || b->index < 0 || bind_elsewhere(rr->aux_kind, rr->aux_index, b->kind, b->index)) return 0;
    int inverted = (b->flags & 1u) != 0;
    if (b->kind == 2) return b->index < rr->button_count && b->index < 32 && (((rr->raw_buttons >> b->index) & 1u) != 0) != inverted;
    float v = b->index < rr->axis_count && b->index < 8 ? rr->raw_axes[b->index] : 0.0f;
    return inverted ? v < -0.25f : v > 0.25f;
}

/* The keys win: a control that was held or left off centre when one was pressed counts again once it moves. */
static int keys_first(int way, int key, int *stale) {
    if (key) *stale = way;
    else if (way != *stale) *stale = 0;
    return key ? key : *stale ? 0 : way;
}

/* Every host pass: what the pilot holds to zoom (Camera mode) and to tilt (every mode). In Camera mode
 * the pad's triggers tilt too, unless the pilot gave one another job. */
static void camera_controls(int menu_open) {
    static int zoom_stale, tilt_stale;
    int zoom = 0, tilt = 0;
    fpv_raw_radio rr;
    memset(&rr, 0, sizeof rr);
    rr.struct_size = sizeof rr;
    if (!menu_open && !g_parked && g_drone && fpv_input_get_raw_radio(&rr)) {
        int held[HOLDS];
        for (int i = 0; i < HOLDS; i++) held[i] = hold_held(&rr, &g_hold_bind[i][g_pad_flies]);
        for (int t = 4; g_pad_triggers && g_cam_mode && g_pad_flies && t < 6; t++) { /* 4 left, 5 right */
            int taken = bind_elsewhere(rr.aux_kind, rr.aux_index, 1, t);
            for (int i = 0; i < HOLDS; i++) taken |= g_hold_bind[i][1].kind == 1 && g_hold_bind[i][1].index == t;
            if (!taken && rr.raw_axes[t] > 0.5f) held[t == 4 ? 3 : 2] = 1;
        }
        if (g_cam_mode) zoom = held[0] - held[1];
        tilt = held[2] - held[3];
    }
    g_cam_zooming = keys_first(zoom, g_bridge.zoom_input, &zoom_stale);
    g_cam_tilting = keys_first(tilt, g_bridge.tilt_input, &tilt_stale);
}

/* The FPV lens: whole degrees, 1 at once and then 30 a second while held. */
static void fpv_pad_tilt(float dt) {
    static float part;
    static int was;
    int way = g_cam_mode || on_wing() ? 0 : g_cam_tilting;
    if (way != was) part = 1.0f;
    was = way;
    if (!way) return;
    int step = (int)part;
    part += 30.0f * dt - (float)step;
    if (step) fpv_camera_set_uptilt(clampf(roundf(fpv_camera_get_uptilt()) + (float)(way * step), -85.0f, 75.0f));
}

static void camera_zoom_reset(void) {
    g_cam_zoom = g_cam_zoom_to = 1.0f;
    g_bridge.camera_zoom = g_cam_mode ? 1.0f : 0.0f;
}

static void camera_set_grid(int grid) {
    wchar_t text[16];
    if (grid < 0 || grid > 3) return;
    g_bridge.camera_grid = (uint32_t)grid;
    _snwprintf(text, 16, L"%d", grid);
    WritePrivateProfileStringW(L"settings", L"camera_grid", text, g_ini);
}

static void camera_publish(void) {
    g_bridge.camera_mode = (uint32_t)g_cam_mode;
    g_bridge.camera_speed = (uint32_t)g_cam_speed;
}

static void camera_save(void) {
    wchar_t text[16];
    WritePrivateProfileStringW(L"settings", L"camera_mode", g_cam_mode ? L"1" : L"0", g_ini);
    _snwprintf(text, 16, L"%d", g_cam_speed);
    WritePrivateProfileStringW(L"settings", L"camera_speed", text, g_ini);
    g_cam_saved_tilt = fpv_camera_get_level_tilt();
    _snwprintf(text, 16, L"%d", (int)lrintf(g_cam_saved_tilt));
    WritePrivateProfileStringW(L"settings", L"camera_tilt", text, g_ini);
}

static void camera_load(void) {
    g_cam_mode = GetPrivateProfileIntW(L"settings", L"camera_mode", 0, g_ini) == 1;
    wchar_t wide[128];
    GetPrivateProfileStringW(L"settings", L"camera_previous_preset", L"", wide, 128, g_ini);
    WideCharToMultiByte(CP_UTF8, 0, wide, -1, g_cam_prev, sizeof g_cam_prev, NULL, NULL);
    GetPrivateProfileStringW(L"settings", L"camera_previous_name", L"", wide, 128, g_ini);
    WideCharToMultiByte(CP_UTF8, 0, wide, -1, g_cam_prev_shown, sizeof g_cam_prev_shown, NULL, NULL);
    g_cam_speed = (int)GetPrivateProfileIntW(L"settings", L"camera_speed", 1, g_ini);
    if (g_cam_speed < 0 || g_cam_speed > 2) g_cam_speed = 1;
    /* GetPrivateProfileIntW does read a minus sign; the result wraps back through the cast. */
    g_cam_saved_tilt = clampf((float)(int)GetPrivateProfileIntW(L"settings", L"camera_tilt", 0, g_ini), -90.0f, 35.0f);
    g_cam_tilt = g_cam_saved_tilt;
    fpv_camera_set_level_tilt(g_cam_mode, g_cam_saved_tilt);
    g_cam_dial = g_cam_saved_tilt;
    g_pad_triggers = GetPrivateProfileIntW(L"settings", L"pad_triggers_tilt", 1, g_ini) != 0;
    int grid = (int)GetPrivateProfileIntW(L"settings", L"camera_grid", 0, g_ini);
    g_bridge.camera_grid = grid >= 0 && grid <= 3 ? (uint32_t)grid : 0;
    for (int i = 0; i < HOLDS; i++) {
        wchar_t key[32];
        memcpy(g_hold_bind[i], HOLD_FIRST[i], sizeof g_hold_bind[i]);
        _snwprintf(key, 32, L"pad_%ls_kind", HOLD_NAMES[i]);
        if ((int)GetPrivateProfileIntW(L"settings", key, -1, g_ini) >= 0) host_bind_load(HOLD_NAMES[i], g_hold_bind[i]);
    }
    hold_use_binding();
    camera_zoom_reset();
    camera_publish();
}

static void camera_set_mode(int on) {
    on = on != 0;
    if (on == g_cam_mode) return;
    if (!on) camera_save(); /* the tilt, before the dial goes back to the FPV camera */
    if (g_swap_hold) {
        g_swap_hold = 0;
        sync_radio_flags_bridge();
    }
    g_cam_mode = on;
    fpv_camera_set_level_tilt(on, on ? g_cam_saved_tilt : NAN);
    g_cam_tilt = g_cam_dial = g_cam_saved_tilt;
    camera_zoom_reset();
    publish_menu();
    if (!on) camera_release();
    camera_save();
    camera_publish();
    logf_("flight mode: camera %s", on ? "on" : "off");
    camera_quad_keep();
}

static void camera_set_speed(int speed) {
    g_cam_speed = (speed % 3 + 3) % 3;
    camera_save();
    camera_publish();
    logf_("camera mode speed: %s", CAMERA_SPEEDS[g_cam_speed].name);
}

static void camera_step_tilt(float degrees) {
    fpv_camera_set_level_tilt(g_cam_mode, fpv_camera_get_level_tilt() + degrees);
    g_cam_dial = fpv_camera_get_level_tilt();
}

/* From here it is parked like any other: idle sticks, motors off. */
static void hover_end(const char *why) {
    g_hover = 0;
    logf_("hover: ended (%s)", why);
}

/* Once per host pass, before the simulation takes the sticks. `f` is the last frame. */
static void camera_drive(const fpv_frame *f, float dt) {
    int flown = (g_cam_mode || g_swap_hold || g_hover) && g_drone && (!g_parked || g_hover) && !g_rth_state && !g_rth_disarm_hold &&
                !(f->flags & (FPV_DRONE_TURTLE | FPV_DRONE_REPLAY | FPV_DRONE_FAILSAFE)) && finite3(f->velocity) &&
                finite3(f->position) && (f->position[0] != 0.0f || f->position[1] != 0.0f || f->position[2] != 0.0f);
    float stick[4];
    if (g_hover) memset(stick, 0, sizeof stick);
    if (!flown || (!g_hover && !fpv_input_get_pilot_sticks(stick))) {
        if (g_hover) hover_end("it cannot hold");
        if (g_swap_hold) swap_hold_end("something else flies it");
        camera_release();
        return;
    }
    if (f->flags & FPV_DRONE_PAUSED) {
        /* Fresh for the moment the game runs again. */
        if (g_cam_driving) {
            float wait[4] = {0.0f, 0.0f, g_cam.flying ? clampf(g_cam.hover, 0.05f, 0.9f) * 2.0f - 1.0f : -1.0f, 0.0f};
            assist_fly(wait);
        }
        return;
    }
    if (!(dt > 0.0f)) return;
    if (dt > 0.02f) dt = 0.02f;

    const CameraSpeed *s = &CAMERA_SPEEDS[g_cam_speed];
    static const float U0[3] = {0.0f, 0.0f, 1.0f};
    float up[3];
    rotate(f->rotation, U0, up);
    int armed = (f->flags & FPV_DRONE_ARMED) != 0, ground = (f->flags & FPV_DRONE_ON_GROUND) != 0;
    if (g_hover && !armed) {
        hover_end("disarmed");
        camera_release();
        return;
    }
    if (g_swap_hold) {
        if (!armed) {
            swap_hold_end("disarmed");
            return;
        }
        swap_hold_watch(pilot_throttle(stick[2]), dt);
        if (!g_swap_hold) return;
        memset(stick, 0, sizeof stick);
    }
    float want_climb = camera_climb(stick[2]);
    float now = frame_heading(f, g_cam.heading);
    const float *p = f->position, *v = f->velocity;

    if (!g_cam_driving || !armed) {
        int was = g_cam_driving;
        memset(&g_cam, 0, sizeof g_cam);
        g_cam_driving = 1;
        g_cam.heading = now;
        g_cam.hover = 0.25f;
        if (armed && !was) {
            /* Taking over: keep the speed it has and brake or fly on from there. */
            float c = cosf(now), n = sinf(now);
            float thr = g_bridge.throttle;
            g_cam.flying = !ground;
            g_cam.fwd = clampf(v[0] * n + v[1] * c, -s->speed, s->speed);
            g_cam.right = clampf(v[0] * c - v[1] * n, -s->speed, s->speed);
            g_cam.climb = clampf(v[2], -s->climb, s->climb);
            if (!ground && thr > 0.08f) g_cam.hover = clampf(thr, 0.10f, 0.60f);
        }
    }
    g_cam.air_s = ground ? 0.0f : g_cam.air_s + dt;
    g_cam.ground_s = ground && want_climb < -0.05f && fabsf(v[2]) < 1.5f ? g_cam.ground_s + dt : 0.0f;
    if (armed && !g_cam.flying && (want_climb > 0.05f || g_cam.air_s > 0.35f)) {
        g_cam.flying = 1;
        g_cam.hold_xy = g_cam.hold_z = 0;
    }
    /* Told to come down and it touches the floor: landed at once, before it can bounce about.
     * Against a wall, or on something the probes missed, only once it has settled there. */
    if (g_cam.ground_s > (camera_floor(p) < 0.5f ? 0.0f : 0.25f)) {
        g_cam.flying = 0;
        g_cam.fwd = g_cam.right = g_cam.climb = g_cam.lean[0] = g_cam.lean[1] = 0.0f;
    }
    if (!armed || !g_cam.flying) {
        /* Motors idle, throttle low: Betaflight arms and disarms as it always does. */
        float idle[4] = {0.0f, 0.0f, -1.0f, 0.0f};
        g_cam.heading = now;
        g_cam.yaw_rate = 0.0f;
        assist_fly(idle);
        return;
    }

    /* Heading: a smooth target the drone turns after, and the picture follows. */
    float yaw_want = camera_shape(stick[3]) * s->yaw / g_cam_zoom * 0.01745329f; /* as fast across the picture at any zoom */
    g_cam.yaw_rate += (yaw_want - g_cam.yaw_rate) * (1.0f - expf(-dt / 0.18f));
    g_cam.heading = wrap_pi(g_cam.heading + g_cam.yaw_rate * dt);
    float behind = wrap_pi(g_cam.heading - now);
    if (fabsf(behind) > 0.6f) { /* knocked round: go with it */
        behind = clampf(behind, -0.6f, 0.6f);
        g_cam.heading = wrap_pi(now + behind);
    }
    float yaw = camera_stick(2, (g_cam.yaw_rate + 3.5f * behind) * 57.29578f, 0);

    /* Level speed: the target slides toward the stick, faster when braking. */
    float to_fwd = camera_shape(stick[1]) * s->speed, to_right = camera_shape(stick[0]) * s->speed;
    float len = sqrtf(to_fwd * to_fwd + to_right * to_right);
    if (len > s->speed) to_fwd *= s->speed / len, to_right *= s->speed / len;
    float dx = to_fwd - g_cam.fwd, dy = to_right - g_cam.right, d = sqrtf(dx * dx + dy * dy);
    float braking = to_fwd * g_cam.fwd + to_right * g_cam.right <= 0.0f ? 1.6f : 1.0f;
    float step = s->accel * braking * dt, k = d > step ? step / d : 1.0f;
    float c0 = cosf(g_cam.heading), n0 = sinf(g_cam.heading);
    g_cam.fwd += dx * k;
    g_cam.right += dy * k;
    float target[2] = {g_cam.fwd * n0 + g_cam.right * c0, g_cam.fwd * c0 - g_cam.right * n0};
    float push[2] = {d > 1e-4f ? (dx * n0 + dy * c0) * k / dt : 0.0f, d > 1e-4f ? (dx * c0 - dy * n0) * k / dt : 0.0f};
    /* A turn at speed bends the path: lean into it. */
    push[0] += g_cam.yaw_rate * target[1];
    push[1] -= g_cam.yaw_rate * target[0];

    if (len > 0.0f || g_cam.fwd * g_cam.fwd + g_cam.right * g_cam.right > 0.0004f) {
        g_cam.hold_xy = 0;
    } else {
        float speed2 = v[0] * v[0] + v[1] * v[1];
        if (!g_cam.hold_xy && speed2 < 0.36f) {
            g_cam.hold_xy = 1;
            g_cam.hold[0] = p[0];
            g_cam.hold[1] = p[1];
        }
        if (g_cam.hold_xy) {
            float hx = g_cam.hold[0] - p[0], hy = g_cam.hold[1] - p[1];
            if (hx * hx + hy * hy > 25.0f) g_cam.hold_xy = 0; /* carried off: settle where it is */
            else {
                target[0] = clampf(1.2f * hx, -2.0f, 2.0f);
                target[1] = clampf(1.2f * hy, -2.0f, 2.0f);
            }
        }
    }
    /* Countering the wind may lean it further than its own speed does. */
    float limit = fminf(CAMERA_STEEPEST, g_angle_limit);
    float most = CAMERA_G * tanf(fminf(s->tilt, limit) * 0.01745329f) + sqrtf(g_cam.lean[0] * g_cam.lean[0] + g_cam.lean[1] * g_cam.lean[1]);
    most = fminf(most, CAMERA_G * tanf(limit * 0.01745329f));
    float err[2] = {target[0] - v[0], target[1] - v[1]}, want[2];
    for (int i = 0; i < 2; i++) want[i] = push[i] + 2.8f * err[i] + g_cam.lean[i] + g_cam.drag * target[i];
    float size = sqrtf(want[0] * want[0] + want[1] * want[1]);
    if (size > most) want[0] *= most / size, want[1] *= most / size;
    /* What is still missing is drag along the way it flies and wind otherwise. Kept apart, so
     * stopping does not leave it leaning against drag that is gone. Learned only while the lean
     * is not already as steep as it may be. */
    float going = sqrtf(target[0] * target[0] + target[1] * target[1]), along = 0.0f;
    if (going > 2.5f) {
        along = (err[0] * target[0] + err[1] * target[1]) / going;
        float next = clampf(g_cam.drag + 0.9f * along / going * dt, 0.0f, 3.0f);
        if (size <= most || next < g_cam.drag) g_cam.drag = next;
    }
    for (int i = 0; i < 2; i++) {
        float next = clampf(g_cam.lean[i] + 1.6f * (err[i] - (going > 2.5f ? along * target[i] / going : 0.0f)) * dt, -most, most);
        if (size <= most || fabsf(next) < fabsf(g_cam.lean[i])) g_cam.lean[i] = next;
    }
    /* Lean angles in the frame the drone faces now. */
    float c = cosf(now), n = sinf(now);
    float pitch = atanf((want[0] * n + want[1] * c) / CAMERA_G);
    float roll = atanf((want[0] * c - want[1] * n) * cosf(pitch) / CAMERA_G);

    /* Height. */
    float climb_want = want_climb * s->climb;
    if (climb_want < 0.0f) {
        float floor_m = camera_floor(p);
        if (floor_m < 4.0f) climb_want = fmaxf(climb_want, -fmaxf(0.5f, floor_m * 0.8f)); /* land softly */
    }
    float climb_step = (climb_want == 0.0f ? 1.6f : 1.0f) * s->accel * dt;
    float before = g_cam.climb;
    g_cam.climb = toward(g_cam.climb, climb_want, climb_step);
    float rise = g_cam.climb, rise_push = (g_cam.climb - before) / dt;
    if (climb_want != 0.0f || g_cam.climb != 0.0f) {
        g_cam.hold_z = 0;
    } else {
        if (!g_cam.hold_z && fabsf(v[2]) < 0.4f) {
            g_cam.hold_z = 1;
            g_cam.hold[2] = p[2];
        }
        if (g_cam.hold_z) {
            float hz = g_cam.hold[2] - p[2];
            if (fabsf(hz) > 4.0f) g_cam.hold_z = 0;
            else rise = clampf(1.4f * hz, -1.5f, 1.5f);
        }
    }
    float climb_err = rise - v[2];
    g_cam.hover = clampf(g_cam.hover * (1.0f + 0.9f * clampf(climb_err, -1.5f, 1.5f) * dt), 0.04f, 0.90f);
    float upright = fmaxf(up[2], 0.45f);
    /* Thrust grows faster than the throttle, about 1.7 g for doubling it around hover. */
    float thr = g_cam.hover / upright * (1.0f + (rise_push + 4.0f * climb_err) / (1.7f * CAMERA_G));
    if (up[2] < 0.2f) thr = 0.08f; /* tumbling: let Angle mode right it before pushing */

    float out[4] = {camera_stick(0, roll * 57.29578f / g_angle_limit, 1), camera_stick(1, pitch * 57.29578f / g_angle_limit, 1),
                    clampf(thr, 0.03f, 0.97f) * 2.0f - 1.0f, yaw};
    assist_fly(out);
}

/* The levelled picture: the lens where it is on the drone, looking along the smooth heading. */
static void camera_level(fpv_camera *cam, const fpv_frame *f, float dt) {
    static float shown;
    static int showing;
    if (!g_cam_mode) {
        showing = 0;
        return;
    }
    float heading = g_cam_driving && g_cam.flying ? g_cam.heading : frame_heading(f, shown);
    /* On the ground, coming home and in turtle mode the heading is the drone's own: ease into it. */
    if (!showing) shown = heading;
    else if (g_cam_driving && g_cam.flying) shown = wrap_pi(shown + wrap_pi(heading - shown) * (1.0f - expf(-dt / 0.03f)));
    else shown = wrap_pi(shown + wrap_pi(heading - shown) * (1.0f - expf(-dt / 0.20f)));
    showing = 1;

    /* Zoom: the same ratio every moment, 1x to 10x in 2.5 s, easing in and out. */
    if (g_cam_zooming) g_cam_zoom_to = clampf(g_cam_zoom_to * expf((g_cam_zooming > 0 ? 0.92f : -0.92f) * dt), 1.0f, CAMERA_ZOOM_MOST);
    g_cam_zoom *= powf(g_cam_zoom_to / g_cam_zoom, 1.0f - expf(-dt / 0.12f));
    if (fabsf(g_cam_zoom - g_cam_zoom_to) < 0.001f) g_cam_zoom = g_cam_zoom_to;
    g_bridge.camera_zoom = g_cam_zoom;
    if (g_cam_zoom > 1.0f) cam->fov_y_degrees = 2.0f * atanf(tanf(cam->fov_y_degrees * 0.5f * 0.01745329f) / g_cam_zoom) * 57.29578f;

    /* A scrolling gimbal dial slows down with it; a slider says where the lens points. */
    float dialled = fpv_camera_get_level_tilt() - g_cam_dial;
    if (dialled != 0.0f && g_cam_zoom > 1.0f && !g_bridge.gimbal_analog) fpv_camera_set_level_tilt(1, g_cam_dial + dialled / g_cam_zoom);
    g_cam_dial = fpv_camera_get_level_tilt();

    static int was_held;
    int held = g_cam_tilting;
    if (held) {
        /* Page Up and Down, a bound control or the pad's triggers, held: 30 degrees a second at 1x. */
        camera_step_tilt((held > 0 ? 30.0f : -30.0f) / g_cam_zoom * dt);
    } else if (was_held) {
        camera_save();
    }
    was_held = held != 0;
    float to = fpv_camera_get_level_tilt();
    g_cam_tilt += (to - g_cam_tilt) * (1.0f - expf(-dt / 0.12f));

    float sh = sinf(shown), ch = cosf(shown), st = sinf(g_cam_tilt * 0.01745329f), ct = cosf(g_cam_tilt * 0.01745329f);
    cam->forward[0] = sh * ct;
    cam->forward[1] = ch * ct;
    cam->forward[2] = st;
    cam->right[0] = ch;
    cam->right[1] = -sh;
    cam->right[2] = 0.0f;
    cam->up[0] = -sh * st;
    cam->up[1] = -ch * st;
    cam->up[2] = ct;
}
