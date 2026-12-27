/* Included by fpvhost.c. What water does to a drone, by drone and not by flight mode.
 *
 * Every drone that goes in through the surface makes a splash: the mod draws it, and a heavy or fast
 * hit gets the jet of water after it. Open FPV quads then fly on against the drag. The DJI drones and
 * the INAV wings are not waterproof (DRONES_IN_WATER): their motors stop, they sink while the mod
 * shows it from outside, and a moment later they are back in the air above, armed or not. A quad is
 * never disarmed for that: the assist idles its motors and holds it after. A wing is launched again.
 * One the pilot had disarmed waits in the air until it is armed. The player can turn it off. */

enum { WATER_NONE = 0, WATER_SINKS = 1, WATER_HELD = 2 };
#define WATER_SINK_S 1.6f
#define WATER_HOLD_S 0.3f       /* the motors come up to speed before it is let go */
#define WATER_BACK_UP 15.0f     /* without a place from the mod */
#define WATER_BACK_UP_WING 30.0f
#define WATER_BIG_J 40.0f       /* the hit that throws up a jet: the Mavic at 9 m/s, a 5" at 11 */

/* The drones that water kills, by preset and by the name in the menu. */
static const struct {
    const char *preset, *name;
    float mass;
} DRONES_IN_WATER[] = {
    {MAVIC_PRESET, MAVIC_NAME, 0.899f},
    {"dji-avata2", "DJI Avata 2", 0.377f},
    {"tbs-chupito", "TBS Chupito (INAV)", 0.65f},
    {"tbs-mojito-gt", "TBS Mojito GT (INAV)", 2.5f},
};

static float g_water_s;         /* in this state */
static float g_water_place[3];
static int g_water_placed;      /* the mod found a free place */
static int g_water_flat;        /* the pack was empty: it comes back with a full one */
static float g_water_heading;
static int g_water_wing;        /* a wing: held on channels, then launched */
static float g_water_off_s;     /* a wing arms only after it saw the arm switch off */

/* Its row in DRONES_IN_WATER, or -1: it survives. */
static int water_kills(void) {
    if (!g_active_preset_known) return -1;
    for (int i = 0; i < (int)(sizeof DRONES_IN_WATER / sizeof *DRONES_IN_WATER); i++)
        if (!strcmp(g_active_preset, DRONES_IN_WATER[i].preset) || !strcmp(g_active_preset, DRONES_IN_WATER[i].name)) return i;
    return -1;
}

/* About what the drone weighs, kg. libfpv does not tell; the props' size does well enough. */
static float drone_mass(const fpv_frame *f) {
    static const float AT[6][2] = {{0.0155f, 0.025f}, {0.020f, 0.045f}, {0.038f, 0.25f}, {0.0635f, 0.65f}, {0.089f, 1.10f}, {0.127f, 1.6f}};
    int known = water_kills();
    if (known >= 0) return DRONES_IN_WATER[known].mass;
    float r = f->prop_radius;
    if (!(r > AT[0][0])) return AT[0][1];
    for (int i = 1; i < 6; i++)
        if (r < AT[i][0]) return AT[i - 1][1] + (AT[i][1] - AT[i - 1][1]) * (r - AT[i - 1][0]) / (AT[i][0] - AT[i - 1][0]);
    return AT[5][1];
}

static void water_set(int state) {
    g_water_state = state;
    g_water_s = 0.0f;
    g_bridge.water_state = (uint32_t)state;
}

/* Something else has the drone now. */
static void water_clear(void) {
    if (!g_water_state) return;
    if (g_water_wing && (g_water_state == WATER_SINKS || g_water_off_s > 0.0f) && !g_parked) fpv_input_clear_channels();
    fpv_input_clear_assist();
    if (g_water_after >= 0) cli_flight_mode(g_water_after);
    g_water_after = -1;
    water_set(WATER_NONE);
}

/* Up out of the water, level, looking the way it went in. */
static void water_respawn(void) {
    float half = -0.5f * g_water_heading;
    float turn[4] = {0.0f, 0.0f, sinf(half), cosf(half)};
    const float *at = g_water_place;
    if (g_water_flat || (g_bridge.flags & FPV_DRONE_CRASHED)) fpv_drone_repair(g_drone);
    InterlockedIncrement(&g_bridge.hazard_seq);
    fpv_result r = fpv_drone_reset(g_drone, at, turn);
    logf_("water: back in the air at (%.1f, %.1f, %.1f)%s%s: %s", at[0], at[1], at[2], g_water_placed ? "" : ", no place from the mod",
          g_water_flat ? ", with a full pack" : "", r == FPV_OK ? "ok" : fpv_last_error());
    g_water_off_s = 0.1f;
    water_set(WATER_HELD);
}

/* The mod's place for it: nothing above the water in its way. */
static void water_place(const float at[3]) {
    if (g_water_state != WATER_SINKS || !finite3(at) || at[2] < g_water) return;
    memcpy(g_water_place, at, sizeof g_water_place);
    g_water_placed = 1;
}

static void water_splash(const fpv_frame *f, float speed) {
    float mass = drone_mass(f), energy = 0.5f * mass * speed * speed;
    int dies = g_bridge.water_damage && water_kills() >= 0, race = (g_bridge.race_in & 2) != 0;
    int big = energy >= WATER_BIG_J;
    g_bridge.splash_at[0] = f->position[0];
    g_bridge.splash_at[1] = f->position[1];
    g_bridge.splash_at[2] = g_water;
    memcpy(g_bridge.splash_velocity, f->velocity, sizeof g_bridge.splash_velocity);
    g_bridge.splash_kind = (uint32_t)big | (dies ? 2u : 0u);
    g_water_heading = frame_heading(f, 0.0f);
    g_bridge.splash_heading = g_water_heading;
    if (dies && !race) {
        /* Before the mod sees the splash: it answers with a place. */
        if (g_rth_state) rth_set(0, "in the water");
        g_water_wing = on_wing();
        g_water_flat = g_battery_drain && f->battery.capacity_mah > 1.0f && f->battery.mah_drawn >= 0.9f * f->battery.capacity_mah;
        g_water_placed = 0;
        g_water_place[0] = f->position[0] - 6.0f * sinf(g_water_heading);
        g_water_place[1] = f->position[1] - 6.0f * cosf(g_water_heading);
        g_water_place[2] = g_water + (g_water_wing ? WATER_BACK_UP_WING : WATER_BACK_UP);
        g_water_after = -1;
        if (g_water_wing) {
            /* Its flight model owns its motion until a reset ends the flight. */
            fpv_drone_reset(g_drone, f->position, f->rotation);
            fpv_drone_push(g_drone, f->velocity, 1);
        } else if (g_swap_hold) {
            g_water_after = g_swap_after;
            g_swap_hold = 0;
            g_swap_after = -1;
            sync_radio_flags_bridge();
        } else if (!g_cam_mode && !g_hover) {
            /* A mode fixed in the menu would not hear the assist's Angle: back to it afterwards. */
            int pilot = fpv_input_get_pilot_mode(), angle = (f->flags & FPV_DRONE_MODE_ANGLE) != 0;
            if (pilot >= 0 && angle != (pilot & 1)) {
                g_water_after = angle ? MODE_ANGLE : MODE_ACRO;
                cli_flight_mode(MODE_SWITCH);
            }
        }
        water_set(WATER_SINKS);
    }
    MemoryBarrier();
    InterlockedIncrement(&g_bridge.splash_seq);
    logf_("water: splash at %.1f m/s, %.2f kg, %.0f J: %s%s", speed, mass, energy, big ? "with the jet" : "plain",
          !dies ? "" : race ? ", back along the race" : ", the drone sinks"); /* the race puts it back itself (race.rs) */
}

/* Water is not solid: under the surface the drone is held back by a light drag that never stops it
 * flying. No prop damage, by the player's choice. */
static void apply_water(const fpv_frame *f, float dt) {
    static int was_in;
    static float since_above = 10.0f, since_splash = 10.0f;
    static int unknown;
    trail_add(f->position);
    if (dt <= 0.0f || dt > 0.1f) return;
    since_above += dt;
    since_splash += dt;
    if (!g_has_water) {
        was_in = 0;
        unknown = 1;
        return;
    }
    int in = f->position[2] < g_water;
    /* Beside a pier the mod may find the water only once the drone is in it: just under, going down. */
    float fast = sqrtf(dot3(f->velocity, f->velocity));
    if (unknown && in && f->velocity[2] < -0.5f && g_water - f->position[2] < 0.3f + 0.1f * fast) since_above = 0.0f;
    unknown = 0;
    if (in != was_in) {
        logf_("drone %s the water (surface %.2f, drone %.2f)", in ? "went into" : "came out of", g_water, f->position[2]);
        was_in = in;
        /* Through the surface: a tunnel or a cellar below sea level is no splash. */
        float speed = fast;
        int dies = g_bridge.water_damage && water_kills() >= 0;
        if (in && !g_water_state && since_above < 0.2f && (dies || (since_splash > 0.4f && speed > 1.0f))) {
            since_splash = 0.0f;
            water_splash(f, speed);
            if (g_water_state) return; /* a wing was just reset: its next frame counts */
        }
    }
    if (!in) since_above = 0.0f;
    if (g_water_state == WATER_HELD || (!in && g_water_state != WATER_SINKS)) return;
    float k = 1.0f - expf(-(g_water_state ? 8.0f : WATER_DRAG) * dt); /* dead, it sinks at about 1.2 m/s */
    float dv[3] = {-f->velocity[0] * k, -f->velocity[1] * k, -f->velocity[2] * k};
    fpv_drone_push(g_drone, dv, 0);
}

/* The pilot has it again. */
static void water_done(void) {
    int after = g_water_after;
    g_water_after = -1;
    water_set(WATER_NONE);
    if (g_water_wing) {
        fpv_input_clear_assist();
    } else {
        g_bridge.throttle = quad_hover(g_active_preset); /* camera_drive starts from it */
        if (g_hover) {
            g_hover_after = after;
        } else if (!g_cam_mode) {
            g_swap_hold = 1;
            g_swap_s = g_swap_side = 0.0f;
            g_swap_after = after;
            sync_radio_flags_bridge();
        }
    }
    logf_("water: flying again");
}

/* Once per host pass, in place of camera_drive while the water has the drone. */
static int water_drive(const fpv_frame *f, float dt) {
    if (!g_water_state) return 0;
    if (!g_drone || (g_water_state == WATER_SINKS && f->position[2] > g_water + 3.0f)) {
        water_clear(); /* moved away: libfpv's own reset */
        return 0;
    }
    int idle = g_parked && !g_hover; /* the host's idle sticks: it waits in the air until F2 */
    int armed = (f->flags & FPV_DRONE_ARMED) != 0, up = g_water_state == WATER_HELD && armed && !idle;
    int launch = g_water_wing && up && g_water_s >= WATER_HOLD_S;
    if (!idle) {
        if (g_water_wing && (g_water_state == WATER_SINKS || g_water_off_s > 0.0f)) {
            float off[10] = {0.0f, 0.0f, -1.0f, 0.0f, -1.0f, -1.0f, -1.0f, -1.0f, -1.0f, -1.0f};
            fpv_input_set_channels(off, 10);
            if (g_water_state == WATER_HELD && (g_water_off_s -= dt) <= 0.0f) fpv_input_clear_channels(); /* the pilot's own again */
        } else {
            float sticks[4] = {0.0f, 0.0f, launch ? 0.4f : up && !g_water_wing ? quad_hover(g_active_preset) * 2.0f - 1.0f : -1.0f, 0.0f};
            assist_fly(sticks);
        }
    }
    g_cam_driving = 0;
    if ((f->flags & FPV_DRONE_PAUSED) || !(dt > 0.0f)) return 1;
    g_water_s += dt < 0.02f ? dt : 0.02f;
    if (g_water_state == WATER_SINKS) {
        if (g_water_s >= WATER_SINK_S) water_respawn();
        return 1;
    }
    if (launch && (f->flags & FPV_DRONE_WING_AIRBORNE)) {
        /* A second of climb before the pilot's throttle counts, which may still be down. */
        if (g_water_s >= WATER_HOLD_S + 1.0f) water_done();
        return 1;
    }
    static const float still[3] = {0.0f, 0.0f, 0.0f};
    fpv_drone_push(g_drone, still, 1);
    if (!up) g_water_s = 0.0f;
    if (g_water_wing || g_water_s < WATER_HOLD_S) return 1;
    water_done();
    return 0;
}
