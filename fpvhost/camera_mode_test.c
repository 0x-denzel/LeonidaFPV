/* Offline test of camera mode: flies every quad (or the ones named on the command line) on
 * libfpv's manual clock through take-off, hover, a fast run, braking, turning, wind and landing,
 * and checks that it stays put and the picture stays level. Build like rates_test.c; -v prints
 * the numbers. Runs much faster than real time and leaves a private profile folder behind. */
#include "libfpv.h"

static float hands[4]; /* roll, pitch, climb, yaw */
static int test_sticks(float out[4]) {
    __builtin_memcpy(out, hands, sizeof hands);
    return 1;
}
#define fpv_input_get_pilot_sticks test_sticks
static int pilot_mode = -1; /* the source and switch the host is told, -1: the real ones */
static int test_mode(void) { return pilot_mode >= 0 ? pilot_mode : (fpv_input_get_pilot_mode)(); }
#define fpv_input_get_pilot_mode test_mode
#include "fpvhost.c"

static int verbose, failures;
static const char *quad;
static fpv_frame frame;
static fpv_camera view;
static float worst_tilt, top_speed, top_lean, camera_jerk;

#define EXPECT(c, ...)                                             \
    do {                                                           \
        if (!(c)) {                                                \
            printf("FAIL %s, %s: ", quad, CAMERA_SPEEDS[g_cam_speed].name); \
            printf(__VA_ARGS__);                                   \
            puts("");                                              \
            failures++;                                            \
        }                                                          \
    } while (0)

static void fly(float seconds) {
    static float last_turn;
    worst_tilt = top_speed = top_lean = camera_jerk = 0.0f;
    float before = atan2f(view.forward[0], view.forward[1]);
    last_turn = NAN;
    for (int i = 0, n = (int)(seconds * 1000.0f); i < n; i++) {
        advance_world(qpc_us());
        static const float idle[1] = {0.0f};
        if (g_parked && !g_hover) fpv_input_set_channels(idle, 0);
        pad_watch();
        if (g_rth_state) rth_poll_and_drive(&frame, 0.001f);
        if (!water_drive(&frame, 0.001f)) camera_drive(&frame, 0.001f);
        if (fpv_step(0.001f) != FPV_OK || fpv_drone_tick(g_drone, 0.001f, &frame) != FPV_OK) {
            printf("FAIL %s: the simulation stopped: %s\n", quad, fpv_last_error());
            exit(1);
        }
        g_bridge.flags = frame.flags;
        apply_water(&frame, 0.001f);
        view = frame.camera;
        camera_level(&view, &frame, 0.001f);
        static const float U0[3] = {0.0f, 0.0f, 1.0f};
        float up[3];
        rotate(frame.rotation, U0, up);
        worst_tilt = fmaxf(worst_tilt, fabsf(view.right[2]));
        top_lean = fmaxf(top_lean, acosf(clampf(up[2], -1.0f, 1.0f)) * 57.29578f);
        top_speed = fmaxf(top_speed, sqrtf(frame.velocity[0] * frame.velocity[0] + frame.velocity[1] * frame.velocity[1]));
        float now = atan2f(view.forward[0], view.forward[1]), turn = wrap_pi(now - before) * 1000.0f;
        if (isfinite(last_turn)) camera_jerk = fmaxf(camera_jerk, fabsf(turn - last_turn));
        last_turn = turn;
        before = now;
    }
}

static void stick(float roll, float pitch, float climb, float yaw) {
    hands[0] = roll, hands[1] = pitch, hands[2] = climb, hands[3] = yaw;
}

static void enter(void) {
    fpv_input_key(FPV_KEY_ENTER, 1);
    fly(0.05f);
    fpv_input_key(FPV_KEY_ENTER, 0);
}

/* The furthest it strays from where it is now, level and in height. */
static void stray(float seconds, float *level, float *height) {
    float at[3];
    memcpy(at, frame.position, sizeof at);
    *level = *height = 0.0f;
    for (float t = 0.0f; t < seconds; t += 0.02f) {
        fly(0.02f);
        float dx = frame.position[0] - at[0], dy = frame.position[1] - at[1];
        *level = fmaxf(*level, sqrtf(dx * dx + dy * dy));
        *height = fmaxf(*height, fabsf(frame.position[2] - at[2]));
    }
}

static void flight(int speed) {
    const CameraSpeed *s = &CAMERA_SPEEDS[speed];
    float level, height, stop, t;
    camera_set_speed(speed);
    fpv_wind_set(NULL);
    fpv_drone_desc desc;
    fpv_drone_desc_defaults(&desc);
    desc.preset = quad;
    desc.position[2] = 0.15f;
    if (fpv_drone_create(&desc, &g_drone) != FPV_OK) {
        printf("FAIL %s: %s\n", quad, fpv_last_error());
        failures++;
        return;
    }
    memset(&frame, 0, sizeof frame);
    frame.struct_size = sizeof frame;
    stick(0, 0, 0, 0);
    fly(2.5f);
    refresh_live_rates(1);
    enter();
    fly(1.0f);
    EXPECT(frame.flags & FPV_DRONE_ARMED, "did not arm: %s", frame.arming_disable_text);
    EXPECT(frame.position[2] < 0.3f, "left the ground by itself (%.2f m)", frame.position[2]);

    stick(0, 0, 1, 0);
    fly(3.0f);
    float rate = frame.velocity[2];
    EXPECT(rate > s->climb * 0.7f && rate < s->climb * 1.3f, "climbs at %.1f m/s, want %.1f", rate, s->climb);
    stick(0, 0, 0, 0);
    fly(3.0f);
    stray(5.0f, &level, &height);
    EXPECT(level < 0.4f && height < 0.4f, "hover strays %.2f m level, %.2f m in height", level, height);
    if (verbose) printf("%s %s: climb %.1f, hover strays %.2f/%.2f", quad, s->name, rate, level, height);

    float z = frame.position[2];
    stick(0, 1, 0, 0);
    fly(speed == 2 ? 6.0f : 5.0f);
    float fast = frame.velocity[1], sideways = fabsf(frame.velocity[0]), lean = top_lean;
    /* A quad with more drag than its lean can beat is as fast as it gets. */
    EXPECT((fast > s->speed * 0.85f || lean > fminf(s->tilt, g_angle_limit) - 2.0f) && fast < s->speed * 1.1f, "flies %.1f m/s, want %.1f", fast, s->speed);
    EXPECT(sideways < 0.8f, "drifts sideways at %.1f m/s", sideways);
    EXPECT(fabsf(frame.position[2] - z) < 1.5f, "height changed %.1f m in the run", frame.position[2] - z);
    EXPECT(worst_tilt < 0.001f, "the picture tilts (%.3f)", worst_tilt);
    stick(0, 0, 0, 0);
    float from = frame.position[1];
    for (t = 0.0f; t < 8.0f && (t < 0.2f || fabsf(frame.velocity[1]) > 0.3f); t += 0.02f) fly(0.02f);
    stop = frame.position[1] - from;
    EXPECT(t < 5.0f, "takes %.1f s to stop", t);
    fly(3.0f);
    stray(3.0f, &level, &height);
    EXPECT(level < 0.5f && height < 0.5f, "after braking strays %.2f m, %.2f m", level, height);
    if (verbose) printf("; run %.1f m/s lean %.0f, stops in %.1f s %.1f m, then %.2f/%.2f", fast, lean, t, stop, level, height);

    /* Sideways and turning together, then a pure turn on the spot. */
    stick(0.6f, 0, 0, 0.4f);
    fly(3.0f);
    EXPECT(worst_tilt < 0.001f, "the picture tilts in a turn (%.3f)", worst_tilt);
    EXPECT(camera_jerk < 0.2f, "the picture jerks in a turn (%.3f rad/s in 1 ms)", camera_jerk);
    stick(0, 0, 0, 0);
    fly(4.0f);
    float before = atan2f(view.forward[0], view.forward[1]);
    stick(0, 0, 0, 1);
    fly(1.0f);
    float turned = wrap_pi(atan2f(view.forward[0], view.forward[1]) - before) * 57.29578f;
    EXPECT(turned > s->yaw * 0.6f && turned < s->yaw * 1.1f, "turned %.0f degrees in 1 s, want about %.0f", turned, s->yaw);
    stick(0, 0, 0, 0);
    fly(2.0f);

    /* Zoomed in: the angle fits the number, and it turns and tilts that much slower. */
    float wide = frame.camera.fov_y_degrees;
    EXPECT(fabsf(view.fov_y_degrees - wide) < 0.01f, "at 1x the view is %.1f, want %.1f", view.fov_y_degrees, wide);
    g_cam_zooming = 1;
    fly(1.0f);
    EXPECT(g_cam_zoom > 1.8f && g_cam_zoom < 3.2f, "%.2fx after a second", g_cam_zoom);
    fly(3.0f);
    g_cam_zooming = 0;
    fly(1.0f);
    EXPECT(g_cam_zoom == 10.0f && g_bridge.camera_zoom == 10.0f, "the longest zoom is %.3f", g_cam_zoom);
    float magnified = tanf(wide * 0.5f * 0.01745329f) / tanf(view.fov_y_degrees * 0.5f * 0.01745329f);
    EXPECT(fabsf(magnified - 10.0f) < 0.05f, "10x magnifies %.2f times", magnified);
    before = atan2f(view.forward[0], view.forward[1]);
    float tilt = fpv_camera_get_level_tilt();
    stick(0, 0, 0, 1);
    g_cam_tilting = 1;
    fly(1.0f);
    g_cam_tilting = 0;
    turned = wrap_pi(atan2f(view.forward[0], view.forward[1]) - before) * 57.29578f;
    EXPECT(turned > s->yaw * 0.05f && turned < s->yaw * 0.12f, "at 10x turned %.1f degrees in 1 s, want about %.1f", turned, s->yaw * 0.1f);
    EXPECT(fabsf(fpv_camera_get_level_tilt() - tilt - 3.0f) < 0.2f, "at 10x tilted %.1f degrees in 1 s, want 3", fpv_camera_get_level_tilt() - tilt);
    camera_step_tilt(tilt - fpv_camera_get_level_tilt());
    stick(0, 0, 0, 0);
    g_cam_zooming = -1;
    fly(4.0f);
    g_cam_zooming = 0;
    EXPECT(g_cam_zoom == 1.0f, "zoomed out to %.3f", g_cam_zoom);
    g_cam_zoom = g_cam_zoom_to = 4.0f; /* left zoomed in: leaving the mode below resets it */

    /* Wind comes up: carried a little, then it holds against it. Whoops cannot fly into much. */
    int light = strstr(quad, "65") || strstr(quad, "75");
    fpv_wind wind;
    fpv_wind_defaults(&wind);
    wind.velocity[0] = light ? 2.5f : 6.0f;
    fpv_wind_set(&wind);
    fly(8.0f);
    stray(4.0f, &level, &height);
    EXPECT(level < 1.2f && height < 0.6f, "strays %.2f m, %.2f m in %.1f m/s of wind", level, height, wind.velocity[0]);
    if (verbose) printf("; turned %.0f; wind %.2f/%.2f", turned, level, height);
    fpv_wind_set(NULL);
    fly(3.0f);

    /* Out of camera mode and back in flight: neither may drop or throw it. */
    camera_set_mode(0);
    EXPECT(!g_cam_driving && !g_bridge.camera_mode, "still driving after camera mode went off");
    EXPECT(g_cam_zoom == 1.0f && g_bridge.camera_zoom == 0.0f, "still zoomed %.1fx after camera mode went off", g_cam_zoom);
    fly(0.1f);
    camera_set_mode(1);
    float back = frame.position[2];
    fly(2.0f);
    EXPECT(g_cam_driving && fabsf(frame.position[2] - back) < 1.5f, "coming back lost %.1f m", back - frame.position[2]);

    /* Down until it lies on the ground. */
    stick(0, 0, -1, 0);
    float touch = 0.0f;
    for (t = 0.0f; t < 40.0f && g_cam.flying; t += 0.01f) {
        touch = frame.velocity[2];
        fly(0.01f);
    }
    EXPECT(!g_cam.flying, "did not land in 40 s (%.1f m up)", frame.position[2]);
    fly(1.5f);
    EXPECT(frame.position[2] < 0.4f && fabsf(frame.velocity[2]) < 0.3f, "not at rest after landing (%.2f m)", frame.position[2]);
    stick(0, 0, 0, 0);
    enter();
    fly(0.5f);
    EXPECT(!(frame.flags & FPV_DRONE_ARMED), "did not disarm on the ground");
    if (verbose) printf("; landed in %.0f s, last %.2f m/s\n", t, touch);
    camera_release();
    fpv_drone_delete(g_drone);
    g_drone = NULL;
}

/* What a swap in the air does to the flight over the next seconds. */
static void after_swap(const char *what, const char *want, float seconds, float room) {
    float low = 0.0f, high = 0.0f, lean = 0.0f, z = frame.position[2];
    char now[128] = "";
    current_preset(now, sizeof now);
    EXPECT(!strcmp(now, want), "%s: the drone is \"%s\", want \"%s\"", what, now, want);
    for (float t = 0.0f; t < seconds; t += 0.02f) {
        fly(0.02f);
        if (!(frame.flags & FPV_DRONE_ARMED)) {
            EXPECT(0, "%s: disarmed after %.2f s (%s)", what, t, frame.arming_disable_text);
            return;
        }
        low = fminf(low, frame.position[2] - z);
        high = fmaxf(high, frame.position[2] - z);
        lean = fmaxf(lean, top_lean);
    }
    printf("%s: height %.2f to +%.2f m, leans up to %.0f degrees, %.2f m/s at the end, hover %.2f\n", what, low, high, lean,
           sqrtf(dot3(frame.velocity, frame.velocity)), g_cam.hover);
    EXPECT(low > -room && high < room, "%s: height changed %.2f to +%.2f m", what, low, high);
    EXPECT(lean < 60.0f, "%s: leaned %.0f degrees", what, lean);
}

/* F2 in the air and back: it waits where it was, whatever the sticks do meanwhile. */
static void hovers(const char *own) {
    float level, height;
    int before = failures;
    quad = own;
    pilot_mode = FPV_INPUT_SOURCE_GAMEPAD << 1;
    g_opt[O_WAR_MODE] = 1;
    for (int cam = 0; cam < 2; cam++) {
        camera_set_mode(1);
        camera_set_speed(1);
        fpv_drone_desc desc;
        fpv_drone_desc_defaults(&desc);
        desc.preset = own;
        desc.position[2] = 0.15f;
        if (fpv_drone_create(&desc, &g_drone) != FPV_OK) {
            EXPECT(0, "%s", fpv_last_error());
            return;
        }
        memset(&frame, 0, sizeof frame);
        frame.struct_size = sizeof frame;
        note_preset_switched(NULL);
        stick(0, 0, 0, 0);
        fly(2.5f);
        enter();
        stick(0, 0, 1, 0);
        fly(5.0f);
        stick(0, 1, 0, 0);
        fly(3.0f);
        if (!cam) camera_set_mode(0);
        fly(0.02f);
        float z = frame.position[2];
        InterlockedExchange(&g_bridge.state, STATE_FLYING);
        park();
        EXPECT(g_parked && g_hover, "F2 in the air does not hover");
        stick(1, -1, -1, 1); /* the character walks about */
        fly(6.0f);
        EXPECT(g_hover && (frame.flags & FPV_DRONE_ARMED), "disarmed while hovering");
        EXPECT(fabsf(frame.position[2] - z) < 1.5f, "height changed %.2f m after F2", frame.position[2] - z);
        stray(5.0f, &level, &height);
        EXPECT(level < 0.5f && height < 0.5f, "hovering it strays %.2f m, %.2f m", level, height);
        printf("%s, %s: after F2 height %+.2f m, then strays %.2f/%.2f m", own, cam ? "camera mode" : "FPV", frame.position[2] - z, level, height);
        z = frame.position[2];
        stick(0, 0, cam ? 0 : -1, 0);
        resume();
        EXPECT(!g_parked && !g_hover && (cam || g_swap_hold), "flying on does not hold it");
        fly(3.0f);
        EXPECT((frame.flags & FPV_DRONE_ARMED) && fabsf(frame.position[2] - z) < 1.0f, "flying on moved it %.2f m", frame.position[2] - z);
        printf(", flying on %+.2f m\n", frame.position[2] - z);
        park();
        fly(1.0f);
        hover_end("test");
        fly(6.0f);
        EXPECT(!(frame.flags & FPV_DRONE_ARMED) && frame.position[2] < 1.0f, "ended, it is still up at %.1f m", frame.position[2]);
        resume();
        enter(); /* the arm key toggles: off for the next one */
        g_swap_hold = 0;
        camera_release();
        fpv_input_clear_channels();
        fpv_input_clear_assist();
        fpv_drone_delete(g_drone);
        g_drone = NULL;
        g_bridge.flags = 0;
    }
    pilot_mode = -1;
    if (failures == before) puts("hover ok");
}

/* Camera mode on and off in the air: the Mavic and the own quad change places while flying. */
static void swaps(const char *own, int source) {
    char mine[128];
    float level, height;
    int before = failures;
    quad = own;
    printf("-- %s, %s\n", own, source == FPV_INPUT_SOURCE_GAMEPAD ? "gamepad" : "radio");
    pilot_mode = source << 1;
    g_opt[O_WAR_MODE] = 1; /* camera mode leaves the quad alone */
    camera_set_mode(1);
    camera_set_speed(1);
    fpv_drone_desc desc;
    fpv_drone_desc_defaults(&desc);
    desc.preset = own;
    desc.position[2] = 0.15f;
    if (fpv_drone_create(&desc, &g_drone) != FPV_OK) {
        EXPECT(0, "%s", fpv_last_error());
        return;
    }
    memset(&frame, 0, sizeof frame);
    frame.struct_size = sizeof frame;
    note_preset_switched(NULL);
    current_preset(mine, sizeof mine);
    stick(0, 0, 0, 0);
    fly(2.5f);
    enter();
    stick(0, 0, 1, 0);
    fly(8.0f);
    stick(0, 1, 0, 0);
    fly(3.0f);
    /* To the Mavic at speed. */
    g_opt[O_WAR_MODE] = 0;
    g_preset_picked = 0;
    camera_quad_keep();
    stick(0, 0, 0, 0);
    after_swap("to the Mavic", MAVIC_PRESET, 6.0f, 1.5f);
    stray(3.0f, &level, &height);
    EXPECT(level < 0.5f && height < 0.5f, "on the Mavic it strays %.2f m, %.2f m", level, height);
    /* Back to the own quad with the throttle right down, from a run. */
    stick(0, 1, 0, 0);
    fly(3.0f);
    stick(0, 0, -1, 0);
    camera_set_mode(0);
    EXPECT(g_swap_hold && !g_cam_prev[0], "nothing holds the own quad");
    after_swap("back to the own", mine, 6.0f, 1.5f);
    EXPECT(g_swap_hold == 1, "with the throttle down the hold says %d", g_swap_hold);
    stray(3.0f, &level, &height);
    EXPECT(level < 0.5f && height < 0.5f, "held it strays %.2f m, %.2f m", level, height);
    /* Again into camera mode and out with the throttle high. */
    stick(0, 0, 0, 0);
    camera_set_mode(1);
    EXPECT(!g_swap_hold, "camera mode left the hold on");
    after_swap("to the Mavic again", MAVIC_PRESET, 4.0f, 1.5f);
    stick(0, 0, 0.9f, 0);
    set_flight_mode(1);
    after_swap("back in Acro, throttle high", mine, 4.0f, 1.5f);
    EXPECT(g_swap_hold == 2 && g_swap_after >= 0, "with the throttle high the hold says %d, mode after %d", g_swap_hold, g_swap_after);
    for (float s = 0.9f; s > -1.0f && g_swap_hold; s -= 0.01f) {
        stick(0, 0, s, 0);
        fly(0.02f);
    }
    float at = pilot_throttle(hands[2]);
    printf("the pilot takes over at %.0f%% throttle\n", at * 100.0f);
    EXPECT(!g_swap_hold && !g_cam_driving && at > 0.05f && at < 0.7f, "the hold did not end (throttle %.2f)", at);
    EXPECT(frame.flags & FPV_DRONE_ARMED, "disarmed at the hand over");
    if (failures == before) puts("swaps ok");
    enter(); /* the arm key toggles: off for the next one */
    fpv_input_clear_assist();
    fpv_drone_delete(g_drone);
    g_drone = NULL;
    g_bridge.flags = 0;
    pilot_mode = -1;
}

/* Into the water: the DJI drones and the wings sink and come back flying, any other quad flies on. */
static void waters(const char *own) {
    static const char *HOW[] = {"gently", "fast", "disarmed while it sinks", "F2 while it sinks", "the mod's place", "disarmed in the air",
                                "an empty pack", "F2 while disarmed", "no water damage"};
    int before = failures, wing = is_wing_preset(own);
    quad = own;
    pilot_mode = FPV_INPUT_SOURCE_GAMEPAD << 1;
    for (int how = 0; how < 9; how++) {
        int mavic = !strcmp(own, MAVIC_PRESET);
        if (wing && how == 2) continue; /* the host has its switches meanwhile: the arm key is not heard */
        g_opt[O_WAR_MODE] = 1;
        camera_set_mode(!wing);
        camera_set_speed(how == 1 ? 2 : 1);
        g_bridge.water_damage = how != 8;
        fpv_drone_desc desc;
        fpv_drone_desc_defaults(&desc);
        desc.preset = own;
        desc.position[2] = 0.15f;
        if (fpv_drone_create(&desc, &g_drone) != FPV_OK) {
            EXPECT(0, "%s", fpv_last_error());
            return;
        }
        memset(&frame, 0, sizeof frame);
        frame.struct_size = sizeof frame;
        note_preset_switched(NULL);
        int dies = how != 8 && water_kills() >= 0;
        stick(0, 0, 0, 0);
        float low[4] = {0.0f, 0.0f, -1.0f, 0.0f}, full[4] = {0.0f, 0.0f, 0.4f, 0.0f}, dive[4] = {0.0f, how == 1 ? 0.35f : 0.12f, -1.0f, 0.0f};
        if (wing) {
            fpv_input_set_assist(low);
            fly(0.5f);
            fpv_input_set_assist(low);
            enter();
            fly(0.2f);
            fpv_input_set_assist(full);
            fly(0.4f);
            EXPECT(frame.flags & FPV_DRONE_WING_AIRBORNE, "%s: the wing did not launch", HOW[how]);
        } else {
            fly(2.5f);
            enter();
            stick(0, 0, 1, 0);
            fly(8.0f);
            if (how == 1 && !mavic) camera_set_mode(0), camera_set_mode(1);
        }
        InterlockedExchange(&g_bridge.state, STATE_FLYING);
        /* The ground goes far down and the water is just below. */
        g_base[0].point[2] = -60.0f;
        g_water = frame.position[2] - (wing ? 1.0f : 4.0f);
        g_has_water = 1;
        LONG splashes = g_bridge.splash_seq;
        /* The mod may find the water only once the drone is in it. */
        int late = how == 0 && !wing;
        if (late) g_has_water = 0;
        stick(0, how == 1 ? 1 : 0, -1, 0);
        if (how == 5 || how == 7) enter();
        for (float t = 0.0f; t < 20.0f && g_bridge.splash_seq == splashes; t += 0.01f) {
            if (wing) fpv_input_set_assist(dive);
            if (late && frame.position[2] < g_water - 0.05f) g_has_water = 1;
            fly(0.01f);
        }
        EXPECT(g_bridge.splash_seq == splashes + 1, "%s: no splash (%.1f m over the water)", HOW[how], frame.position[2] - g_water);
        float speed = sqrtf(dot3(g_bridge.splash_velocity, g_bridge.splash_velocity));
        printf("%s, %s: splash at %.1f m/s, kind %u", own, HOW[how], speed, g_bridge.splash_kind);
        if (!dies) {
            EXPECT(!g_water_state, "%s: it sinks", HOW[how]);
            if (!wing && how != 5 && how != 7) {
                stick(0, 0, 1, 0);
                fly(5.0f);
                EXPECT((frame.flags & FPV_DRONE_ARMED) && frame.position[2] > g_water, "%s: it did not fly out", HOW[how]);
            }
        } else {
            int off = how == 2 || how == 5 || how == 7;
            EXPECT(g_water_state == WATER_SINKS, "%s: it does not sink", HOW[how]);
            float want = g_water + (wing ? WATER_BACK_UP_WING : WATER_BACK_UP);
            if (how == 4) {
                float place[3] = {3.0f, 4.0f, g_water + 7.0f};
                water_place(place);
                want = place[2];
            }
            if (how == 6) g_water_flat = 1;
            stick(1, 1, 1, 1); /* dead: the sticks do nothing */
            fly(1.0f);
            printf(", %.1f m down", g_water - frame.position[2]);
            EXPECT(frame.position[2] < g_water && frame.position[2] > g_water - 8.0f, "%s: %.1f m down after a second", HOW[how], g_water - frame.position[2]);
            if (how == 2) enter();
            if (how == 3 || how == 7) {
                park();
                EXPECT(g_parked && g_hover == (how == 3 && !wing), "%s: hover %d", HOW[how], g_hover);
            }
            stick(0, 0, 0, 0);
            fly(1.5f);
            if (how == 7 || (how == 3 && wing)) {
                fly(3.0f);
                EXPECT(g_water_state == WATER_HELD && fabsf(frame.position[2] - want) < 0.6f, "%s: parked %.2f m off", HOW[how], frame.position[2] - want);
                resume();
                fly(0.2f);
            }
            if (off) {
                fly(3.0f);
                EXPECT(g_water_state == WATER_HELD && !(frame.flags & FPV_DRONE_ARMED), "%s: not held disarmed (state %d)", HOW[how], g_water_state);
                EXPECT(fabsf(frame.position[2] - want) < 0.6f, "%s: held %.2f m off", HOW[how], frame.position[2] - want);
                enter();
                fly(1.0f);
            }
            if (wing) {
                fly(1.5f);
                printf(", back %+.1f m off at %.0f km/h", frame.position[2] - want, frame.speed_kmh);
                EXPECT(!g_water_state && (frame.flags & FPV_DRONE_WING_AIRBORNE) && (frame.flags & FPV_DRONE_ARMED), "%s: the wing does not fly again (state %d, flags %x)", HOW[how], g_water_state, frame.flags);
                EXPECT(frame.speed_kmh > 30.0f && frame.position[2] > want - 6.0f, "%s: %.0f km/h, %.1f m off", HOW[how], frame.speed_kmh, frame.position[2] - want);
            } else {
                EXPECT(!g_water_state && (frame.flags & FPV_DRONE_ARMED), "%s: not flying again (state %d, %s)", HOW[how], g_water_state, frame.arming_disable_text);
                fly(3.0f);
                float level, height;
                stray(3.0f, &level, &height);
                printf(", back %+.2f m off, strays %.2f/%.2f", frame.position[2] - want, level, height);
                EXPECT(fabsf(frame.position[2] - want) < 1.5f && level < 0.5f && height < 0.5f, "%s: %.2f m off, strays %.2f m, %.2f m", HOW[how], frame.position[2] - want, level, height);
            }
            EXPECT(g_bridge.splash_seq == splashes + 1, "%s: it splashed again", HOW[how]);
            if (how == 3 && !wing) resume();
        }
        puts("");
        g_has_water = 0;
        water_clear();
        if (frame.flags & FPV_DRONE_ARMED) enter(); /* the arm key toggles: off for the next one */
        camera_release();
        fpv_input_clear_channels();
        fpv_input_clear_assist();
        fpv_drone_delete(g_drone);
        g_drone = NULL;
        g_bridge.flags = 0;
        g_base[0].point[2] = 0.0f;
    }
    pilot_mode = -1;
    if (failures == before) puts("water ok");
}

/* Return home from under a bridge: out from under it, up, and home. Then with a wall in the way, then from
 * between the beams right under the deck, closed on every side but below, and with a beam below it too. */
static void roofs(const char *own) {
    int before = failures;
    quad = own;
    for (int wall = 0; wall < 4; wall++) {
        static const char *const WHERE[4] = {"deck", "a wall too", "between beams", "between beams, one below"};
        g_opt[O_WAR_MODE] = 1;
        camera_set_mode(1);
        camera_set_speed(1);
        fpv_drone_desc desc;
        fpv_drone_desc_defaults(&desc);
        desc.preset = own;
        desc.position[2] = 0.15f;
        if (fpv_drone_create(&desc, &g_drone) != FPV_OK) {
            EXPECT(0, "%s", fpv_last_error());
            return;
        }
        memset(&frame, 0, sizeof frame);
        frame.struct_size = sizeof frame;
        stick(0, 0, 0, 0);
        fly(2.5f);
        enter();
        stick(0, 0, 1, 0);
        fly(2.0f);
        stick(0, 0, 0, 0);
        fly(1.5f);
        if (wall >= 2) { /* in from the far side, then up */
            stick(0, 1, 0, 0);
            fly(4.0f);
            stick(0, 0, 0, 0);
            fly(1.5f);
            stick(0, 0, 1, 0);
            fly(1.5f);
            stick(0, 0, 0, 0);
            fly(1.5f);
        }
        const float *in = frame.position;
        float deck = in[2] + (wall >= 2 ? 0.6f : 5.0f);
        g_base[1] = (WorldPlane){.point = {0, 0, deck}, .normal = {0, 0, -1}, .radius = 14.0f};
        g_base[2] = (WorldPlane){.point = {0, 6, deck - 5.0f}, .normal = {0, -1, 0}, .radius = 9.0f};
        g_base_count = wall ? 3 : 2;
        if (wall >= 2) {
            g_base[1] = (WorldPlane){.point = {in[0], in[1], deck}, .normal = {0, 0, -1}, .radius = 9.0f};
            for (int k = 0; k < 4; k++) {
                float x = sinf(k * 1.5708f), y = cosf(k * 1.5708f);
                g_base[2 + k] = (WorldPlane){.point = {in[0] + x * 1.2f, in[1] + y * 1.2f, in[2]}, .normal = {-x, -y, 0}, .radius = 1.3f};
            }
            g_base_count = 6;
            if (wall == 3) { /* up beside a beam, then over it */
                g_base[6] = (WorldPlane){.point = {in[0] + 0.62f, in[1], in[2] - 0.35f}, .normal = {0, 0, 1}, .radius = 0.4f};
                g_base_count = 7;
                for (float t = 0.0f, from = in[0]; t < 6.0f && in[0] < from + 0.5f; t += 0.02f) {
                    stick(0.12f, 0, 0, 0);
                    fly(0.02f);
                }
                stick(0, 0, 0, 0);
                fly(1.0f);
                EXPECT(rth_look(in, 0, 0, -1, 1.2f) >= 0.0f, "not over the beam");
                memcpy(g_bridge.position, frame.position, sizeof g_bridge.position);
            }
        }
        g_bridge.pilot[0] = 0.0f, g_bridge.pilot[1] = 90.0f, g_bridge.pilot[2] = 0.0f;
        g_bridge.pilot_valid = 1;
        g_bridge.flags |= FPV_DRONE_OSD_DISABLED;
        memcpy(g_bridge.position, frame.position, sizeof g_bridge.position);
        rth_set(1, "test");
        EXPECT(g_rth_state == 1, "%s: return home did not start", WHERE[wall]);
        float t = 0.0f, high = 0.0f;
        for (; t < 45.0f && g_rth_state == 1; t += 0.05f) {
            fly(0.05f);
            if (verbose && fmodf(t, 1.0f) < 0.05f) printf("  %.0f s: %.1f %.1f %.1f, %.1f m/s, way %d, still %.1f, out %d, heading %.0f\n", t, frame.position[0], frame.position[1], frame.position[2], frame.speed_kmh / 3.6f, g_rth_roof.turns, g_rth_roof.still, g_rth_roof.out, atan2f(view.forward[0], view.forward[1]) * 57.3f);
            if (hypotf(frame.position[0] - g_base[1].point[0], frame.position[1] - g_base[1].point[1]) < g_base[1].radius - 1.0f) high = fmaxf(high, frame.position[2]);
        }
        printf("%s, %s: under the deck for good after %.1f s, at %.1f, %.1f, %.1f m\n", own, WHERE[wall], t, frame.position[0], frame.position[1], frame.position[2]);
        EXPECT(t < 40.0f, "took %.0f s", t);
        EXPECT(g_rth_state == 2, "still climbing after %.0f s at %.1f, %.1f, %.1f", t, frame.position[0], frame.position[1], frame.position[2]);
        EXPECT(high < deck, "went through the deck (%.1f, deck %.1f)", high, deck);
        EXPECT(frame.flags & FPV_DRONE_ARMED, "disarmed on the way");
        EXPECT(!(frame.flags & FPV_DRONE_OSD_DISABLED), "the OSD is off on the way home");
        for (t = 0.0f; t < 60.0f && g_rth_state == 2; t += 0.05f) fly(0.05f);
        EXPECT(g_rth_state >= 3, "not home after %.0f s", t);
        rth_set(0, "test");
        g_base_count = 1;
        g_bridge.pilot_valid = 0;
        fly(0.6f);
        enter();
        camera_release();
        fpv_input_clear_channels();
        fpv_input_clear_assist();
        fpv_drone_delete(g_drone);
        g_drone = NULL;
        g_bridge.flags = 0;
    }
    if (failures == before) puts("roofs ok");
}

int main(int argc, char **argv) {
    char data[128];
    snprintf(data, sizeof data, "camera-mode-test-%lu-%llu", (unsigned long)GetCurrentProcessId(), (unsigned long long)GetTickCount64());
    _snwprintf(g_ini, MAX_PATH * 2, L".\\%hs\\leonidafpv.ini", data);
    CreateDirectoryA(data, NULL);
    fpv_global_config cfg;
    fpv_global_config_defaults(&cfg);
    cfg.data_dir = data;
    snprintf(g_bridge.data_dir, sizeof g_bridge.data_dir, "%s", data);
    write_custom_presets(); /* the Mavic 3, the one camera mode flies */
    cfg.coords.right = FPV_AXIS_POS_X;
    cfg.coords.forward = FPV_AXIS_POS_Y;
    cfg.coords.up = FPV_AXIS_POS_Z;
    cfg.coords.units_per_meter = 1;
    cfg.flags = FPV_INIT_NO_DEVICE_INPUT | FPV_INIT_NO_CONFIGURATOR | FPV_INIT_NO_PLAYBACK;
    cfg.timing = FPV_TIMING_MANUAL;
    cfg.sim_rate_hz = 1000;
    if (fpv_global_init(&cfg) != FPV_OK) {
        printf("FAIL init: %s\n", fpv_last_error());
        return 1;
    }
    fpv_world_set_raycast_callback_ex(raycast_ex, NULL);
    fpv_sim_set_options(fpv_sim_get_options() | FPV_SIM_NO_DAMAGE | FPV_SIM_NO_BATTERY_DRAIN);
    g_base_count = g_plane_count = 1;
    g_base[0] = (WorldPlane){.normal = {0, 0, 1}, .radius = 3000.0f};
    g_planes[0] = g_base[0];

    g_opt[O_WAR_MODE] = 1; /* each flight is on the quad it names, not the Mavic */
    camera_load();
    camera_set_mode(1);
    camera_step_tilt(-120.0f);
    camera_save();
    if (fpv_camera_get_level_tilt() != -90.0f) puts("FAIL: the tilt goes past straight down"), failures++;
    camera_load();
    if (!g_cam_mode || g_cam_saved_tilt != -90.0f) puts("FAIL: camera mode was not saved"), failures++;
    camera_step_tilt(80.0f);
    if (g_hold_bind[0][1].index != 11 || g_hold_bind[1][1].index != 12 || g_hold_bind[2][1].index != 14 || g_hold_bind[3][1].index != 13)
        puts("FAIL: the D-pad starts on other jobs"), failures++;
    float stale = 0;
    if (keys_first(1, 0, &stale) != 1 || keys_first(1, -1, &stale) != -1 || keys_first(1, 0, &stale) != 0 ||
        keys_first(0, 0, &stale) != 0 || keys_first(1, 0, &stale) != 1)
        puts("FAIL: a control off centre works against the keys"), failures++;
    /* Out of camera mode the D-pad moves the FPV lens: one degree for a tap, about 30 a second held. */
    camera_set_mode(0);
    fpv_camera_set_uptilt(0.0f);
    g_cam_tilting = -1;
    fpv_pad_tilt(0.001f);
    if (fabsf(fpv_camera_get_uptilt() + 1.0f) > 0.01f) printf("FAIL: a tap tilts to %.1f, want -1\n", fpv_camera_get_uptilt()), failures++;
    for (int i = 0; i < 1000; i++) fpv_pad_tilt(0.001f);
    if (fabsf(fpv_camera_get_uptilt() + 31.0f) > 1.5f) printf("FAIL: a second tilts to %.1f, want about -31\n", fpv_camera_get_uptilt()), failures++;
    g_cam_tilting = 1;
    for (int i = 0; i < 6000; i++) fpv_pad_tilt(0.001f);
    if (fpv_camera_get_uptilt() != 75.0f) printf("FAIL: the tilt ends at %.1f, want 75\n", fpv_camera_get_uptilt()), failures++;
    g_cam_tilting = 0;
    fpv_pad_tilt(0.001f);
    /* A trigger pressed part of the way: slower, and without the jump of a tap. */
    fpv_camera_set_uptilt(0.0f);
    g_cam_tilting = 0.2f;
    fpv_pad_tilt(0.001f);
    if (fpv_camera_get_uptilt() > 0.05f) printf("FAIL: a light press jumps to %.2f\n", fpv_camera_get_uptilt()), failures++;
    for (int i = 0; i < 1000; i++) fpv_pad_tilt(0.001f);
    if (fabsf(fpv_camera_get_uptilt() - 6.0f) > 0.2f) printf("FAIL: a light press tilts to %.2f in a second, want 6\n", fpv_camera_get_uptilt()), failures++;
    g_cam_tilting = 0;
    fpv_pad_tilt(0.001f);
    stale = 0; /* a trigger held still while a key was used stays out, however much it trembles */
    keys_first(0.5f, 1, &stale);
    if (keys_first(0.53f, 0, &stale) != 0 || keys_first(0.9f, 0, &stale) != 0.9f) puts("FAIL: a trembling trigger works against the keys"), failures++;
    fpv_camera_set_uptilt(25.0f);
    camera_set_mode(1);

    if (argc > 1 && !strcmp(argv[1], "swaps")) {
        for (int i = 2; i < argc; i++) {
            swaps(argv[i], FPV_INPUT_SOURCE_GAMEPAD);
            swaps(argv[i], FPV_INPUT_SOURCE_RADIO);
        }
        fpv_global_terminate();
        printf(failures ? "%d FAILED\n" : "PASS swaps\n", failures);
        return failures != 0;
    }
    if (argc > 1 && !strcmp(argv[1], "hover")) {
        for (int i = 2; i < argc; i++) hovers(argv[i]);
        fpv_global_terminate();
        printf(failures ? "%d FAILED\n" : "PASS hover\n", failures);
        return failures != 0;
    }
    if (argc > 1 && !strcmp(argv[1], "water")) {
        for (int i = 2; i < argc; i++) waters(argv[i]);
        fpv_global_terminate();
        printf(failures ? "%d FAILED\n" : "PASS water\n", failures);
        return failures != 0;
    }
    if (argc > 1 && !strcmp(argv[1], "roof")) {
        for (int i = 2; i < argc; i++)
            if (!strcmp(argv[i], "-v")) verbose = 1;
            else roofs(argv[i]);
        fpv_global_terminate();
        printf(failures ? "%d FAILED\n" : "PASS roof\n", failures);
        return failures != 0;
    }
    int first = 1;
    if (argc > 1 && !strcmp(argv[1], "-v")) verbose = 1, first = 2;
    int count = argc > first ? argc - first : (int)fpv_preset_count(), flights = 0;
    for (int i = 0; i < count; i++) {
        char name[128];
        snprintf(name, sizeof name, "%s", argc > first ? argv[first + i] : fpv_preset_name((uint32_t)i));
        quad = name;
        for (int speed = 0; speed < 3; speed++, flights++) flight(speed);
    }
    fpv_global_terminate();
    if (failures) printf("%d FAILED\n", failures);
    else printf("PASS %d flights\n", flights);
    return failures != 0;
}
