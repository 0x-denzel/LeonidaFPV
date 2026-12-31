/* fpvhost.dll: runs libfpv for LarpFPV.
 *
 * LarpFPV.dll (the loader) calls fpvhost_start() once while Larp starts. That starts one thread
 * of our own, which owns everything libfpv: it initialises libfpv, creates and removes the drone
 * when the in-game mod asks, ticks it 1000 times a second (camera_hz) and writes the drone's camera
 * straight into the game's script camera object. The game draws whatever that object holds at
 * its next frame, so the picture lags the simulation by at most ~1 ms plus the game's own frame,
 * and no game code ever runs on our thread (game code expects the game's own threads).
 *
 * The in-game mod (a Z-ROX mod, game thread, ~30 calls a second) talks to us only through the
 * FpvBridge struct below: plain memory, no calls. Its Rust twin is in mod/src/bridge.rs.
 */
#include <winsock2.h>
#include <windows.h>
#include <mmsystem.h>
#include <shellapi.h>
#include <shlobj.h>
#include <mmreg.h>
#include <immintrin.h>
#include <math.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <wchar.h>

#include "libfpv.h"
#include "analog.h"

#define BRIDGE_MAGIC 0x56504C46u /* "FLPV" */
#define BRIDGE_VERSION 28u
/* The release this is (tools/package.ps1 checks it against the Cargo.toml versions). */
#define FPVHOST_VERSION "1.4.0"
/* F4 opens libfpv's own settings window (ui.c) in place of the mod's menu. */
#define LIBFPV_MENU 1
#define MAX_SIGNAL_LINES 320  /* FPV_VIDEO_MAX_LINES */
#define SIGNAL_BYTES 5
#define MAX_PLANES 48
#define MAX_OPTIONS 20
#define OSD_CELLS (FPV_OSD_ROWS * FPV_OSD_COLS)

/* A surface one of the game's line probes hit: valid as a flat disc of `radius` around `point`
 * (probes are a few tens of degrees apart, so a hit stands for the area around it). */
typedef struct WorldPlane {
    float point[3];
    float normal[3];   /* unit, facing where the probe came from */
    float radius;
    uint32_t object;   /* 0 the map or nothing with physics, else an id of the moving thing hit */
    float origin[3];   /* with object: where that thing is, game world, m */
    float velocity[3]; /* with object: how fast it moves, m/s, game world axes */
    float rotation[4]; /* with object: its rotation, quaternion x, y, z, w (identity when unknown) */
    float angular[3];  /* with object: how fast it turns, rad/s, game world axes (0 when unknown) */
} WorldPlane;

/* Published under world_seq. The position belongs to the last draw and seconds
 * is the game interval from that draw to the one about to be rendered. */
typedef struct CameraStep {
    float last_lens[3], velocity[3], forward[3];
    float fov, seconds;
} CameraStep;

enum { CMD_NONE = 0, CMD_SPAWN = 1, CMD_DESPAWN = 2, CMD_FLIP = 3, CMD_PARK = 4, CMD_RESUME = 5 };
/* PARKED: the drone is disarmed on idle sticks, silent and with no camera, and falls to rest
 * where it was; CMD_RESUME gives the pilot's radio back and flies on from there. */
enum { STATE_STARTING = 0, STATE_READY = 1, STATE_FLYING = 2, STATE_PARKED = 3, STATE_FAILED = -1 };

typedef struct ProjectedProps {
    float prop_tan;           /* tan of half the camera's vertical field of view */
    float prop_radius;        /* the prop disc's radius */
    uint32_t prop_blades;
    uint32_t prop_ducted;     /* a whoop: ducts around the props, no arms */
    float prop_axes[9];       /* the drone's right, forward and up axes */
    float prop_center[3];     /* the frame's centre */
    float prop_hubs[16];      /* per motor: hub x, y, z, and rpm (+ turns from right toward forward) */
    uint32_t prop_broken;     /* a bit per motor whose prop is broken */
} ProjectedProps;

typedef struct ReplayTrack {
    uint32_t mode, flags;
    float at[3], rotation[4], lens[3], speed, volts, altitude, rate;
    uint32_t whoop;
    ProjectedProps props;
} ReplayTrack;

typedef struct FpvBridge {
    uint32_t magic, version;
    /* mod -> host: fill the command fields, then increment `request`. */
    volatile LONG request;
    volatile LONG done;       /* host: the last request handled */
    uint32_t command;         /* CMD_* */
    float spawn[3];           /* game coords, where the bottom of the frame rests */
    float heading;            /* radians about +Z, 0 = facing +Y */
    float ground;             /* height of the flat test ground */
    /* The script camera object to write (0 = none). The mod sets it to 0, then waits while
     * `writing` is 1, before it lets the game destroy the camera. */
    volatile int64_t camera;
    volatile LONG writing;
    /* host -> mod */
    volatile LONG state;      /* STATE_* */
    volatile LONG writes;     /* camera writes so far */
    float position[3];
    float speed_kmh;
    uint32_t armed;
    char message[160];
    float velocity[3];        /* host -> mod, game units / s */
    /* mod -> host, the world around the drone as the game's line probes found it. The mod makes
     * `world_seq` odd while it writes and even when done; the host copies only a whole set. */
    volatile LONG world_seq;
    float water;              /* water surface height under the drone, if has_water */
    uint32_t has_water;
    uint32_t plane_count;
    /* The game runs: the mod's clock (QPC ms, low 32 bits, never 0) at its last tick; 0 while
     * the game is paused. A stale value means the mod stopped running (paused scripts). */
    volatile uint32_t game_alive;
    uint64_t world_us;        /* the mod's QPC clock (us) when it probed the planes */
    WorldPlane planes[MAX_PLANES];
    /* host -> mod, for the OSD */
    float cell_voltage;       /* average per cell, under load */
    float throttle;           /* average motor command 0..1 */
    /* mod -> host, the menu: fill opt_index and opt_delta (+1 next value, -1 previous, 0 the
     * row's action), then increment opt_request. */
    volatile LONG opt_request;
    volatile LONG opt_done;
    int32_t opt_index;
    int32_t opt_delta;
    /* host -> mod, the menu's rows. menu_seq is odd while the host writes them. */
    volatile LONG menu_seq;
    uint32_t opt_count;
    int32_t opt_values[MAX_OPTIONS];
    char opt_labels[MAX_OPTIONS][24];
    char opt_texts[MAX_OPTIONS][40];
    char configurator[64];    /* "ws://localhost:5761", or "" when the server is off */
    /* host -> mod, Betaflight's OSD as character codes of its font; odd while written. */
    volatile LONG osd_seq;
    uint32_t osd_rows;
    uint8_t osd[OSD_CELLS];
    /* mod -> host: the character's feet, for hearing the drone from the character. */
    float pilot[3];
    uint32_t pilot_valid;
    uint32_t flags;           /* host -> mod: fpv_drone_flags of the last frame */
    float video_noise;        /* host -> mod: the analog link's noise, 0 perfect .. 1 unwatchable */
    /* host -> mod, the analog signal of the last field, per line (libfpv's video feed); odd
     * while written. video_lines: SIGNAL_BYTES per line, see publish_signal. */
    volatile LONG video_seq;
    uint32_t video_line_count;   /* lines in video_lines: the picture's, then the blanking */
    uint32_t video_picture_lines;
    float video_roll;            /* 0 locked, else the fraction of the frame the picture rolled */
    uint8_t video_lines[MAX_SIGNAL_LINES * SIGNAL_BYTES];
    /* host -> mod: bit 0 libfpv's settings window is open (it has the mouse and keyboard), bit 1 F1
     * is its key (ui.c). */
    volatile uint32_t overlay_open;
    /* host -> mod, the drone's own props, motors and arms as the onboard camera sees them
     * (publish_props); odd while written. Camera space: x right, y up, z forward, metres. */
    volatile LONG props_seq;
    uint32_t prop_count;      /* 4, or 0: nothing to draw */
    float prop_tan;           /* tan of half the camera's vertical field of view */
    float prop_radius;        /* the prop disc's radius */
    uint32_t prop_blades;
    uint32_t prop_ducted;     /* a whoop: ducts around the props, no arms */
    float prop_axes[9];       /* the drone's right, forward and up axes */
    float prop_center[3];     /* the frame's centre */
    float prop_hubs[16];      /* per motor: hub x, y, z, and rpm (+ turns from right toward forward) */
    uint32_t prop_broken;     /* a bit per motor whose prop is broken */
    float rotation[4];        /* host -> mod: the drone's attitude, quaternion x, y, z, w (with `position`) */
    uint32_t drone_model;     /* host -> mod: larpfpv.ini drone_model: 0 none, 1 the game's drone prop */
    uint32_t view;            /* mod -> host: 0 the drone's camera, 1 the game's own camera (F1 outside view) */
    /* mod -> host: the game's mean wind while wind_valid (m/s, the way the air moves; mod: wind.rs) */
    float wind[3];
    uint32_t wind_valid;
    /* UTF-8 directory passed to libfpv. Set once before publishing the bridge.
     * The game-side preset check must follow local_profile and the shared-path fallback. */
    char data_dir[MAX_PATH * 3];
    /* host -> mod: telemetry for the DJI Goggles 3 / O4 OSD */
    uint32_t cell_count;
    float pack_voltage;
    float mah_drawn;
    float capacity_mah;
    float camera_tilt_deg;
    float camera_fov_y;
    float cam_forward[3];
    float cam_right[3];
    float armed_seconds;
    int32_t rc_quality;       /* 0..100, or 0 in failsafe / disconnected */
    char arming_disable[96];  /* why it does not arm, empty when armable */
    float signal_strength;    /* video link signal strength 0..1 */
    /* host <-> mod: starter menu state, live wind/battery toggles and live radio gimbals */
    uint32_t wind_enabled;
    uint32_t battery_drain;
    uint32_t rc_source;
    uint32_t rc_needs_setup;
    float rc_axes[4];         /* Roll, Pitch, Throttle, Yaw (-1..1) */
    uint32_t rc_buttons;      /* raw controller/RC3 buttons mask */
    char rc_device[64];
    char active_preset[64];
    float presets_uptilt;
    volatile LONG host_cmd_seq;
    volatile LONG host_cmd_done;
    uint32_t host_cmd;        /* 1 toggle wind, 2 toggle battery_drain, 3 open F4 UI, 4 gimbal setup, 5 invert gimbal, 6 gimbal mode, 7 cycle gimbal step, 8 reset tilt */
    int32_t gimbal_axis;      /* -1 unbound/skipped, else 0-based axis */
    uint32_t gimbal_inverted; /* 0 normal, 1 inverted */
    uint32_t gimbal_analog;   /* 0 scroll wheel steps, 1 absolute slider */
    float gimbal_step_deg;    /* not used: the dial has one speed */
    float gimbal_live_deg;    /* live effective camera tilt (-85..75) */
    /* Bridge v18: host command args, raw radio snapshot, live Betaflight rates */
    int32_t host_cmd_a;
    int32_t host_cmd_b;
    int32_t host_cmd_c;
    uint32_t host_cmd_flags;
    float host_cmd_f[4];
    float cal_min[4];
    float cal_center[4];
    float cal_max[4];
    int32_t raw_axis_count;
    int32_t raw_button_count;
    uint32_t raw_buttons;
    int32_t radio_complete;
    float raw_axes[8];
    float stick_deadzone;
    uint32_t radio_only;
    int32_t stick_axes[4];
    int32_t aux_kind[6];
    int32_t aux_index[6];
    uint32_t aux_flags[6];
    float aux_live[6];
    int32_t rates_valid;
    int32_t bf_rates_type;
    int32_t bf_rc_rate[3];
    int32_t bf_srate[3];
    int32_t bf_expo[3];
    int32_t bf_limit[3];
    int32_t bf_thr_mid;
    int32_t bf_thr_expo;
    float bf_max_dps[3];
    char rates_status_msg[48];
    int32_t wizard_active;
    /* Bridge v19: angular velocity, impact counter, and Return-to-Home (RTH) */
    float angular_velocity[3];
    uint32_t impact_count;
    uint32_t rth_state;
    int32_t rth_aux_kind;
    int32_t rth_aux_index;
    uint32_t rth_aux_flags;
    /* Bridge v20: camera travel between draws and the recorded flight being replayed */
    CameraStep camera_step;
    volatile LONG hazard_seq; /* recent contact or fast rotation between game ticks */
    volatile LONG track_seq;  /* recorded visuals only, odd during publication */
    ReplayTrack track;
    /* Bridge v21: camera mode and video recording */
    uint32_t camera_mode;       /* 1: level picture, the sticks ask for speed */
    uint32_t camera_speed;      /* 0 Cine, 1 Normal, 2 Sport */
    int32_t tilt_input;         /* mod -> host: camera tilt key held, -1 down, 1 up */
    uint32_t rec_state;         /* 0 off, 1 recording, 2 finishing the file, 3 failed */
    uint32_t rec_seconds;
    uint32_t rec_available;     /* 0: no video output found to record */
    int32_t rec_aux_kind;
    int32_t rec_aux_index;
    uint32_t rec_aux_flags;
    char rec_message[68];       /* the last file's name, or why it failed */
    /* Bridge v22: tricks */
    uint32_t tap; /* belly touches on walls and ceilings: count << 2 | the last one's kind (1 wall, 2 ceiling) */
    uint32_t wing_mode; /* 0: not a wing, else 1 Acro, 2 Manual, 3 Loiter, 4 Return home */
    /* LED lights (leds.h), offsets from the drone's centre in its own axes */
    uint32_t led_color; /* 0 off, 2.. one colour (LED_COLOR) */
    uint32_t led_count;
    float led_at[4][3];
    uint32_t led_rgb[4];
    /* The game's own drone races (race_state.h) */
    uint32_t race_in;       /* mod -> host: 1 the player sits in the race's drone, 2 libfpv flies it */
    int32_t race_state;     /* -1 unknown, else the game's: 3 countdown, 4 racing, 5 reset, 6 finished .. 9 over */
    int32_t race_route;     /* 0 free flight, 1 to 3 a race, -1 unknown */
    int32_t race_time_ms;   /* the game's own time, 0 until the finish */
    int32_t race_target_ms; /* the time to beat, 0 unknown */
    uint32_t race_pad;      /* a pad holds the drone where it starts or goes back to */
    uint32_t race_takeover; /* setting: fly the races with libfpv by itself */
    uint64_t race_image;    /* mod -> host: the game's image base */
    /* Bridge v23: how to record */
    uint32_t rec_osd;       /* 0: the mod hides the OSD while it records */
    uint32_t rec_spare;
    uint32_t rec_height;    /* 0: the game's own */
    uint32_t rec_fps;
    uint32_t rec_mbps;
    uint32_t rec_ready;     /* 2: the folder window is open */
    char rec_folder[232];   /* UTF-8 */
    /* Bridge v24: camera mode's zoom, the framing grid, and the update check */
    int32_t zoom_input;     /* mod -> host: zoom key held, -1 out, 1 in */
    float camera_zoom;      /* 1 to 10, 0 outside camera mode */
    uint32_t camera_grid;   /* 0 off, 1 3x3, 2 diagonals, 3 both */
    int32_t zoom_kind[2];   /* what zooms in and out on the device that flies */
    int32_t zoom_index[2];
    uint32_t update_state;  /* update.h: 0 not asked, 1 asking, 2 this is the latest, 3 failed, else the newer 0xMMmmpp */
    /* Bridge v25: tilt can be bound like zoom */
    int32_t tilt_kind[2];   /* what tilts up and down on the device that flies */
    int32_t tilt_index[2];
    uint32_t hold_flags;    /* bit 0 zoom in, 1 out, 2 tilt up, 3 down: that axis turned the other way */
    /* Bridge v26: water (water.h) */
    uint32_t water_state;   /* 0, 1 the drone sinks, 2 held in the air after it */
    volatile LONG splash_seq; /* a splash each time it changes */
    uint32_t splash_kind;   /* bit 0 with the jet, bit 1 the drone dies of it */
    float splash_at[3];
    float splash_velocity[3];
    float splash_heading;   /* where it looked, for the place it comes back at */
    uint32_t water_damage;  /* setting: water kills the drones that are not waterproof */
    /* Bridge v28: mod -> host, the OSD the pilot sees while a video without it records */
    volatile LONG pilot_seq; /* odd while the mod writes */
    char pilot_osd[2044];    /* lib.rs pilot_osd() */
} FpvBridge;

_Static_assert(sizeof(WorldPlane) == 84, "bridge layout");
_Static_assert(offsetof(WorldPlane, rotation) == 56, "bridge layout");
_Static_assert(offsetof(WorldPlane, angular) == 72, "bridge layout");
_Static_assert(offsetof(FpvBridge, camera) == 40, "bridge layout");
_Static_assert(offsetof(FpvBridge, writing) == 48, "bridge layout");
_Static_assert(offsetof(FpvBridge, message) == 80, "bridge layout");
_Static_assert(offsetof(FpvBridge, world_seq) == 252, "bridge layout");
_Static_assert(offsetof(FpvBridge, world_us) == 272, "bridge layout");
_Static_assert(offsetof(FpvBridge, planes) == 280, "bridge layout");
_Static_assert(offsetof(FpvBridge, opt_request) == 4320, "bridge layout");
_Static_assert(offsetof(FpvBridge, opt_values) == 4344, "bridge layout");
_Static_assert(offsetof(FpvBridge, opt_labels) == 4424, "bridge layout");
_Static_assert(offsetof(FpvBridge, opt_texts) == 4904, "bridge layout");
_Static_assert(offsetof(FpvBridge, configurator) == 5704, "bridge layout");
_Static_assert(offsetof(FpvBridge, osd_seq) == 5768, "bridge layout");
_Static_assert(offsetof(FpvBridge, osd) == 5776, "bridge layout");
_Static_assert(offsetof(FpvBridge, pilot) == 6256, "bridge layout");
_Static_assert(offsetof(FpvBridge, video_seq) == 6280, "bridge layout");
_Static_assert(offsetof(FpvBridge, video_lines) == 6296, "bridge layout");
_Static_assert(offsetof(FpvBridge, overlay_open) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES, "bridge layout");
_Static_assert(offsetof(FpvBridge, props_seq) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 4, "bridge layout");
_Static_assert(offsetof(FpvBridge, prop_hubs) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 76, "bridge layout");
_Static_assert(offsetof(FpvBridge, rotation) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 144, "bridge layout");
_Static_assert(offsetof(FpvBridge, view) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 164, "bridge layout");
_Static_assert(offsetof(FpvBridge, wind) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 168, "bridge layout");
_Static_assert(offsetof(FpvBridge, data_dir) == 6296 + MAX_SIGNAL_LINES * SIGNAL_BYTES + 184, "bridge layout");
_Static_assert(offsetof(FpvBridge, cell_count) == 8860, "bridge layout");
_Static_assert(offsetof(FpvBridge, pack_voltage) == 8864, "bridge layout");
_Static_assert(offsetof(FpvBridge, wind_enabled) == 9016, "bridge layout");
_Static_assert(offsetof(FpvBridge, host_cmd_seq) == 9184, "bridge layout");
_Static_assert(offsetof(FpvBridge, arming_disable) == 8916, "bridge layout");
_Static_assert(offsetof(FpvBridge, gimbal_axis) == 9196, "bridge layout");
_Static_assert(offsetof(FpvBridge, host_cmd_a) == 9216, "bridge layout");
_Static_assert(offsetof(FpvBridge, raw_axis_count) == 9296, "bridge layout");
_Static_assert(offsetof(FpvBridge, rates_valid) == 9464, "bridge layout");
_Static_assert(offsetof(FpvBridge, wizard_active) == 9588, "bridge layout");
_Static_assert(offsetof(FpvBridge, angular_velocity) == 9592, "bridge layout");
_Static_assert(offsetof(FpvBridge, impact_count) == 9604, "bridge layout");
_Static_assert(offsetof(FpvBridge, rth_state) == 9608, "bridge layout");
_Static_assert(offsetof(FpvBridge, rth_aux_flags) == 9620, "bridge layout");
_Static_assert(sizeof(CameraStep) == 44, "camera step layout");
_Static_assert(offsetof(FpvBridge, camera_step) == 9624, "bridge layout");
_Static_assert(sizeof(ProjectedProps) == 132, "props layout");
_Static_assert(offsetof(FpvBridge, prop_broken) - offsetof(FpvBridge, prop_tan) + 4 == sizeof(ProjectedProps), "live props");
_Static_assert(offsetof(FpvBridge, hazard_seq) == 9668, "bridge layout");
_Static_assert(offsetof(FpvBridge, track) == 9676 && sizeof(ReplayTrack) == 200, "track layout");
_Static_assert(offsetof(FpvBridge, camera_mode) == 9876, "bridge layout");
_Static_assert(offsetof(FpvBridge, tap) == 9980, "bridge layout");
_Static_assert(offsetof(FpvBridge, wing_mode) == 9984, "bridge layout");
_Static_assert(offsetof(FpvBridge, led_color) == 9988, "bridge layout");
_Static_assert(offsetof(FpvBridge, race_in) == 10060, "bridge layout");
_Static_assert(offsetof(FpvBridge, race_image) == 10088, "bridge layout");
_Static_assert(offsetof(FpvBridge, rec_osd) == 10096, "bridge layout");
_Static_assert(offsetof(FpvBridge, zoom_input) == 10352, "bridge layout");
_Static_assert(offsetof(FpvBridge, tilt_kind) == 10384, "bridge layout");
_Static_assert(offsetof(FpvBridge, water_state) == 10404, "bridge layout");
_Static_assert(offsetof(FpvBridge, pilot_seq) == 10448, "bridge layout");
_Static_assert(sizeof(FpvBridge) == 12496, "bridge layout");

/* Script camera object fields (game build 1.0.2.1, from SET_CAM_COORD / SET_CAM_ROT /
 * SET_CAM_FOV): a 3x4 matrix of 16-byte rows. */
enum { CAM_RIGHT = 0x20, CAM_FORWARD = 0x30, CAM_UP = 0x40, CAM_POS = 0x50, CAM_FOV = 0x70 };
/* Positions are stored as a remainder inside a 32 m sector plus the sector index (two int16s
 * in the w lane), exactly as the game's own setter does it. */
static const float SECTOR = 32.0f;
/* Per second: v' = -k v under water (the player asked for twice the first 0.6). */
static const float WATER_DRAG = 1.2f;
/* Surfaces count as this much proud of where the probe found them, for the drone's collision
 * (larpfpv.ini surface_margin_mm, 0 to 100). It was 60 mm, there to keep the camera out of walls,
 * and it made every gap 12 cm narrower than it is: the drone could not get through windows and
 * doors it fits through. The camera is now kept out of walls on its own (CAMERA_CLEARANCE). */
static float g_surface_margin = 0.02f;
/* The camera drawn on screen stays at least this far in front of any surface near it: the game's
 * collision mesh sits a little inside what it draws, and the lens sits at the drone's front. Only
 * the view moves, a few centimetres; the drone's collision does not. */
static const float CAMERA_CLEARANCE = 0.07f;
/* libfpv material slot for moving things: a 49 g whoop on a car must grip and stay, not slide or
 * hop off as on map surfaces (libfpv's default 0.55 friction, 0.2 restitution). Larger quads catch
 * more of the wind over a moving car on their props and frame and slid back off the roof, so they
 * grip harder (riding_grip(), larpfpv.ini riding_grip in percent of that extra, default 100). */
#define MOVING_MATERIAL 1
static const float MOVING_FRICTION = 0.9f, MOVING_RESTITUTION = 0.0f;
static int g_riding_grip = 100;
/* Camera writes a second while flying (larpfpv.ini camera_hz, 100 to 2000). Scheduled on a fixed
 * clock, so each game frame finds a write of nearly the same age (the old "2 ms after the work"
 * wait gave about 400 a second, 0 to 2.5 ms old). */
static int g_camera_hz = 1000;

static FpvBridge g_bridge;
static FILE *g_log;
static fpv_drone *g_drone;
static int g_parked; /* the drone is parked (STATE_PARKED): idle sticks, silent, not drawn into any camera */
static int g_water_state; /* water.h: the drone sinks or has just come back */
static int g_water_after = -1; /* MODE_... it goes back to then */
static float g_ground;
static int g_wait_for_world;
static LONG g_before_stop;

/* Called from libfpv's threads too: one fputs per line keeps lines whole. */
static void logf_(const char *fmt, ...) {
    if (!g_log) return;
    char line[1024];
    SYSTEMTIME t;
    GetLocalTime(&t);
    int n = snprintf(line, sizeof line, "[%02d:%02d:%02d.%03d] ", t.wHour, t.wMinute, t.wSecond, t.wMilliseconds);
    va_list ap;
    va_start(ap, fmt);
    vsnprintf(line + n, sizeof line - n - 1, fmt, ap);
    va_end(ap);
    strcat(line, "\n");
    fputs(line, g_log);
    fflush(g_log);
}

static void set_message(const char *text) {
    strncpy(g_bridge.message, text, sizeof g_bridge.message - 1);
    g_bridge.message[sizeof g_bridge.message - 1] = 0;
}

static void on_libfpv_log(void *user, fpv_log_level level, const char *message) {
    (void)user;
    logf_("libfpv[%d] %s", (int)level, message);
}

/* The host thread's copy of the world the mod last published (g_base, probed at g_world_us), and
 * the same moved on with each moving thing's velocity to now (g_planes: what the rays see). */
static WorldPlane g_base[MAX_PLANES];
static uint32_t g_base_count;
static uint64_t g_world_us;
static CameraStep g_camera_step;
static WorldPlane g_planes[MAX_PLANES];
static uint32_t g_plane_count;
static int g_have_world;   /* the mod has published at least one set since the spawn */
static float g_water;
static int g_has_water;
static uint32_t g_world_sets;
/* larpfpv.ini moving_surfaces = 1 (the default): moving things carry and knock the drone (no button); 0 keeps
 * them solid but still, as before: their planes come in as object 0 (no pose, no grip material). */
static int g_moving_surfaces;

static float dot3(const float a[3], const float b[3]) {
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
}

static double qpc_us(void);

/* How far each moving thing turned up from where the last set, moved on at its speed, put it:
 * the jump a drone riding it feels at each new set. Logged once a second while something moves. */
static void check_prediction(const WorldPlane *next, uint32_t n, uint64_t next_us) {
    static double next_log;
    static float worst, sum;
    static uint32_t count;
    static uint64_t min_gap = UINT64_MAX, max_gap;
    if (g_have_world && next_us > g_world_us) {
        uint64_t gap = next_us - g_world_us;
        float dt = (float)gap * 1e-6f;
        for (uint32_t i = 0; i < n; i++) {
            if (!next[i].object) continue;
            for (uint32_t j = 0; j < g_base_count; j++) {
                const WorldPlane *o = &g_base[j];
                if (o->object != next[i].object) continue;
                float e[3];
                for (int k = 0; k < 3; k++) e[k] = next[i].origin[k] - (o->origin[k] + o->velocity[k] * dt);
                float err = sqrtf(dot3(e, e));
                if (err > worst) worst = err;
                sum += err;
                count++;
                if (gap < min_gap) min_gap = gap;
                if (gap > max_gap) max_gap = gap;
                break;
            }
        }
    }
    double now = qpc_us();
    if (count && now >= next_log) {
        logf_("moving prediction: %u samples, error mean %.1f cm max %.1f cm, sets %.0f-%.0f ms apart", count,
              100.0f * sum / (float)count, 100.0f * worst, min_gap * 1e-3, max_gap * 1e-3);
        next_log = now + 1e6;
        worst = sum = 0.0f;
        count = 0;
        min_gap = UINT64_MAX;
        max_gap = 0;
    }
}

/* Moving things' jumps, smoothed out: each new set puts a moving thing a few centimetres from
 * where the last set, carried on at its speed, had it (up to 15 cm on a bus at 43 km/h), and the
 * drone riding it felt every jump as a knock backwards. The difference is kept as an offset that
 * fades over SMOOTH_S, so the roof moves on without a step. A jump over SMOOTH_MAX is a real one
 * (a crash, a teleport) and is taken at once. */
#define MAX_TRACKED 16
static const float SMOOTH_S = 0.12f, SMOOTH_MAX = 0.4f;
typedef struct Smooth {
    uint32_t object;
    float offset[3];   /* added to the thing's planes, fading from g_world_us */
} Smooth;
static Smooth g_smooth[MAX_TRACKED];
static uint32_t g_smooth_count;

static const float *smooth_offset(uint32_t object) {
    for (uint32_t i = 0; i < g_smooth_count; i++)
        if (g_smooth[i].object == object) return g_smooth[i].offset;
    return NULL;
}

static void smooth_jumps(const WorldPlane *next, uint32_t n, uint64_t next_us) {
    float dt = (float)(next_us - g_world_us) * 1e-6f;
    float fade = expf(-dt / SMOOTH_S);
    Smooth out[MAX_TRACKED];
    uint32_t count = 0;
    for (uint32_t i = 0; i < n && count < MAX_TRACKED; i++) {
        uint32_t id = next[i].object;
        if (!id) continue;
        int seen = 0;
        for (uint32_t k = 0; k < count; k++) seen |= out[k].object == id;
        if (seen) continue;
        for (uint32_t j = 0; j < g_base_count; j++) {
            const WorldPlane *o = &g_base[j];
            if (o->object != id) continue;
            const float *was = smooth_offset(id);
            float c[3], len2 = 0.0f;
            for (int k = 0; k < 3; k++) {
                /* where the drone saw it (old prediction plus its fading offset) less where the new set puts it */
                float shown = o->origin[k] + o->velocity[k] * dt + (was ? was[k] * fade : 0.0f);
                c[k] = shown - next[i].origin[k];
                len2 += c[k] * c[k];
            }
            if (len2 < SMOOTH_MAX * SMOOTH_MAX) {
                out[count].object = id;
                memcpy(out[count].offset, c, sizeof c);
                count++;
            }
            break;
        }
    }
    memcpy(g_smooth, out, count * sizeof(Smooth));
    g_smooth_count = count;
}

/* A moving thing right by the drone that a new set leaves out (a probe the game refused, or the
 * drone's centre inside its shell, where line probes cannot see it) keeps its last planes, carried
 * on at its speed, for up to HOLD_S: a car the drone sits on does not vanish from under it for a
 * tick. Returns the new count. */
static const float HOLD_NEAR = 1.0f;
static const double HOLD_S = 0.2;
static uint32_t hold_missing(WorldPlane *next, uint32_t n, uint64_t next_us) {
    static struct { uint32_t object; uint64_t since; } held[MAX_TRACKED];
    static uint32_t held_count, logged;
    float drone[3];
    memcpy(drone, (const void *)g_bridge.position, sizeof drone);
    float dt = (float)(next_us - g_world_us) * 1e-6f;
    uint32_t keep = 0;
    for (uint32_t h = 0; h < held_count; h++) {
        int back = 0;
        for (uint32_t i = 0; i < n; i++) back |= next[i].object == held[h].object;
        if (!back) held[keep++] = held[h];
    }
    held_count = keep;
    for (uint32_t j = 0; j < g_base_count && n < MAX_PLANES; j++) {
        const WorldPlane *o = &g_base[j];
        if (!o->object) continue;
        int present = 0;
        for (uint32_t i = 0; i < n; i++) present |= next[i].object == o->object;
        if (present) continue;
        float d[3] = {o->point[0] + o->velocity[0] * dt - drone[0], o->point[1] + o->velocity[1] * dt - drone[1],
                      o->point[2] + o->velocity[2] * dt - drone[2]};
        uint32_t h = 0;
        while (h < held_count && held[h].object != o->object) h++;
        if (h == held_count) {
            /* only a thing that was right by the drone starts a hold */
            if (dot3(d, d) > HOLD_NEAR * HOLD_NEAR || held_count >= MAX_TRACKED) continue;
            held[held_count].object = o->object;
            held[held_count].since = g_world_us;
            held_count++;
            if (logged++ < 50) logf_("moving object %u left out by the probes next to the drone: kept for up to %.0f ms", o->object, HOLD_S * 1e3);
        }
        if ((double)(next_us - held[h].since) * 1e-6 > HOLD_S) continue;
        /* every plane of it the last set had, moved on to the new set's time */
        for (uint32_t k = j; k < g_base_count && n < MAX_PLANES; k++) {
            if (g_base[k].object != o->object) continue;
            WorldPlane p = g_base[k];
            for (int c = 0; c < 3; c++) {
                p.point[c] += p.velocity[c] * dt;
                p.origin[c] += p.velocity[c] * dt;
            }
            next[n++] = p;
        }
    }
    return n;
}

/* Copies the mod's latest set of planes if it is whole (not mid-write). */
static void read_world(void) {
    LONG s1 = g_bridge.world_seq;
    if (s1 & 1) return;
    MemoryBarrier();
    uint32_t n = g_bridge.plane_count;
    if (n > MAX_PLANES) n = MAX_PLANES;
    static WorldPlane copy[MAX_PLANES];
    memcpy(copy, (const void *)g_bridge.planes, n * sizeof(WorldPlane));
    float water = g_bridge.water;
    int has_water = g_bridge.has_water != 0;
    uint64_t world_us = g_bridge.world_us;
    CameraStep step = g_bridge.camera_step;
    MemoryBarrier();
    if (g_bridge.world_seq != s1 || s1 == 0) return;
    static LONG last;
    if (s1 == last && g_have_world) return;
    last = s1;
    if (!g_moving_surfaces)
        for (uint32_t i = 0; i < n; i++) copy[i].object = 0;
    check_prediction(copy, n, world_us);
    if (g_have_world && world_us > g_world_us) {
        n = hold_missing(copy, n, world_us);
        smooth_jumps(copy, n, world_us);
    }
    memcpy(g_base, copy, n * sizeof(WorldPlane));
    g_base_count = n;
    g_world_us = world_us;
    g_camera_step = step;
    g_water = water;
    g_has_water = has_water;
    g_have_world = 1;
    g_world_sets++;
}

/* Rotates v by the unit quaternion q (x, y, z, w). */
static void rotate(const float q[4], const float v[3], float out[3]) {
    float tx = 2.0f * (q[1] * v[2] - q[2] * v[1]);
    float ty = 2.0f * (q[2] * v[0] - q[0] * v[2]);
    float tz = 2.0f * (q[0] * v[1] - q[1] * v[0]);
    out[0] = v[0] + q[3] * tx + (q[1] * tz - q[2] * ty);
    out[1] = v[1] + q[3] * ty + (q[2] * tx - q[0] * tz);
    out[2] = v[2] + q[3] * tz + (q[0] * ty - q[1] * tx);
}

/* The mod probes once a game tick (about 33 ms); libfpv casts every 2 ms. Moving things' discs go on
 * at their velocity, and turn about their origin at their turn rate, so libfpv sees them on a smooth
 * path and fits their real speed and spin (and turns a drone riding them). Capped at 0.1 s so a
 * paused or stalled game does not run them away. */
static void advance_world(double now_us) {
    double age = (now_us - (double)g_world_us) * 1e-6;
    float a = (float)(age < 0.0 ? 0.0 : age > 0.1 ? 0.1 : age);
    memcpy(g_planes, g_base, g_base_count * sizeof(WorldPlane));
    g_plane_count = g_base_count;
    float fade = expf(-(float)(age < 0.0 ? 0.0 : age) / SMOOTH_S);
    for (uint32_t i = 0; i < g_plane_count; i++) {
        WorldPlane *p = &g_planes[i];
        if (!p->object) continue;
        const float *off = smooth_offset(p->object);
        for (int k = 0; k < 3; k++) {
            float o = off ? off[k] * fade : 0.0f;
            p->point[k] += p->velocity[k] * a + o;
            p->origin[k] += p->velocity[k] * a + o;
        }
        float w = sqrtf(dot3(p->angular, p->angular));
        if (w <= 0.0f) continue;
        /* dq turns by angular * a; the disc turns about the origin, the pose becomes dq * rotation. */
        float h = 0.5f * w * a, s = sinf(h) / w;
        float dq[4] = {p->angular[0] * s, p->angular[1] * s, p->angular[2] * s, cosf(h)};
        float rel[3] = {p->point[0] - p->origin[0], p->point[1] - p->origin[1], p->point[2] - p->origin[2]}, r[3], n[3];
        rotate(dq, rel, r);
        rotate(dq, p->normal, n);
        for (int k = 0; k < 3; k++) p->point[k] = p->origin[k] + r[k];
        memcpy(p->normal, n, sizeof n);
        const float *q = p->rotation;
        float m[4] = {dq[3] * q[0] + dq[0] * q[3] + dq[1] * q[2] - dq[2] * q[1],
                      dq[3] * q[1] - dq[0] * q[2] + dq[1] * q[3] + dq[2] * q[0],
                      dq[3] * q[2] + dq[0] * q[1] - dq[1] * q[0] + dq[2] * q[3],
                      dq[3] * q[3] - dq[0] * q[0] - dq[1] * q[1] - dq[2] * q[2]};
        float l = sqrtf(m[0] * m[0] + m[1] * m[1] + m[2] * m[2] + m[3] * m[3]);
        if (l > 0.5f)
            for (int k = 0; k < 4; k++) p->rotation[k] = m[k] / l;
    }
}

static double qpc_us(void) {
    LARGE_INTEGER c, f;
    QueryPerformanceCounter(&c);
    QueryPerformanceFrequency(&f);
    return (double)c.QuadPart * 1e6 / (double)f.QuadPart;
}

/* libfpv's rays, answered from the planes: the nearest disc the ray enters within max_distance.
 * Before the mod's first set arrives, a flat floor at the spawn ground keeps the drone up.
 * Fills hit and returns the plane's index; -1 for the floor or no hit (a miss leaves hit untouched). */
static int cast(const float o[3], const float d[3], float max_distance, fpv_raycast_hit *hit) {
    float best = max_distance;
    int index = -1;
    const float *normal = NULL;
    static const float up[3] = {0.0f, 0.0f, 1.0f};
    uint32_t object = 0;
    if (!g_have_world) {
        if (d[2] < -1e-4f) {
            float t = (o[2] - g_ground) / -d[2];
            if (t < 0.0f) t = 0.0f;
            if (t <= best) {
                best = t;
                normal = up;
            }
        }
    }
    for (uint32_t i = 0; i < g_plane_count; i++) {
        const WorldPlane *p = &g_planes[i];
        float facing = dot3(d, p->normal);
        if (facing > -1e-4f) continue; /* the ray runs along it or away from it */
        float rel[3] = {o[0] - p->point[0], o[1] - p->point[1], o[2] - p->point[2]};
        /* Surfaces count as a little proud of where the probe found them: the game's collision
         * mesh sits a little inside what it draws (g_surface_margin). */
        float height = dot3(rel, p->normal) - g_surface_margin;
        if (height < -0.5f) continue; /* well behind it: the other side of that surface */
        float t = height > 0.0f ? height / -facing : 0.0f;
        if (t > best) continue;
        float q[3] = {rel[0] + d[0] * t, rel[1] + d[1] * t, rel[2] + d[2] * t};
        if (dot3(q, q) > p->radius * p->radius) continue;
        best = t;
        normal = p->normal;
        object = p->object;
        index = (int)i;
    }
    if (!normal) return -1;
    hit->distance = best;
    memcpy(hit->normal, normal, sizeof hit->normal);
    hit->material = object ? MOVING_MATERIAL : 0;
    hit->object_id = object;
    return index;
}

/* The same, with the pose of a moving thing hit, so libfpv rides its planes along with it. */
static int raycast_ex(void *user, const float o[3], const float d[3], float max_distance, fpv_raycast_hit_ex *hx) {
    (void)user;
    hx->hit.distance = -1.0f;
    int i = cast(o, d, max_distance, &hx->hit);
    if (hx->hit.distance < 0.0f) return 0;
    if (i >= 0 && g_planes[i].object && hx->struct_size >= offsetof(fpv_raycast_hit_ex, object_rotation) + 16) {
        hx->flags = FPV_RAYCAST_HIT_POSE;
        memcpy(hx->object_position, g_planes[i].origin, sizeof hx->object_position);
        static const float identity[4] = {0.0f, 0.0f, 0.0f, 1.0f};
        const float *q = g_planes[i].rotation;
        int known = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3] >= 0.25f;
        memcpy(hx->object_rotation, known ? q : identity, sizeof hx->object_rotation);
    }
    return 1;
}

/* Moves the camera position `pos` out in front of any disc it is closer to than CAMERA_CLEARANCE
 * (or a little behind), along that disc's normal. The drone itself may touch the surface now (the
 * collision margin is small); its lens must not show what lies behind it. */
static void clear_camera(float pos[3]) {
    for (int pass = 0; pass < 2; pass++) {
        for (uint32_t i = 0; i < g_plane_count; i++) {
            const WorldPlane *p = &g_planes[i];
            float rel[3] = {pos[0] - p->point[0], pos[1] - p->point[1], pos[2] - p->point[2]};
            float h = dot3(rel, p->normal);
            if (h >= CAMERA_CLEARANCE || h < -0.15f) continue;
            float onp[3] = {rel[0] - p->normal[0] * h, rel[1] - p->normal[1] * h, rel[2] - p->normal[2] * h};
            if (dot3(onp, onp) > p->radius * p->radius) continue;
            float push = CAMERA_CLEARANCE - h;
            for (int k = 0; k < 3; k++) pos[k] += p->normal[k] * push;
        }
    }
}

/* Friction on moving things for a quad with props of `prop_radius` m: 0.9 for whoops (props up to
 * 50 mm across), rising to 1.5 for 5" props and 1.8 for 7" and up. */
static float riding_grip(float prop_radius) {
    const float small = 0.025f, five = 0.0635f, seven = 0.0889f;
    float extra;
    if (!(prop_radius > small)) extra = 0.0f;
    else if (prop_radius < five) extra = 0.6f * (prop_radius - small) / (five - small);
    else if (prop_radius < seven) extra = 0.6f + 0.3f * (prop_radius - five) / (seven - five);
    else extra = 0.9f;
    return MOVING_FRICTION + extra * (float)g_riding_grip * 0.01f;
}

/* Sets the moving things' material for the quad flying now, when its props' size changes. */
static void update_riding_grip(const fpv_frame *f) {
    static float set_for = -1.0f;
    if (f->struct_size < offsetof(fpv_frame, prop_radius) + sizeof f->prop_radius) return;
    float r = f->prop_radius;
    if (!(r > 0.0f) || fabsf(r - set_for) < 0.001f) return;
    set_for = r;
    fpv_material grip = {MOVING_RESTITUTION, riding_grip(r), 0};
    fpv_result res = fpv_material_set(MOVING_MATERIAL, &grip);
    logf_("riding grip %.2f for %.0f mm props: %s", grip.friction, r * 2000.0f, res == FPV_OK ? "ok" : fpv_last_error());
}

static void store_row(uintptr_t cam, int offset, const float v[3]) {
    float *p = (float *)(cam + offset);
    __m128 row = _mm_set_ps(p[3], v[2], v[1], v[0]); /* keep the game's w */
    _mm_store_ps(p, row);
}

static void store_position(uintptr_t cam, const float pos[3]) {
    float out[4];
    int16_t sector[2];
    for (int i = 0; i < 2; i++) {
        float s = truncf(pos[i] * (1.0f / SECTOR));
        sector[i] = (int16_t)s;
        out[i] = pos[i] - s * SECTOR;
    }
    out[2] = pos[2];
    memcpy(&out[3], sector, 4);
    _mm_store_ps((float *)(cam + CAM_POS), _mm_loadu_ps(out));
}

static int finite3(const float v[3]) {
    return isfinite(v[0]) && isfinite(v[1]) && isfinite(v[2]);
}

#include "camera_step.h"
#include "camera_clock.h"
#ifdef LEONIDA_JITTER_TEST
#include "jitter_test.h"
#endif

/* The game's wind, as the mod reads it (its mean over a few seconds): libfpv flies the drone in
 * it and adds the gusts, the stronger wind higher up and the lee of what the probes found. The
 * player enables it or scales it in libfpv's window (Fly > Wind), which shows it before a
 * flight too. Without it (another game build): still air, as before. */
static float g_wind[3]; /* what libfpv was given last */
static int g_have_wind = -1;

static void apply_wind(void) {
    float w[3];
    memcpy(w, (const void *)g_bridge.wind, sizeof w);
    int have = g_bridge.wind_valid && finite3(w);
    if (!have) memset(w, 0, sizeof w);
    if (have == g_have_wind && fabsf(w[0] - g_wind[0]) + fabsf(w[1] - g_wind[1]) <= 0.02f) return;
    fpv_wind wind;
    fpv_wind_defaults(&wind);
    wind.velocity[0] = w[0];
    wind.velocity[1] = w[1];
    fpv_result r = fpv_wind_set(have ? &wind : NULL);
    if (have != g_have_wind)
        logf_("wind: %s: %s", have ? "the game's, from the mod" : "none from the game (still air)", r == FPV_OK ? "ok" : fpv_last_error());
    g_have_wind = have;
    memcpy(g_wind, w, sizeof g_wind);
}

/* Now and then in a flight: what the game gives and what the drone gets of it. */
static void log_wind(const fpv_frame *f) {
    if (g_have_wind != 1) return;
    float from = atan2f(-g_wind[0], -g_wind[1]) * 57.29578f;
    logf_("wind: the game's %.1f m/s from %.0f deg (0 north, 90 east); at the drone %.1f m/s", sqrtf(g_wind[0] * g_wind[0] + g_wind[1] * g_wind[1]),
          from < 0.0f ? from + 360.0f : from, sqrtf(f->wind[0] * f->wind[0] + f->wind[1] * f->wind[1] + f->wind[2] * f->wind[2]));
}

/* Writes the drone camera into the game's camera object, unless the mod has let go of it. Every
 * read of the object, its vtable too, happens while `writing` is 1: the mod waits for 0 before it
 * lets the game destroy the camera. */
static void write_camera(const fpv_camera *c) {
    static uintptr_t vtable, vtable_for;
    InterlockedExchange(&g_bridge.writing, 1);
    uintptr_t cam = (uintptr_t)InterlockedCompareExchange64((volatile LONG64 *)&g_bridge.camera, 0, 0);
    int changed = cam != vtable_for;
    if (changed) {
        /* Remember what the object is, so a camera the game reused for something else is never
         * written. */
        vtable_for = cam;
        vtable = cam ? *(volatile uintptr_t *)cam : 0;
    }
    if (cam && *(volatile uintptr_t *)cam == vtable && finite3(c->position) && finite3(c->forward)) {
        store_row(cam, CAM_RIGHT, c->right);
        store_row(cam, CAM_FORWARD, c->forward);
        store_row(cam, CAM_UP, c->up);
        store_position(cam, c->position);
        float fov = c->fov_y_degrees;
        if (fov < 1.0f) fov = 1.0f;
        if (fov > 150.0f) fov = 150.0f;
        *(volatile float *)(cam + CAM_FOV) = fov;
        InterlockedIncrement(&g_bridge.writes);
    }
    InterlockedExchange(&g_bridge.writing, 0);
    if (changed) logf_("camera object %#llx (vtable %#llx)", (unsigned long long)cam, (unsigned long long)vtable);
}

/* Motor sound: libfpv mixes it; we play it through waveOut, 48 kHz stereo float, in 10 ms
 * buffers (about 80 ms queued, so a busy moment in the game doesn't starve the device).
 * Silence when no drone flies. */
enum { AUDIO_RATE = 48000, AUDIO_FRAMES = 480, AUDIO_BUFFERS = 8 };
#define MOTOR_HEADROOM 0.4f

/* "Sound tone: Soft" (the default): a gentle high shelf that turns down the motors' whine and
 * the harsh top of their buzz. Two one-pole low-passes at about 3.2 kHz; what lies above them
 * is kept at 30%, so the sound is calmer but not muffled. */
static volatile LONG g_soft_tone = 1;
static volatile LONG g_menu_mouse_open;
static volatile LONG g_legacy_allow_open;

typedef struct Shaper {
    float a[2], b[2]; /* the shelf's two low-passes, per channel */
    float power;      /* loudness follower (mean square) */
    float peak;       /* loudest RMS since the last report */
} Shaper;

/* Top end: a gentle compressor that only touches the loudest sound (small quads like the
 * Air65 at full throttle). Above COMP_LEVEL (RMS) the rise is cut to a quarter, and the highs
 * are turned down further in step, since that's where it screams. Hover and cruising sit below
 * it and are left alone. */
#define COMP_LEVEL 0.20f
#define COMP_RATIO 4.0f

static void shape(float *s, int frames, Shaper *st, int soft) {
    const float k = 0.342f;      /* 1 - exp(-2*pi*3200/48000) */
    const float attack = 1.04e-3f;  /* about 20 ms */
    const float release = 5.2e-5f;  /* about 400 ms */
    for (int f = 0; f < frames; f++) {
        float l = s[f * 2], r = s[f * 2 + 1];
        float p = 0.5f * (l * l + r * r);
        st->power += (p > st->power ? attack : release) * (p - st->power);
        float rms = sqrtf(st->power);
        if (rms > st->peak) st->peak = rms;
        float gain = rms > COMP_LEVEL ? powf(COMP_LEVEL / rms, 1.0f - 1.0f / COMP_RATIO) : 1.0f;
        float keep = (soft ? 0.30f : 1.0f) * gain; /* share of the highs left */
        for (int c = 0; c < 2; c++) {
            float x = s[f * 2 + c];
            st->a[c] += k * (x - st->a[c]);
            st->b[c] += k * (st->a[c] - st->b[c]);
            s[f * 2 + c] = (st->b[c] + keep * (x - st->b[c])) * gain;
        }
    }
}

static DWORD WINAPI audio_thread(void *arg) {
    (void)arg;
    if (fpv_audio_configure(AUDIO_RATE, 2) != FPV_OK) {
        logf_("audio: libfpv refused 48 kHz stereo: %s", fpv_last_error());
        return 0;
    }
    WAVEFORMATEX fmt = {0};
    fmt.wFormatTag = WAVE_FORMAT_IEEE_FLOAT;
    fmt.nChannels = 2;
    fmt.nSamplesPerSec = AUDIO_RATE;
    fmt.wBitsPerSample = 32;
    fmt.nBlockAlign = 8;
    fmt.nAvgBytesPerSec = AUDIO_RATE * 8;
    HANDLE ev = CreateEventW(NULL, FALSE, FALSE, NULL);
    HWAVEOUT out;
    MMRESULT r = waveOutOpen(&out, WAVE_MAPPER, &fmt, (DWORD_PTR)ev, 0, CALLBACK_EVENT);
    if (r != MMSYSERR_NOERROR) {
        logf_("audio: waveOutOpen failed (%u)", r);
        return 0;
    }
    static float samples[AUDIO_BUFFERS][AUDIO_FRAMES * 2];
    static WAVEHDR hdr[AUDIO_BUFFERS];
    for (int i = 0; i < AUDIO_BUFFERS; i++) {
        hdr[i].lpData = (LPSTR)samples[i];
        hdr[i].dwBufferLength = sizeof samples[i];
        waveOutPrepareHeader(out, &hdr[i], sizeof hdr[i]);
        hdr[i].dwFlags |= WHDR_DONE;
    }
    logf_("audio: playing motor sound through the default device (%d ms queued)", AUDIO_BUFFERS * AUDIO_FRAMES * 1000 / AUDIO_RATE);
    Shaper shaper = {0};
    int primed = 0;
    unsigned dropouts = 0, low = 0;
    ULONGLONG reported = GetTickCount64();
    for (;;) {
        /* A dropout: every buffer had played out before we refilled one, so the device went
         * silent for a moment (a click or stutter). "Low": only one buffer was left. */
        int queued = 0;
        for (int i = 0; i < AUDIO_BUFFERS; i++)
            if (!(hdr[i].dwFlags & WHDR_DONE)) queued++;
        if (primed && g_drone) {
            if (queued == 0) dropouts++;
            else if (queued == 1) low++;
        }
        for (int i = 0; i < AUDIO_BUFFERS; i++) {
            if (!(hdr[i].dwFlags & WHDR_DONE)) continue;
            if (g_drone && !g_parked && g_water_state != 1) { /* 1: it sinks, its motors are dead */
                fpv_audio_read(samples[i], AUDIO_FRAMES);
                shape(samples[i], AUDIO_FRAMES, &shaper, g_soft_tone);
            } else memset(samples[i], 0, sizeof samples[i]);
            hdr[i].dwFlags &= ~WHDR_DONE;
            waveOutWrite(out, &hdr[i], sizeof hdr[i]);
        }
        primed = 1;
        ULONGLONG t = GetTickCount64();
        if (t - reported >= 10000) {
            if (dropouts || low) logf_("audio: %u dropouts, %u near-dropouts in the last 10 s", dropouts, low);
            if (shaper.peak > 0.01f)
                logf_("audio: loudest %.3f RMS in the last 10 s (compressor above %.2f)", shaper.peak, COMP_LEVEL);
            shaper.peak = 0;
            dropouts = low = 0;
            reported = t;
        }
        WaitForSingleObject(ev, 50);
    }
}

static void start_audio(void) {
    HANDLE t = CreateThread(NULL, 0, audio_thread, NULL, 0, NULL);
    if (t) {
        SetThreadPriority(t, THREAD_PRIORITY_TIME_CRITICAL);
        CloseHandle(t);
    }
}

/* ---------------------------------------------------------------------------------------------
 * Settings: the menu's options (F4 in the game), kept in <mod folder>\larpfpv.ini. libfpv keeps
 * its own copy of some of them in its settings.json too; ours is applied over it at start.
 * ------------------------------------------------------------------------------------------- */
enum {
    O_PRESET, O_VIDEO, O_ASPECT, O_OSD, O_TILT, O_FOV, O_RATES, O_THR_EXPO, O_HEAR,
    O_MOTOR_VOL, O_BEEP_VOL, O_WIND_VOL, O_TONE, O_PROPS, O_SIGNAL_LOSS, O_CONFIGURATOR, O_PHYSICS, O_PILOT_GEAR, O_WAR_MODE,
    O_NPC_REACTIONS, O_COUNT
};
_Static_assert(O_COUNT <= MAX_OPTIONS, "options");

typedef struct OptDesc {
    const wchar_t *key;
    const char *label;
    int count, def;
} OptDesc;

static const OptDesc OPTS[O_COUNT] = {
    {L"preset", "Drone", 1, 0},
    {L"video", "Video", 2, 1},
    {L"aspect", "Aspect ratio", 2, 1},
    {L"osd", "OSD", 6, 0},
    {L"camera_angle", "Camera angle", 34, 0},
    {L"fov", "Field of view", 10, 4}, /* 70 to 150 degrees; 0 was "Preset", 100 on every quad */
    {L"rates", "Rates", 6, 0},
    {L"throttle_expo", "Throttle expo", 5, 0},
    {L"hear_from", "Hear the drone from", 2, 0},
    {L"motor_volume", "Motor volume", 21, 10},
    {L"beep_volume", "Beep volume", 21, 1},
    {L"wind_volume", "Wind noise", 21, 1},
    {L"sound_tone", "Sound tone", 2, 0},
    {L"props", "Props in view", 2, 0},
    {L"signal_loss_off", "Analog signal loss", 2, 0},
    {L"configurator", "Betaflight Configurator", 1, 0},
    {L"physics", "Physics", 5, 0}, /* Classic: libfpv's own model */
    {L"pilot_gear", "Pilot gear", 2, 1}, /* read by the mod at take-off and fly-on */
    {L"war_mode", "War mode", 2, 0}, /* the war drone only; it explodes on vehicles and people (mod: war.rs) */
    {L"npc_reactions", "NPC reactions", 2, 1},
};

static int g_opt[O_COUNT];
static uint32_t g_pending;      /* options waiting to be applied (bit per O_*) */
static ULONGLONG g_pending_at;
static wchar_t g_ini[MAX_PATH * 2];
static int g_reactions_changed; /* preserve the TOML default until the pilot chooses */
static wchar_t g_custom_rates[MAX_PATH * 2];
static int g_overlay_key;       /* optional larpfpv.ini overlay_key (fpv_key, 0 = unset) */
static char g_active_preset[128];
static int g_active_preset_known;
static int g_wind_enabled;
static int g_preset_picked;
static float g_armed_seconds;
static uint32_t g_impact_count;

/* A gentle touch with the belly: 1 on a wall, 2 on a ceiling, 0 for anything else. */
static int tap_kind(const float q[4], const fpv_impact *hit) {
    if (hit->speed > 5.0f) return 0;
    const float *n = hit->normal;
    float up[3] = {2 * (q[0] * q[2] + q[3] * q[1]), 2 * (q[1] * q[2] - q[3] * q[0]), 1 - 2 * (q[0] * q[0] + q[1] * q[1])};
    if (n[0] * up[0] + n[1] * up[1] + n[2] * up[2] < 0.6f) return 0;
    return n[2] < -0.5f ? 2 : fabsf(n[2]) <= 0.5f ? 1 : 0;
}
static int g_rth_state;
static int g_rth_aux_kind;
static int g_rth_aux_index = -1;
static uint32_t g_rth_aux_flags;
static double g_rth_started_us;
static float g_rth_target_z;
static float g_rth_thr_hover = 0.40f;
static float g_rth_base_axes[4];
static int g_rth_has_base;
static int g_rth_btn_was;
/* The device's own switches (aux) hold this same control for an action of theirs. */
static int bind_held_too(const fpv_raw_radio *rr, int kind, int index) {
    for (int k = 0; k < 6; k++)
        if (rr->aux_kind[k] == kind && rr->aux_index[k] == index && (rr->aux_flags[k] & 4u)) return 1;
    return 0;
}
/* Whether a bound control was just pressed. One that is also held for something else counts once it
 * is let go early, or a hold would do both. */
static int bind_pressed(const fpv_raw_radio *rr, int kind, int index, int pressed, int *was, double *since) {
    int fired = pressed && !*was;
    if (bind_held_too(rr, kind, index)) {
        if (fired) *since = qpc_us();
        fired = !pressed && *was && *since > 0.0 && qpc_us() - *since < 800000.0;
    }
    if (!pressed) *since = 0.0;
    *was = pressed;
    return fired;
}
static int g_rth_disarm_hold;
static int g_rth_hold_arm_seen;
static double g_rth_hold_arm_us;
static double g_rth_touch_us;
static double g_rth_disarm_us;
static float g_rth_land_off[2] = {4.0f, 0.0f};
static float g_rth_start_dist;
static float g_rth_start_agl;

static int is_wing_preset(const char *preset) {
    return !strcmp(preset, "tbs-chupito") || !strcmp(preset, "tbs-mojito-gt");
}

static int on_wing(void) {
    return g_active_preset_known && is_wing_preset(g_active_preset);
}
static AnalogPublish analog_publish;
static float g_angle_limit = 60.0f; /* Betaflight's Angle mode lean at full stick, degrees */
/* The radio and the gamepad each keep their own switches for Return home and recording: [1] is the
 * gamepad's. The g_rth_aux_* and g_rec_* in use are those of whichever flies. */
typedef struct HostBind {
    int kind, index;
    uint32_t flags;
} HostBind;
static HostBind g_rth_bind[2] = {{0, -1, 0}, {0, -1, 0}}, g_rec_bind[2] = {{0, -1, 0}, {0, -1, 0}};
/* Held to zoom and to tilt. The gamepad's start on the D-pad: up and down zoom, right and left tilt. */
enum { HOLDS = 4 };
static const wchar_t *const HOLD_NAMES[HOLDS] = {L"zoom_in", L"zoom_out", L"tilt_up", L"tilt_down"};
static const HostBind HOLD_FIRST[HOLDS][2] = {
    {{0, -1, 0}, {2, 11, 0}}, {{0, -1, 0}, {2, 12, 0}}, {{0, -1, 0}, {2, 14, 0}}, {{0, -1, 0}, {2, 13, 0}}};
static HostBind g_hold_bind[HOLDS][2];
static int g_pad_flies;         /* the gamepad was the last of the two to fly */
static int g_pad_flip = -1;     /* the gamepad button the mod uses to flip upright, saved */
static int pad_in_menu(void);
static float g_cam_tilting; /* held on the keyboard, the radio or the pad: -1 to 1, less for a light press */
static float g_cam_zooming;
static OverlayGrid overlay_grid;
static OverlayOsd overlay_osd;

static void save_settings(void);
static void host_bind_load(const wchar_t *name, HostBind bind[2]);
#include "leds.h"
#include "race_state.h"
#include "camera_mode.h"
#include "record.h"
#include "update.h"

/* The shared libfpv setting used to default to on even when the host supplied
 * no wind. Only an explicit choice in this installation should enable it. */
static void save_wind_switch(int enabled) {
    g_wind_enabled = enabled ? 1 : 0;
    g_bridge.wind_enabled = (uint32_t)g_wind_enabled;
    if (!WritePrivateProfileStringW(L"settings", L"wind_enabled", enabled ? L"1" : L"0", g_ini))
        logf_("wind: could not save wind_enabled in leonidafpv.ini (%lu)", GetLastError());
}

static void load_wind_switch(void) {
    int enabled = GetPrivateProfileIntW(L"settings", L"wind_enabled", 0, g_ini) == 1;
    g_wind_enabled = enabled;
    g_bridge.wind_enabled = (uint32_t)enabled;
    fpv_wind_use_host_switch(enabled, save_wind_switch);
    logf_("wind simulation: %s (leonidafpv.ini)", enabled ? "on" : "off");
}

static void start_analog(const wchar_t *folder) {
    /* Use the packaged receiver by default. Mode 0 skips DXGI entirely. */
    int mode = GetPrivateProfileIntW(L"settings", L"analog_gpu", 2, g_ini);
    if (mode != 1 && mode != 2) return;
    wchar_t path[MAX_PATH * 2];
    if (_snwprintf(path, MAX_PATH * 2, L"%ls\\analog.dll", folder) < 0) return;
    HMODULE dll = LoadLibraryExW(path, NULL, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
    if (!dll) {
        logf_("analog: optional receiver unavailable (%lu)", GetLastError());
        return;
    }
    FARPROC proc = GetProcAddress(dll, "analog_start_v2");
    AnalogStart start = NULL;
    memcpy(&start, &proc, sizeof(start));
    /* Keep the module resident for the lifetime of the translator. */
    if (start) analog_publish = start(logf_, mode);
    if (analog_publish) record_connect(dll);
    proc = GetProcAddress(dll, "overlay_grid");
    if (analog_publish && proc) memcpy(&overlay_grid, &proc, sizeof overlay_grid);
    else logf_("analog: incompatible receiver, reinstall the matching analog.dll");
    proc = GetProcAddress(dll, "overlay_osd");
    if (analog_publish && proc) memcpy(&overlay_osd, &proc, sizeof overlay_osd);
}

/* The player looks through the drone's camera, with no menu over it. */
/* A stutter stops the game for a moment, which pauses the drone like the pause menu does. The analog
 * picture and the grid stay on through it: without this the static cut to a clean picture. */
static int paused_for_long(void) {
    static double since;
    if (!fpv_is_paused()) since = 0;
    else if (since == 0) since = qpc_us();
    return since != 0 && qpc_us() - since > 400000.0;
}

static int picture_shown(void) {
    return !g_bridge.view && !(g_bridge.overlay_open & 1) && !g_menu_mouse_open && g_bridge.state == STATE_FLYING &&
           g_bridge.camera && !g_parked && !paused_for_long();
}

/* The movie's OSD would be in the video. With OSD in video off, this goes over the picture instead. */
static void send_pilot_osd(void) {
    static char shown[sizeof g_bridge.pilot_osd];
    if (!overlay_osd) return;
    if (g_bridge.rec_state != 1 || g_bridge.rec_osd || (g_bridge.overlay_open & 1) || g_menu_mouse_open ||
        g_bridge.state != STATE_FLYING || g_parked || fpv_is_paused()) {
        overlay_osd(NULL);
        return;
    }
    const LONG seq = g_bridge.pilot_seq;
    if (!(seq & 1)) {
        char now[sizeof shown];
        MemoryBarrier();
        memcpy(now, g_bridge.pilot_osd, sizeof now);
        MemoryBarrier();
        if (g_bridge.pilot_seq == seq) memcpy(shown, now, sizeof shown);
    }
    shown[sizeof shown - 1] = 0;
    overlay_osd(shown);
}

static int send_analog(const fpv_frame *frame) {
    const fpv_video_feed *v = frame ? &frame->video_feed : NULL;
    static int previous;
    int on = v && g_opt[O_VIDEO] == 0 && picture_shown();
    if (on != previous) {
        previous = on;
        logf_("analog: %s", on ? "FPV active" : "bypass");
    }
    if (!on) { analog_publish(NULL); return 0; }
    /* F4 selects analog independently of the preset's own transmitter. */
    int pal = v->system == FPV_VIDEO_PAL;
    int valid = v->system != FPV_VIDEO_DIGITAL && v->luma_cycles >= 40 && v->luma_cycles <= 360 &&
                v->chroma_cycles >= 10 && v->chroma_cycles <= 180;
    AnalogFeed a = {pal ? 576u : 480u, valid ? v->field : (unsigned)(GetTickCount64() / 17),
                    g_opt[O_ASPECT] != 0, valid ? v->luma_cycles : 205.f, valid ? v->chroma_cycles : 52.66f,
                    valid && v->sharpening >= 0 && v->sharpening <= 1 ? v->sharpening : .55f, {0}};
    if (!g_opt[O_SIGNAL_LOSS] && valid && (v->flags & FPV_VIDEO_FEED_NOISE) &&
        v->line_count >= a.height/2 && v->line_count <= sizeof(a.link.lines)/8) {
        a.link.count = v->line_count;
        a.link.roll = v->roll;
        a.link.boost = v->chroma_boost;
        a.link.sweep = v->hue_sweep;
        memcpy(a.link.tint, v->chroma_tint, sizeof a.link.tint);
        memcpy(a.link.lines, v->lines, 8 * v->line_count);
    }
    // F4 owns the visual effect even when the shared profile disables line data.
    // Keep the close picture clean and let actual link fades exceed the range curve.
    float pilot[3];
    memcpy(pilot, g_bridge.pilot, sizeof pilot);
    if (!g_bridge.pilot_valid || !finite3(pilot)) memcpy(pilot, g_bridge.spawn, sizeof pilot);
    /* The original pilot can be across the map from today's player.
     * libfpv saved their LOS camera alongside the recorded position. */
    if ((frame->flags & FPV_DRONE_REPLAY) && finite3(frame->los_camera.position))
        memcpy(pilot, frame->los_camera.position, sizeof pilot);
    float x=frame->position[0]-pilot[0], y=frame->position[1]-pilot[1], z=frame->position[2]-pilot[2];
    float distance=sqrtf(x*x+y*y+z*z);
    if (!g_opt[O_SIGNAL_LOSS]) {
        // Start at 25 m, build to 15% by 100 m, then meet the original curve at 300 m.
        float range = distance < 100.f ? fmaxf(0.f, (distance-25.f)*.002f)
                    : distance < 300.f ? .15f + (distance-100.f)*.00113f
                    : (distance-65.f)/625.f;
        float fade=fmaxf(0.f,(frame->video.noise-.06f)/.94f);
        a.link.loss=fminf(0.52f,fmaxf(range,fade));
        if (!a.link.count && a.link.loss>0) a.field=(unsigned)(GetTickCount64()/17);
    }
    static int prev_mode=-1;
    static ULONGLONG next_log;
    int mode=g_opt[O_SIGNAL_LOSS] ? 0 : a.link.count ? 2 : 1;
    ULONGLONG now=GetTickCount64();
    if (mode!=prev_mode || now>=next_log) {
        prev_mode=mode;
        next_log=now+3000;
        logf_("analog: link=%s lines=%u distance=%.0fm noise=%.3f loss=%.3f",
              mode==2 ? "native+range" : mode ? "local" : "off",a.link.count,distance,frame->video.noise,a.link.loss);
    }
    return analog_publish(&a) && mode;
}
#define RATES_CUSTOM 5
static const char *const RATE_NAMES[6] = {"Keep current", "Beginner", "Betaflight default", "Freestyle", "Racing", "Custom (CLI)"};
/* Betaflight "Actual" rates: centre sensitivity / 10, max rate / 10, expo in %. */
static const int RATE_SET[5][3] = {{0, 0, 0}, {10, 45, 30}, {7, 67, 0}, {20, 75, 50}, {25, 85, 40}};
static const char *const EXPO_NAMES[5] = {"Keep (Configurator)", "0", "0.20", "0.40", "0.60"};
static const int EXPO_SET[5] = {0, 0, 20, 40, 60};
static const char *const PHYSICS_NAMES[5] = {"Classic", "V3", "V3, gravity x1.3", "V3, gravity x1.5", "V3, gravity x1.7"};
static int g_battery_drain; /* larpfpv.ini battery_drain = 1: the pack empties, across restarts */
/* larpfpv.ini radio_only_flying (default 1): while a radio is connected, the drone listens to it
 * alone. The gamepad stays the character's: it neither flies nor flips the drone. A radio that
 * drops out failsafes; once the drone has disarmed, the gamepad flies it (from disarmed). Without a
 * radio the gamepad flies as before. (The character never gets the gamepad during a flight:
 * pad_block.rs in the mod.) */
static int g_radio_only = 1;
static int g_airmode = 1;
static int g_stick_mode = 2; /* 1 to 4: how a gamepad flies, and what the calibration starts with */
static volatile LONG g_menu_wheel_delta;
static int16_t g_menu_wheel_seq;
static const char *const DEFAULT_PRESET = "Freestyler (5\" 6S)";
#define MAVIC_NAME "DJI Mavic 3" /* the drone camera mode flies */
#define MAVIC_PRESET "dji-mavic3"

static int g_pad_holds; /* a radio is connected, but the gamepad has the drone armed */
static void sync_radio_flags_bridge(void) {
    LONG w = InterlockedExchange(&g_menu_wheel_delta, 0);
    if (w != 0) g_menu_wheel_seq = (int16_t)(g_menu_wheel_seq + (int16_t)(w / WHEEL_DELTA));
    g_bridge.radio_only = (uint32_t)((g_radio_only != 0) | ((g_airmode != 0) << 1) | (g_pad_flies << 2) | (g_pad_holds << 3) | (g_swap_hold << 4) | ((g_stick_mode - 1) << 6) | (((uint32_t)(uint16_t)g_menu_wheel_seq) << 16));
}

static int opt_count(int i) {
    if (i == O_PRESET) {
        uint32_t n = fpv_preset_count();
        return n ? (int)n : 1;
    }
    return OPTS[i].count;
}

static const char *preset_name(int i) {
    return fpv_preset_count() ? fpv_preset_name((uint32_t)i) : NULL;
}

static void opt_text(int i, char *out, size_t n) {
    int v = g_opt[i];
    static const char *const OSD[6] = {"DJI Avata 2", "DJI O4", "Antigravity A1", "Betaflight", "Simple", "Off"};
    switch (i) {
    case O_PRESET: snprintf(out, n, "%s", preset_name(v) ? preset_name(v) : "default"); break;
    case O_VIDEO: snprintf(out, n, "%s", v ? "Digital" : "Analog"); break;
    case O_ASPECT: snprintf(out, n, "%s", v ? "16:9" : "4:3"); break;
    case O_OSD: snprintf(out, n, "%s", OSD[v]); break;
    case O_TILT:
        if (v == 0) snprintf(out, n, "Preset");
        else snprintf(out, n, "%d\xC2\xB0", -85 + (v - 1) * 5);
        break;
    case O_FOV:
        snprintf(out, n, "%d\xC2\xB0", 60 + v * 10);
        break;
    case O_RATES: snprintf(out, n, "%s", RATE_NAMES[v]); break;
    case O_THR_EXPO: snprintf(out, n, "%s", EXPO_NAMES[v]); break;
    case O_HEAR: snprintf(out, n, "%s", v ? "Character" : "Drone"); break;
    case O_MOTOR_VOL:
    case O_BEEP_VOL:
    case O_WIND_VOL: snprintf(out, n, "%d%%", v * 10); break;
    case O_TONE: snprintf(out, n, "%s", v ? "Natural" : "Soft"); break;
    case O_PROPS: snprintf(out, n, "%s", v ? "Off" : "On"); break;
    case O_SIGNAL_LOSS: snprintf(out, n, "%s", v ? "Off" : "On"); break;
    case O_CONFIGURATOR: snprintf(out, n, "%s", g_bridge.configurator[0] ? g_bridge.configurator : "off"); break;
    case O_PHYSICS: snprintf(out, n, "%s", PHYSICS_NAMES[v]); break;
    case O_PILOT_GEAR:
    case O_NPC_REACTIONS:
    case O_WAR_MODE: snprintf(out, n, "%s", v ? "On" : "Off"); break;
    default: out[0] = 0;
    }
}

static void publish_menu(void) {
    InterlockedIncrement(&g_bridge.menu_seq); /* odd: being written */
    MemoryBarrier();
    g_bridge.opt_count = O_COUNT;
    for (int i = 0; i < O_COUNT; i++) {
        g_bridge.opt_values[i] = g_opt[i];
        snprintf(g_bridge.opt_labels[i], sizeof g_bridge.opt_labels[i], "%s", OPTS[i].label);
        opt_text(i, g_bridge.opt_texts[i], sizeof g_bridge.opt_texts[i]);
    }
    MemoryBarrier();
    InterlockedIncrement(&g_bridge.menu_seq); /* even: whole */
}

static void cli(const char *commands) {
    char *out = NULL;
    fpv_result r = fpv_cli_exec(commands, &out);
    char first[80];
    snprintf(first, sizeof first, "%s", commands);
    char *nl = strchr(first, '\n');
    if (nl) *nl = 0;
    if (r == FPV_OK) logf_("betaflight cli \"%s...\": ok", first);
    else logf_("betaflight cli \"%s...\" failed: %s (is Configurator connected in CLI mode?)", first, fpv_last_error());
    if (out) fpv_free(out);
}

static void war_apply(void);
enum { MODE_ANGLE, MODE_SWITCH, MODE_ACRO }; /* see cli_flight_mode */
static void cli_flight_mode(int how);
static int g_swap_after = -1;   /* MODE_... for when the hold after a swap in the air ends */
static void camera_quad_picked(const char *name);
static void camera_quad_remember(const char *name, const char *shown);
static void camera_set_mode(int on);
static char g_fpv_shown[128]; /* the FPV quad picked last, by its name in the menu */
static void apply_option(int i, int changed);
static int current_preset(char *out, size_t n);
static void seed_new_quads(void);

static int ascii_tolower(int c) {
    return (c >= 'A' && c <= 'Z') ? c + ('a' - 'A') : c;
}

static int ascii_strncasecmp(const char *a, const char *b, size_t n) {
    for (size_t i = 0; i < n; i++) {
        int ca = ascii_tolower((unsigned char)a[i]);
        int cb = ascii_tolower((unsigned char)b[i]);
        if (ca != cb || ca == 0) return ca - cb;
    }
    return 0;
}

static int ascii_strcasecmp(const char *a, const char *b) {
    while (*a && *b) {
        int ca = ascii_tolower((unsigned char)*a++);
        int cb = ascii_tolower((unsigned char)*b++);
        if (ca != cb) return ca - cb;
    }
    return ascii_tolower((unsigned char)*a) - ascii_tolower((unsigned char)*b);
}

/* Parses and sanitizes Betaflight CLI rate/expo lines from `in` into `out` (newline-separated,
 * NUL-terminated, without a trailing `save`). Returns the count of valid rate lines, or 0 if
 * empty or invalid. */
__declspec(dllexport) int fpvhost_sanitize_rates(const char *in, char *out, size_t out_size) {
    /* Limits from the bundled Betaflight build. */
    static const struct { const char *name; int min_value, max_value; } keys[] = {
        {"rates_type", 0, 0},
        {"roll_rc_rate", 1, 255}, {"pitch_rc_rate", 1, 255}, {"yaw_rc_rate", 1, 255},
        {"roll_srate", 0, 255}, {"pitch_srate", 0, 255}, {"yaw_srate", 0, 255},
        {"roll_expo", 0, 100}, {"pitch_expo", 0, 100}, {"yaw_expo", 0, 100},
        {"roll_rate_limit", 200, 1998}, {"pitch_rate_limit", 200, 1998}, {"yaw_rate_limit", 200, 1998},
        {"thr_mid", 0, 100}, {"thr_expo", 0, 100}
    };
    static const char *const rate_types[] = {"ACTUAL", "BETAFLIGHT", "RACEFLIGHT", "KISS", "QUICK"};
    if (out && out_size > 0) out[0] = 0;
    if (!in || !out || out_size < 2) return 0;
    if ((unsigned char)in[0] == 0xEF && (unsigned char)in[1] == 0xBB && (unsigned char)in[2] == 0xBF) in += 3;

    size_t used = 0;
    int count = 0;
    const char *p = in;
    while (*p) {
        const char *ls = p;
        while (*p && *p != '\r' && *p != '\n') p++;
        const char *le = p;
        while (*p == '\r' || *p == '\n') p++;

        const char *ce = le;
        for (const char *c = ls; c < le; c++) {
            if (*c == '#') {
                ce = c;
                break;
            }
        }
        while (ls < ce && (*ls == ' ' || *ls == '\t')) ls++;
        while (ce > ls && (ce[-1] == ' ' || ce[-1] == '\t')) ce--;
        if (ls == ce) continue;

        int clean_ascii = 1;
        for (const char *c = ls; c < ce; c++) {
            unsigned char u = (unsigned char)*c;
            if (u != '\t' && (u < 0x20 || u > 0x7E)) {
                clean_ascii = 0;
                break;
            }
        }

        char canon[96];
        canon[0] = 0;
        size_t len = (size_t)(ce - ls);
        if (len >= 11 && ascii_strncasecmp(ls, "rateprofile", 11) == 0 &&
            (len == 11 || ls[11] == ' ' || ls[11] == '\t')) {
            if (!clean_ascii || len == 11) { out[0] = 0; return 0; }
            const char *v = ls + 11;
            while (v < ce && (*v == ' ' || *v == '\t')) v++;
            if (v == ce || ce - v > 2) { out[0] = 0; return 0; }
            int idx = 0;
            for (const char *d = v; d < ce; d++) {
                if (*d < '0' || *d > '9') { out[0] = 0; return 0; }
                idx = idx * 10 + (*d - '0');
            }
            if (idx > 3) { out[0] = 0; return 0; }
            snprintf(canon, sizeof canon, "rateprofile %d", idx);
        } else if (len > 3 && ascii_strncasecmp(ls, "set", 3) == 0 && (ls[3] == ' ' || ls[3] == '\t')) {
            const char *ks = ls + 3;
            while (ks < ce && (*ks == ' ' || *ks == '\t')) ks++;
            const char *ke = ks;
            while (ke < ce && ((*ke >= 'a' && *ke <= 'z') || (*ke >= 'A' && *ke <= 'Z') ||
                               (*ke >= '0' && *ke <= '9') || *ke == '_')) {
                ke++;
            }
            size_t klen = (size_t)(ke - ks);
            int matched = -1;
            for (size_t k = 0; k < sizeof keys / sizeof keys[0]; k++) {
                if (strlen(keys[k].name) == klen && ascii_strncasecmp(ks, keys[k].name, klen) == 0) {
                    matched = (int)k;
                    break;
                }
            }
            if (matched < 0) continue;
            if (!clean_ascii) { out[0] = 0; return 0; }
            const char *eq = ke;
            while (eq < ce && (*eq == ' ' || *eq == '\t')) eq++;
            if (eq == ce || *eq != '=') { out[0] = 0; return 0; }
            const char *vs = eq + 1;
            while (vs < ce && (*vs == ' ' || *vs == '\t')) vs++;
            if (vs == ce) { out[0] = 0; return 0; }
            size_t vlen = (size_t)(ce - vs);
            if (matched == 0) {
                const char *rt = NULL;
                for (size_t t = 0; t < sizeof rate_types / sizeof rate_types[0]; t++) {
                    if (strlen(rate_types[t]) == vlen && ascii_strncasecmp(vs, rate_types[t], vlen) == 0) {
                        rt = rate_types[t];
                        break;
                    }
                }
                if (!rt) { out[0] = 0; return 0; }
                snprintf(canon, sizeof canon, "set rates_type = %s", rt);
            } else {
                if (vlen > 4) { out[0] = 0; return 0; }
                int val = 0;
                for (const char *d = vs; d < ce; d++) {
                    if (*d < '0' || *d > '9') { out[0] = 0; return 0; }
                    val = val * 10 + (*d - '0');
                }
                if (val < keys[matched].min_value || val > keys[matched].max_value) { out[0] = 0; return 0; }
                snprintf(canon, sizeof canon, "set %s = %d", keys[matched].name, val);
            }
        } else {
            continue;
        }

        size_t clen = strlen(canon);
        size_t need = (used ? 1 : 0) + clen + 1;
        if (used + need > out_size) { out[0] = 0; return 0; }
        if (used) out[used++] = '\n';
        memcpy(out + used, canon, clen + 1);
        used += clen;
        count++;
    }
    if (!count) out[0] = 0;
    return count;
}

/* The transport can return FPV_OK with an error in Betaflight's reply.
 * Check the whole import before saving anything to the quad's EEPROM. */
static const char *rate_command(const char *script, int saving) {
    char *out = NULL;
    fpv_result r = fpv_cli_exec(script, &out);
    const char *error = NULL;
    if (r == FPV_ERROR_BUSY) error = "close Configurator CLI and retry";
    else if (r != FPV_OK || !out || !*out || strstr(out, "###ERROR") || strstr(out, "# refused:") ||
             strstr(out, "Unknown command") || (saving && !strstr(out, "# saving")))
        error = saving ? "Betaflight save failed" : "Betaflight rejected rates";
    if (out) fpv_free(out);
    return error;
}

static const char *write_rates(const char *commands) {
    const char *error = rate_command(commands, 0);
    return error ? error : rate_command("save", 1);
}

static const char *apply_custom_rates_file(void) {
    FILE *f = _wfopen(g_custom_rates, L"rb");
    if (!f) return "custom_rates.txt unavailable";
    char raw[16384], clean[4096];
    size_t n = fread(raw, 1, sizeof raw, f);
    int bad = ferror(f) || n == sizeof raw || memchr(raw, 0, n);
    fclose(f);
    if (bad) return "invalid custom_rates.txt";
    raw[n] = 0;
    int lines = fpvhost_sanitize_rates(raw, clean, sizeof clean);
    if (!lines) return "no valid saved rates";
    const char *error = write_rates(clean);
    if (!error) logf_("custom rates: applied %d line(s) from custom_rates.txt", lines);
    return error;
}

static const char *apply_rates(int choice) {
    if (!choice) return NULL; /* Keep current */
    if (choice == RATES_CUSTOM) return apply_custom_rates_file();
    const int *s = RATE_SET[choice];
    char cmd[512];
    snprintf(cmd, sizeof cmd,
             "set rates_type = ACTUAL\nset roll_rc_rate = %d\nset pitch_rc_rate = %d\nset yaw_rc_rate = %d\n"
             "set roll_srate = %d\nset pitch_srate = %d\nset yaw_srate = %d\n"
             "set roll_expo = %d\nset pitch_expo = %d\nset yaw_expo = %d",
             s[0], s[0], s[0], s[1], s[1], s[1], s[2], s[2], s[2]);
    return write_rates(cmd);
}

/* Keep the previous selection on disk until the debounced click succeeds. */
static int g_saved_rates;
static char g_rate_target[128];
static int g_rate_target_known;
static char g_paste_rates_status[48];
static void ui_publish_actions(void);
static void save_settings(void);

static void refresh_live_rates(int force) {
    static double next_us;
    double now = qpc_us();
    if (!force && now < next_us) return;
    next_us = now + 900000.0; /* ~1 Hz passive sync; never called inside 1000 Hz physics */
    fpv_rates_data rd;
    memset(&rd, 0, sizeof rd);
    rd.struct_size = sizeof rd;
    if (fpv_rates_get(&rd) == FPV_OK && rd.valid) {
        g_bridge.rates_valid = 1;
        g_bridge.bf_rates_type = rd.rates_type;
        for (int a = 0; a < 3; a++) {
            g_bridge.bf_rc_rate[a] = rd.rc_rate[a];
            g_bridge.bf_srate[a] = rd.srate[a];
            g_bridge.bf_expo[a] = rd.expo[a];
            g_bridge.bf_limit[a] = rd.limit[a];
            g_bridge.bf_max_dps[a] = rd.max_dps[a];
        }
        g_bridge.bf_thr_mid = rd.thr_mid;
        g_bridge.bf_thr_expo = rd.thr_expo;
        g_angle_limit = (float)rd.angle_limit;
    } else {
        g_bridge.rates_valid = 0;
    }
}

static void rates_status(const char *error) {
    snprintf(g_paste_rates_status, sizeof g_paste_rates_status, "%s", error ? error : "");
    snprintf(g_bridge.rates_status_msg, sizeof g_bridge.rates_status_msg, "%s", g_paste_rates_status);
    if (error) logf_("rates: %s", error);
    refresh_live_rates(1);
    publish_menu();
    if (LIBFPV_MENU) ui_publish_actions();
}

static void keep_quad_rates(void) {
    g_pending &= ~(1u << O_RATES);
    g_opt[O_RATES] = g_saved_rates = 0;
    save_settings();
    rates_status(NULL);
}

static void rates_on_switch(void) {
    if (on_wing()) {
        g_pending &= ~(1u << O_RATES);
        return;
    }
    /* Don't write a delayed selection to the wrong quad. A click made on
     * the new preset before the poll caught up still belongs to it. */
    if (g_pending & (1u << O_RATES)) {
        if (g_rate_target_known && g_active_preset_known && !strcmp(g_rate_target, g_active_preset)) return;
        keep_quad_rates();
        return;
    }
    /* Only an explicit Custom choice follows the pilot. Built-ins are
     * one-shot writes to the selected quad, so show Keep current again. */
    if (g_opt[O_RATES] == RATES_CUSTOM) {
        rates_status(apply_custom_rates_file());
    } else if (g_opt[O_RATES]) {
        keep_quad_rates();
    }
}

static void seed_craft_name(void);
static void apply_airmode(void);

static void note_preset_switched(const char *preset_file) {
    if (preset_file && preset_file[0]) {
        snprintf(g_active_preset, sizeof g_active_preset, "%s", preset_file);
        g_active_preset_known = 1;
    } else {
        g_active_preset_known = current_preset(g_active_preset, sizeof g_active_preset);
    }
    if (g_active_preset_known) {
        snprintf(g_bridge.active_preset, sizeof g_bridge.active_preset, "%s", g_active_preset);
    }
    if (LIBFPV_MENU) seed_new_quads();
    seed_craft_name();
    apply_airmode();
    rates_on_switch();
    if (!LIBFPV_MENU && g_opt[O_THR_EXPO]) apply_option(O_THR_EXPO, 1);
    refresh_live_rates(1);
}

/* About the throttle that carries it, to start from. */
static float quad_hover(const char *name) {
    return !strcmp(name, MAVIC_PRESET) || !strcmp(name, MAVIC_NAME) ? 0.43f : strstr(name, "eteor75") ? 0.50f : 0.25f;
}

static void rth_set(int active, const char *reason);
static void trail_add(const float *at);
#include "water.h"

/* Puts quad `name` in place of the one there. In the air the assist has it at once: camera mode
 * flies on with it, otherwise it holds its place until the pilot takes over. */
static fpv_result quad_swap(const char *name) {
    if (g_water_state == WATER_SINKS) water_respawn(); /* the new one starts in the air */
    g_water_after = -1;
    int armed = (g_bridge.flags & FPV_DRONE_ARMED) != 0 && !on_wing() && (!g_parked || g_hover) && !g_rth_state;
    int air = armed && !(g_bridge.flags & (FPV_DRONE_ON_GROUND | FPV_DRONE_TURTLE));
    /* About where it hovers; the assist learns the rest. The Mavic and the Meteor75 need the most. */
    float hover = quad_hover(name);
    float wait[4] = {0.0f, 0.0f, air ? hover * 2.0f - 1.0f : -1.0f, 0.0f};
    if (armed) assist_fly(wait);
    fpv_result r = fpv_drone_set_preset(g_drone, name);
    if (r != FPV_OK) {
        if (armed && !g_cam_driving) fpv_input_clear_assist();
        return r;
    }
    if (armed) assist_fly(wait);
    note_preset_switched(NULL);
    g_water_wing = on_wing();
    if (!armed) return r;
    if (on_wing()) {
        g_hover = 0;
        fpv_input_clear_assist();
        return r;
    }
    cli_flight_mode(MODE_SWITCH); /* a quad fixed on Acro would not hear the assist's Angle */
    assist_fly(wait);
    g_cam_driving = 0; /* start over with this quad */
    g_bridge.throttle = hover; /* camera_drive starts from it */
    if (g_hover) {
        /* camera_drive has it from here */
    } else if (!g_cam_mode && air) {
        g_swap_hold = 1;
        g_swap_s = g_swap_side = 0.0f;
        g_swap_after = -1;
        sync_radio_flags_bridge();
    } else if (!g_cam_mode) {
        fpv_input_clear_assist();
    }
    return r;
}

/* Applies option i to libfpv. `changed`: the player just changed it (rates and expo are written
 * into Betaflight only then; Betaflight keeps them itself). */

static void apply_option(int i, int changed) {
    int v = g_opt[i];
    char cmd[512];
    switch (i) {
    case O_PRESET:
        if (preset_name(v) && strcmp(preset_name(v), MAVIC_NAME)) {
            snprintf(g_fpv_shown, sizeof g_fpv_shown, "%s", preset_name(v));
        } else if (changed && preset_name(v) && !g_cam_mode && !g_opt[O_WAR_MODE]) {
            /* The Mavic: camera mode brings it, once the drone is disarmed. */
            char now[128] = "";
            if (g_fpv_shown[0] && (g_preset_picked || !current_preset(now, sizeof now) || !strcmp(now, MAVIC_PRESET)))
                snprintf(now, sizeof now, "%s", g_fpv_shown);
            if (now[0] && !g_cam_prev[0]) camera_quad_remember(now, g_fpv_shown[0] ? g_fpv_shown : now);
            camera_set_mode(1);
            break;
        }
        if (changed) {
            g_preset_picked = 1;
            camera_quad_picked(preset_name(v));
        }
        if (changed && g_drone && preset_name(v)) {
            fpv_result r = quad_swap(preset_name(v));
            logf_("preset \"%s\": %s", preset_name(v), r == FPV_OK ? "ok" : fpv_last_error());
        } else if (changed && preset_name(v)) {
            snprintf(g_bridge.active_preset, sizeof g_bridge.active_preset, "%s", preset_name(v));
        }
        break;
    case O_FOV: fpv_camera_set_fov(60.0f + 10.0f * v); break;
    case O_TILT:
        if (changed) fpv_camera_set_uptilt(v == 0 ? -999.0f : (float)(-85 + (v - 1) * 5));
        break;
    case O_PHYSICS: {
        uint32_t o = fpv_sim_get_options() &
                     ~(uint32_t)(FPV_SIM_NO_BATTERY_DRAIN | FPV_SIM_PHYSICS_V3 | FPV_SIM_GRAVITY_BOOST_MASK);
        if (!g_battery_drain) o |= FPV_SIM_NO_BATTERY_DRAIN;
        if (v) o |= FPV_SIM_PHYSICS_V3 | ((uint32_t)(v - 1) << 3); /* FPV_SIM_GRAVITY_BOOST_* */
        fpv_sim_set_options(o);
        /* libfpv takes it when it next loads the quad: load it again. With libfpv's own window the
         * quad is libfpv's choice, which it does not tell: then from the next take-off. */
        if (changed && g_drone && LIBFPV_MENU) logf_("physics %s: from the next take-off", PHYSICS_NAMES[v]);
        if (changed && g_drone && !LIBFPV_MENU && preset_name(g_opt[O_PRESET])) {
            fpv_result r = fpv_drone_set_preset(g_drone, preset_name(g_opt[O_PRESET]));
            logf_("physics %s: %s", PHYSICS_NAMES[v], r == FPV_OK ? "ok" : fpv_last_error());
        }
        break;
    }
    case O_THR_EXPO:
        if (changed && v) {
            snprintf(cmd, sizeof cmd, "set thr_expo = %d\nsave", EXPO_SET[v]);
            cli(cmd);
        }
        break;
    case O_WAR_MODE:
        if (changed) war_apply();
        break;
    case O_HEAR:
        if (g_drone) fpv_set_view(v ? FPV_VIEW_PILOT : FPV_VIEW_FPV);
        break;
    /* libfpv ends its mix with tanh(): at full volume full throttle drives it hard into
     * saturation (loud, gritty, clipped). MOTOR_HEADROOM keeps 100% well below that. */
    case O_MOTOR_VOL: fpv_audio_set_volume(MOTOR_HEADROOM * 0.1f * v); break;
    case O_TONE: g_soft_tone = !v; break;
    case O_BEEP_VOL: fpv_audio_set_beep_volume(0.1f * v); break;
    case O_WIND_VOL: fpv_audio_set_wind_noise_volume(0.1f * v); break;
    case O_SIGNAL_LOSS: {
        /* Drawn by the receiver or fallback overlay from libfpv's analog signal (publish_signal); nothing to tell
         * libfpv. Its radio link simulation (the drone losing control far away) is not offered,
         * so keep it off, also for players whose libfpv settings had it on. */
        fpv_rc_link_config c;
        fpv_rc_link_config_defaults(&c);
        c.struct_size = sizeof c;
        fpv_rc_link_get_config(&c);
        if (c.enabled) {
            c.enabled = 0;
            fpv_rc_link_set_config(&c);
        }
        break;
    }
    default: break;
    }
}

static void host_bind_save(const wchar_t *name, const HostBind bind[2]);
static void save_settings(void) {
    for (int i = 0; i < O_COUNT; i++) {
        if (i == O_NPC_REACTIONS && !g_reactions_changed) continue;
        if (i == O_CONFIGURATOR || (i == O_RATES && (g_pending & (1u << O_RATES)))) continue;
        wchar_t text[128];
        if (i == O_PRESET) {
            const char *name = preset_name(g_opt[i]);
            MultiByteToWideChar(CP_UTF8, 0, name ? name : "", -1, text, 128);
        } else {
            _snwprintf(text, 128, L"%d", g_opt[i]);
        }
        WritePrivateProfileStringW(L"settings", OPTS[i].key, text, g_ini);
    }
    WritePrivateProfileStringW(L"settings", L"battery_drain", g_battery_drain ? L"1" : L"0", g_ini);
    WritePrivateProfileStringW(L"settings", L"radio_only_flying", g_radio_only ? L"1" : L"0", g_ini);
    WritePrivateProfileStringW(L"settings", L"airmode", g_airmode ? L"1" : L"0", g_ini);
    wchar_t stick_mode[2] = {(wchar_t)(L'0' + g_stick_mode), 0};
    WritePrivateProfileStringW(L"settings", L"stick_mode", stick_mode, g_ini);
    WritePrivateProfileStringW(L"settings", L"moving_surfaces", g_moving_surfaces ? L"1" : L"0", g_ini);
    wchar_t model[16];
    _snwprintf(model, 16, L"%u", g_bridge.drone_model);
    WritePrivateProfileStringW(L"settings", L"drone_model", model, g_ini);
    host_bind_save(L"rth", g_rth_bind);
    host_bind_save(L"record", g_rec_bind);
    for (int i = 0; i < HOLDS; i++) host_bind_save(HOLD_NAMES[i], g_hold_bind[i]);
}

static void rth_sync_bridge(void);
/* Return home's switch on whichever flies. A press held right now does not count. */
static void rth_use_binding(void) {
    const HostBind *b = &g_rth_bind[g_pad_flies];
    g_rth_aux_kind = b->kind;
    g_rth_aux_index = b->index;
    g_rth_aux_flags = b->flags;
    g_rth_btn_was = 1;
    rth_sync_bridge();
}

/* <name>_kind, _index and _flags, and the gamepad's as pad_<name>_... */
static void host_bind_save(const wchar_t *name, const HostBind bind[2]) {
    for (int i = 0; i < 2; i++) {
        const wchar_t *const keys[3] = {L"kind", L"index", L"flags"};
        const int values[3] = {bind[i].kind, bind[i].index, (int)bind[i].flags};
        for (int k = 0; k < 3; k++) {
            wchar_t key[40], text[16];
            _snwprintf(key, 40, L"%ls%ls_%ls", i ? L"pad_" : L"", name, keys[k]);
            _snwprintf(text, 16, L"%d", values[k]);
            WritePrivateProfileStringW(L"settings", key, text, g_ini);
        }
    }
}
static void host_bind_load(const wchar_t *name, HostBind bind[2]) {
    for (int i = 0; i < 2; i++) {
        wchar_t key[40];
        const wchar_t *pad = i ? L"pad_" : L"";
        _snwprintf(key, 40, L"%ls%ls_kind", pad, name);
        bind[i].kind = (int)GetPrivateProfileIntW(L"settings", key, 0, g_ini);
        _snwprintf(key, 40, L"%ls%ls_index", pad, name);
        bind[i].index = (int)GetPrivateProfileIntW(L"settings", key, -1, g_ini);
        _snwprintf(key, 40, L"%ls%ls_flags", pad, name);
        bind[i].flags = (uint32_t)GetPrivateProfileIntW(L"settings", key, 0, g_ini);
    }
}

/* Existing installations can have [mod] peds = false. Read this one simple
 * key beside the mod as the initial Fly value. A saved choice wins. */
static int reactions_default(void) {
    wchar_t path[MAX_PATH * 2 + 32], value[32];
    wcscpy(path, g_ini);
    wchar_t *slash = wcsrchr(path, L'\\');
    if (!slash) return OPTS[O_NPC_REACTIONS].def;
    wcscpy(slash + 1, L"mods\\leonida_fpv.toml");
    GetPrivateProfileStringW(L"mod", L"peds", L"", value, 32, path);
    value[wcscspn(value, L" \t#;")] = 0;
    return _wcsicmp(value, L"false") && _wcsicmp(value, L"off") &&
           _wcsicmp(value, L"no") && wcscmp(value, L"0");
}

static void load_settings(void) {
    g_reactions_changed = 0;
    for (int i = 0; i < O_COUNT; i++) {
        int def = i == O_NPC_REACTIONS ? reactions_default() : OPTS[i].def;
        int v = (int)GetPrivateProfileIntW(L"settings", OPTS[i].key, def, g_ini);
        if (v < (i == O_FOV) || v >= opt_count(i)) v = def;
        g_opt[i] = v;
    }
    g_saved_rates = g_opt[O_RATES];
    g_battery_drain = GetPrivateProfileIntW(L"settings", L"battery_drain", 0, g_ini) != 0;
    g_radio_only = GetPrivateProfileIntW(L"settings", L"radio_only_flying", 1, g_ini) != 0;
    g_airmode = GetPrivateProfileIntW(L"settings", L"airmode", 1, g_ini) != 0;
    g_stick_mode = (int)GetPrivateProfileIntW(L"settings", L"stick_mode", 2, g_ini);
    if (g_stick_mode < 1 || g_stick_mode > 4) g_stick_mode = 2;
    fpv_input_set_pad_stick_mode(g_stick_mode);
    sync_radio_flags_bridge();
    g_moving_surfaces = GetPrivateProfileIntW(L"settings", L"moving_surfaces", 1, g_ini) != 0;
    int margin = (int)GetPrivateProfileIntW(L"settings", L"surface_margin_mm", 20, g_ini);
    g_surface_margin = (margin < 0 ? 0 : margin > 100 ? 100 : margin) * 0.001f;
    g_riding_grip = (int)GetPrivateProfileIntW(L"settings", L"riding_grip", 100, g_ini);
    if (g_riding_grip < 0) g_riding_grip = 0;
    if (g_riding_grip > 300) g_riding_grip = 300;
    g_camera_hz = (int)GetPrivateProfileIntW(L"settings", L"camera_hz", 1000, g_ini);
    if (g_camera_hz < 100) g_camera_hz = 100;
    if (g_camera_hz > 2000) g_camera_hz = 2000;
    logf_("camera writes: %d a second while flying", g_camera_hz);
    logf_("surface margin %.0f mm, riding grip %d%%", g_surface_margin * 1000.0f, g_riding_grip);
    /* drone_model = 0: no drone drawn where it flies; 1: the game's prop */
    g_bridge.drone_model = GetPrivateProfileIntW(L"settings", L"drone_model", 1, g_ini);
    if (g_bridge.drone_model > 1) g_bridge.drone_model = 1;
    host_bind_load(L"rth", g_rth_bind);
    g_pad_flip = (int)GetPrivateProfileIntW(L"settings", L"pad_flip_button", -1, g_ini);
    rth_use_binding();
    camera_load();
    record_load();
    g_bridge.led_color = (uint32_t)led_choice((int)GetPrivateProfileIntW(L"settings", L"led_color", LED_PINK, g_ini));
    g_bridge.race_takeover = GetPrivateProfileIntW(L"settings", L"race_takeover", 1, g_ini) != 0;
    g_bridge.water_damage = GetPrivateProfileIntW(L"settings", L"water_damage", 1, g_ini) != 0;
    wchar_t wide[128];
    char name[256];
    GetPrivateProfileStringW(L"settings", L"preset", L"", wide, 128, g_ini);
    WideCharToMultiByte(CP_UTF8, 0, wide, -1, name, sizeof name, NULL, NULL);
    int found = -1, fallback = 0;
    for (int i = 0; i < opt_count(O_PRESET); i++) {
        const char *p = preset_name(i);
        if (!p) break;
        if (name[0] && strcmp(p, name) == 0) found = i;
        if (strcmp(p, DEFAULT_PRESET) == 0) fallback = i;
    }
    g_opt[O_PRESET] = found >= 0 ? found : fallback;
}

/* Diagnostics: the menu opens the Betaflight app on RELAY_PORT, and this passes every byte on to
 * libfpv's Configurator port unchanged, recording both directions in configurator.trace next to
 * larpfpv.ini (records: 'C' app->drone or 'D' drone->app, uint32 ms, uint32 length, bytes). */
#define RELAY_PORT 5770
static int g_relay_port = RELAY_PORT;
static int g_cfg_port = 5761;
static CRITICAL_SECTION g_trace_lock;
static FILE *g_trace;

typedef struct RelayPipe {
    SOCKET from, to;
    char dir;
} RelayPipe;

/* The Betaflight app turns arming off when it connects (MSP_SET_ARMING_DISABLED), like on a real
 * quad, but a closed tab never turns it back on. So once the app has gone, this opens a short
 * connection of its own and sends "arming allowed" (MSP 99, 0, 0). */
static int send_all(SOCKET s, const uint8_t *p, int n);

static void send_arming_enable(void) {
    Sleep(300); /* let libfpv see the app's connection close first */
    SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (s == INVALID_SOCKET) return;
    struct sockaddr_in a;
    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    a.sin_port = htons((u_short)g_cfg_port);
    DWORD tmo = 1000;
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char *)&tmo, sizeof tmo);
    int ok = 0;
    if (connect(s, (struct sockaddr *)&a, sizeof a) == 0) {
        static const char req[] =
            "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
            "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n"
            "Sec-WebSocket-Protocol: binary\r\n\r\n";
        char buf[1024];
        int got = 0;
        if (send_all(s, (const uint8_t *)req, (int)sizeof req - 1)) {
            while (got < (int)sizeof buf - 1) {
                int n = recv(s, buf + got, (int)sizeof buf - 1 - got, 0);
                if (n <= 0) break;
                got += n;
                buf[got] = 0;
                if (strstr(buf, "\r\n\r\n")) break;
            }
        }
        if (strstr(buf, " 101 ")) {
            /* masked client frame (mask 0), payload $M< len 2 cmd 99 [0 0] checksum */
            static const uint8_t frame[] = {0x82, 0x88, 0, 0, 0, 0, '$', 'M', '<', 2, 99, 0, 0, 2 ^ 99};
            if (send_all(s, frame, sizeof frame)) {
                int n = recv(s, buf, sizeof buf, 0);
                ok = n > 0;
            }
        }
    }
    closesocket(s);
    logf_("Betaflight app gone: arming allowed again%s", ok ? "" : " (no answer)");
}

static DWORD WINAPI relay_pump(void *arg) {
    RelayPipe *p = (RelayPipe *)arg;
    char buf[8192];
    for (;;) {
        int n = recv(p->from, buf, sizeof buf, 0);
        if (n <= 0) break;
        EnterCriticalSection(&g_trace_lock);
        if (g_trace) {
            uint32_t ms = (uint32_t)GetTickCount64(), len = (uint32_t)n;
            fputc(p->dir, g_trace);
            fwrite(&ms, 4, 1, g_trace);
            fwrite(&len, 4, 1, g_trace);
            fwrite(buf, 1, (size_t)n, g_trace);
            fflush(g_trace);
        }
        LeaveCriticalSection(&g_trace_lock);
        int off = 0;
        while (off < n) {
            int w = send(p->to, buf + off, n - off, 0);
            if (w <= 0) goto done;
            off += w;
        }
    }
done:
    shutdown(p->to, SD_SEND);
    shutdown(p->from, SD_RECEIVE);
    if (p->dir == 'C') send_arming_enable(); /* the app side ended */
    return 0;
}

static void trace_record(char dir, const uint8_t *data, uint32_t len) {
    EnterCriticalSection(&g_trace_lock);
    if (g_trace) {
        uint32_t ms = (uint32_t)GetTickCount64();
        fputc(dir, g_trace);
        fwrite(&ms, 4, 1, g_trace);
        fwrite(&len, 4, 1, g_trace);
        if (len) fwrite(data, 1, len, g_trace);
        fflush(g_trace);
    }
    LeaveCriticalSection(&g_trace_lock);
}

static int send_all(SOCKET s, const uint8_t *p, int n) {
    while (n > 0) {
        int w = send(s, (const char *)p, n, 0);
        if (w <= 0) return 0;
        p += w;
        n -= w;
    }
    return 1;
}

/* Sends `n` bytes to the app as one binary websocket message (server frames are not masked). */
static int ws_send_binary(SOCKET s, const uint8_t *p, int n) {
    uint8_t h[4];
    int hl;
    h[0] = 0x82;
    if (n < 126) { h[1] = (uint8_t)n; hl = 2; }
    else { h[1] = 126; h[2] = (uint8_t)(n >> 8); h[3] = (uint8_t)n; hl = 4; }
    trace_record('A', p, (uint32_t)n); /* what the app gets */
    return send_all(s, h, hl) && send_all(s, p, n);
}

/* Length of the MSP message at the start of b (0: not complete yet, -1: not an MSP message). */
static int msp_frame_len(const uint8_t *b, int n) {
    if (n < 1 || b[0] != '$') return -1;
    if (n < 2) return 0;
    if (b[1] == 'M') {
        if (n < 4) return 0;
        if (b[3] == 255) {
            if (n < 7) return 0;
            return 8 + (b[5] | (b[6] << 8));
        }
        return 6 + b[3];
    }
    if (b[1] == 'X') {
        if (n < 8) return 0;
        return 9 + (b[6] | (b[7] << 8));
    }
    return -1;
}

/* Drone -> app. libfpv's websocket server sends each reply in pieces (often "$", "M", ">" and
 * the rest as separate messages), and the Betaflight app drops replies that arrive in more than
 * two pieces, retries, and gives up on the connection. So this takes the drone's frames apart and
 * passes each MSP reply on as one message. Anything else (CLI text, control frames) goes on as
 * it comes. */
static DWORD WINAPI relay_down(void *arg) {
    RelayPipe *p = (RelayPipe *)arg;
    static const int CAP = 1 << 17;
    uint8_t *in = (uint8_t *)malloc(CAP), *data = (uint8_t *)malloc(CAP);
    int inlen = 0, datalen = 0, http = 1;
    ULONGLONG data_at = 0;
    for (;;) {
        fd_set rd;
        FD_ZERO(&rd);
        FD_SET(p->from, &rd);
        struct timeval tv = {0, 30000};
        int r = select(0, &rd, NULL, NULL, &tv);
        if (r < 0) break;
        if (r > 0) {
            int n = recv(p->from, (char *)in + inlen, CAP - inlen, 0);
            if (n <= 0) break;
            trace_record(p->dir, in + inlen, (uint32_t)n);
            inlen += n;
        }
        if (http) {
            /* the upgrade answer goes on untouched */
            for (int i = 3; i < inlen; i++) {
                if (in[i - 3] == '\r' && in[i - 2] == '\n' && in[i - 1] == '\r' && in[i] == '\n') {
                    if (!send_all(p->to, in, i + 1)) goto done;
                    memmove(in, in + i + 1, (size_t)(inlen - i - 1));
                    inlen -= i + 1;
                    http = 0;
                    break;
                }
            }
            if (http) {
                if (inlen == CAP) goto done;
                continue;
            }
        }
        /* whole websocket frames out of `in` */
        for (;;) {
            if (inlen < 2) break;
            int op = in[0] & 0x0F, hl = 2;
            uint64_t len = in[1] & 0x7F;
            int masked = (in[1] & 0x80) != 0;
            if (len == 126) { if (inlen < 4) break; len = ((uint64_t)in[2] << 8) | in[3]; hl = 4; }
            else if (len == 127) { if (inlen < 10) break; len = 0; for (int k = 2; k < 10; k++) len = (len << 8) | in[k]; hl = 10; }
            if (masked) hl += 4;
            if (len > (uint64_t)(CAP / 2) || (uint64_t)inlen < hl + len) {
                if (len > (uint64_t)(CAP / 2)) goto done;
                break;
            }
            int total = hl + (int)len;
            if (op == 0 || op == 1 || op == 2) {
                uint8_t *pl = in + hl;
                if (masked) for (int k = 0; k < (int)len; k++) pl[k] ^= in[hl - 4 + (k & 3)];
                if (datalen + (int)len > CAP) goto done;
                memcpy(data + datalen, pl, len);
                datalen += (int)len;
                data_at = GetTickCount64();
            } else {
                if (!send_all(p->to, in, total)) goto done; /* close, ping, pong */
            }
            memmove(in, in + total, (size_t)(inlen - total));
            inlen -= total;
        }
        /* complete MSP replies out of `data`, each as one message */
        while (datalen > 0) {
            int f = msp_frame_len(data, datalen);
            int send_n;
            if (f > 0 && f <= datalen) send_n = f;
            else if (f < 0) {
                /* not MSP (CLI text): up to the next '$' */
                send_n = 1;
                while (send_n < datalen && data[send_n] != '$') send_n++;
            } else if (GetTickCount64() - data_at > 200) send_n = datalen; /* a stalled piece */
            else break;
            if (!ws_send_binary(p->to, data, send_n)) goto done;
            memmove(data, data + send_n, (size_t)(datalen - send_n));
            datalen -= send_n;
        }
    }
done:
    shutdown(p->to, SD_SEND);
    shutdown(p->from, SD_RECEIVE);
    free(in);
    free(data);
    return 0;
}

static DWORD WINAPI relay_thread(void *arg) {
    (void)arg;
    WSADATA wsa;
    if (WSAStartup(MAKEWORD(2, 2), &wsa) != 0) return 0;
    SOCKET ls = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    struct sockaddr_in a;
    memset(&a, 0, sizeof a);
    a.sin_family = AF_INET;
    a.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    a.sin_port = htons((u_short)g_relay_port);
    if (ls == INVALID_SOCKET || bind(ls, (struct sockaddr *)&a, sizeof a) != 0 || listen(ls, 4) != 0) {
        logf_("configurator relay: cannot listen on %d (%d)", g_relay_port, WSAGetLastError());
        return 0;
    }
    logf_("configurator relay on %d, recording to configurator.trace", g_relay_port);
    for (;;) {
        SOCKET c = accept(ls, NULL, NULL);
        if (c == INVALID_SOCKET) break;
        SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
        struct sockaddr_in b = a;
        b.sin_port = htons((u_short)g_cfg_port);
        if (s == INVALID_SOCKET || connect(s, (struct sockaddr *)&b, sizeof b) != 0) {
            logf_("configurator relay: cannot reach libfpv on %d (%d)", g_cfg_port, WSAGetLastError());
            closesocket(c);
            if (s != INVALID_SOCKET) closesocket(s);
            continue;
        }
        int one = 1;
        setsockopt(c, IPPROTO_TCP, TCP_NODELAY, (const char *)&one, sizeof one);
        setsockopt(s, IPPROTO_TCP, TCP_NODELAY, (const char *)&one, sizeof one);
        EnterCriticalSection(&g_trace_lock);
        if (g_trace) {
            uint32_t ms = (uint32_t)GetTickCount64(), len = 0;
            fputc('N', g_trace); /* a new connection */
            fwrite(&ms, 4, 1, g_trace);
            fwrite(&len, 4, 1, g_trace);
            fflush(g_trace);
        }
        LeaveCriticalSection(&g_trace_lock);
        RelayPipe *up = (RelayPipe *)malloc(sizeof *up), *down = (RelayPipe *)malloc(sizeof *down);
        up->from = c; up->to = s; up->dir = 'C';
        down->from = s; down->to = c; down->dir = 'D';
        HANDLE t1 = CreateThread(NULL, 0, relay_pump, up, 0, NULL);
        HANDLE t2 = CreateThread(NULL, 0, relay_down, down, 0, NULL);
        /* sockets and pipes are left to the process: a handful per session, for diagnostics */
        if (t1) CloseHandle(t1);
        if (t2) CloseHandle(t2);
    }
    return 0;
}

static void start_relay(void) {
    InitializeCriticalSection(&g_trace_lock);
    wchar_t path[MAX_PATH * 2];
    wcscpy(path, g_ini);
    wchar_t *slash = wcsrchr(path, L'\\');
    if (slash) wcscpy(slash + 1, L"configurator.trace");
    g_trace = _wfopen(path, L"wb");
    HANDLE t = CreateThread(NULL, 0, relay_thread, NULL, 0, NULL);
    if (t) CloseHandle(t);
}

/* Changes option i by one step (delta 0: the row's action). */
static void change_option(int i, int delta) {
    if (i < 0 || i >= O_COUNT) return;
    if (i == O_CONFIGURATOR) {
        if (delta == 0) {
            /* The Betaflight app connects by itself when the page is opened with ?connect=. */
            fpv_configurator_info info;
            memset(&info, 0, sizeof info);
            info.struct_size = sizeof info;
            int ok = fpv_configurator_get_info(&info) == FPV_OK;
            if (ok && info.client_count > 0) {
                /* A second app tab on the same drone fights the first one over every save. */
                logf_("Betaflight app already connected (%d); not opening another", info.client_count);
                return;
            }
            g_cfg_port = ok && info.port ? info.port : 5761;
            int port = g_relay_port; /* through the recording relay, for now */
            wchar_t url[128];
            _snwprintf(url, 128, L"https://app.betaflight.com/?connect=ws%%3A%%2F%%2Flocalhost%%3A%d", port);
            HINSTANCE r = ShellExecuteW(NULL, L"open", url, NULL, NULL, SW_SHOWNORMAL);
            logf_("opened Betaflight Configurator in the browser (%lld)", (long long)(intptr_t)r);
        }
        return;
    }
    if (delta == 0) delta = 1;
    int n = opt_count(i);
    if (i == O_FOV) g_opt[i] = (int)clampf((float)(g_opt[i] + delta), 1.0f, (float)(n - 1));
    else g_opt[i] = ((g_opt[i] + delta) % n + n) % n;
    if (i == O_NPC_REACTIONS) g_reactions_changed = 1;
    char text[64];
    opt_text(i, text, sizeof text);
    logf_("option %s: %s", OPTS[i].label, text);
    if (i == O_RATES && !g_opt[i]) {
        /* Stop following Custom immediately, even during a rapid switch. */
        keep_quad_rates();
        return;
    }
    if (i == O_PRESET || i == O_RATES || i == O_THR_EXPO || i == O_PHYSICS || i == O_WAR_MODE) {
        /* Switching quads reboots Betaflight and rates are written into it: wait until the
         * player stops on a value, so stepping through the list writes nothing on the way. */
        if (i == O_RATES) g_rate_target_known = current_preset(g_rate_target, sizeof g_rate_target);
        g_pending |= 1u << i;
        g_pending_at = GetTickCount64() + 1200;
    } else {
        apply_option(i, 1);
    }
    save_settings();
    publish_menu();
}

static void apply_pending(void) {
    if (!g_pending || GetTickCount64() < g_pending_at) return;
    for (int i = 0; i < O_COUNT; i++) {
        if (!(g_pending & (1u << i))) continue;
        if (i != O_RATES) {
            apply_option(i, 1);
            continue;
        }
        char now[128];
        int same = g_rate_target_known && current_preset(now, sizeof now) && !strcmp(now, g_rate_target);
        if (!same) {
            keep_quad_rates();
            rates_status("check quad and retry");
            continue;
        }
        const char *error = apply_rates(g_opt[i]);
        g_pending &= ~(1u << O_RATES);
        if (error) g_opt[i] = g_saved_rates;
        else {
            g_saved_rates = g_opt[i];
            save_settings();
        }
        rates_status(error);
    }
    g_pending = 0;
}

static int find_cli_value(const char *out, const char *key, char *dst, size_t dst_sz) {
    if (!out || !key || !dst || dst_sz == 0) return 0;
    size_t klen = strlen(key);
    const char *p = out;
    while (*p) {
        const char *eol = p;
        while (*eol && *eol != '\r' && *eol != '\n') eol++;
        const char *s = p;
        while (s < eol && (*s == ' ' || *s == '\t')) s++;
        if ((size_t)(eol - s) > klen && strncmp(s, key, klen) == 0 &&
            (s[klen] == ' ' || s[klen] == '\t' || s[klen] == '=')) {
            const char *eq = s + klen;
            while (eq < eol && (*eq == ' ' || *eq == '\t')) eq++;
            if (eq < eol && *eq == '=') {
                const char *v = eq + 1;
                while (v < eol && (*v == ' ' || *v == '\t')) v++;
                const char *end = eol;
                while (end > v && (end[-1] == ' ' || end[-1] == '\t')) end--;
                size_t n = (size_t)(end - v);
                if (n >= dst_sz) n = dst_sz - 1;
                memcpy(dst, v, n);
                dst[n] = 0;
                return 1;
            }
        }
        p = *eol ? eol + 1 : eol;
    }
    return 0;
}

/* Replaces libfpv's default "LIBFPV" Betaflight craft_name/pilot_name with "LEONIDAFPV" and
 * shifts osd_pilot_name_pos from col 23 (2071, which clips to "LEONIDA") to col 20 (2068). */
static void seed_craft_name(void) {
    char *out = NULL;
    if (fpv_cli_exec("get craft_name\nget pilot_name\nget osd_pilot_name_pos", &out) != FPV_OK) return;
    char craft[32] = {0}, pilot[32] = {0}, ppos[32] = {0};
    int has_craft = out && find_cli_value(out, "craft_name", craft, sizeof craft);
    int has_pilot = out && find_cli_value(out, "pilot_name", pilot, sizeof pilot);
    int has_ppos = out && find_cli_value(out, "osd_pilot_name_pos", ppos, sizeof ppos);
    if (out) fpv_free(out);

    char batch[256] = {0};
    size_t len = 0;
    if (has_craft && (craft[0] == 0 || _stricmp(craft, "LIBFPV") == 0)) {
        len += (size_t)snprintf(batch + len, sizeof batch - len, "set craft_name = LEONIDAFPV\n");
    }
    if (has_pilot && (pilot[0] == 0 || _stricmp(pilot, "LIBFPV") == 0)) {
        len += (size_t)snprintf(batch + len, sizeof batch - len, "set pilot_name = LEONIDAFPV\n");
    }
    if (has_ppos && atoi(ppos) == 2071) {
        len += (size_t)snprintf(batch + len, sizeof batch - len, "set osd_pilot_name_pos = 2068\n");
    }
    if (len > 0) {
        snprintf(batch + len, sizeof batch - len, "save");
        cli(batch);
        logf_("osd: updated Betaflight names/pos");
    }
}

/* Shows the elements the player asked for (average cell voltage, speed, altitude) along the
 * bottom of Betaflight's OSD once, if none of them is on yet. After that the OSD is the
 * player's, in Betaflight Configurator's OSD tab. */
static void seed_osd(void) {
    seed_craft_name();
    if (GetPrivateProfileIntW(L"settings", L"osd_seeded", 0, g_ini)) return;
    static const char *const names[3] = {"osd_avg_cell_voltage_pos", "osd_gps_speed_pos", "osd_altitude_pos"};
    char *out = NULL;
    if (fpv_cli_exec("get osd_avg_cell_voltage_pos\nget osd_gps_speed_pos\nget osd_altitude_pos", &out) != FPV_OK) {
        logf_("osd: could not read Betaflight's OSD layout: %s", fpv_last_error());
        return;
    }
    int visible = 0;
    for (int i = 0; i < 3 && out; i++) {
        const char *at = strstr(out, names[i]);
        const char *eq = at ? strchr(at, '=') : NULL;
        if (eq && (atoi(eq + 1) & 0x800)) visible = 1;
    }
    if (out) fpv_free(out);
    if (!visible) {
        /* Row 12 (the last row an NTSC OSD shows), columns 1, 12 and 23; 0x800 = shown. */
        cli("set osd_avg_cell_voltage_pos = 2433\nset osd_gps_speed_pos = 2444\nset osd_altitude_pos = 2455\nsave");
        logf_("osd: turned on average cell voltage, speed and altitude");
    }
    WritePrivateProfileStringW(L"settings", L"osd_seeded", L"1", g_ini);
}

#include "osd_layouts.h"

enum { OSD_LAYOUT_COUNT = sizeof OSD_LAYOUTS / sizeof OSD_LAYOUTS[0] };
static unsigned char g_layout_pending[OSD_LAYOUT_COUNT]; /* the quad has no configuration yet */

static void eeprom_path(const char *stem, wchar_t *out, size_t n) {
    wchar_t dir[MAX_PATH * 2], w[64];
    MultiByteToWideChar(CP_UTF8, 0, g_bridge.data_dir, -1, dir, MAX_PATH * 2);
    MultiByteToWideChar(CP_UTF8, 0, stem, -1, w, 64);
    _snwprintf(out, n, L"%ls\\eeprom\\%ls.eeprom", dir, w);
}

/* Before libfpv starts: which quads have never flown on this PC (no Betaflight configuration). */
static void note_new_quads(void) {
    for (int i = 0; i < OSD_LAYOUT_COUNT; i++) {
        wchar_t path[MAX_PATH * 2];
        eeprom_path(OSD_LAYOUTS[i].eeprom, path, MAX_PATH * 2);
        g_layout_pending[i] = GetFileAttributesW(path) == INVALID_FILE_ATTRIBUTES;
    }
}

/* A quad's configuration was just created (its first flight): it is the one Betaflight runs now,
 * so give it its starting OSD. */
static void seed_new_quads(void) {
    for (int i = 0; i < OSD_LAYOUT_COUNT; i++) {
        if (!g_layout_pending[i]) continue;
        wchar_t path[MAX_PATH * 2];
        eeprom_path(OSD_LAYOUTS[i].eeprom, path, MAX_PATH * 2);
        if (GetFileAttributesW(path) == INVALID_FILE_ATTRIBUTES) continue;
        char *out = NULL;
        fpv_result r = fpv_cli_exec(OSD_LAYOUTS[i].cli, &out);
        if (out) fpv_free(out);
        if (r == FPV_ERROR_BUSY) continue; /* the Configurator's CLI tab is open: later */
        g_layout_pending[i] = 0;
        logf_("osd: %s's starting layout: %s", OSD_LAYOUTS[i].eeprom, r == FPV_OK ? "ok" : fpv_last_error());
    }
}

/* Betaflight refuses to save (MSP_EEPROM_WRITE) while the drone is armed, and the app shows no
 * error for it: a radio with its arm switch on made every Configurator save vanish. So while the
 * app is connected the drone is held disarmed, like a real quad on the Configurator's USB: libfpv
 * gets idle channels (throttle low, every switch off) in place of the radio. */
static int g_cfg_clients;

static void hold_disarmed(void) {
    /* Arming itself is blocked by Betaflight while the app is connected (the app sends
     * MSP_SET_ARMING_DISABLED; libfpv is patched to honour it, see send_arming_enable), so the
     * radio stays live: sticks and switches show in the app, only arming is refused. */
    static int connected;
    if ((g_cfg_clients > 0) != connected) {
        connected = g_cfg_clients > 0;
        logf_(connected ? "Betaflight app connected: arming blocked until it closes" : "Betaflight app closed");
    }
}

/* Tells libfpv whether the gamepad may fly (g_radio_only). */
static void apply_radio_only(void) {
    fpv_input_set_radio_only(g_radio_only);
    sync_radio_flags_bridge();
    logf_("gamepad while flying: %s", g_radio_only ? "ignored while a radio is connected" : "flies when no radio is set up");
}

/* Toggles Betaflight permanent AirMode feature (keeps PID control at zero throttle). */
static void apply_airmode(void) {
    cli(g_airmode ? "feature AIRMODE\nsave" : "feature -AIRMODE\nsave");
    sync_radio_flags_bridge();
    logf_("airmode: %s", g_airmode ? "ON" : "OFF");
}

static void set_stick_mode(int mode) {
    if (mode < 1 || mode > 4 || mode == g_stick_mode) return;
    g_stick_mode = mode;
    fpv_input_set_pad_stick_mode(mode);
    sync_radio_flags_bridge();
    save_settings();
    logf_("stick mode %d", mode);
}

/* Sample live radio/gamepad axes and buttons for the menu gimbals (works on foot too). */
static void poll_menu_sticks(const fpv_frame *f) {
    static double next_hw_us, next_scan_us;
    static int joy_id = -1, x_id = -1;
    static JOYCAPSW joy_caps;
    static float hw_ax[4] = {0.0f, 0.0f, -1.0f, 0.0f};
    static uint32_t hw_btns = 0;

    double now = qpc_us();
    if (now >= next_hw_us) {
        next_hw_us = now + 33000.0; /* 30 Hz max: keeps the 1000 Hz flight loop completely unblocked */
        fpv_input_status in;
        memset(&in, 0, sizeof in);
        in.struct_size = sizeof in;
        if (fpv_input_get_status(&in) == FPV_OK) {
            /* The pilot's controller, not the idle channels a parked drone gets from here. */
            char held[128];
            g_bridge.rc_source = (uint32_t)fpv_input_get_pilot_device(held, sizeof held);
            g_bridge.rc_needs_setup = (uint32_t)(in.needs_setup != 0);
            snprintf(g_bridge.rc_device, sizeof g_bridge.rc_device, "%s", held);
        }

        int scan = now >= next_scan_us;
        if (scan) next_scan_us = now + 2000000.0;

        int got_joy = 0;
        if (joy_id >= 0) {
            JOYINFOEX ji;
            memset(&ji, 0, sizeof ji);
            ji.dwSize = sizeof ji;
            ji.dwFlags = JOY_RETURNALL;
            if (joyGetPosEx((UINT)joy_id, &ji) == JOYERR_NOERROR) {
                hw_ax[0] = (joy_caps.wXmax > joy_caps.wXmin) ? ((float)ji.dwXpos - joy_caps.wXmin) / (float)(joy_caps.wXmax - joy_caps.wXmin) * 2.0f - 1.0f : 0.0f;
                hw_ax[1] = (joy_caps.wYmax > joy_caps.wYmin) ? ((float)ji.dwYpos - joy_caps.wYmin) / (float)(joy_caps.wYmax - joy_caps.wYmin) * 2.0f - 1.0f : 0.0f;
                hw_ax[2] = (joy_caps.wZmax > joy_caps.wZmin) ? ((float)ji.dwZpos - joy_caps.wZmin) / (float)(joy_caps.wZmax - joy_caps.wZmin) * 2.0f - 1.0f : -1.0f;
                hw_ax[3] = (joy_caps.wRmax > joy_caps.wRmin) ? ((float)ji.dwRpos - joy_caps.wRmin) / (float)(joy_caps.wRmax - joy_caps.wRmin) * 2.0f - 1.0f : 0.0f;
                hw_btns = ji.dwButtons;
                got_joy = 1;
            } else {
                joy_id = -1;
            }
        } else if (scan) {
            for (UINT id = JOYSTICKID1; id <= JOYSTICKID1 + 3; id++) {
                JOYINFOEX ji;
                memset(&ji, 0, sizeof ji);
                ji.dwSize = sizeof ji;
                ji.dwFlags = JOY_RETURNALL;
                if (joyGetPosEx(id, &ji) == JOYERR_NOERROR && joyGetDevCapsW(id, &joy_caps, sizeof joy_caps) == JOYERR_NOERROR) {
                    joy_id = (int)id;
                    hw_ax[0] = (joy_caps.wXmax > joy_caps.wXmin) ? ((float)ji.dwXpos - joy_caps.wXmin) / (float)(joy_caps.wXmax - joy_caps.wXmin) * 2.0f - 1.0f : 0.0f;
                    hw_ax[1] = (joy_caps.wYmax > joy_caps.wYmin) ? ((float)ji.dwYpos - joy_caps.wYmin) / (float)(joy_caps.wYmax - joy_caps.wYmin) * 2.0f - 1.0f : 0.0f;
                    hw_ax[2] = (joy_caps.wZmax > joy_caps.wZmin) ? ((float)ji.dwZpos - joy_caps.wZmin) / (float)(joy_caps.wZmax - joy_caps.wZmin) * 2.0f - 1.0f : -1.0f;
                    hw_ax[3] = (joy_caps.wRmax > joy_caps.wRmin) ? ((float)ji.dwRpos - joy_caps.wRmin) / (float)(joy_caps.wRmax - joy_caps.wRmin) * 2.0f - 1.0f : 0.0f;
                    hw_btns = ji.dwButtons;
                    got_joy = 1;
                    break;
                }
            }
        }

        if (!got_joy) {
            typedef struct { unsigned long dwPacketNumber; struct { unsigned short wButtons; unsigned char bLT, bRT; short sLX, sLY, sRX, sRY; } Gamepad; } XState;
            typedef unsigned long (__stdcall *XInputFn)(unsigned long, XState *);
            static XInputFn xfn;
            static int xinit;
            if (!xinit) {
                xinit = 1;
                HMODULE xm = LoadLibraryW(L"xinput1_4.dll");
                if (xm) xfn = (XInputFn)(void *)GetProcAddress(xm, "XInputGetState");
            }
            if (xfn) {
                if (x_id >= 0) {
                    XState xs;
                    if (xfn((unsigned long)x_id, &xs) == 0) {
                        hw_ax[0] = (float)xs.Gamepad.sRX / 32767.0f;
                        hw_ax[1] = (float)xs.Gamepad.sRY / 32767.0f;
                        hw_ax[2] = (float)xs.Gamepad.sLY / 32767.0f;
                        hw_ax[3] = (float)xs.Gamepad.sLX / 32767.0f;
                        hw_btns = xs.Gamepad.wButtons;
                    } else {
                        x_id = -1;
                        hw_btns = 0;
                    }
                } else if (scan) {
                    for (unsigned long i = 0; i < 4; i++) {
                        XState xs;
                        if (xfn(i, &xs) == 0) {
                            x_id = (int)i;
                            hw_ax[0] = (float)xs.Gamepad.sRX / 32767.0f;
                            hw_ax[1] = (float)xs.Gamepad.sRY / 32767.0f;
                            hw_ax[2] = (float)xs.Gamepad.sLY / 32767.0f;
                            hw_ax[3] = (float)xs.Gamepad.sLX / 32767.0f;
                            hw_btns = xs.Gamepad.wButtons;
                            break;
                        }
                    }
                }
            }
        }
    }

    float ax[4] = {hw_ax[0], hw_ax[1], hw_ax[2], hw_ax[3]};
    if (f) {
        ax[0] = f->channels[0];
        ax[1] = f->channels[1];
        ax[2] = f->channels[2];
        ax[3] = f->channels[3];
    } else if (g_pad_flies && g_bridge.raw_axis_count >= 4) { /* its sticks in the chosen mode; up is negative */
        for (int k = 0; k < 4; k++) {
            int from = g_bridge.stick_axes[k];
            if (from >= 0 && from < 4) ax[k] = from & 1 ? -g_bridge.raw_axes[from] : g_bridge.raw_axes[from];
        }
    }
    for (int k = 0; k < 4; k++) {
        if (ax[k] < -1.0f) ax[k] = -1.0f;
        if (ax[k] > 1.0f) ax[k] = 1.0f;
        g_bridge.rc_axes[k] = ax[k];
    }
    g_bridge.rc_buttons = hw_btns;
    g_bridge.wind_enabled = (uint32_t)(g_wind_enabled != 0);
    g_bridge.battery_drain = (uint32_t)(g_battery_drain != 0);
    {
        int g_ax = -1, g_inv = 0, g_ana = 0;
        fpv_input_get_gimbal_info(&g_ax, &g_inv, &g_ana);
        g_bridge.gimbal_axis = g_ax;
        g_bridge.gimbal_inverted = (uint32_t)(g_inv != 0);
        g_bridge.gimbal_analog = (uint32_t)(g_ana != 0);
        g_bridge.gimbal_step_deg = fpv_camera_get_gimbal_step();
        float uptilt = fpv_camera_get_uptilt(); /* also saves one that has rested */
        g_bridge.gimbal_live_deg = g_cam_mode ? fpv_camera_get_level_tilt() : uptilt;
    }
    {
        static fpv_raw_radio rr_cache;
        static int rr_valid;
        static int idle_tgl_prev[6];
        static int idle_tgl_on[6];
        static double idle_hold_start[6];
        static int idle_hold_fired[6];
        fpv_raw_radio rr;
        memset(&rr, 0, sizeof rr);
        rr.struct_size = sizeof rr;
        if (fpv_input_get_raw_radio(&rr)) {
            rr_cache = rr;
            rr_valid = 1;
            g_bridge.raw_axis_count = rr.axis_count;
            g_bridge.raw_button_count = rr.button_count;
            g_bridge.raw_buttons = rr.raw_buttons;
            g_bridge.radio_complete = rr.complete;
            for (int k = 0; k < 8; k++) g_bridge.raw_axes[k] = rr.raw_axes[k];
            g_bridge.stick_deadzone = rr.deadzone;
            for (int k = 0; k < 4; k++) g_bridge.stick_axes[k] = rr.stick_axes[k];
            for (int k = 0; k < 6; k++) {
                g_bridge.aux_kind[k] = rr.aux_kind[k];
                g_bridge.aux_index[k] = rr.aux_index[k];
                g_bridge.aux_flags[k] = rr.aux_flags[k];
            }
        } else {
            rr_valid = 0;
            g_bridge.raw_axis_count = 0;
            g_bridge.raw_button_count = 0;
            g_bridge.raw_buttons = 0;
            g_bridge.radio_complete = 0;
            for (int k = 0; k < 4; k++) g_bridge.stick_axes[k] = -1;
            for (int k = 0; k < 6; k++) {
                g_bridge.aux_kind[k] = 0;
                g_bridge.aux_index[k] = -1;
                g_bridge.aux_flags[k] = 0;
            }
        }
        sync_radio_flags_bridge();
        if (f) {
            for (int k = 0; k < 6; k++) g_bridge.aux_live[k] = f->channels[4 + k];
        } else if (rr_valid) {
            for (int k = 0; k < 6; k++) {
                float v = -1.0f;
                int inv = (rr_cache.aux_flags[k] & 1u) != 0;
                int tgl = (rr_cache.aux_flags[k] & 2u) != 0;
                int hld = (rr_cache.aux_flags[k] & 4u) != 0;
                if (rr_cache.aux_kind[k] == 2 && rr_cache.aux_index[k] >= 0 &&
                    rr_cache.aux_index[k] < rr_cache.button_count) {
                    int pr = ((rr_cache.raw_buttons >> rr_cache.aux_index[k]) & 1u) != 0;
                    v = (pr != inv) ? 1.0f : -1.0f;
                } else if (rr_cache.aux_kind[k] == 1 && rr_cache.aux_index[k] >= 0 &&
                           rr_cache.aux_index[k] < rr_cache.axis_count) {
                    float raw = rr_cache.raw_axes[rr_cache.aux_index[k]];
                    v = inv ? -raw : raw;
                }
                if (hld) {
                    int pr = v > 0.0f;
                    double now_us = qpc_us();
                    if (pr) {
                        if (idle_hold_start[k] <= 0.0) idle_hold_start[k] = now_us;
                        if (!idle_hold_fired[k] && (now_us - idle_hold_start[k]) >= 800000.0) {
                            idle_tgl_on[k] = !idle_tgl_on[k];
                            idle_hold_fired[k] = 1;
                        }
                    } else {
                        idle_hold_start[k] = 0.0;
                        idle_hold_fired[k] = 0;
                    }
                    v = idle_tgl_on[k] ? 1.0f : -1.0f;
                } else if (tgl) {
                    int pr = v > 0.0f;
                    if (pr && !idle_tgl_prev[k]) idle_tgl_on[k] = !idle_tgl_on[k];
                    idle_tgl_prev[k] = pr;
                    v = idle_tgl_on[k] ? 1.0f : -1.0f;
                }
                g_bridge.aux_live[k] = v;
            }
        } else {
            for (int k = 0; k < 6; k++) g_bridge.aux_live[k] = -1.0f;
        }
    }
}

static void rth_sync_bridge(void) {
    g_bridge.rth_state = (uint32_t)g_rth_state;
    g_bridge.rth_aux_kind = g_rth_aux_kind;
    g_bridge.rth_aux_index = g_rth_aux_index;
    g_bridge.rth_aux_flags = g_rth_aux_flags;
}

static void flip(void);

/* A wing flies home with INAV's own guidance: our return home is a quad's. */
static void wing_rth_toggle(const char *reason) {
    static int before;
    int now = fpv_wing_get_mode();
    if (now != 3) before = now == 1 ? 1 : 0;
    fpv_wing_set_mode(now == 3 ? before : 3);
    logf_("wing return home %s (%s)", now == 3 ? "off" : "on", reason);
}

/* The way it flew here, newest last, so Return home can go back out of a place it cannot see a way out of. */
#define TRAIL_MAX 160
#define TRAIL_STEP 0.75f
static float g_trail[TRAIL_MAX][3];
static int g_trail_n;

static float gap3(const float *a, const float *b) {
    float d[3] = {a[0] - b[0], a[1] - b[1], a[2] - b[2]};
    return sqrtf(dot3(d, d));
}

/* Something solid over the climb, like a bridge: fly out from under it towards home, then climb. */
static struct {
    int out;                        /* flying out */
    int back;                       /* going back the way it came */
    float z, go;                    /* the height it keeps meanwhile, and that with the room there is */
    float found[3];                 /* where the roof was */
    float slow, clear, still, turned; /* seconds: not climbing, nothing above, not moving, since the last turn */
    int turns, tried;               /* which way: home, to its right, to its left, away; and how often it changed */
} g_rth_roof;

static void trail_add(const float *at) {
    if (g_rth_state == 1 && g_rth_roof.out && g_rth_roof.back) return; /* it is being flown back */
    if (g_trail_n && gap3(at, g_trail[g_trail_n - 1]) < TRAIL_STEP) return;
    if (g_trail_n && gap3(at, g_trail[g_trail_n - 1]) > 6.0f) g_trail_n = 0; /* put somewhere else */
    if (g_trail_n == TRAIL_MAX) memmove(g_trail, g_trail + 1, sizeof g_trail - sizeof *g_trail), g_trail_n--;
    memcpy(g_trail[g_trail_n++], at, sizeof *g_trail);
}

/* How far the surface that way is, or -1 with none within reach. */
static float rth_look(const float *at, float x, float y, float z, float reach) {
    float o[3] = {at[0], at[1], at[2]}, d[3] = {x, y, z};
    fpv_raycast_hit hit;
    memset(&hit, 0, sizeof hit);
    return cast(o, d, reach, &hit) >= 0 ? hit.distance : -1.0f;
}

/* Back along the trail: 0 at its end. */
static int rth_back(const float *p, float way[2]) {
    while (g_trail_n) {
        const float *to = g_trail[g_trail_n - 1];
        float level = hypotf(to[0] - p[0], to[1] - p[1]);
        if ((level < 0.5f && fabsf(to[2] - p[2]) < 0.5f) || (g_trail_n > 1 && gap3(p, g_trail[g_trail_n - 2]) < gap3(p, to)) || g_rth_roof.still > 4.0f) {
            g_trail_n--;
            g_rth_roof.still = 0.0f;
            continue;
        }
        int over = to[2] < p[2] && level > 0.15f; /* above where it came up: over there first, not down onto a beam */
        float speed = fminf(2.5f, level * 2.0f) * (over ? 1.0f : fmaxf(0.25f, 1.0f - fabsf(to[2] - p[2])));
        way[0] = level > 0.01f ? (to[0] - p[0]) / level * speed : 0.0f;
        way[1] = level > 0.01f ? (to[1] - p[1]) / level * speed : 0.0f;
        g_rth_roof.go = to[2];
        if (over) { /* level, and off the deck: pressed against it, it would not slide */
            float floor = rth_look(p, 0.0f, 0.0f, -1.0f, 1.0f), roof = rth_look(p, 0.0f, 0.0f, 1.0f, 1.0f);
            g_rth_roof.go = p[2] + (roof < 0.0f ? 0.0f : floor >= 0.0f ? 0.5f * (roof - floor) : fminf(0.0f, roof - 0.5f));
        }
        return 1;
    }
    return 0;
}

/* While climbing: 1 to fly out instead, with the level velocity for it. `home`: the bearing home. */
static int rth_roof(const fpv_frame *f, float dt, float home, float way[2]) {
    static const float WAYS[4] = {0.0f, 1.5708f, -1.5708f, 3.1416f};
    const float *p = f->position, *v = f->velocity;
    if (!g_rth_roof.out) {
        g_rth_roof.slow = v[2] < 0.3f ? g_rth_roof.slow + dt : 0.0f;
        if (rth_look(p, 0.0f, 0.0f, 1.0f, 2.5f) < 0.0f && g_rth_roof.slow < 2.0f) return 0;
        int back = g_rth_roof.back;
        memset(&g_rth_roof, 0, sizeof g_rth_roof);
        g_rth_roof.out = 1;
        g_rth_roof.back = back && g_trail_n > 1;
        g_rth_roof.z = p[2] - 1.0f;
        memcpy(g_rth_roof.found, p, sizeof g_rth_roof.found);
        logf_("rth: something overhead at %.1f m, flying out from under it%s", p[2], g_rth_roof.back ? ", further back the way it came" : "");
    }
    float floor = rth_look(p, 0.0f, 0.0f, -1.0f, 3.0f), roof = rth_look(p, 0.0f, 0.0f, 1.0f, 14.0f);
    float low = floor >= 0.0f ? p[2] - floor + 1.5f : -1e9f, high = roof >= 0.0f ? p[2] + roof - 0.8f : 1e9f;
    g_rth_roof.go = low > high ? 0.5f * (low + high) : fminf(high, fmaxf(low, g_rth_roof.z));
    /* The mod's probes reach about 4 m up: from further below, the same roof only looks gone. */
    int seen = g_rth_roof.found[2] - p[2] < 3.0f || hypotf(p[0] - g_rth_roof.found[0], p[1] - g_rth_roof.found[1]) > 12.0f;
    g_rth_roof.clear = roof >= 0.0f || !seen ? 0.0f : g_rth_roof.clear + dt;
    if (g_rth_roof.clear > 1.2f) {
        int back = g_rth_roof.back;
        memset(&g_rth_roof, 0, sizeof g_rth_roof);
        g_rth_roof.back = back; /* under it again: on from here */
        logf_("rth: clear above, climbing");
        return 0;
    }
    g_rth_roof.still = dot3(v, v) < 0.25f ? g_rth_roof.still + dt : 0.0f;
    g_rth_roof.turned += dt;
    int stuck = g_rth_roof.still > 2.0f, was = g_rth_roof.turns;
    int shut = 0; /* boxed in: looking for a way would only wedge it */
    for (int k = 0; k < 4; k++) shut += rth_look(p, sinf(home + WAYS[k]), cosf(home + WAYS[k]), 0.0f, 2.5f) >= 0.0f;
    if (!g_rth_roof.back && g_trail_n > 1 && (stuck || shut == 4 || g_rth_roof.tried >= 3)) {
        g_rth_roof.back = 1;
        g_rth_roof.still = 0.0f;
        logf_("rth: no way out in sight, going back the way it came (%d points)", g_trail_n);
    }
    if (g_rth_roof.back) {
        if (rth_back(p, way)) return 1;
        g_rth_roof.back = g_rth_roof.tried = 0;
        g_rth_roof.z = p[2];
        logf_("rth: back at the start of the way it came");
        stuck = 0;
    }
    float most = -1.0f;
    for (int i = 0; i < (stuck ? 3 : 4); i++) {
        /* Home again as soon as nothing is in the way there, else on as it goes, else another way. */
        int k = i == 0 && g_rth_roof.turned > 2.5f && !stuck ? 0 : (was + i + stuck) % 4;
        float x = sinf(home + WAYS[k]), y = cosf(home + WAYS[k]);
        if (i == 0 && k != was && rth_look(p, x, y, 0.0f, 5.0f) >= 0.0f) k = was, x = sinf(home + WAYS[k]), y = cosf(home + WAYS[k]);
        float room = rth_look(p, x, y, 0.0f, 2.5f);
        if (room >= 0.0f) {
            if (stuck && room > most) most = room, g_rth_roof.turns = k; /* the widest, with none free */
            continue;
        }
        g_rth_roof.turns = k;
        break;
    }
    if (g_rth_roof.turns != was || stuck) {
        g_rth_roof.still = g_rth_roof.turned = 0.0f;
        g_rth_roof.tried++;
        logf_("rth: %s, going way %d", stuck ? "stuck" : "round something", g_rth_roof.turns);
    }
    way[0] = way[1] = 0.0f;
    for (int k = 0; k < 4; k++) { /* and keep off whatever is close on any side */
        float x = sinf(home + WAYS[k]), y = cosf(home + WAYS[k]), near_by = rth_look(p, x, y, 0.0f, 3.0f);
        float speed = (k == g_rth_roof.turns ? 4.0f : 0.0f) - (near_by >= 0.0f ? (3.0f - near_by) * 1.5f : 0.0f);
        way[0] += x * speed;
        way[1] += y * speed;
    }
    return 1;
}

static void rth_set(int active, const char *reason) {
    if (active && g_water_state) return; /* once it flies again */
    if (on_wing()) {
        if (active) wing_rth_toggle(reason);
        return;
    }
    if (active && !g_rth_state) {
        if (!g_drone || g_parked) return;
        g_rth_disarm_hold = 0;
        g_rth_hold_arm_seen = 0;
        g_rth_hold_arm_us = 0.0;
        const float *q = g_bridge.rotation;
        float up_z = 1.0f - 2.0f * (q[0] * q[0] + q[1] * q[1]);
        if (isfinite(up_z) && up_z < 0.35f) {
            flip();
        }
        g_rth_state = 1;
        memset(&g_rth_roof, 0, sizeof g_rth_roof);
        g_rth_started_us = qpc_us();
        float px = (g_bridge.pilot_valid && finite3(g_bridge.pilot)) ? g_bridge.pilot[0] : g_bridge.spawn[0];
        float py = (g_bridge.pilot_valid && finite3(g_bridge.pilot)) ? g_bridge.pilot[1] : g_bridge.spawn[1];
        float tz = (g_bridge.pilot_valid && finite3(g_bridge.pilot)) ? g_bridge.pilot[2] : g_bridge.spawn[2];
        float dx0 = (isfinite(g_bridge.position[0]) ? g_bridge.position[0] : px) - px;
        float dy0 = (isfinite(g_bridge.position[1]) ? g_bridge.position[1] : py) - py;
        float d0 = sqrtf(dx0 * dx0 + dy0 * dy0);
        if (d0 > 0.5f) {
            g_rth_land_off[0] = (dx0 / d0) * 4.0f;
            g_rth_land_off[1] = (dy0 / d0) * 4.0f;
        } else {
            g_rth_land_off[0] = 4.0f;
            g_rth_land_off[1] = 0.0f;
        }
        float pz = isfinite(g_bridge.position[2]) ? g_bridge.position[2] : tz;
        g_rth_start_dist = fmaxf(d0 - 4.0f, 1.0f);
        g_rth_start_agl = fmaxf(0.0f, pz - tz);
        g_rth_target_z = (g_rth_start_agl > 25.0f) ? (tz + g_rth_start_agl) : fmaxf(tz + 22.0f, pz + 10.0f);
        float thr = g_bridge.throttle;
        g_rth_thr_hover = (isfinite(thr) && thr > 0.15f) ? fminf(0.65f, fmaxf(0.25f, thr)) : 0.40f;
        g_rth_has_base = 0;
        g_rth_touch_us = 0.0;
        g_rth_disarm_us = 0.0;
        fpv_raw_radio rr;
        memset(&rr, 0, sizeof rr);
        rr.struct_size = sizeof rr;
        if (fpv_input_get_raw_radio(&rr) && rr.axis_count > 0) {
            for (int k = 0; k < 4; k++) {
                int ax = rr.stick_axes[k];
                g_rth_base_axes[k] = (ax >= 0 && ax < rr.axis_count && ax < 8) ? rr.raw_axes[ax] : 0.0f;
            }
            g_rth_has_base = 1;
        }
        g_bridge.rth_state = (uint32_t)g_rth_state;
        logf_("rth: engaged (%s), climb target %.1f m", reason, g_rth_target_z);
    } else if (!active && g_rth_state) {
        int landed = (reason && strcmp(reason, "auto-landed") == 0);
        g_rth_state = 0;
        g_rth_touch_us = 0.0;
        g_rth_disarm_us = 0.0;
        g_bridge.rth_state = 0;
        if (landed) {
            g_rth_disarm_hold = 1;
            g_rth_hold_arm_seen = 0;
            g_rth_hold_arm_us = 0.0;
            logf_("rth: landed -> holding disarm until arm switch/button cycled");
        } else {
            g_rth_disarm_hold = 0;
            fpv_input_clear_channels();
        }
        logf_("rth: disengaged (%s)", reason);
    }
}

static int rth_arm_hw_high(const fpv_raw_radio *rr) {
    if (!rr || rr->aux_kind[0] == 0 || rr->aux_index[0] < 0) return -1;
    int inv = (rr->aux_flags[0] & 1u) != 0;
    if (rr->aux_kind[0] == 2 && rr->aux_index[0] < rr->button_count) {
        int raw = ((rr->raw_buttons >> rr->aux_index[0]) & 1u) != 0;
        return (inv ? !raw : raw) ? 1 : 0;
    }
    if (rr->aux_kind[0] == 1 && rr->aux_index[0] < rr->axis_count && rr->aux_index[0] < 8) {
        float v = inv ? -rr->raw_axes[rr->aux_index[0]] : rr->raw_axes[rr->aux_index[0]];
        return (v > 0.25f) ? 1 : 0;
    }
    return -1;
}

static void rth_poll_and_drive(const fpv_frame *f, float dt) {
    fpv_raw_radio rr;
    memset(&rr, 0, sizeof rr);
    rr.struct_size = sizeof rr;
    int got_rr = fpv_input_get_raw_radio(&rr);
    if (pad_in_menu()) {
        g_rth_btn_was = 1; /* the menu has the pad: only a new press after it counts */
    } else if (got_rr && g_rth_aux_kind != 0 && g_rth_aux_index >= 0) {
        int pressed = 0;
        int inv = (g_rth_aux_flags & 1u) != 0;
        if (g_rth_aux_kind == 2 && g_rth_aux_index < rr.button_count) {
            int raw = ((rr.raw_buttons >> g_rth_aux_index) & 1u) != 0;
            pressed = inv ? !raw : raw;
        } else if (g_rth_aux_kind == 1 && g_rth_aux_index < rr.axis_count && g_rth_aux_index < 8) {
            float v = rr.raw_axes[g_rth_aux_index];
            pressed = inv ? (v < -0.25f) : (v > 0.25f);
        }
        static double since;
        if (bind_pressed(&rr, g_rth_aux_kind, g_rth_aux_index, pressed, &g_rth_btn_was, &since)) rth_set(!g_rth_state, "radio RTH switch");
    } else {
        g_rth_btn_was = 0;
    }
    if (g_rth_disarm_hold) {
        int hw = got_rr ? rth_arm_hw_high(&rr) : -1;
        if (!f || !g_drone || g_parked || !got_rr || hw < 0) {
            g_rth_disarm_hold = 0;
            fpv_input_clear_channels();
        } else {
            int is_tgl = (rr.aux_flags[0] & 2u) != 0;
            int is_hld = (rr.aux_flags[0] & 4u) != 0;
            if (is_tgl || is_hld) {
                double tnow = qpc_us();
                if (hw == 1) {
                    if (is_tgl) {
                        g_rth_hold_arm_seen = 1;
                    } else {
                        if (g_rth_hold_arm_us <= 0.0) g_rth_hold_arm_us = tnow;
                        if ((tnow - g_rth_hold_arm_us) >= 750000.0) g_rth_hold_arm_seen = 1;
                    }
                } else {
                    g_rth_hold_arm_us = 0.0;
                    if (g_rth_hold_arm_seen) {
                        g_rth_disarm_hold = 0;
                        g_rth_hold_arm_seen = 0;
                        fpv_input_clear_channels();
                        logf_("rth: arm button cycled -> disarm hold released");
                        return;
                    }
                }
            } else if (hw == 0) {
                g_rth_disarm_hold = 0;
                fpv_input_clear_channels();
                logf_("rth: arm switch cleared -> disarm hold released");
                return;
            }
            float ch[10] = {0.0f, 0.0f, -1.0f, 0.0f, -1.0f, 1.0f, -1.0f, -1.0f, -1.0f, -1.0f};
            fpv_input_set_channels(ch, 10);
        }
        return;
    }
    if (!g_rth_state || !f) return;

    double now_us = qpc_us();
    if (g_rth_state == 4) {
        float ch[10] = {0.0f, 0.0f, -1.0f, 0.0f, -1.0f, 1.0f, -1.0f, -1.0f, -1.0f, -1.0f};
        fpv_input_set_channels(ch, 10);
        if ((now_us - g_rth_disarm_us) >= 250000.0) {
            rth_set(0, "auto-landed");
        }
        return;
    }
    if (g_battery_drain && f->battery.capacity_mah > 1.0f && f->battery.mah_drawn >= f->battery.capacity_mah) {
        g_rth_state = 4;
        g_rth_disarm_us = now_us;
        g_bridge.rth_state = 3;
        logf_("rth: battery depleted (0%%) -> disarming");
        float ch[10] = {0.0f, 0.0f, -1.0f, 0.0f, -1.0f, 1.0f, -1.0f, -1.0f, -1.0f, -1.0f};
        fpv_input_set_channels(ch, 10);
        return;
    }

    if (got_rr && rr.axis_count > 0 && (now_us - g_rth_started_us) > 400000.0) {
        if (!g_rth_has_base) {
            for (int k = 0; k < 4; k++) {
                int ax = rr.stick_axes[k];
                g_rth_base_axes[k] = (ax >= 0 && ax < rr.axis_count && ax < 8) ? rr.raw_axes[ax] : 0.0f;
            }
            g_rth_has_base = 1;
        } else {
            static const int check_k[3] = {0, 1, 3}; /* Roll, Pitch, Yaw */
            for (int c = 0; c < 3; c++) {
                int k = check_k[c];
                int ax = rr.stick_axes[k];
                if (ax >= 0 && ax < rr.axis_count && ax < 8) {
                    if (fabsf(rr.raw_axes[ax] - g_rth_base_axes[k]) > 0.22f) {
                        rth_set(0, "pilot stick takeover");
                        return;
                    }
                }
            }
        }
    }

    if (dt <= 0.0f || dt > 0.1f) dt = 0.002f;
    float target[3];
    if (g_bridge.pilot_valid && finite3(g_bridge.pilot)) {
        memcpy(target, g_bridge.pilot, sizeof target);
    } else {
        memcpy(target, g_bridge.spawn, sizeof target);
    }
    target[0] += g_rth_land_off[0];
    target[1] += g_rth_land_off[1];
    float dx = target[0] - f->position[0];
    float dy = target[1] - f->position[1];
    float dist = sqrtf(dx * dx + dy * dy);

    if (g_rth_state == 1 && (f->position[2] >= g_rth_target_z - 1.5f || dist < 8.0f)) {
        g_rth_state = 2;
        logf_("rth: phase -> CRUISE (dist %.1f m)", dist);
    }
    if (g_rth_state == 2 && dist < 8.0f) {
        g_rth_state = 3;
        g_rth_touch_us = 0.0;
        logf_("rth: phase -> AUTO-LAND (dist %.1f m)", dist);
    }
    if (g_rth_state == 3 && dist > 18.0f && (f->position[2] - target[2]) > 8.0f) {
        g_rth_state = 2;
        g_rth_touch_us = 0.0;
        logf_("rth: drift detected (dist %.1f m, agl %.1f m) -> re-entering CRUISE", dist, f->position[2] - target[2]);
    }
    g_bridge.rth_state = (uint32_t)g_rth_state;

    static const float F0[3] = {0.0f, 1.0f, 0.0f};
    static const float R0[3] = {1.0f, 0.0f, 0.0f};
    static const float U0[3] = {0.0f, 0.0f, 1.0f};
    float fwd3[3], right3[3], up3[3];
    rotate(f->rotation, F0, fwd3);
    rotate(f->rotation, R0, right3);
    rotate(f->rotation, U0, up3);
    float fx = fwd3[0], fy = fwd3[1];
    float fl = sqrtf(fx * fx + fy * fy);
    if (fl > 0.05f) {
        fx /= fl;
        fy /= fl;
    } else {
        fx = 0.0f;
        fy = 1.0f;
    }
    float rx = fy, ry = -fx;
    float v_fwd = f->velocity[0] * fx + f->velocity[1] * fy;
    float v_right = f->velocity[0] * rx + f->velocity[1] * ry;
    float cur_pitch = atan2f(-fwd3[2], sqrtf(fwd3[0] * fwd3[0] + fwd3[1] * fwd3[1]));
    float cur_roll = atan2f(-right3[2], fmaxf(0.10f, up3[2]));

    float agl = f->position[2] - target[2];
    float vz_des = 0.0f;
    float roll_cmd = 0.0f, pitch_cmd = 0.0f, yaw_cmd = 0.0f;
    int use_acro = 0;
    float way[2];
    if (g_rth_state == 1 && rth_roof(f, dt, atan2f(dx, dy), way)) {
        /* Level flight that way without turning first, so it also gets off a wall it touches. */
        pitch_cmd = fminf(0.45f, fmaxf(-0.45f, (way[0] * fx + way[1] * fy - v_fwd) * 0.22f));
        roll_cmd = fminf(0.45f, fmaxf(-0.45f, (way[0] * rx + way[1] * ry - v_right) * 0.22f));
        vz_des = fminf(2.0f, fmaxf(-2.0f, (g_rth_roof.go - f->position[2]) * 0.8f));
    } else if (g_rth_state == 1) {
        vz_des = fminf(5.5f, fmaxf(1.5f, (g_rth_target_z - f->position[2]) * 0.80f));
        pitch_cmd = fminf(0.22f, fmaxf(-0.22f, -v_fwd * 0.08f));
        roll_cmd = fminf(0.22f, fmaxf(-0.22f, -v_right * 0.08f));
    } else if (g_rth_state == 2) {
        float denom = fmaxf(g_rth_start_dist, 25.0f);
        float u = fminf(1.0f, fmaxf(0.0f, 1.0f - dist / denom));
        float s = u * u * (3.0f - 2.0f * u);
        float start_agl = fmaxf(22.0f, g_rth_start_agl);
        float des_agl = start_agl * (1.0f - s) + 12.0f * s;
        float min_agl = fmaxf(12.0f, fminf(24.0f, dist * 0.18f));
        if (des_agl < min_agl) des_agl = min_agl;
        float desired_z = target[2] + des_agl;
        vz_des = fminf(4.0f, fmaxf(-7.5f, (desired_z - f->position[2]) * 0.75f));
        float right_c = dx * rx + dy * ry;
        float fwd_c = dx * fx + dy * fy;
        float yaw_err = atan2f(right_c, fwd_c);
        if (dist > 45.0f && fabsf(yaw_err) < 0.50f && up3[2] > 0.25f) {
            /* Mid/long-range ACRO attitude-hold cruise: bypasses Angle mode's tilt limit
             * so fast quads reach 30-52 m/s and finish ~1.5 km returns under ~1 minute. */
            use_acro = 1;
            float v_des = fminf(52.0f, fmaxf(16.0f, dist * 0.085f));
            float des_pitch = fminf(1.08f, fmaxf(0.22f, 0.30f + (v_des - v_fwd) * 0.045f + v_des * 0.015f));
            float des_roll = fminf(0.35f, fmaxf(-0.35f, -v_right * 0.035f));
            pitch_cmd = fminf(0.75f, fmaxf(-0.75f, (des_pitch - cur_pitch) * 1.45f));
            roll_cmd = fminf(0.60f, fmaxf(-0.60f, (des_roll - cur_roll) * 1.45f));
            yaw_cmd = fminf(0.65f, fmaxf(-0.65f, yaw_err * 0.90f));
        } else {
            yaw_cmd = fminf(0.55f, fmaxf(-0.55f, yaw_err * 0.85f));
            float v_des = (dist < 10.0f)
                ? fmaxf(3.0f, dist * 0.55f)
                : fmaxf(5.0f, fminf(18.0f, dist * 0.45f));
            if (fabsf(yaw_err) > 0.7f) v_des = fminf(v_des, 3.0f);
            float max_pitch = (dist < 35.0f) ? 0.65f : 0.85f;
            pitch_cmd = fminf(max_pitch, fmaxf(-0.60f, (v_des - v_fwd) * 0.28f));
            roll_cmd = fminf(0.45f, fmaxf(-0.45f, -v_right * 0.16f));
        }
    } else {
        if (agl > 40.0f) {
            vz_des = -8.0f;
        } else if (agl > 15.0f) {
            vz_des = -4.5f;
        } else if (agl > 5.0f) {
            vz_des = -2.2f;
        } else if (agl > 1.5f) {
            vz_des = -1.1f;
        } else {
            vz_des = -0.50f;
        }
        if (agl > 0.6f && dist > 1.5f) {
            float right_c = dx * rx + dy * ry;
            float fwd_c = dx * fx + dy * fy;
            float yaw_err = atan2f(right_c, fwd_c);
            yaw_cmd = fminf(0.45f, fmaxf(-0.45f, yaw_err * 0.70f));
            float v_des = fminf(8.0f, dist * 0.85f);
            pitch_cmd = fminf(0.50f, fmaxf(-0.50f, (v_des - v_fwd) * 0.25f));
            roll_cmd = fminf(0.45f, fmaxf(-0.45f, -v_right * 0.22f));
        } else {
            pitch_cmd = fminf(0.18f, fmaxf(-0.18f, -v_fwd * 0.08f));
            roll_cmd = fminf(0.18f, fmaxf(-0.18f, -v_right * 0.08f));
        }
    }

    float vz_err = vz_des - f->velocity[2];
    float cos_tilt = fmaxf(0.38f, up3[2]);
    g_rth_thr_hover = fminf(0.78f, fmaxf(0.22f, g_rth_thr_hover + vz_err * dt * 0.12f));
    float thr01 = fminf(0.96f, fmaxf(0.12f, (g_rth_thr_hover / cos_tilt) + vz_err * 0.10f));

    if (g_rth_state == 3) {
        int on_ground = (f->flags & (1u << 5)) != 0;
        int settled = on_ground || (agl < 0.8f && fabsf(f->velocity[2]) < 0.14f && thr01 < 0.30f);
        if (settled) {
            if (g_rth_touch_us <= 0.0) {
                g_rth_touch_us = now_us;
            } else if ((now_us - g_rth_touch_us) >= 450000.0) {
                g_rth_state = 4;
                g_rth_disarm_us = now_us;
                g_bridge.rth_state = 3;
                logf_("rth: touchdown confirmed -> auto-disarming");
                float ch[10] = {0.0f, 0.0f, -1.0f, 0.0f, -1.0f, 1.0f, -1.0f, -1.0f, -1.0f, -1.0f};
                fpv_input_set_channels(ch, 10);
                return;
            }
        } else {
            g_rth_touch_us = 0.0;
        }
    }

    float ch[10] = {roll_cmd, pitch_cmd, thr01 * 2.0f - 1.0f, yaw_cmd, 1.0f, use_acro ? -1.0f : 1.0f, -1.0f, -1.0f, 1.0f, -1.0f};
    fpv_input_set_channels(ch, 10);
}

static void ui_paste_rates(void);

static int g_cam_after = -1;    /* MODE_...: Angle or Acro picked before the own quad was back */

/* What Betaflight makes of the pilot's Angle / Acro switch: always Angle, the switch decides, or
 * always Acro (2075 is above any switch). */
static void cli_flight_mode(int how) {
    cli(how == MODE_ANGLE ? "aux 1 1 1 900 2100 0 0\nsave"
        : how == MODE_ACRO ? "aux 1 1 1 2075 2100 0 0\nsave" : "aux 1 1 1 1700 2100 0 0\nsave");
}

static double g_mode_quiet_us; /* until then a change of the pilot's switch is our own doing */
static int g_mode_flown;       /* 0 Angle, 1 Acro, 2 Camera */

/* The pilot has the new quad, or something else took it. */
static void swap_hold_end(const char *why) {
    g_swap_hold = 0;
    camera_release();
    if (g_swap_after >= 0) cli_flight_mode(g_swap_after);
    g_swap_after = -1;
    sync_radio_flags_bridge();
    logf_("swap in the air: the hold ends, %s", why);
}

static void set_flight_mode(int acro) {
    camera_set_mode(0);
    int own = fpv_input_get_pilot_mode();
    int how = !acro ? MODE_ANGLE : own >= 0 && (own & 1) ? MODE_ACRO : MODE_SWITCH;
    /* A mode button can simply be put where the menu wants it, so the next press goes on from there. */
    if (fpv_input_set_pilot_mode(!acro)) how = MODE_SWITCH;
    g_mode_quiet_us = qpc_us() + 100000.0;
    if (g_water_state) g_water_after = how;
    else if (g_swap_hold) g_swap_after = how; /* the hold flies on Angle: once the pilot has it */
    else cli_flight_mode(how);
    if (g_cam_prev[0]) g_cam_after = how; /* each quad keeps its own: again once it is back */
    logf_("flight mode: %s (from menu)", acro ? "ACRO" : "ANGLE");
}

/* ---------------------------------------------------------------------------------------------
 * The game's own drone races. The race holds its drone where it starts, often metres up; libfpv's
 * would drop from there before the pilot arms. An invisible 1 m square holds it until it lifts
 * off, at the start and wherever a restart puts it.
 * ------------------------------------------------------------------------------------------- */
static uint32_t g_pad;
static float g_pad_at[3];
static int g_pad_used; /* the drone was on it since it was placed */

static void pad_remove(void) {
    if (g_pad) fpv_surface_object_delete(g_pad);
    g_pad = 0;
    g_bridge.race_pad = 0;
}

static void pad_place(const float at[3]) {
    static const float corners[] = {-0.5f, -0.5f, 0, 0.5f, -0.5f, 0, 0.5f, 0.5f, 0, -0.5f, 0.5f, 0};
    static const uint32_t triangles[] = {0, 1, 2, 0, 2, 3};
    fpv_mesh mesh;
    fpv_transform where;
    pad_remove();
    memcpy(g_pad_at, at, sizeof g_pad_at);
    g_pad_used = 0;
    memset(&mesh, 0, sizeof mesh);
    memset(&where, 0, sizeof where);
    mesh.positions = corners;
    mesh.vertex_count = 4;
    mesh.indices = triangles;
    mesh.triangle_count = 2;
    memcpy(where.position, at, sizeof where.position);
    where.rotation[3] = 1.0f;
    if (fpv_surface_object_create(&mesh, &where, &g_pad) != FPV_OK) {
        g_pad = 0;
        logf_("race: no launch pad: %s", fpv_last_error());
    }
    g_bridge.race_pad = g_pad != 0;
}

static void pad_tick(const fpv_frame *f) {
    if (!g_pad) return;
    if (!(g_bridge.race_in & 2)) {
        pad_remove();
        return;
    }
    if (fabsf(f->position[2] - g_pad_at[2]) < 0.3f &&
        hypotf(f->position[0] - g_pad_at[0], f->position[1] - g_pad_at[1]) < 0.7f) {
        g_pad_used = 1;
        return;
    }
    if (!g_pad_used) return; /* a restart: the frame still shows where the drone was before */
    pad_remove();
    logf_("race: off the launch pad");
}

static void race_go_to(const float at[3], float heading) {
    if (!g_drone || !(g_bridge.race_in & 2) || !finite3(at) || !isfinite(heading)) return;
    float place[3] = {at[0], at[1], at[2]};
    float turn[4] = {0.0f, 0.0f, sinf(heading * 0.5f), cosf(heading * 0.5f)};
    pad_place(place);
    place[2] += 0.02f;
    fpv_drone_repair(g_drone);
    InterlockedIncrement(&g_bridge.hazard_seq);
    fpv_result r = fpv_drone_reset(g_drone, place, turn);
    logf_("race: back to (%.1f, %.1f, %.1f): %s", place[0], place[1], place[2], r == FPV_OK ? "ok" : fpv_last_error());
}

/* Reads the race's state while the player sits in its drone; idle the rest of the time. */
static DWORD WINAPI race_thread(void *unused) {
    (void)unused;
    static const char *const NAME[] = {"setup", "waits for the camera", "prepares", "countdown", "racing",
                                       "reset", "finished", "results", "quit", "over"};
    RaceScratch *scratch = NULL;
    RaceSample now;
    memset(&now, 0, sizeof now);
    ULONGLONG next_search = 0;
    int state = RACE_UNKNOWN, route = -1;
    for (;;) {
        if (!g_bridge.race_in || !g_bridge.race_image) {
            if (scratch) {
                free(scratch);
                scratch = NULL;
                memset(&now, 0, sizeof now);
                next_search = 0;
                state = route = -1;
                g_bridge.race_state = g_bridge.race_route = -1;
                g_bridge.race_time_ms = g_bridge.race_target_ms = 0;
            }
            Sleep(250);
            continue;
        }
        if (!scratch && !(scratch = malloc(sizeof *scratch))) return 0;
        RaceSample s;
        ULONGLONG t = GetTickCount64();
        int alive = now.object && race_sample(now.object, now.record, &s);
        if (alive) now = s;
        else if (now.object) next_search = t; /* it moved or ended: look again now */
        if (t >= next_search) {
            if (!race_search(g_bridge.race_image, alive ? now.object : 0, scratch, (const volatile LONG *)&g_bridge.race_in, &now))
                memset(&now, 0, sizeof now);
            next_search = GetTickCount64() + (now.object ? 5000 : 1000);
        }
        if (now.object) {
            g_bridge.race_time_ms = now.time_ms;
            g_bridge.race_target_ms = race_target_ms(now.van, now.route);
            g_bridge.race_route = now.route;
            MemoryBarrier();
            g_bridge.race_state = now.state;
            if (now.state != state || now.route != route)
                logf_("race: %s, route %d, time %d ms, target %d ms", NAME[now.state], now.route, now.time_ms, g_bridge.race_target_ms);
            state = now.state;
            route = now.route;
        }
        Sleep(30);
    }
}


static void handle_host_cmd(void) {
    LONG req = g_bridge.host_cmd_seq;
    if (req == g_bridge.host_cmd_done) return;
    MemoryBarrier();
    uint32_t cmd = g_bridge.host_cmd;
    if (cmd == 1) {
        int next = !g_wind_enabled;
        save_wind_switch(next);
        fpv_wind_use_host_switch(next, save_wind_switch);
        logf_("wind simulation toggled -> %s", next ? "on" : "off");
    } else if (cmd == 2) {
        g_battery_drain = !g_battery_drain;
        uint32_t o = fpv_sim_get_options();
        if (g_battery_drain) o &= ~(uint32_t)FPV_SIM_NO_BATTERY_DRAIN;
        else o |= (uint32_t)FPV_SIM_NO_BATTERY_DRAIN;
        fpv_sim_set_options(o);
        g_bridge.battery_drain = (uint32_t)g_battery_drain;
        save_settings();
        logf_("battery drain toggled -> %s", g_battery_drain ? "on" : "off");
    } else if (cmd == 3) {
        InterlockedExchange(&g_legacy_allow_open, 1);
        fpv_overlay_set_open(1);
    } else if (cmd == 4) {
        fpv_overlay_start_gimbal_setup();
    } else if (cmd == 5) {
        int ax = -1, inv = 0, ana = 0;
        if (fpv_input_get_gimbal_info(&ax, &inv, &ana)) {
            fpv_input_set_gimbal_options(!inv, ana);
            g_bridge.gimbal_inverted = (uint32_t)(!inv);
        }
    } else if (cmd == 6) {
        int ax = -1, inv = 0, ana = 0;
        if (fpv_input_get_gimbal_info(&ax, &inv, &ana)) {
            fpv_input_set_gimbal_options(inv, !ana);
            g_bridge.gimbal_analog = (uint32_t)(!ana);
        }
    } else if (cmd == 8) {
        fpv_camera_set_uptilt(-999.0f);
        g_opt[O_TILT] = 0;
        save_settings();
        publish_menu();
        g_bridge.gimbal_live_deg = fpv_camera_get_uptilt();
    } else if (cmd == 9) {
        fpv_radio_calibration cal;
        memset(&cal, 0, sizeof cal);
        cal.struct_size = sizeof cal;
        uint32_t axp = (uint32_t)g_bridge.host_cmd_a;
        uint32_t mask = (uint32_t)g_bridge.host_cmd_b;
        for (int k = 0; k < 4; k++) {
            int8_t idx = (int8_t)((axp >> (k * 8)) & 0xFFu);
            cal.stick_axes[k] = (int32_t)idx;
            cal.stick_inverted[k] = (int32_t)((mask >> k) & 1u);
            cal.stick_min[k] = g_bridge.cal_min[k];
            cal.stick_center[k] = g_bridge.cal_center[k];
            cal.stick_max[k] = g_bridge.cal_max[k];
        }
        cal.deadzone = g_bridge.host_cmd_f[0];
        cal.set_gimbal = (mask & (1u << 6)) != 0;
        cal.gimbal_axis = g_bridge.host_cmd_c;
        cal.gimbal_inverted = (mask & (1u << 4)) != 0;
        cal.gimbal_analog = (mask & (1u << 5)) != 0;
        cal.gimbal_center = g_bridge.host_cmd_f[1];
        cal.gimbal_min = g_bridge.host_cmd_f[2];
        cal.gimbal_max = g_bridge.host_cmd_f[3];
        set_stick_mode((int)((mask >> 8) & 7u)); /* 0: the dial alone */
        fpv_result rr = fpv_input_apply_calibration(&cal);
        fpv_input_set_wizard_active(0);
        g_bridge.wizard_active = 0;
        poll_menu_sticks(NULL);
        logf_("radio calibration applied: %s", rr == FPV_OK ? "ok" : fpv_last_error());
    } else if (cmd == 10) {
        int active = g_bridge.host_cmd_a != 0;
        fpv_input_set_wizard_active(active);
        g_bridge.wizard_active = active;
    } else if (cmd == 11) {
        fpv_result rr = fpv_rates_set(g_bridge.host_cmd_a, g_bridge.host_cmd_b, g_bridge.host_cmd_c);
        if (rr == FPV_OK) {
            refresh_live_rates(1);
            g_bridge.rates_status_msg[0] = 0;
        } else {
            snprintf(g_bridge.rates_status_msg, sizeof g_bridge.rates_status_msg, "%s", fpv_last_error());
        }
    } else if (cmd == 12) {
        int inv = (g_bridge.host_cmd_flags & 1u) != 0;
        int mode = (g_bridge.host_cmd_flags & 4u) != 0 ? 2 : ((g_bridge.host_cmd_flags & 2u) != 0 ? 1 : 0);
        fpv_result rr = fpv_input_bind_aux(g_bridge.host_cmd_a, g_bridge.host_cmd_b, g_bridge.host_cmd_c,
                                           g_bridge.host_cmd_f[0], g_bridge.host_cmd_f[1], inv, mode);
        if (g_bridge.host_cmd_a == 1) { /* choosing the mode button leaves the mode alone */
            fpv_input_set_pilot_mode(g_mode_flown != 1);
            g_mode_quiet_us = qpc_us() + 300000.0;
        }
        poll_menu_sticks(NULL);
        logf_("aux%d bind (kind %d idx %d mode %d): %s", g_bridge.host_cmd_a + 1, g_bridge.host_cmd_b,
              g_bridge.host_cmd_c, mode, rr == FPV_OK ? "ok" : fpv_last_error());
    } else if (cmd == 13) {
        fpv_result rr = fpv_input_set_deadzone(g_bridge.host_cmd_f[0]);
        if (rr == FPV_OK) g_bridge.stick_deadzone = g_bridge.host_cmd_f[0];
        poll_menu_sticks(NULL);
    } else if (cmd == 14) {
        g_radio_only = !g_radio_only;
        apply_radio_only();
        save_settings();
        if (LIBFPV_MENU) ui_publish_actions();
    } else if (cmd == 15) {
        ui_paste_rates();
        snprintf(g_bridge.rates_status_msg, sizeof g_bridge.rates_status_msg, "%s", g_paste_rates_status);
        refresh_live_rates(1);
    } else if (cmd == 16) {
        fpv_input_forget_active();
        fpv_input_set_wizard_active(0);
        g_bridge.wizard_active = 0;
        poll_menu_sticks(NULL);
        logf_("radio mapping forgotten from menu");
    } else if (cmd == 17) {
        int choice = g_bridge.host_cmd_a;
        if (choice >= 1 && choice <= RATES_CUSTOM) {
            g_opt[O_RATES] = g_saved_rates = choice;
            const char *err = apply_rates(choice);
            if (!err) save_settings();
            rates_status(err);
        }
    } else if (cmd == 18) {
        InterlockedExchange(&g_menu_mouse_open, g_bridge.host_cmd_a != 0 ? 1 : 0);
    } else if (cmd == 19) {
        rth_set(!g_rth_state, "mod request");
    } else if (cmd == 20) {
        g_rth_bind[g_pad_flies] = (HostBind){g_bridge.host_cmd_b, g_bridge.host_cmd_c, g_bridge.host_cmd_flags};
        rth_use_binding(); /* the press that chose it does not count */
        save_settings();
        logf_("rth binding: kind %d idx %d flags %u", g_rth_aux_kind, g_rth_aux_index, g_rth_aux_flags);
    } else if (cmd == 21) {
        static const wchar_t *const ABOUT_URLS[7] = {
            L"https://ko-fi.com/derafpv",
            L"https://derafpv.com/",
            L"https://www.youtube.com/@derafpv",
            L"https://www.instagram.com/derafpv/",
            L"https://www.tiktok.com/@derafpv0",
            L"https://x.com/derafpv",
            L"https://github.com/0x-denzel/LeonidaFPV/releases/latest",
        };
        int idx = g_bridge.host_cmd_a;
        if (idx >= 0 && idx < 7) {
            ShellExecuteW(NULL, L"open", ABOUT_URLS[idx], NULL, NULL, SW_SHOWNORMAL);
            logf_("about: opened link %d", idx);
        }
#ifdef LEONIDA_JITTER_TEST
    } else if (cmd == 99) {
        jitter_test_set(g_bridge.host_cmd_a != 0);
#endif
    } else if (cmd == 22) {
        g_airmode = !g_airmode;
        apply_airmode();
        save_settings();
    } else if (cmd == 23) {
        set_flight_mode(g_bridge.host_cmd_a == 0);
    } else if (cmd == 24 && on_wing()) { /* 0 Acro, 1 Manual, 2 Loiter, 3 Return home */
        fpv_wing_set_mode(g_bridge.host_cmd_a);
    } else if (cmd == 24) { /* 0 Angle, 1 Acro, 2 Camera */
        if (g_bridge.host_cmd_a == 2) camera_set_mode(1);
        else set_flight_mode(g_bridge.host_cmd_a == 1);
    } else if (cmd == 25) {
        camera_set_speed(g_bridge.host_cmd_a);
    } else if (cmd == 26) {
        if (g_cam_mode) {
            camera_step_tilt((float)g_bridge.host_cmd_a);
            camera_save();
        } else {
            fpv_camera_set_uptilt(clampf(roundf(fpv_camera_get_uptilt()) + (float)g_bridge.host_cmd_a, -85.0f, 75.0f));
            g_bridge.gimbal_live_deg = fpv_camera_get_uptilt();
        }
    } else if (cmd == 27) {
        record_toggle("menu or key");
    } else if (cmd == 28) {
        record_bind(g_bridge.host_cmd_b, g_bridge.host_cmd_c, g_bridge.host_cmd_flags);
    } else if (cmd == 29) { /* LED colour */
        int choice = g_bridge.host_cmd_a;
        if (choice >= 0 && choice < LED_CHOICES) {
            wchar_t text[16];
            choice = led_choice(choice);
            g_bridge.led_color = (uint32_t)choice;
            swprintf(text, 16, L"%d", choice);
            WritePrivateProfileStringW(L"settings", L"led_color", text, g_ini);
        }
    } else if (cmd == 30) { /* a race: back to a place on the course */
        race_go_to(g_bridge.host_cmd_f, g_bridge.host_cmd_f[3]);
    } else if (cmd == 31) {
        g_bridge.race_takeover = g_bridge.host_cmd_a != 0;
        WritePrivateProfileStringW(L"settings", L"race_takeover", g_bridge.race_takeover ? L"1" : L"0", g_ini);
    } else if (cmd == 32) { /* a recording setting: which, value */
        record_set(g_bridge.host_cmd_a, g_bridge.host_cmd_b);
    } else if (cmd == 33) { /* the recording folder: 0 choose, 1 open, 2 back to Videos */
        record_folder_command(g_bridge.host_cmd_a);
    } else if (cmd == 34) { /* the gamepad button that flips upright, or -1 */
        wchar_t text[16];
        g_pad_flip = g_bridge.host_cmd_a;
        _snwprintf(text, 16, L"%d", g_pad_flip);
        WritePrivateProfileStringW(L"settings", L"pad_flip_button", text, g_ini);
    } else if (cmd == 35) { /* the framing grid */
        camera_set_grid(g_bridge.host_cmd_a);
    } else if (cmd == 36) { /* what zooms (0 in, 1 out) and tilts (2 up, 3 down) */
        if (g_bridge.host_cmd_a >= 0 && g_bridge.host_cmd_a < HOLDS)
            hold_bind(g_bridge.host_cmd_a, g_bridge.host_cmd_b, g_bridge.host_cmd_c, g_bridge.host_cmd_flags);
    } else if (cmd == 38) { /* the radio's gimbal dial, or -1 for none; the sticks keep their calibration */
        int ax = -1, inv = 0, ana = 0;
        fpv_radio_calibration cal;
        memset(&cal, 0, sizeof cal);
        cal.struct_size = sizeof cal;
        fpv_input_get_gimbal_info(&ax, &inv, &ana);
        for (int k = 0; k < 4; k++) cal.stick_axes[k] = -2;
        cal.set_gimbal = 1;
        cal.gimbal_axis = g_bridge.host_cmd_a >= 0 && g_bridge.host_cmd_a < 8 ? g_bridge.host_cmd_a : -1;
        cal.gimbal_inverted = inv;
        cal.gimbal_analog = ana;
        cal.gimbal_min = -1.0f;
        cal.gimbal_max = 1.0f;
        fpv_result dial = fpv_input_apply_calibration(&cal);
        poll_menu_sticks(NULL);
        logf_("gimbal dial binding: axis %d: %s", cal.gimbal_axis, dial == FPV_OK ? "ok" : fpv_last_error());
    } else if (cmd == 41) {
        set_stick_mode(g_bridge.host_cmd_a);
    } else if (cmd == 40) { /* water damage */
        g_bridge.water_damage = g_bridge.host_cmd_a != 0;
        WritePrivateProfileStringW(L"settings", L"water_damage", g_bridge.water_damage ? L"1" : L"0", g_ini);
        logf_("water damage -> %s", g_bridge.water_damage ? "on" : "off");
    } else if (cmd == 39) { /* where a drone that sinks comes back */
        water_place(g_bridge.host_cmd_f);
    } else if (cmd == 37) {
        update_check();
    }
    InterlockedExchange(&g_bridge.host_cmd_done, req);
}

/* Whether the pilot's mode control is a button (a tap or a hold toggles it), not a switch. */
static int mode_is_button(void) {
    fpv_raw_radio rr;
    memset(&rr, 0, sizeof rr);
    rr.struct_size = sizeof rr;
    return fpv_input_get_raw_radio(&rr) && rr.aux_kind[1] != 0 && (rr.aux_flags[1] & 6u) != 0;
}

/* The pilot's own flight mode control, on the radio or the gamepad. A switch has two places: Angle
 * and Acro, and moving it ends Camera mode. A button steps on from the mode that flies: Angle,
 * Acro, Camera. Either takes over from a mode picked in the menu. */
static void pilot_mode_watch(uint32_t flags) {
    static int was = -1;
    static double check_us;
    int now = fpv_input_get_pilot_mode(), source = now < 0 ? 0 : now >> 1;
    if (!g_drone || g_parked || g_rth_state || g_rth_disarm_hold || on_wing() ||
        (source != FPV_INPUT_SOURCE_RADIO && source != FPV_INPUT_SOURCE_GAMEPAD)) {
        was = -1;
        check_us = 0.0;
        return;
    }
    if (qpc_us() < g_mode_quiet_us) was = now;
    if (was >= 0 && was != now && was >> 1 == source) {
        static const char *const NAMES[3] = {"ANGLE", "ACRO", "CAMERA"};
        int next = now & 1 ? 0 : 1;
        if (mode_is_button()) {
            next = (g_mode_flown + 1) % 3;
            fpv_input_set_pilot_mode(next != 1); /* Camera flies on Angle */
            now = fpv_input_get_pilot_mode();
        }
        logf_("flight mode: %s (from the %s)", NAMES[next], source == FPV_INPUT_SOURCE_RADIO ? "radio" : "gamepad");
        if (g_cam_mode != (next == 2)) camera_set_mode(next == 2);
        if (next != 2 && g_cam_prev[0]) g_cam_after = MODE_SWITCH; /* each quad keeps its own: again once it is back */
        g_mode_flown = next;
        check_us = qpc_us() + 300000.0;
    }
    was = now;
    if (g_swap_hold) { /* held on Angle: what Betaflight makes of the switch shows afterwards */
        if (check_us > 0.0) check_us = qpc_us() + 300000.0;
        return;
    }
    if (check_us == 0.0) g_mode_flown = g_cam_mode ? 2 : (flags & FPV_DRONE_MODE_ANGLE) ? 0 : 1;
    if (check_us > 0.0 && qpc_us() >= check_us) {
        check_us = 0.0;
        /* Betaflight did not follow: a pick in the menu had fixed the mode. */
        if (((flags & FPV_DRONE_MODE_ANGLE) != 0) != (now & 1)) cli_flight_mode(MODE_SWITCH);
    }
}

static int pad_in_menu(void) { return g_pad_flies && (g_menu_mouse_open || (g_bridge.overlay_open & 1)); }

/* Every pass: which of the two flies, and what of the gamepad reaches the drone. */
static void pad_watch(void) {
    fpv_input_source held = fpv_input_get_pilot_device(NULL, 0); /* also while the drone is parked */
    if (held == FPV_INPUT_SOURCE_RADIO || held == FPV_INPUT_SOURCE_GAMEPAD) {
        int pad = held == FPV_INPUT_SOURCE_GAMEPAD;
        if (pad != g_pad_flies) {
            g_pad_flies = pad;
            rth_use_binding();
            record_use_binding();
            hold_use_binding();
            sync_radio_flags_bridge();
        }
    }
    if (fpv_input_get_pad_holds() != g_pad_holds) {
        g_pad_holds = !g_pad_holds;
        sync_radio_flags_bridge();
    }
    uint32_t reserved = 0;
    if (g_rth_bind[1].kind == 2 && g_rth_bind[1].index >= 0) reserved |= 1u << (g_rth_bind[1].index & 31);
    if (g_rec_bind[1].kind == 2 && g_rec_bind[1].index >= 0) reserved |= 1u << (g_rec_bind[1].index & 31);
    if (g_pad_flip >= 0) reserved |= 1u << (g_pad_flip & 31);
    for (int i = 0; i < HOLDS; i++) /* zoom only in Camera mode; a control with another job keeps that */
        if ((g_cam_mode || i >= 2) && g_pad_flies && g_hold_bind[i][1].kind == 2 && g_hold_bind[i][1].index >= 0 &&
            !bind_elsewhere(g_bridge.aux_kind, g_bridge.aux_index, 2, g_hold_bind[i][1].index))
            reserved |= 1u << (g_hold_bind[i][1].index & 31);
    if (g_pad_flies) /* one that is also held for something else has to reach it */
        for (int k = 0; k < 6; k++)
            if (g_bridge.aux_kind[k] == 2 && (g_bridge.aux_flags[k] & 4u)) reserved &= ~(1u << (g_bridge.aux_index[k] & 31));
    int own = !g_drone || (g_parked && !g_hover) || g_rth_disarm_hold; /* the pad is the character's, or must arm anew */
    /* Hovering, it is the character's too but stays armed for the way back. */
    fpv_input_set_pad_muted(own ? 2 : g_hover || g_menu_mouse_open || (g_bridge.overlay_open & 1) || fpv_is_paused(), reserved);
}

/* Logs which device flies whenever it changes (libfpv logs each device it finds, with its guid). */
static void log_input(void) {
    static fpv_input_status last;
    fpv_input_status in;
    memset(&in, 0, sizeof in);
    in.struct_size = sizeof in;
    if (fpv_input_get_status(&in) != FPV_OK) return;
    static char last_held[128];
    char held[128];
    fpv_input_get_pilot_device(held, sizeof held);
    if (in.source == last.source && in.device_count == last.device_count && in.needs_setup == last.needs_setup &&
        strcmp(in.device_name, last.device_name) == 0 && strcmp(held, last_held) == 0)
        return;
    last = in;
    snprintf(last_held, sizeof last_held, "%s", held);
    logf_("input: source %d (0 none, 1 radio, 2 gamepad, 3 keyboard, 4 host), device \"%s\", the pilot's \"%s\", %d device(s), needs setup %d",
          (int)in.source, in.device_name, held, in.device_count, in.needs_setup);
}

/* Logs the switches as Betaflight gets them, and its modes, when either changes: switch positions
 * in thirds (an analog AUX near a step must not flood the log), at most once a second; a change
 * held back is logged when the second is up. */
static void log_switches(const fpv_frame *f) {
    static int last_key = -1;
    static uint32_t last_modes = ~0u;
    static ULONGLONG last_at;
    int key = 0;
    for (int k = 4; k < 10; k++) key = key * 3 + (int)lrintf(f->channels[k]) + 1;
    uint32_t modes = f->flags & (FPV_DRONE_ARMED | FPV_DRONE_MODE_ANGLE | FPV_DRONE_MODE_HORIZON | FPV_DRONE_TURTLE);
    ULONGLONG now = GetTickCount64();
    if ((key == last_key && modes == last_modes) || now - last_at < 1000) return;
    last_key = key;
    last_modes = modes;
    last_at = now;
    logf_("switches: aux1 %.2f aux2 %.2f aux3 %.2f aux4 %.2f aux5 %.2f aux6 %.2f; armed %d angle %d horizon %d turtle %d",
          f->channels[4], f->channels[5], f->channels[6], f->channels[7], f->channels[8], f->channels[9],
          !!(modes & FPV_DRONE_ARMED), !!(modes & FPV_DRONE_MODE_ANGLE), !!(modes & FPV_DRONE_MODE_HORIZON),
          !!(modes & FPV_DRONE_TURTLE));
}

/* Keeps the Configurator address in the menu current. */
static void refresh_configurator(void) {
    fpv_configurator_info info;
    memset(&info, 0, sizeof info);
    info.struct_size = sizeof info;
    char text[64] = "";
    int ok = fpv_configurator_get_info(&info) == FPV_OK;
    g_cfg_clients = ok ? info.client_count : 0;
    if (ok && info.enabled && info.url[0])
        snprintf(text, sizeof text, "%s%s", info.url, info.client_count > 0 ? " (connected)" : "");
    if (strcmp(text, g_bridge.configurator) != 0) {
        memcpy(g_bridge.configurator, text, sizeof g_bridge.configurator);
        publish_menu();
    }
}

/* The camera angle the player chose instead of the preset's: the drone's own axes, tilted up. */
static float tilt_camera(const fpv_frame *f, fpv_camera *c) {
    static const float F0[3] = {0.0f, 1.0f, 0.0f}, U0[3] = {0.0f, 0.0f, 1.0f}, R0[3] = {1.0f, 0.0f, 0.0f};
    float F[3], U[3], R[3];
    rotate(f->rotation, F0, F);
    rotate(f->rotation, U0, U);
    rotate(f->rotation, R0, R);
    float deg = atan2f(dot3(c->forward, U), dot3(c->forward, F)) * 57.29578f;
    static int logged;
    if (!logged) {
        logged = 1;
        logf_("camera: the preset's uptilt measures %.1f deg (right axis agreement %.3f)", deg, dot3(c->right, R));
    }
    return deg;
}

static void publish_osd(const fpv_frame *f) {
    static uint32_t last = 0xFFFFFFFFu;
    /* Live and recorded OSD revisions are separate counters. A seek can
     * also land on a different recording with the same revision. */
    if (f->osd_revision == last && !memcmp(g_bridge.osd, f->osd, OSD_CELLS)) return;
    last = f->osd_revision;
    InterlockedIncrement(&g_bridge.osd_seq);
    MemoryBarrier();
    memcpy(g_bridge.osd, f->osd, OSD_CELLS);
    uint32_t rows = f->video_feed.osd_rows;
    g_bridge.osd_rows = rows >= 1 && rows <= FPV_OSD_ROWS ? rows : FPV_OSD_ROWS;
    MemoryBarrier();
    InterlockedIncrement(&g_bridge.osd_seq);
}

/* The analog field libfpv computed (fpv_video_feed.lines), boiled down for the overlay to
 * SIGNAL_BYTES per line: grain amplitude, sparkle density, picture (0 = all snow .. 255),
 * horizontal shift (signed, 127 = a quarter of the width), luma offset (128 = none). */
static void publish_signal(const fpv_frame *f, int gpu_signal) {
    static uint32_t last_field = 0xFFFFFFFFu;
    const fpv_video_feed *v = &f->video_feed;
    uint32_t n = v->line_count;
    if (gpu_signal || !(v->flags & FPV_VIDEO_FEED_NOISE) || v->system == FPV_VIDEO_DIGITAL || n == 0 || g_opt[O_SIGNAL_LOSS]) {
        last_field = 0xFFFFFFFFu;
        if (g_bridge.video_line_count != 0) {
            InterlockedIncrement(&g_bridge.video_seq);
            MemoryBarrier();
            g_bridge.video_line_count = 0;
            MemoryBarrier();
            InterlockedIncrement(&g_bridge.video_seq);
        }
        return;
    }
    if (v->field == last_field) return;
    last_field = v->field;
    if (n > MAX_SIGNAL_LINES) n = MAX_SIGNAL_LINES;
    InterlockedIncrement(&g_bridge.video_seq);
    MemoryBarrier();
    for (uint32_t i = 0; i < n; i++) {
        const uint8_t *t = v->lines + i * 8;
        uint8_t *o = g_bridge.video_lines + i * SIGNAL_BYTES;
        o[0] = t[0];                         /* grain (* 0.5) */
        o[1] = t[1];                         /* sparkle density, cubed */
        o[2] = t[3];                         /* picture, 0 = snow */
        float shift = ((t[4] << 8 | t[5]) / 65535.0f) * 0.5f - 0.25f; /* of the width */
        int s = (int)lrintf(shift * 4.0f * 127.0f);
        o[3] = (uint8_t)(int8_t)(s < -127 ? -127 : s > 127 ? 127 : s);
        o[4] = t[6];                         /* luma offset + 0.5 */
    }
    g_bridge.video_line_count = n;
    uint32_t pic = v->raster_height / 2;     /* a field carries every other line */
    g_bridge.video_picture_lines = pic > 0 && pic <= n ? pic : n;
    g_bridge.video_roll = v->roll;
    MemoryBarrier();
    InterlockedIncrement(&g_bridge.video_seq);
}

/* The drone's own props, motors and arms in the onboard camera's space, for the overlay to draw
 * where they really are: at a normal field of view only the tips of the front props reach into
 * the lower corners, at a wide one the motors and arms come into view too. The frame is rigid, so
 * only the rpm changes in flight; the overlay spins the blades itself every frame. */
static void project_props(const fpv_frame *f, const fpv_camera *c, ProjectedProps *out) {
    static const float F0[3] = {0.0f, 1.0f, 0.0f}, U0[3] = {0.0f, 0.0f, 1.0f}, R0[3] = {1.0f, 0.0f, 0.0f};
    float axis[3][3], off[3];
    rotate(f->rotation, R0, axis[0]);
    rotate(f->rotation, F0, axis[1]);
    rotate(f->rotation, U0, axis[2]);
    for (int k = 0; k < 3; k++) off[k] = f->position[k] - c->position[k];
#define TO_CAM(v, out) ((out)[0] = dot3((v), c->right), (out)[1] = dot3((v), c->up), (out)[2] = dot3((v), c->forward))
    for (int a = 0; a < 3; a++) TO_CAM(axis[a], out->prop_axes + a * 3);
    TO_CAM(off, out->prop_center);
    uint32_t broken = 0;
    for (int m = 0; m < 4; m++) {
        const fpv_motor_state *ms = &f->motors[m];
        float hub[3];
        for (int k = 0; k < 3; k++)
            hub[k] = off[k] + axis[0][k] * ms->position[0] + axis[1][k] * ms->position[1] + axis[2][k] * ms->position[2];
        TO_CAM(hub, out->prop_hubs + m * 4);
        /* spin_direction: +1 clockwise seen from above, which turns from forward toward right */
        out->prop_hubs[m * 4 + 3] = -ms->rpm * (ms->spin_direction < 0.0f ? -1.0f : 1.0f);
        if (ms->flags & FPV_MOTOR_PROP_BROKEN) broken |= 1u << m;
    }
#undef TO_CAM
    float fov = c->fov_y_degrees;
    if (fov < 1.0f) fov = 1.0f;
    if (fov > 150.0f) fov = 150.0f;
    out->prop_tan = tanf(fov * 0.00872665f);
    out->prop_radius = f->prop_radius;
    out->prop_blades = f->prop_blade_count >= 2 && f->prop_blade_count <= 6 ? f->prop_blade_count : 3;
    out->prop_ducted = f->prop_ducted;
    /* Bridge v16. Bit 31 marks a wing, bit 30 selects the GT, bit 29 turns off the fin LEDs.
     * Use the sampled frame for both live flight and historical replays. */
    if (f->flags & FPV_DRONE_CHUPITO) {
        memset(out->prop_hubs + 4, 0, 12 * sizeof(float));
        /* One pusher leaves the next two floats free for the left and right
         * servo positions in both the live and recorded bridge packets. */
        if (f->struct_size >= offsetof(fpv_frame, elevons) + sizeof f->elevons)
            memcpy(out->prop_hubs + 4, f->elevons, sizeof f->elevons);
        broken |= 0x80000000u;
        if (f->flags & FPV_DRONE_MOJITO_GT) broken |= 0x40000000u;
        if (f->flags & FPV_DRONE_WING_LEDS_OFF) broken |= 0x20000000u;
    }
    /* Spare high bits for the two compressed-X models. Keeping the
     * selection on the frame also handles replay over another live craft. */
    if (!(f->flags & FPV_DRONE_CHUPITO) && (f->flags & FPV_DRONE_ERA)) {
        broken |= 1u << 27;
        if (f->flags & FPV_DRONE_ERA_NANO) broken |= 1u << 26;
    }
    out->prop_broken = broken;
}

static void publish_props(const fpv_frame *f, const fpv_camera *c) {
    /* FPV reflections need the frame dimensions even with the overlay props disabled.
     * The Rust overlay still honors O_PROPS independently. */
    int on = ((f->flags & FPV_DRONE_CHUPITO) || g_opt[O_PROPS] == 0 || g_bridge.drone_model) && f->struct_size >= offsetof(fpv_frame, prop_ducted) + sizeof f->prop_ducted &&
             f->prop_radius > 0.0f && finite3(c->forward);
    if (!on && g_bridge.prop_count == 0) return;
    InterlockedIncrement(&g_bridge.props_seq);
    MemoryBarrier();
    if (on) {
        ProjectedProps props;
        project_props(f, c, &props);
        memcpy((unsigned char *)&g_bridge + offsetof(FpvBridge, prop_tan), &props, sizeof props);
    }
    g_bridge.prop_count = on ? ((f->flags & FPV_DRONE_CHUPITO) ? 1 : 4) : 0;
    MemoryBarrier();
    InterlockedIncrement(&g_bridge.props_seq);
}

/* Hide the five-inch render model before a fast impact can reverse
 * the camera between game ticks. Test the existing finite probe discs in
 * their own moving frames. No change to collision or camera timing. */
static int approaching_surface(const fpv_frame *f) {
    if (f->prop_ducted || f->prop_radius < 0.060f || f->prop_radius > 0.0675f) return 0;
    for (uint32_t i = 0; i < g_plane_count; ++i) {
        const WorldPlane *p = &g_planes[i];
        float v[3], rel[3];
        for (int k = 0; k < 3; ++k) {
            v[k] = f->velocity[k] - p->velocity[k];
            rel[k] = f->position[k] - p->point[k];
        }
        float closing = -dot3(v, p->normal);
        if (closing < 3.f) continue;
        float gap = dot3(rel, p->normal);
        if (gap < 0.f || gap > 0.18f + 0.080f * closing) continue;
        float t = gap / closing;
        for (int k = 0; k < 3; ++k) rel[k] += t * v[k];
        float reach = p->radius + 0.18f;
        if (dot3(rel, rel) <= reach*reach) return 1;
    }
    return 0;
}

#include "replay.h"

static int ui_vk_from_key(int key); /* ui.c */

/* F1 explicitly cedes LOS to the overlay. F2/F3 remain flight controls,
 * and the game uses F5 through F10. Numeric and named keys obey the same rules. */
static int valid_overlay_key(int key) {
    return key != FPV_KEY_ESCAPE && key != FPV_KEY_F2 && key != FPV_KEY_F3 &&
           !(key >= FPV_KEY_F5 && key <= FPV_KEY_F10) && ui_vk_from_key(key) != 0;
}

__declspec(dllexport) int fpvhost_parse_overlay_key(const char *text) {
    if (!text) return 0;
    while (*text == ' ' || *text == '\t' || *text == '\r' || *text == '\n') text++;
    size_t len = strlen(text);
    while (len > 0 && (text[len - 1] == ' ' || text[len - 1] == '\t' || text[len - 1] == '\r' || text[len - 1] == '\n'))
        len--;
    if (!len || len >= 32) return 0;
    char buf[32];
    memcpy(buf, text, len);
    buf[len] = 0;

    if ((buf[0] == 'F' || buf[0] == 'f') && len >= 2 && len <= 3) {
        int n = 0, digits = 1;
        for (size_t i = 1; i < len; i++) {
            if (buf[i] < '0' || buf[i] > '9') { digits = 0; break; }
            n = n * 10 + (buf[i] - '0');
        }
        if (digits && n >= 1 && n <= 12) {
            int key = FPV_KEY_F1 + n - 1;
            return valid_overlay_key(key) ? key : 0;
        }
    }
    if (ascii_strcasecmp(buf, "Insert") == 0) return FPV_KEY_INSERT;
    if (ascii_strcasecmp(buf, "Delete") == 0) return FPV_KEY_DELETE;
    if (ascii_strcasecmp(buf, "PageUp") == 0 || ascii_strcasecmp(buf, "Page_Up") == 0) return FPV_KEY_PAGE_UP;
    if (ascii_strcasecmp(buf, "PageDown") == 0 || ascii_strcasecmp(buf, "Page_Down") == 0) return FPV_KEY_PAGE_DOWN;

    if (len <= 4) {
        int code = 0;
        for (size_t i = 0; i < len; i++) {
            if (buf[i] < '0' || buf[i] > '9') return 0;
            code = code * 10 + (buf[i] - '0');
        }
        return valid_overlay_key(code) ? code : 0;
    }
    return 0;
}

static void overlay_key_name(int key, char *out, size_t n) {
    if (key >= FPV_KEY_F1 && key <= FPV_KEY_F12) {
        snprintf(out, n, "F%d", key - FPV_KEY_F1 + 1);
        return;
    }
    switch (key) {
    case FPV_KEY_INSERT: snprintf(out, n, "Insert"); return;
    case FPV_KEY_DELETE: snprintf(out, n, "Delete"); return;
    case FPV_KEY_PAGE_UP: snprintf(out, n, "PageUp"); return;
    case FPV_KEY_PAGE_DOWN: snprintf(out, n, "PageDown"); return;
    case FPV_KEY_HOME: snprintf(out, n, "Home"); return;
    case FPV_KEY_END: snprintf(out, n, "End"); return;
    case FPV_KEY_BACKSPACE: snprintf(out, n, "Backspace"); return;
    case FPV_KEY_TAB: snprintf(out, n, "Tab"); return;
    case FPV_KEY_ENTER: snprintf(out, n, "Enter"); return;
    case FPV_KEY_SPACE: snprintf(out, n, "Space"); return;
    case FPV_KEY_LEFT: snprintf(out, n, "Left"); return;
    case FPV_KEY_RIGHT: snprintf(out, n, "Right"); return;
    case FPV_KEY_UP: snprintf(out, n, "Up"); return;
    case FPV_KEY_DOWN: snprintf(out, n, "Down"); return;
    default:
        if ((key >= 'A' && key <= 'Z') || (key >= '0' && key <= '9')) snprintf(out, n, "%c", key);
        else snprintf(out, n, "key %d", key);
        return;
    }
}

/* libfpv owns settings.json. Apply the INI override after the full profile loads. */
static void apply_ini_overlay_key(void) {
    wchar_t wide[64];
    char raw[128];
    DWORD n = GetPrivateProfileStringW(L"settings", L"overlay_key", L"", wide, 64, g_ini);
    g_overlay_key = 0;
    if (n && n < 63 && WideCharToMultiByte(CP_UTF8, 0, wide, -1, raw, sizeof raw, NULL, NULL))
        g_overlay_key = fpvhost_parse_overlay_key(raw);
    if (n && !g_overlay_key) logf_("overlay_key: unsupported or reserved key, ignoring override");
    if (g_overlay_key) {
        fpv_overlay_set_toggle_key(g_overlay_key);
    } else if (!GetPrivateProfileIntW(L"settings", L"legacy_overlay_unbound", 0, g_ini)) {
        /* Unbind libfpv's default F4 hotkey so it doesn't clash with VISE (F4 / Insert).
         * Users can still open it from F12 -> RADIO -> ADVANCED -> Legacy PID / CLI overlay,
         * or explicitly set overlay_key= in leonidafpv.ini. */
        fpv_overlay_set_toggle_key(0);
        WritePrivateProfileStringW(L"settings", L"legacy_overlay_unbound", L"1", g_ini);
    }
}

/* libfpv writes one setting per line. Don't stop at 64 KiB in a large profile. */
static int read_lib_setting(const char *key, char *value, size_t size) {
    wchar_t dir[MAX_PATH * 2], path[MAX_PATH * 2];
    if (!MultiByteToWideChar(CP_UTF8, 0, g_bridge.data_dir, -1, dir, MAX_PATH * 2)) return 0;
    if (swprintf(path, MAX_PATH * 2, L"%ls\\settings.json", dir) < 0) return 0;
    FILE *f = _wfopen(path, L"rb");
    if (!f) return 0;
    char line[1024];
    int ok = 0;
    while (fgets(line, sizeof line, f)) {
        const char *p = strstr(line, key);
        if (!p) continue;
        p += strlen(key);
        p += strspn(p, " \t");
        if (*p++ != ':') continue;
        p += strspn(p, " \t");
        int quoted = *p == '"';
        if (quoted) p++;
        size_t len = strcspn(p, quoted ? "\"" : ",} \t\r\n");
        if (len < size && p[len] && (!quoted || p[len] == '"')) {
            memcpy(value, p, len);
            value[len] = 0;
            ok = 1;
        }
        break;
    }
    fclose(f);
    return ok;
}

#include "ui.c"

#ifdef LEONIDA_PERSONAL_MACROS
static const char g_personal_macros_marker[] = "LEONIDA_PERSONAL_MACROS_BUILD";
#include "personal_macros.h"
#endif

/* With libfpv's own window, it owns the settings it has itself (the quad, camera, rates, sound,
 * where you hear from); ours are only the ones it lacks. */
static int host_option(int i) {
    return !LIBFPV_MENU || i == O_RATES || i == O_VIDEO || i == O_ASPECT || i == O_OSD || i == O_TONE || i == O_PROPS ||
           i == O_SIGNAL_LOSS || i == O_CONFIGURATOR || i == O_PHYSICS || i == O_PILOT_GEAR || i == O_WAR_MODE ||
           i == O_NPC_REACTIONS;
}

/* A plane on a thing moving 10 m/s along x, probed 50 ms ago: its disc and pose must be 0.5 m on.
 * Then one turning about Z at +1 and -1 rad/s: after 50 ms the disc at (1, 0, 0) is at
 * (cos 0.05, +-sin 0.05, 0) and the pose's yaw has turned by 0.05 the same way. */
static void moving_self_check(void) {
    double now = qpc_us();
    /* No rotation known (zero quaternion, no turn): the pose must come out as identity. */
    WorldPlane p = {{0.0f, 0.0f, 0.0f}, {0.0f, 0.0f, 1.0f}, 0.2f, 7, {0.0f, 0.0f, 0.0f}, {10.0f, 0.0f, 0.0f},
                    {0.0f, 0.0f, 0.0f, 0.0f}, {0.0f, 0.0f, 0.0f}};
    g_base[0] = p;
    g_base_count = 1;
    g_world_us = (uint64_t)(now - 50000.0);
    g_have_world = 1;
    advance_world(now);
    float x = g_planes[0].point[0];
    static const float o[3] = {0.5f, 0.0f, 1.0f}, down[3] = {0.0f, 0.0f, -1.0f};
    fpv_raycast_hit_ex hx = {0};
    hx.struct_size = sizeof hx;
    int got = raycast_ex(NULL, o, down, 2.0f, &hx);
    int ok = fabsf(x - 0.5f) < 0.01f && got && hx.flags == FPV_RAYCAST_HIT_POSE && fabsf(hx.object_position[0] - 0.5f) < 0.01f &&
             hx.object_rotation[3] == 1.0f;
    for (int c = 0; c < 2; c++) {
        float spin = c ? -1.0f : 1.0f, yaw0 = c ? -0.5f : 0.0f;
        WorldPlane t = {{1.0f, 0.0f, 0.0f}, {0.0f, 0.0f, 1.0f}, 0.2f, 8, {0.0f, 0.0f, 0.0f}, {0.0f, 0.0f, 0.0f},
                        {0.0f, 0.0f, sinf(0.5f * yaw0), cosf(0.5f * yaw0)}, {0.0f, 0.0f, spin}};
        g_base[0] = t;
        advance_world(now);
        const float *pt = g_planes[0].point;
        float ex = cosf(0.05f), ey = spin * sinf(0.05f);
        float o2[3] = {ex, ey, 1.0f};
        fpv_raycast_hit_ex h2 = {0};
        h2.struct_size = sizeof h2;
        int got2 = raycast_ex(NULL, o2, down, 2.0f, &h2);
        float yaw = 2.0f * atan2f(h2.object_rotation[2], h2.object_rotation[3]);
        ok = ok && fabsf(pt[0] - ex) < 1e-3f && fabsf(pt[1] - ey) < 1e-3f && fabsf(pt[2]) < 1e-3f && got2 &&
             h2.flags == FPV_RAYCAST_HIT_POSE && fabsf(yaw - (yaw0 + 0.05f * spin)) < 1e-3f;
    }
    g_base_count = g_plane_count = 0;
    g_world_us = 0;
    g_have_world = 0;
    logf_("moving surfaces %s, self-check %s", g_moving_surfaces ? "on" : "off", ok ? "ok" : "FAILED");
}

/* -------------------------------------------------------------------------------------------
 * Custom presets: war drone (war_mode), DJI Avata 2 (native ducted 3" airframe) and DJI Mavic 3
 * (camera mode, with its own motor, propeller and battery) written into <libfpv data>\presets before libfpv starts whenever missing or differing.
 * ------------------------------------------------------------------------------------------- */
#define WAR_PRESET "leonidafpv-war-7"
#define AVATA2_PRESET "dji-avata2"
#define AVATA2_NAME "DJI Avata 2"
/* libfpv's nomade-7.json (v1.5.4) with: frame mass 0.27 -> 0.505 kg (all-up 0.94 -> 1.175 kg, +25%),
 * invInertia / 1.25 (inertia up with the mass), its own name. */
static const char WAR_PRESET_JSON[] =
    "{\n"
    "    \"version\": 1,\n"
    "    \"name\": \"War drone (7\\\" heavy)\",\n"
    "    \"fileName\": \"" WAR_PRESET "\",\n"
    "    \"buildIn\": false,\n"
    "    \"description\": \"LeonidaFPV war mode: the Nomade 7\\\" carrying a 235 g payload, 25% heavier (about 1.18 kg). "
    "It explodes when it hits a vehicle or a person. Turn war mode off in F4 to fly the other quads.\",\n"
    "    \"frameDragArea\": { \"x\": 0.012, \"y\": 0.015, \"z\": 0.012 },\n"
    "    \"frameDragConstant\": 1.2,\n"
    "    \"rotorDragFactor\": 0.6,\n"
    "    \"electronicsPower\": 9.0,\n"
    "    \"mass\": 0.505,\n"
    "    \"invInertia\": { \"x\": 176.0, \"y\": 104.0, \"z\": 176.0 },\n"
    "    \"gyroBaseNoiseAmp\": 0.005,\n"
    "    \"gyrobaseNoiseFreq\": 180.0,\n"
    "    \"frameHarmonic1Amp\": 0.02,\n"
    "    \"frameHarmonic1Freq\": 150.0,\n"
    "    \"frameHarmonic2Amp\": 0.005,\n"
    "    \"frameHarmonic2Freq\": 300.0,\n"
    "    \"minPropWashSpeed\": 1.0,\n"
    "    \"maxPropWashSpeed\": 16.0,\n"
    "    \"propWashAngleOfAttack\": 0.1,\n"
    "    \"propWashFactor\": 1.2,\n"
    "    \"maxGroundEffectDist\": 0.45,\n"
    "    \"motor1Pos\": { \"x\": 0.1114, \"y\": 0.006, \"z\": -0.1114 },\n"
    "    \"motor2Pos\": { \"x\": 0.1114, \"y\": 0.006, \"z\": 0.1114 },\n"
    "    \"motor3Pos\": { \"x\": -0.1114, \"y\": 0.006, \"z\": -0.1114 },\n"
    "    \"motor4Pos\": { \"x\": -0.1114, \"y\": 0.006, \"z\": 0.1114 },\n"
    "    \"motorVariance\": { \"x\": 0.99, \"y\": 0.995, \"z\": 0.985, \"w\": 1.0 },\n"
    "    \"motor\": \"Generic 2806.5 1300kV\",\n"
    "    \"propeller\": \"Generic 7x3.5x3\",\n"
    "    \"battery\": \"Generic 6S1P 4200mAh Li-ion\",\n"
    "    \"vtx\": \"TBS Unify Pro32 HV (1 W)\",\n"
    "    \"vtxAntennaShadowDb\": 10.0,\n"
    "    \"soundMaxRpm\": 25000.0,\n"
    "    \"camera\": { \"model\": \"Caddx Ratel 2\", \"uptiltDeg\": 20.0 }\n"
    "}\n";

static const char AVATA2_PRESET_JSON[] =
    "{\n"
    "    \"version\": 1,\n"
    "    \"name\": \"" AVATA2_NAME "\",\n"
    "    \"fileName\": \"" AVATA2_PRESET "\",\n"
    "    \"buildIn\": false,\n"
    "    \"description\": \"DJI Avata 2: 3\\\" ducted digital cinewhoop with native Avata 2 airframe, "
    "SMax 1404 3800kV motors, SProp 3x4x3 props, 4S 1100mAh pack and Digital HD VTX (377 g ready to fly).\",\n"
    "    \"frameDragArea\": { \"x\": 0.014, \"y\": 0.022, \"z\": 0.011 },\n"
    "    \"frameDragConstant\": 1.25,\n"
    "    \"rotorDragFactor\": 0.9,\n"
    "    \"ductThrustGain\": 0.3,\n"
    "    \"electronicsPower\": 8.0,\n"
    "    \"mass\": 0.18635,\n"
    "    \"invInertia\": { \"x\": 1450.0, \"y\": 780.0, \"z\": 1620.0 },\n"
    "    \"rotorTurbulence\": 0.012,\n"
    "    \"gyroBaseNoiseAmp\": 0.008,\n"
    "    \"gyrobaseNoiseFreq\": 260.0,\n"
    "    \"frameHarmonic1Amp\": 0.008,\n"
    "    \"frameHarmonic1Freq\": 240.0,\n"
    "    \"frameHarmonic2Amp\": 0.002,\n"
    "    \"frameHarmonic2Freq\": 480.0,\n"
    "    \"minPropWashSpeed\": 1.0,\n"
    "    \"maxPropWashSpeed\": 12.0,\n"
    "    \"propWashAngleOfAttack\": 0.12,\n"
    "    \"propWashFactor\": 1.0,\n"
    "    \"maxGroundEffectDist\": 0.22,\n"
    "    \"motor1Pos\": { \"x\": 0.05875, \"y\": -0.002, \"z\": -0.045 },\n"
    "    \"motor2Pos\": { \"x\": 0.05875, \"y\": -0.002, \"z\": 0.045 },\n"
    "    \"motor3Pos\": { \"x\": -0.05875, \"y\": -0.002, \"z\": -0.045 },\n"
    "    \"motor4Pos\": { \"x\": -0.05875, \"y\": -0.002, \"z\": 0.045 },\n"
    "    \"motorVariance\": { \"x\": 0.99, \"y\": 0.995, \"z\": 0.992, \"w\": 1.0 },\n"
    "    \"motor\": \"SMax 1404 3800kV\",\n"
    "    \"propeller\": \"SProp 3x4x3\",\n"
    "    \"battery\": \"SHL 4s 1100mah\",\n"
    "    \"vtx\": \"Digital HD vtx\",\n"
    "    \"soundMaxRpm\": 35000.0,\n"
    "    \"camera\": { \"model\": \"HDZero Nano 90\", \"uptiltDeg\": 20.0 },\n"
    "    \"collision\": {\n"
    "        \"bodyRadius\": 0.0285,\n"
    "        \"motorRadius\": 0.0465,\n"
    "        \"canopy\": {\n"
    "            \"offset\": { \"x\": 0.0, \"y\": 0.012, \"z\": 0.012 },\n"
    "            \"radius\": 0.029\n"
    "        }\n"
    "    }\n"
    "}\n";

/* The camera drone. Weight, size and battery are DJI's; its motors and props are estimates that carry
 * it like the real one. Motor places are the 3D model's (tools/quad/bake_mavic3.py). */
static const char MAVIC_PRESET_JSON[] =
    "{\n"
    "    \"version\": 1,\n"
    "    \"name\": \"DJI Mavic 3\",\n"
    "    \"fileName\": \"dji-mavic3\",\n"
    "    \"buildIn\": false,\n"
    "    \"description\": \"DJI Mavic 3 Cine, the drone Camera mode flies: 899 g, 380 mm across, 9.4 inch folding props and a 5000 mAh pack.\",\n"
    "    \"frameDragArea\": {\n"
    "        \"x\": 0.012,\n"
    "        \"y\": 0.022,\n"
    "        \"z\": 0.012\n"
    "    },\n"
    "    \"frameDragConstant\": 1.2,\n"
    "    \"rotorDragFactor\": 0.6,\n"
    "    \"electronicsPower\": 12.0,\n"
    "    \"mass\": 0.4075,\n"
    "    \"invInertia\": {\n"
    "        \"x\": 170.0,\n"
    "        \"y\": 105.0,\n"
    "        \"z\": 190.0\n"
    "    },\n"
    "    \"gyroBaseNoiseAmp\": 0.003,\n"
    "    \"gyrobaseNoiseFreq\": 120.0,\n"
    "    \"frameHarmonic1Amp\": 0.004,\n"
    "    \"frameHarmonic1Freq\": 100.0,\n"
    "    \"frameHarmonic2Amp\": 0.001,\n"
    "    \"frameHarmonic2Freq\": 200.0,\n"
    "    \"minPropWashSpeed\": 1.0,\n"
    "    \"maxPropWashSpeed\": 14.0,\n"
    "    \"propWashAngleOfAttack\": 0.1,\n"
    "    \"propWashFactor\": 0.8,\n"
    "    \"maxGroundEffectDist\": 0.5,\n"
    "    \"motor1Pos\": {\n"
    "        \"x\": 0.12827,\n"
    "        \"y\": 0.0,\n"
    "        \"z\": -0.12131\n"
    "    },\n"
    "    \"motor2Pos\": {\n"
    "        \"x\": 0.16157,\n"
    "        \"y\": 0.0,\n"
    "        \"z\": 0.12101\n"
    "    },\n"
    "    \"motor3Pos\": {\n"
    "        \"x\": -0.12827,\n"
    "        \"y\": 0.0,\n"
    "        \"z\": -0.12131\n"
    "    },\n"
    "    \"motor4Pos\": {\n"
    "        \"x\": -0.16157,\n"
    "        \"y\": 0.0,\n"
    "        \"z\": 0.12101\n"
    "    },\n"
    "    \"motorVariance\": {\n"
    "        \"x\": 1.0,\n"
    "        \"y\": 1.0,\n"
    "        \"z\": 1.0,\n"
    "        \"w\": 1.0\n"
    "    },\n"
    "    \"motor\": \"DJI Mavic 3 motor\",\n"
    "    \"propeller\": \"DJI Mavic 3 9.4x5.3x2\",\n"
    "    \"battery\": \"DJI Mavic 3 battery\",\n"
    "    \"vtx\": \"HD 1080p VTX\",\n"
    "    \"soundMaxRpm\": 16000.0,\n"
    "    \"camera\": {\n"
    "        \"model\": \"HD 1080p camera\",\n"
    "        \"uptiltDeg\": 0.0,\n"
    "        \"offset\": {\n"
    "            \"x\": 0.0,\n"
    "            \"y\": -0.008,\n"
    "            \"z\": 0.12\n"
    "        }\n"
    "    },\n"
    "    \"collision\": {\n"
    "        \"bodyRadius\": 0.055,\n"
    "        \"motorRadius\": 0.02,\n"
    "        \"canopy\": {\n"
    "            \"offset\": {\n"
    "                \"x\": 0.0,\n"
    "                \"y\": -0.005,\n"
    "                \"z\": 0.112\n"
    "            },\n"
    "            \"radius\": 0.037\n"
    "        }\n"
    "    }\n"
    "}\n";
static const char MAVIC_MOTOR_JSON[] =
    "{\n"
    "    \"version\": 1,\n"
    "    \"name\": \"DJI Mavic 3 motor\",\n"
    "    \"fileName\": \"dji-mavic3\",\n"
    "    \"buildIn\": false,\n"
    "    \"description\": \"Estimated for the Mavic 3: turns 9.4 inch props slowly.\",\n"
    "    \"motorKV\": 800.0,\n"
    "    \"motorR\": 0.085,\n"
    "    \"motorI0\": 0.4,\n"
    "    \"motorRth\": 7.0,\n"
    "    \"motorCth\": 22.0,\n"
    "    \"motorMaxT\": 128.0,\n"
    "    \"motorImbalance\": {\n"
    "        \"x\": 4.0,\n"
    "        \"y\": 3.0,\n"
    "        \"z\": 2.0\n"
    "    },\n"
    "    \"mass\": 0.03\n"
    "}\n";
static const char MAVIC_PROP_JSON[] =
    "{\n"
    "    \"version\": 1,\n"
    "    \"name\": \"DJI Mavic 3 9.4x5.3x2\",\n"
    "    \"fileName\": \"dji-mavic3\",\n"
    "    \"buildIn\": false,\n"
    "    \"description\": \"Estimated for the Mavic 3's folding two-blade propeller.\",\n"
    "    \"diameterInch\": 9.4,\n"
    "    \"bladeCount\": 2,\n"
    "    \"pitchInch\": 5.3,\n"
    "    \"propMaxRpm\": 11000.0,\n"
    "    \"propAudioPitch\": 0.6,\n"
    "    \"propAFactor\": 6e-08,\n"
    "    \"propTorqueFactor\": 0.0145,\n"
    "    \"propInertia\": 3.5e-05,\n"
    "    \"propThrustFactor\": {\n"
    "        \"x\": 0.0,\n"
    "        \"y\": 0.0,\n"
    "        \"z\": 9.0\n"
    "    },\n"
    "    \"propHarmonic1Amp\": 0.015,\n"
    "    \"propHarmonic2Amp\": 0.03,\n"
    "    \"mass\": 0.009,\n"
    "    \"durability\": 9.0\n"
    "}\n";
static const char MAVIC_BATTERY_JSON[] =
    "{\n"
    "    \"version\": 1,\n"
    "    \"name\": \"DJI Mavic 3 battery\",\n"
    "    \"fileName\": \"dji-mavic3\",\n"
    "    \"buildIn\": false,\n"
    "    \"description\": \"The Mavic 3's 4S 5000 mAh, 77 Wh pack.\",\n"
    "    \"maxVoltageSag\": 1.6,\n"
    "    \"batCellCount\": 4,\n"
    "    \"batCapacityCharged\": 5000.0,\n"
    "    \"batCapacity\": 5000.0,\n"
    "    \"mass\": 0.3355\n"
    "}\n";

/* Before libfpv starts (it reads its preset folder then): writes a built-in custom preset
 * into <libfpv data>\presets\<kind> when it is missing or differs. */
static void write_custom_preset(const wchar_t *kind, const char *file_name, const char *json, size_t json_len) {
    wchar_t dir[MAX_PATH * 2], wname[128], path[MAX_PATH * 2];
    MultiByteToWideChar(CP_UTF8, 0, g_bridge.data_dir, -1, dir, MAX_PATH * 2);
    CreateDirectoryW(dir, NULL);
    wcscat(dir, L"\\presets");
    CreateDirectoryW(dir, NULL);
    wcscat(dir, L"\\");
    wcscat(dir, kind);
    CreateDirectoryW(dir, NULL);
    MultiByteToWideChar(CP_UTF8, 0, file_name, -1, wname, 128);
    _snwprintf(path, MAX_PATH * 2, L"%ls\\%ls.json", dir, wname);
    static char old[8192];
    size_t n = 0;
    FILE *f = _wfopen(path, L"rb");
    if (f) {
        n = fread(old, 1, sizeof old - 1, f);
        fclose(f);
    }
    old[n] = 0;
    if (strcmp(old, json) == 0) return;
    f = _wfopen(path, L"wb");
    if (f) {
        fwrite(json, 1, json_len, f);
        fclose(f);
        logf_("preset: wrote %ls\\%s.json", kind, file_name);
    } else {
        logf_("preset: could not write %s.json", file_name);
    }
}

static void write_custom_presets(void) {
    write_custom_preset(L"quad", WAR_PRESET, WAR_PRESET_JSON, sizeof WAR_PRESET_JSON - 1);
    write_custom_preset(L"quad", AVATA2_PRESET, AVATA2_PRESET_JSON, sizeof AVATA2_PRESET_JSON - 1);
    write_custom_preset(L"motor", MAVIC_PRESET, MAVIC_MOTOR_JSON, sizeof MAVIC_MOTOR_JSON - 1);
    write_custom_preset(L"propeller", MAVIC_PRESET, MAVIC_PROP_JSON, sizeof MAVIC_PROP_JSON - 1);
    write_custom_preset(L"battery", MAVIC_PRESET, MAVIC_BATTERY_JSON, sizeof MAVIC_BATTERY_JSON - 1);
    write_custom_preset(L"quad", MAVIC_PRESET, MAVIC_PRESET_JSON, sizeof MAVIC_PRESET_JSON - 1);
}

/* The quad libfpv flies now: "preset" (its file name) in libfpv's settings.json. */
static int current_preset(char *out, size_t n) {
    return read_lib_setting("\"preset\"", out, n);
}

/* The quad to fly after war mode: the one kept when it started. */
static void war_previous(char *out, size_t n) {
    wchar_t wide[128];
    GetPrivateProfileStringW(L"settings", L"war_previous_preset", L"freestyler-5", wide, 128, g_ini);
    WideCharToMultiByte(CP_UTF8, 0, wide, -1, out, (int)n, NULL, NULL);
    if (!out[0] || strcmp(out, WAR_PRESET) == 0) snprintf(out, n, "freestyler-5");
}

static void sync_wing_controls(void) {
    if (on_wing()) {
        /* The explicit aircraft choice wins over the quad-only override. */
        g_pending &= ~((1u << O_WAR_MODE) | (1u << O_PHYSICS) | (1u << O_RATES));
        if (g_opt[O_WAR_MODE]) {
            g_opt[O_WAR_MODE] = 0;
            WritePrivateProfileStringW(L"settings", L"war_mode", L"0", g_ini);
            publish_menu();
        }
        logf_("%s: INAV fixed-wing, arm at idle then 30%% throttle to launch", g_active_preset);
    }
    ui_publish_actions();
}

/* Prefer the selected wing. For a quad, preserve the previous war-mode override and restore behaviour. */
static const char *war_spawn_preset(void) {
    static char name[128];
    char now[128] = "";
    int known = current_preset(now, sizeof now);
    if (known && is_wing_preset(now)) return NULL;
    if (g_opt[O_WAR_MODE]) {
        if (known && strcmp(now, WAR_PRESET) != 0) {
            wchar_t wide[128];
            MultiByteToWideChar(CP_UTF8, 0, now, -1, wide, 128);
            WritePrivateProfileStringW(L"settings", L"war_previous_preset", wide, g_ini);
        }
        return WAR_PRESET;
    }
    if (known && strcmp(now, WAR_PRESET) == 0) {
        war_previous(name, sizeof name);
        return name;
    }
    return NULL;
}

/* ---------------------------------------------------------------------------------------------
 * Camera mode flies one drone, the DJI Mavic 3, and gives the pilot's own quad back afterwards.
 * Picking the Mavic turns camera mode on, so it is never the quad to give back.
 * Another quad reboots Betaflight. libfpv arms a flying one again on the spot, and quad_swap holds
 * it there until the pilot has it. Picking another quad ends camera mode. War mode's drone goes
 * before this one.
 * ------------------------------------------------------------------------------------------- */
static int g_cam_placed;        /* the Mavic is in place: another quad now is the pilot's pick */
static int g_cam_refused;       /* libfpv refused the swap: not again until the mode changes */


static void camera_quad_remember(const char *name, const char *shown) {
    wchar_t wide[128];
    snprintf(g_cam_prev, sizeof g_cam_prev, "%s", name);
    snprintf(g_cam_prev_shown, sizeof g_cam_prev_shown, "%s", shown);
    MultiByteToWideChar(CP_UTF8, 0, g_cam_prev, -1, wide, 128);
    WritePrivateProfileStringW(L"settings", L"camera_previous_preset", wide, g_ini);
    MultiByteToWideChar(CP_UTF8, 0, g_cam_prev_shown, -1, wide, 128);
    WritePrivateProfileStringW(L"settings", L"camera_previous_name", wide, g_ini);
}

static void camera_quad_show(const char *shown) {
    if (g_pending & (1u << O_PRESET)) return; /* the pilot is stepping through the list */
    for (int i = 0; i < opt_count(O_PRESET); i++) {
        const char *name = preset_name(i);
        if (!name || strcmp(name, shown) || g_opt[O_PRESET] == i) continue;
        g_opt[O_PRESET] = i;
        publish_menu();
        return;
    }
}

/* The quad camera mode wants flown, or the pilot's own one still to be put back; NULL: neither. */
static const char *camera_quad(void) {
    if (!g_cam_mode) return g_cam_prev[0] ? g_cam_prev : NULL;
    if (!g_cam_prev[0]) {
        char now[128] = "";
        const char *shown = preset_name(g_opt[O_PRESET]);
        if (g_preset_picked && shown) snprintf(now, sizeof now, "%s", shown);
        else if (!current_preset(now, sizeof now) || !now[0]) snprintf(now, sizeof now, "%s", shown ? shown : DEFAULT_PRESET);
        else if (strcmp(now, WAR_PRESET) == 0) war_previous(now, sizeof now);
        if (!strcmp(now, MAVIC_PRESET) || !strcmp(now, MAVIC_NAME)) { /* picked in libfpv's window */
            shown = g_fpv_shown[0] ? g_fpv_shown : DEFAULT_PRESET;
            snprintf(now, sizeof now, "%s", shown);
        }
        camera_quad_remember(now, shown ? shown : now);
    }
    return MAVIC_PRESET;
}

/* The quad camera_quad asked for is the one flown now. */
static void camera_quad_done(void) {
    if (g_cam_mode) {
        g_cam_placed = 1;
        g_cam_after = -1;
        camera_quad_show(MAVIC_NAME);
        return;
    }
    if (!g_cam_prev[0]) return;
    camera_quad_show(g_cam_prev_shown);
    camera_quad_remember("", "");
    g_cam_placed = 0;
    if (g_swap_hold && g_cam_after >= 0) g_swap_after = g_cam_after;
    else if (g_cam_after >= 0) cli_flight_mode(g_cam_after);
    g_cam_after = -1;
}

/* The pilot picked quad `name` himself (NULL: in libfpv's window). */
static void camera_quad_picked(const char *name) {
    if (g_cam_mode && name && strcmp(name, MAVIC_NAME) == 0) return;
    if (!g_cam_mode && !g_cam_prev[0]) return;
    camera_quad_remember("", "");
    g_cam_placed = 0;
    g_cam_after = -1;
    if (g_cam_mode) {
        logf_("camera mode: another quad was picked, so it ends");
        camera_set_mode(0);
    }
}

/* When the mode changes and about ten times a second. */
static void camera_quad_keep(void) {
    static int mode = -1;
    if (mode != g_cam_mode) mode = g_cam_mode, g_cam_refused = 0;
    if (g_opt[O_WAR_MODE] || (!g_cam_mode && !g_cam_prev[0]) || g_cam_refused) return;
    if (g_bridge.track.mode == REPLAY_GOGGLES || g_bridge.track.mode == REPLAY_FREE) return;
    const char *want = camera_quad();
    if (!g_drone) { /* the next take-off brings it */
        camera_quad_show(g_cam_mode ? MAVIC_NAME : g_cam_prev_shown);
        return;
    }
    char now[128];
    if (!current_preset(now, sizeof now)) return;
    int right = strcmp(now, want) == 0;
    if (g_cam_mode && g_cam_placed) {
        if (!right) camera_quad_picked(NULL);
        return;
    }
    if (!right) {
        fpv_result r = quad_swap(want);
        logf_("camera mode %s: the drone is now \"%s\": %s", g_cam_mode ? "on" : "off", want, r == FPV_OK ? "ok" : fpv_last_error());
        if (r != FPV_OK) {
            g_cam_refused = 1;
            return;
        }
    }
    camera_quad_done();
}

/* War mode turned on or off, or the player picked another quad in libfpv's window while it is
 * on: the drone flying now becomes the right one. Without a drone, the next one is (spawn). */
static void war_apply(void) {
    const char *want = war_spawn_preset(), *cam = g_opt[O_WAR_MODE] ? NULL : camera_quad();
    if (cam) want = cam;
    if (!want || !g_drone) return;
    fpv_result r = quad_swap(want);
    logf_("war mode %s: the drone is now \"%s\": %s", g_opt[O_WAR_MODE] ? "on" : "off", want,
          r == FPV_OK ? "ok" : fpv_last_error());
    if (r == FPV_OK) note_preset_switched(want);
    if (r == FPV_OK && cam) camera_quad_done();
}

static void sync_preset_rates(void) {
    char now[128];
    if (!current_preset(now, sizeof now)) return;
    if (g_active_preset_known && strcmp(now, g_active_preset) == 0) return;
    int had_prev = g_active_preset_known;
    snprintf(g_active_preset, sizeof g_active_preset, "%s", now);
    snprintf(g_bridge.active_preset, sizeof g_bridge.active_preset, "%s", now);
    g_active_preset_known = 1;
    sync_wing_controls();
    if (had_prev) rates_on_switch();
}

/* About once a second in war mode: libfpv's window may have switched to another quad. */
static void war_keep(void) {
    char now[128];
    if (!g_opt[O_WAR_MODE] || !g_drone || !current_preset(now, sizeof now) || strcmp(now, WAR_PRESET) == 0) return;
    logf_("war mode: \"%s\" was picked; war mode flies the war drone only (turn war mode off in F4 for other quads)", now);
    war_apply();
}

static int init_libfpv(void) {
    /* Upstream's ABI number alone cannot distinguish our custom prop fields
     * from 1.5.4's. Check the pair before passing any versioned structures. */
    if (fpv_abi_version() != LIBFPV_ABI_VERSION || strcmp(fpv_version_string(), LIBFPV_VERSION_STRING)) {
        logf_("libfpv version mismatch: built for %s, loaded %s", LIBFPV_VERSION_STRING, fpv_version_string());
        set_message("libfpv mismatch. Reinstall the full LeonidaFPV mods folder.");
        return 0;
    }
    fpv_global_config cfg;
    fpv_global_config_defaults(&cfg);
    cfg.data_dir = g_bridge.data_dir;
    /* The game: X east (right), Y north (forward), Z up, metres. */
    cfg.coords.right = FPV_AXIS_POS_X;
    cfg.coords.up = FPV_AXIS_POS_Z;
    cfg.coords.forward = FPV_AXIS_POS_Y;
    cfg.coords.units_per_meter = 1.0f;
    cfg.log = on_libfpv_log;
    cfg.log_level = FPV_LOG_INFO;
    /* For testing beside a running game: other ports. */
    const char *cport = getenv("FPVHOST_CONFIGURATOR_PORT"), *rport = getenv("FPVHOST_RELAY_PORT");
    if (cport && atoi(cport) > 0) cfg.configurator_port = g_cfg_port = atoi(cport);
    if (rport && atoi(rport) > 0) g_relay_port = atoi(rport);
    /* We do not draw the fisheye post-process, so keep the plain field of view. */
    /* The analog signal per line is drawn by the overlay. A recorded position must never drive
     * live world probes or NPC reactions. */
    cfg.flags = FPV_INIT_NO_LENS_DISTORTION | FPV_INIT_VIDEO_FEED | FPV_INIT_NO_PLAYBACK;
    cfg.host_name = "leonida-fpv";
    cfg.host_title = "LeonidaFPV";
    cfg.host_build = FPVHOST_VERSION;
    cfg.host_url = "https://github.com/0x-denzel/LeonidaFPV";
    note_new_quads();
    write_custom_presets();
    fpv_result r = fpv_global_init(&cfg);
    if (r != FPV_OK) {
        char text[160];
        snprintf(text, sizeof text, "libfpv did not start: %s", fpv_last_error());
        logf_("%s", text);
        set_message(text);
        return 0;
    }
    load_wind_switch();
    fpv_world_set_raycast_callback_ex(raycast_ex, NULL);
    fpv_material grip = {MOVING_RESTITUTION, MOVING_FRICTION, 0};
    if (fpv_material_set(MOVING_MATERIAL, &grip) != FPV_OK) logf_("moving surface material: %s", fpv_last_error());
    /* The player's choice: nothing breaks and the battery never runs down (battery_drain = 1 in
     * larpfpv.ini lets it, applied with the physics option below). */
    fpv_sim_set_options(fpv_sim_get_options() | FPV_SIM_NO_DAMAGE | FPV_SIM_NO_BATTERY_DRAIN);
    start_audio();
    load_settings();
    moving_self_check();
    for (int i = 0; i < O_COUNT; i++)
        if (host_option(i)) apply_option(i, 0);
    apply_radio_only();
    if (LIBFPV_MENU && !GetPrivateProfileIntW(L"settings", L"libfpv_menu_volumes", 0, g_ini)) {
        /* Once: the calmer volumes from our menu, which libfpv's sliders then show and change. */
        apply_option(O_MOTOR_VOL, 0);
        apply_option(O_BEEP_VOL, 0);
        apply_option(O_WIND_VOL, 0);
        WritePrivateProfileStringW(L"settings", L"libfpv_menu_volumes", L"1", g_ini);
    }
    if (LIBFPV_MENU) apply_ini_overlay_key();
    if (LIBFPV_MENU) seed_new_quads();
    else seed_osd();
    seed_craft_name();
    apply_airmode();
    g_active_preset_known = current_preset(g_active_preset, sizeof g_active_preset);
    if (g_active_preset_known) snprintf(g_bridge.active_preset, sizeof g_bridge.active_preset, "%s", g_active_preset);
    g_bridge.battery_drain = (uint32_t)(g_battery_drain != 0);
    g_bridge.wind_enabled = (uint32_t)(g_wind_enabled != 0);
    if (!g_bridge.presets_uptilt) g_bridge.presets_uptilt = 25.0f;
    sync_wing_controls();
    refresh_configurator();
    /* libfpv's websocket now sends each reply whole (patches/betaflightext-0001), so the
     * Configurator connects straight to the address libfpv's window shows; the recording relay
     * is only for our own menu's link. */
    if (!LIBFPV_MENU) start_relay();
    publish_menu();
    logf_("libfpv %s started, data in %s; %u presets", fpv_version_string(), g_bridge.data_dir, fpv_preset_count());
    for (uint32_t i = 0; i < fpv_preset_count(); i++) logf_("  preset: %s", fpv_preset_name(i));
    log_input();
    return 1;
}

static void spawn(void) {
    water_clear();
    retire_track();
    camera_zoom_reset();
    g_parked = g_hover = 0;
    g_rth_state = 0;
    g_rth_disarm_hold = 0;
    g_bridge.rth_state = 0;
    fpv_input_clear_channels(); /* the pilot's radio, if a parked drone had idle sticks */
    if (g_drone) {
        fpv_drone_delete(g_drone);
        g_drone = NULL;
    }
    g_ground = g_bridge.ground;
    memcpy(g_bridge.position, g_bridge.spawn, sizeof g_bridge.position);
    memset(g_bridge.velocity, 0, sizeof g_bridge.velocity);
    g_have_world = 0;
    g_base_count = 0;
    read_world(); /* the mod publishes the spawn's surroundings before it asks */
    advance_world(qpc_us());
    fpv_drone_desc desc;
    fpv_drone_desc_defaults(&desc);
    memcpy(desc.position, g_bridge.spawn, sizeof desc.position);
    float h = g_bridge.heading * 0.5f;
    desc.rotation[0] = 0.0f;
    desc.rotation[1] = 0.0f;
    desc.rotation[2] = sinf(h);
    desc.rotation[3] = cosf(h);
    memcpy(desc.pilot_position, g_bridge.spawn, sizeof desc.pilot_position);
    memcpy(g_bridge.rotation, desc.rotation, sizeof g_bridge.rotation);
    desc.preset = LIBFPV_MENU ? (g_preset_picked && !g_opt[O_WAR_MODE] ? preset_name(g_opt[O_PRESET]) : war_spawn_preset()) : preset_name(g_opt[O_PRESET]); /* NULL: libfpv's last choice */
    const char *cam = g_opt[O_WAR_MODE] ? NULL : camera_quad();
    if (cam) desc.preset = cam;
    g_preset_picked = 0;
    pad_remove();
    if (g_bridge.race_in & 2) { /* before the drone: it must never fall */
        float under[3] = {g_bridge.spawn[0], g_bridge.spawn[1], g_bridge.spawn[2] - 0.02f};
        pad_place(under);
    }
    /* FPVHOST_FAIL_SPAWN=1: every take-off fails, to test the mod's way back from it. */
    const char *fail = getenv("FPVHOST_FAIL_SPAWN");
    int forced = fail && atoi(fail) > 0;
    fpv_result r = forced ? FPV_ERROR_INVALID_ARGUMENT : fpv_drone_create(&desc, &g_drone);
    if (r != FPV_OK && !forced) {
        logf_("preset \"%s\" refused (%s); using the last or default preset", desc.preset, fpv_last_error());
        desc.preset = cam = NULL;
        r = fpv_drone_create(&desc, &g_drone);
    }
    if (r != FPV_OK) {
        /* No drone now (the last one was deleted above): READY, so the mod ends the flight it
         * started and the next F2 takes off afresh rather than "flying on" a drone that is gone. */
        char text[160];
        snprintf(text, sizeof text, "the drone could not be created: %s", forced ? "FPVHOST_FAIL_SPAWN is set" : fpv_last_error());
        logf_("%s", text);
        set_message(text);
        g_drone = NULL;
        InterlockedExchange(&g_bridge.state, STATE_READY);
        return;
    }
    fpv_drone_repair(g_drone); /* a full pack, which then never drains */
    if (LIBFPV_MENU) seed_new_quads();
    seed_craft_name();
    apply_airmode();
    if (cam) {
        note_preset_switched(NULL); /* the mod draws the quad this names */
        camera_quad_done();
    }
    g_armed_seconds = 0.0f;
    g_bridge.armed_seconds = 0.0f;
    if (!LIBFPV_MENU) fpv_set_view(g_opt[O_HEAR] ? FPV_VIEW_PILOT : FPV_VIEW_FPV);
    logf_("drone spawned at (%.2f, %.2f, %.2f) heading %.3f, ground %.2f", g_bridge.spawn[0], g_bridge.spawn[1],
          g_bridge.spawn[2], g_bridge.heading, g_ground);
    set_message("flying");
    InterlockedExchange(&g_bridge.state, STATE_FLYING);
    refresh_live_rates(1);
    fpv_replay_set_available(1);
}

/* Upright where it is, at its current heading, lifted a little clear of what it lay on. */
static void flip(void) {
    if (!g_drone || g_water_state || g_bridge.track.mode == REPLAY_GOGGLES || g_bridge.track.mode == REPLAY_FREE) return;
    float at[3] = {g_bridge.position[0], g_bridge.position[1], g_bridge.position[2] + 0.3f};
    InterlockedIncrement(&g_bridge.hazard_seq);
    fpv_result r = fpv_drone_reset(g_drone, at, NULL);
    logf_("flipped upright at (%.2f, %.2f, %.2f): %s", at[0], at[1], at[2], r == FPV_OK ? "ok" : fpv_last_error());
}

/* F2 tapped in flight: in the air the drone stays there, hovering (camera_drive), until it flies on.
 * On the ground, or a wing, it disarms on idle sticks (see host_thread) and comes to rest. */
static void park(void) {
    retire_track();
    if (!g_drone || g_parked) return;
    int wet = g_water_state != 0;
    if (g_water_state == WATER_SINKS) water_respawn(); /* it waits in the air, not under the water */
    int hover = (g_bridge.flags & FPV_DRONE_ARMED) && (wet || !(g_bridge.flags & (FPV_DRONE_ON_GROUND | FPV_DRONE_TURTLE))) &&
                !on_wing() && !g_rth_disarm_hold;
    if (hover) {
        /* A mode fixed in the menu would not hear the assist's Angle: back to it afterwards. */
        int pilot = fpv_input_get_pilot_mode(), angle = (g_bridge.flags & FPV_DRONE_MODE_ANGLE) != 0;
        g_hover_after = wet ? g_water_after : g_swap_hold ? g_swap_after : -1;
        if (!g_cam_mode && !wet && !g_swap_hold && !g_rth_state && pilot >= 0 && angle != (pilot & 1))
            g_hover_after = angle ? MODE_ANGLE : MODE_ACRO;
        if (!g_cam_mode && (g_hover_after >= 0 || g_rth_state)) cli_flight_mode(MODE_SWITCH);
    }
    rth_set(0, "parked");
    record_stop("parked");
    camera_release();
    if (g_swap_hold) {
        g_swap_hold = 0;
        sync_radio_flags_bridge();
    }
    if (g_cam_mode) camera_save();
    g_rth_disarm_hold = 0;
    g_parked = 1;
    g_hover = hover;
    logf_("drone parked at (%.2f, %.2f, %.2f): %s, silent", g_bridge.position[0], g_bridge.position[1],
          g_bridge.position[2], hover ? "hovering" : "idle sticks");
    set_message("parked");
    InterlockedExchange(&g_bridge.state, STATE_PARKED);
}

/* F2 tapped while parked: flies on from where it came to rest, with the world the mod just found
 * there. The pilot's radio is back: it arms as its arm switch says. */
static void resume(void) {
    if (!g_drone || !g_parked) return;
    int hover = g_hover;
    g_parked = 0;
    g_hover = 0;
    g_rth_disarm_hold = 0;
    fpv_input_clear_channels();
    if (hover) { /* no gap in what flies it; outside camera mode it is held until the pilot has it */
        assist_fly(g_cam_out);
        if (!g_cam_mode) {
            g_swap_hold = 1;
            g_swap_s = g_swap_side = 0.0f;
            g_swap_after = g_hover_after;
            sync_radio_flags_bridge();
        }
    }
    g_have_world = 0;
    g_base_count = 0;
    read_world();
    advance_world(qpc_us());
    logf_("drone flies on from (%.2f, %.2f, %.2f)", g_bridge.position[0], g_bridge.position[1], g_bridge.position[2]);
    set_message("flying");
    InterlockedExchange(&g_bridge.state, STATE_FLYING);
    refresh_live_rates(1);
    fpv_replay_set_available(1);
}

static void despawn(void) {
    water_clear();
    retire_track();
    pad_remove();
    g_bridge.led_count = 0;
    g_parked = g_hover = 0;
    g_rth_state = 0;
    g_rth_disarm_hold = 0;
    g_bridge.rth_state = 0;
    fpv_input_clear_channels();
    record_stop("flight ended");
    camera_release();
    if (g_cam_mode) camera_save();
    if (g_drone) {
        fpv_drone_delete(g_drone);
        g_drone = NULL;
        logf_("drone removed after %ld camera writes", g_bridge.writes);
    }
    g_armed_seconds = 0.0f;
    g_bridge.armed_seconds = 0.0f;
    set_message("ready");
    InterlockedExchange(&g_bridge.state, STATE_READY);
}

/* The speed of the first plane of moving thing `object` (0 if none). */
static float surface_speed(uint32_t object) {
    for (uint32_t i = 0; object && i < g_plane_count; i++)
        if (g_planes[i].object == object) return sqrtf(dot3(g_planes[i].velocity, g_planes[i].velocity));
    return 0.0f;
}

/* Logs when the drone settles on or leaves a moving thing (0.25 m under it): to ride along, its
 * speed must come to match the surface's. */
static void log_riding(const fpv_frame *f) {
    static uint32_t on;
    static const float down[3] = {0.0f, 0.0f, -1.0f};
    fpv_raycast_hit hit;
    int i = cast(f->position, down, 0.25f, &hit);
    uint32_t object = i >= 0 ? g_planes[i].object : 0;
    float drone = sqrtf(dot3(f->velocity, f->velocity));
    if (object != on && on) logf_("left moving surface object %u (drone %.1f m/s)", on, drone);
    if (object && object != on)
        logf_("on moving surface object %u at %.1f m/s (drone %.1f m/s)", object, surface_speed(object), drone);
    on = object;
    /* While riding, 4 times a second: where the drone sits on the thing and how it moves against
     * it, in the thing's own axes (x right, y forward, z up), to tell a slide from a hop. */
    static double next_us;
    double now = qpc_us();
    if (!object || now < next_us) return;
    next_us = now + 250000.0;
    const WorldPlane *p = &g_planes[i];
    const float *q = p->rotation;
    int known = q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3] >= 0.25f;
    float inv[4] = {-q[0], -q[1], -q[2], q[3]};
    static const float identity[4] = {0.0f, 0.0f, 0.0f, 1.0f};
    float rel[3] = {f->position[0] - p->origin[0], f->position[1] - p->origin[1], f->position[2] - p->origin[2]};
    float dv[3] = {f->velocity[0] - p->velocity[0], f->velocity[1] - p->velocity[1], f->velocity[2] - p->velocity[2]};
    float lp[3], lv[3];
    rotate(known ? inv : identity, rel, lp);
    rotate(known ? inv : identity, dv, lv);
    float thr = 0.25f * (f->motors[0].command + f->motors[1].command + f->motors[2].command + f->motors[3].command);
    logf_("riding %u: at (%.2f, %.2f, %.2f) on it, slip (%.2f, %.2f, %.2f) m/s, gap %.3f m, its speed %.1f m/s turn %.2f rad/s, "
          "armed %u throttle %.2f",
          object, lp[0], lp[1], lp[2], lv[0], lv[1], lv[2], hit.distance, sqrtf(dot3(p->velocity, p->velocity)),
          sqrtf(dot3(p->angular, p->angular)), (f->flags & FPV_DRONE_ARMED) ? 1u : 0u, thr);
}

static DWORD WINAPI host_thread(void *arg) {
    (void)arg;
    if (!init_libfpv()) {
        InterlockedExchange(&g_bridge.state, STATE_FAILED);
        return 0;
    }
    set_message("ready");
    InterlockedExchange(&g_bridge.state, STATE_READY);

    /* B on an Xbox pad, Circle on a PlayStation one: flip upright, like F3. (libfpv's own
     * gamepad layout is patched to leave that button free; X / Square switches flight mode.) */
    enum { CONTROL_FLIP = 1, CONTROL_RECORD, CONTROLS = 2 };
    fpv_control_desc controls[CONTROLS] = {
        {sizeof(fpv_control_desc), CONTROL_FLIP, "leonidafpv.flip_upright", "Flip upright",
         FPV_CONTROL_INSTANT, 0, FPV_GAMEPAD_EAST},
        {sizeof(fpv_control_desc), CONTROL_RECORD, "leonidafpv.record", "Record video",
         FPV_CONTROL_INSTANT, 0, FPV_GAMEPAD_BACK}};
    if (fpv_controls_set(controls, CONTROLS) != FPV_OK) logf_("game controls: %s", fpv_last_error());

    HANDLE timer = CreateWaitableTimerExW(NULL, NULL, CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
    if (!timer) timeBeginPeriod(1);
    LARGE_INTEGER freq, last, now;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&last);
    static fpv_frame frame;
    uint32_t ticks = 0, idle_ticks = 0;
    LONGLONG next_due = last.QuadPart; /* QPC time of the next pass while flying */
    CoInitializeEx(NULL, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE); /* for ShellExecute */

    for (;;) {
        LONG req = g_bridge.request;
        if (req != g_bridge.done) {
            MemoryBarrier();
            if (g_bridge.command == CMD_SPAWN) spawn();
            else if (g_bridge.command == CMD_DESPAWN) despawn();
            else if (g_bridge.command == CMD_FLIP) flip();
            else if (g_bridge.command == CMD_PARK) park();
            else if (g_bridge.command == CMD_RESUME) resume();
            InterlockedExchange(&g_bridge.done, req);
        }
        uint32_t flips = 0;
        fpv_control_poll(CONTROL_FLIP, &flips);
        if (flips && g_drone && !g_parked) flip();
        /* The menu uses the same pad buttons to move around. */
        int menu_open = g_menu_mouse_open || (g_bridge.overlay_open & 1);
        uint32_t takes = 0;
        fpv_control_poll(CONTROL_RECORD, &takes);
        if (takes && g_drone && !g_parked && !menu_open) record_toggle("gamepad");
        pad_watch();
        pilot_mode_watch(frame.flags);
        if (menu_open) update_menu_seen();
        camera_controls(menu_open);
        record_poll();
        LONG opt = g_bridge.opt_request;
        if (opt != g_bridge.opt_done) {
            MemoryBarrier();
            change_option(g_bridge.opt_index, g_bridge.opt_delta);
            InterlockedExchange(&g_bridge.opt_done, opt);
        }
        handle_host_cmd();
        apply_pending();
        if (LIBFPV_MENU) ui_poll_actions();
        if (++idle_ticks % 10 == 0 && !g_drone) poll_menu_sticks(NULL);
        if (idle_ticks % 100 == 0) {
            apply_wind();
            refresh_configurator();
            refresh_live_rates(0);
            if (LIBFPV_MENU) {
                seed_new_quads();
                sync_preset_rates();
            }
            camera_quad_keep();
            log_input();
            if (idle_ticks % 500 == 0) war_keep();
        }
        hold_disarmed();

        QueryPerformanceCounter(&now);
        float dt = (float)(now.QuadPart - last.QuadPart) / (float)freq.QuadPart;
        last = now;
        record_hold(g_drone && g_bridge.game_alive == 0); /* the pause menu only, not a stutter */
        /* The game's pause menu (or a loading screen) pauses the drone; it flies on after. */
        if (g_drone) {
            uint32_t alive = g_bridge.game_alive;
            uint32_t now_ms = (uint32_t)(now.QuadPart * 1000 / freq.QuadPart);
            /* The mod writes 0 itself for the pause menu; a stale value means its scripts stopped
             * (a loading screen). Signed: its stamp is odd (never 0), so it can be 1 ms ahead of
             * this clock, which unsigned read as stale and paused the drone for a moment. */
            if (g_wait_for_world && g_bridge.world_seq != g_before_stop && !(g_bridge.world_seq & 1)) {
                read_world();
                advance_world(qpc_us());
                g_wait_for_world = 0;
            }
            int paused = g_wait_for_world || alive == 0 || (int32_t)(now_ms - alive) > 300;
            if (paused != fpv_is_paused()) {
                fpv_set_paused(paused);
                logf_("game %s: drone %s", paused ? "paused" : "running", paused ? "paused" : "flying again");
            }
        } else if (fpv_is_paused()) {
            fpv_set_paused(0);
        }
        if (g_drone) {
            /* Parked: idle sticks, arm switch off, fresher than libfpv's 0.5 s, so the radio or
             * pad cannot reach the drone. Count 0: every channel at its idle value. */
            static const float idle[1] = {0.0f};
            if (g_parked && !g_hover) fpv_input_set_channels(idle, 0);
            /* Surface and riding state belongs to the paused live drone.
             * Do not advance it for the duration of a recording. */
            int watching = g_bridge.track.mode == REPLAY_GOGGLES || g_bridge.track.mode == REPLAY_FREE;
            if (!watching) read_world();
            double tick_us = (double)now.QuadPart * 1e6 / (double)freq.QuadPart;
            if (!watching) advance_world(tick_us);
            if (LIBFPV_MENU) {
                /* The mod's view: libfpv's "Hear the drone from: Auto" hears the drone onboard on
                 * the drone's camera and from the pilot on the game's own camera (F1). */
                static uint32_t view_set;
                uint32_t view = g_bridge.view ? 1u : 0u;
                if (view != view_set) {
                    view_set = view;
                    fpv_set_view(view ? FPV_VIEW_PILOT : FPV_VIEW_FPV);
                    logf_("view: %s", view ? "outside (pilot)" : "FPV");
                }
            }
            frame.struct_size = sizeof frame;
            if (!g_parked) rth_poll_and_drive(&frame, dt);
            if (!water_drive(&frame, dt)) camera_drive(&frame, dt);
#ifdef LEONIDA_PERSONAL_MACROS
            if (!g_parked && !g_rth_state && !g_cam_mode && !watching) personal_macros_poll_and_drive(&frame, dt);
#endif
            /* The first tick after a spawn can come back before the simulation has a pose. */
            int have_frame = fpv_drone_tick(g_drone, dt, &frame) == FPV_OK;
            if (have_frame && watching && !(frame.flags & FPV_DRONE_REPLAY)) {
                /* Stop can jump back to a live spot streamed out by playback.
                 * Hold until the script has submitted fresh live probes. */
                fpv_set_paused(1);
                g_wait_for_world = 1;
                g_before_stop = g_bridge.world_seq;
                g_have_world = 0;
                g_base_count = 0;
            }
            if (have_frame && !present_recording(&frame) &&
                !(frame.position[0] == 0.0f && frame.position[1] == 0.0f && frame.position[2] == 0.0f)) {
                /* The first live tick after Stop must not borrow the last
                 * camera step from before Play. */
                if (watching) {
                    g_camera_step.seconds = 0.0f;
                    InterlockedIncrement(&g_bridge.hazard_seq);
                }
                if (frame.impact_count || dot3(frame.angular_velocity, frame.angular_velocity) > 9.0f ||
                    approaching_surface(&frame))
                    InterlockedIncrement(&g_bridge.hazard_seq);
                apply_water(&frame, dt);
                update_riding_grip(&frame);
                float cam_tilt = tilt_camera(&frame, &frame.camera);
                /* The props are drawn from where the lens sits on the frame, before clear_camera
                 * pushes it out of a surface: that push is along the surface's normal, so on its
                 * back (turtled) it moved the lens down toward the props and the motors came into
                 * view. The frame is rigid, so the props stay where they are in the picture. */
                fpv_camera on_frame = frame.camera;
                /* Only the displayed lens moves. The rigid prop projection, OSD,
                 * radio, collision and vehicle probes keep the live pose. */
                fpv_camera display = on_frame;
                camera_level(&display, &frame, dt);
                fpv_pad_tilt(dt);
                if (g_cam_mode) cam_tilt = g_cam_tilt;
                if (watching || !steady_lens(&display, &frame, tick_us)) adjust_display_lens(&display, &frame, tick_us);
                clear_camera(display.position);
#ifdef LEONIDA_JITTER_TEST
                jitter_test_pass(&display, sqrtf(dot3(frame.velocity, frame.velocity)), tick_us);
#endif
                write_camera(&display);
                publish_osd(&frame);
                int gpu_signal = analog_publish && send_analog(&frame);
                /* The movie draws the grid, below the OSD. While recording that would be in the video:
                 * then it goes on top of the finished picture, after the recorder took it. */
                if (overlay_grid) overlay_grid(!watching && g_bridge.rec_state == 1 && picture_shown() ? (int)g_bridge.camera_grid : 0, g_opt[O_ASPECT] != 0);
                send_pilot_osd();
                publish_signal(&frame, gpu_signal);
                publish_props(&frame, &on_frame);
                g_bridge.flags = frame.flags;
                g_bridge.video_noise = (g_opt[O_VIDEO] != 0 || gpu_signal || g_opt[O_SIGNAL_LOSS]) ? 0.0f : fminf(0.50f, frame.video.noise);
                g_bridge.signal_strength = g_opt[O_SIGNAL_LOSS] ? 1.0f : frame.video.signal_strength;
                g_bridge.cell_count = frame.battery.cell_count;
                g_bridge.pack_voltage = frame.battery.voltage;
                g_bridge.mah_drawn = frame.battery.mah_drawn;
                g_bridge.capacity_mah = frame.battery.capacity_mah;
                g_bridge.camera_tilt_deg = cam_tilt;
                g_bridge.gimbal_live_deg = cam_tilt;
                g_bridge.camera_fov_y = display.fov_y_degrees;
                memcpy(g_bridge.cam_forward, display.forward, sizeof g_bridge.cam_forward);
                memcpy(g_bridge.cam_right, display.right, sizeof g_bridge.cam_right);
                if ((frame.flags & FPV_DRONE_ARMED) && !(frame.flags & FPV_DRONE_PAUSED)) {
                    g_armed_seconds += dt;
                }
                g_bridge.armed_seconds = g_armed_seconds;
                fpv_rc_link_state rcs;
                memset(&rcs, 0, sizeof rcs);
                rcs.struct_size = sizeof rcs;
                int32_t rc_q = 100;
                if (fpv_rc_link_get_state(&rcs) == FPV_OK && rcs.enabled) {
                    rc_q = rcs.connected ? (int32_t)lroundf(fminf(100.0f, fmaxf(0.0f, rcs.link_quality))) : 0;
                } else if (frame.flags & FPV_DRONE_FAILSAFE) {
                    rc_q = 0;
                } else if (!g_opt[O_SIGNAL_LOSS]) {
                    float sig = frame.video.signal_strength;
                    if (sig < 0.0f) sig = 0.0f;
                    if (sig > 1.0f) sig = 1.0f;
                    rc_q = (int32_t)lroundf(sig * 100.0f);
                }
                g_bridge.rc_quality = rc_q;
                poll_menu_sticks(&frame);
                float own[4];
                /* The stick display shows the pilot's hands, not what camera mode makes of them. */
                if (g_cam_driving && fpv_input_get_pilot_sticks(own)) memcpy(g_bridge.rc_axes, own, sizeof own);
                if (!g_cam_mode) g_bridge.presets_uptilt = cam_tilt;
                memcpy(g_bridge.arming_disable, frame.arming_disable_text, sizeof g_bridge.arming_disable);
                g_bridge.arming_disable[sizeof g_bridge.arming_disable - 1] = 0;
                if (g_bridge.pilot_valid && ticks % 25 == 0) {
                    float feet[3];
                    memcpy(feet, g_bridge.pilot, sizeof feet);
                    if (finite3(feet)) fpv_drone_set_pilot_position(g_drone, feet);
                }
                if (ticks % 10000 == 5000) log_wind(&frame);
                memcpy(g_bridge.position, frame.position, sizeof g_bridge.position);
                memcpy(g_bridge.velocity, frame.velocity, sizeof g_bridge.velocity);
                memcpy(g_bridge.rotation, frame.rotation, sizeof g_bridge.rotation);
                memcpy(g_bridge.angular_velocity, frame.angular_velocity, sizeof g_bridge.angular_velocity);
                g_bridge.cell_voltage = frame.battery.cell_voltage;
                pad_tick(&frame);
                LedLights leds;
                led_lights(&frame, (int)g_bridge.led_color, &leds);
                memcpy(g_bridge.led_at, leds.at, sizeof leds.at);
                memcpy(g_bridge.led_rgb, leds.rgb, sizeof leds.rgb);
                g_bridge.led_count = leds.count;
                g_bridge.wing_mode = on_wing() ? (uint32_t)fpv_wing_get_mode() + 1u : 0u;
                g_bridge.throttle = (frame.flags & FPV_DRONE_CHUPITO) ? frame.motors[0].command :
                                    0.25f * (frame.motors[0].command + frame.motors[1].command +
                                             frame.motors[2].command + frame.motors[3].command);
                for (uint32_t i = 0; i < frame.impact_count && i < FPV_MAX_IMPACTS; i++) {
                    int tap = tap_kind(frame.rotation, &frame.impacts[i]);
                    if (tap) g_bridge.tap = ((g_bridge.tap >> 2) + 1) << 2 | (uint32_t)tap;
                    else if (frame.impacts[i].speed > 3.0f) g_impact_count++; /* a brush in a tight gap is no crash */
                    if (frame.impacts[i].speed > 3.0f)
                        logf_("impact %.1f m/s object %u surface %.1f m/s", frame.impacts[i].speed, frame.impacts[i].object_id,
                              surface_speed(frame.impacts[i].object_id));
                }
                g_bridge.impact_count = g_impact_count;
                if (!g_parked) log_riding(&frame); /* frozen: a car leaving under it is not riding */
                g_bridge.speed_kmh = frame.speed_kmh;
                g_bridge.armed = (frame.flags & FPV_DRONE_ARMED) != 0;
                log_switches(&frame);
                if (++ticks % 2500 == 0) {
                    uint32_t moving = 0;
                    for (uint32_t i = 0; i < g_plane_count; i++) moving += g_planes[i].object != 0;
                    logf_("pos (%.1f, %.1f, %.1f) %.0f km/h armed %u, %ld writes, %u world sets, %u planes (%u moving), "
                          "water %d %.1f, disarm reason \"%s\"",
                          frame.position[0], frame.position[1], frame.position[2], frame.speed_kmh, g_bridge.armed,
                          g_bridge.writes, g_world_sets, g_plane_count, moving, g_has_water, g_water,
                          frame.arming_disable_text);
                }
            }
        }

#ifdef LEONIDA_JITTER_TEST
        jitter_test_stall();
#endif
        if (analog_publish && !g_drone) send_analog(NULL);
        LARGE_INTEGER end;
        QueryPerformanceCounter(&end);
        LONGLONG wait_100ns;
        if (g_drone && (!g_parked || g_hover)) {
            /* Flying: a fixed clock of g_camera_hz, not a fixed wait after the work. */
            LONGLONG period = freq.QuadPart / g_camera_hz;
            next_due += period;
            if (next_due < end.QuadPart - freq.QuadPart / 20) next_due = end.QuadPart + period; /* fell far behind: resync */
            LONGLONG left = next_due - end.QuadPart;
            wait_100ns = left > 0 ? left * 10000000 / freq.QuadPart : 0;
        } else {
            next_due = end.QuadPart;
            wait_100ns = 100000; /* 10 ms idle */
        }
        if (wait_100ns > 0) {
            if (timer) {
                LARGE_INTEGER due;
                due.QuadPart = -wait_100ns; /* relative, 100 ns units */
                SetWaitableTimer(timer, &due, 0, NULL, NULL, FALSE);
                WaitForSingleObject(timer, INFINITE);
            } else {
                Sleep((DWORD)((wait_100ns + 9999) / 10000));
            }
        }
    }
}

__declspec(dllexport) FpvBridge *fpvhost_start(const wchar_t *folder) {
    if (g_bridge.magic == BRIDGE_MAGIC) return &g_bridge;
    wchar_t path[MAX_PATH * 2];
    _snwprintf(path, MAX_PATH * 2, L"%ls\\fpvhost.log", folder);
    g_log = _wfopen(path, L"w");
    _snwprintf(g_ini, MAX_PATH * 2, L"%ls\\leonidafpv.ini", folder);
    _snwprintf(g_custom_rates, MAX_PATH * 2, L"%ls\\custom_rates.txt", folder);
    /* The folder every libfpv game shares (%APPDATA%\libfpv): the pilot's radio mapping and
     * Betaflight tune come along from the libfpv test app and other libfpv games. */
    /* Allow a test installation to keep its rates and key bindings private. */
    if (GetPrivateProfileIntW(L"settings", L"local_profile", 0, g_ini) == 1 ||
        fpv_shared_data_dir(g_bridge.data_dir, sizeof g_bridge.data_dir) != FPV_OK) {
        int n = swprintf(path, MAX_PATH * 2, L"%ls\\data", folder);
        if (n < 0 || n >= MAX_PATH * 2 ||
            !WideCharToMultiByte(CP_UTF8, 0, path, -1, g_bridge.data_dir, sizeof g_bridge.data_dir, NULL, NULL)) {
            logf_("cannot resolve local libfpv profile directory");
            return NULL;
        }
    }
    g_bridge.version = BRIDGE_VERSION;
    g_bridge.race_state = g_bridge.race_route = -1;
    g_bridge.state = STATE_STARTING;
    set_message("starting");
    g_bridge.magic = BRIDGE_MAGIC;
    logf_("fpvhost " FPVHOST_VERSION ", bridge at %p", (void *)&g_bridge);
    start_analog(folder);
    HANDLE t = CreateThread(NULL, 0, host_thread, NULL, 0, NULL);
    if (!t) {
        logf_("could not start the host thread (%lu)", GetLastError());
        g_bridge.state = STATE_FAILED;
        return &g_bridge;
    }
    SetThreadPriority(t, THREAD_PRIORITY_ABOVE_NORMAL);
    CloseHandle(t);
    if (LIBFPV_MENU) start_ui();
    HANDLE race = CreateThread(NULL, 0, race_thread, NULL, 0, NULL);
    if (race) {
        SetThreadPriority(race, THREAD_PRIORITY_BELOW_NORMAL);
        CloseHandle(race);
    }
    return &g_bridge;
}
