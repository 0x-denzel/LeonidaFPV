/* Offline check of fpvhost.dll: verifies CLI rate sanitization and overlay_key parsing, starts
 * the host with overlay_key + custom_rates.txt, takes off, lets it write a fake camera object,
 * lets go of the camera and removes the drone. Exits 1 at the first thing that is wrong, 0 if all
 * is well. Run next to fpvhost.dll and libfpv.dll. Data goes in a new test folder.
 * Build: gcc -O2 -o smoke.exe fpvhost\smoke.c */
#include <windows.h>
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MAX_PLANES 48
#define MAX_OPTIONS 20

typedef struct {
    float point[3], normal[3], radius;
    uint32_t object;
    float origin[3], velocity[3], rotation[4], angular[3];
} WorldPlane;

/* The start of fpvhost.c's FpvBridge (bridge version 23). */
typedef struct {
    uint32_t magic, version;
    volatile LONG request, done;
    uint32_t command;
    float spawn[3], heading, ground;
    volatile int64_t camera;
    volatile LONG writing, state, writes;
    float position[3], speed_kmh;
    uint32_t armed;
    char message[160];
    float velocity[3];
    volatile LONG world_seq;
    float water;
    uint32_t has_water, plane_count;
    volatile uint32_t game_alive;
    uint64_t world_us;
    WorldPlane planes[MAX_PLANES];
    float cell_voltage, throttle;
    volatile LONG opt_request, opt_done;
    int32_t opt_index, opt_delta;
    volatile LONG menu_seq;
    uint32_t opt_count;
    int32_t opt_values[MAX_OPTIONS];
    char opt_labels[MAX_OPTIONS][24];
    char opt_texts[MAX_OPTIONS][40];
    uint8_t unused[7900 - 4904 - MAX_OPTIONS * 40];
    volatile LONG props_seq;
    uint32_t prop_count;
    float prop_tan, prop_radius;
    uint32_t prop_blades, prop_ducted;
    float prop_axes[9], prop_center[3], prop_hubs[16];
    uint32_t prop_broken;
    float rotation[4];
    uint32_t drone_model, view;
    float wind[3];
    uint32_t wind_valid;
    char data_dir[MAX_PATH * 3];
    uint8_t dji_tail[9016 - 8080 - MAX_PATH * 3];
    uint32_t wind_enabled;
    uint32_t battery_drain;
    uint32_t rc_source;
    uint32_t rc_needs_setup;
    float rc_axes[4];
    uint32_t rc_buttons;
    char rc_device[64];
    char active_preset[64];
    float presets_uptilt;
    volatile LONG host_cmd_seq;
    volatile LONG host_cmd_done;
    uint32_t host_cmd;
    int32_t gimbal_axis;
    uint32_t gimbal_inverted;
    uint32_t gimbal_analog;
    float gimbal_step_deg;
    float gimbal_live_deg;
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
    float angular_velocity[3];
    uint32_t impact_count;
    uint32_t rth_state;
    int32_t rth_aux_kind;
    int32_t rth_aux_index;
    uint32_t rth_aux_flags;
} Bridge;
_Static_assert(sizeof(WorldPlane) == 84, "bridge layout");
_Static_assert(offsetof(Bridge, camera) == 40, "bridge layout");
_Static_assert(offsetof(Bridge, writing) == 48, "bridge layout");
_Static_assert(offsetof(Bridge, message) == 80, "bridge layout");
_Static_assert(offsetof(Bridge, world_seq) == 252, "bridge layout");
_Static_assert(offsetof(Bridge, game_alive) == 268, "bridge layout");
_Static_assert(offsetof(Bridge, world_us) == 272, "bridge layout");
_Static_assert(offsetof(Bridge, planes) == 280, "bridge layout");
_Static_assert(offsetof(Bridge, opt_request) == 4320, "bridge layout");
_Static_assert(offsetof(Bridge, opt_values) == 4344, "bridge layout");
_Static_assert(offsetof(Bridge, opt_labels) == 4424, "bridge layout");
_Static_assert(offsetof(Bridge, opt_texts) == 4904, "bridge layout");
_Static_assert(offsetof(Bridge, props_seq) == 7900, "bridge layout");
_Static_assert(offsetof(Bridge, data_dir) == 8080, "bridge layout");
_Static_assert(offsetof(Bridge, wind_enabled) == 9016, "bridge layout");
_Static_assert(offsetof(Bridge, host_cmd_seq) == 9184, "bridge layout");
_Static_assert(offsetof(Bridge, gimbal_axis) == 9196, "bridge layout");
_Static_assert(offsetof(Bridge, host_cmd_a) == 9216, "bridge layout");
_Static_assert(offsetof(Bridge, raw_axis_count) == 9296, "bridge layout");
_Static_assert(offsetof(Bridge, rates_valid) == 9464, "bridge layout");
_Static_assert(offsetof(Bridge, wizard_active) == 9588, "bridge layout");
_Static_assert(offsetof(Bridge, angular_velocity) == 9592, "bridge layout");
_Static_assert(offsetof(Bridge, rth_aux_flags) == 9620, "bridge layout");
_Static_assert(sizeof(Bridge) == 9624, "bridge layout");

enum {
    MAGIC = 0x56504C46, VERSION = 28,
    CMD_SPAWN = 1, CMD_DESPAWN = 2,
    STATE_READY = 1, STATE_FLYING = 2,
    O_PRESET_INDEX = 0, O_OSD_INDEX = 3, O_RATES_INDEX = 6, O_NPC_REACTIONS_INDEX = 19
};
/* fpvhost.c's camera object offsets (CAM_*), in floats. */
enum { RIGHT = 8, FORWARD = 12, UP = 16, POS = 20, FOV = 28 };

static Bridge *b;
static volatile LONG beating = 1;
static int g_checks_passed;

#define CHECK(c, ...)                         \
    do {                                      \
        if (!(c)) {                           \
            printf("FAIL: " __VA_ARGS__);     \
            printf("  (host: \"%s\")\n", b ? b->message : ""); \
            return 1;                         \
        }                                     \
        g_checks_passed++;                    \
    } while (0)

/* The mod's heartbeat (bridge.rs set_game_running): QPC milliseconds, odd, every 20 ms. Without
 * it the host pauses the drone. */
static DWORD WINAPI heartbeat(void *arg) {
    (void)arg;
    LARGE_INTEGER f, c;
    QueryPerformanceFrequency(&f);
    while (beating) {
        QueryPerformanceCounter(&c);
        b->game_alive = (uint32_t)(c.QuadPart * 1000 / f.QuadPart) | 1u;
        Sleep(20);
    }
    b->game_alive = 0;
    return 0;
}

static int request(uint32_t command, int timeout_ms) {
    b->command = command;
    LONG want = InterlockedIncrement(&b->request);
    for (int t = 0; t < timeout_ms && b->done != want; t += 5) Sleep(5);
    return b->done == want;
}

/* The fields after `track`, by offset (bridge.rs asserts the same ones). */
enum { CAMERA_MODE = 9876, CAMERA_SPEED = 9880, REC_STATE = 9888, REC_KIND = 9900, REC_INDEX = 9904, REC_MESSAGE = 9912, WING_MODE = 9984, LED_COLOR = 9988, LED_COUNT = 9992, LED_RGB = 10044, RACE_IN = 10060, RACE_STATE = 10064, RACE_PAD = 10080, RTH_STATE = 9608, REC_OSD = 10096, REC_HEIGHT = 10104, REC_FPS = 10108, REC_FOLDER = 10120, ZOOM_INPUT = 10352, CAMERA_ZOOM = 10356, CAMERA_GRID = 10360, ZOOM_KIND = 10364, ZOOM_INDEX = 10372, TILT_KIND = 10384, TILT_INDEX = 10392, HOLD_FLAGS = 10400 };
static uint32_t tail(size_t at) { return *(volatile uint32_t *)((char *)b + at); }

static int host_command(uint32_t cmd, int32_t a, int32_t kind, int32_t index) {
    b->host_cmd_a = a;
    b->host_cmd_b = kind;
    b->host_cmd_c = index;
    b->host_cmd = cmd;
    MemoryBarrier();
    LONG want = InterlockedIncrement(&b->host_cmd_seq);
    for (int t = 0; t < 3000 && b->host_cmd_done != want; t += 5) Sleep(5);
    return b->host_cmd_done == want;
}

static int opt_step(int32_t index, int32_t delta, int timeout_ms) {
    b->opt_index = index;
    b->opt_delta = delta;
    MemoryBarrier();
    LONG want = InterlockedIncrement(&b->opt_request);
    for (int t = 0; t < timeout_ms && b->opt_done != want; t += 5) Sleep(5);
    return b->opt_done == want;
}

static int finite_n(const float *v, int n) {
    for (int i = 0; i < n; i++)
        if (!isfinite(v[i])) return 0;
    return 1;
}

static int read_file_text(const wchar_t *path, char *out, size_t out_size) {
    FILE *f = _wfopen(path, L"rb");
    if (!f) {
        out[0] = 0;
        return 0;
    }
    size_t n = fread(out, 1, out_size - 1, f);
    fclose(f);
    out[n] = 0;
    return 1;
}

typedef int (*SanitizeRatesFn)(const char *, char *, size_t);
typedef int (*ParseOverlayKeyFn)(const char *);

static int test_helpers(HMODULE m) {
    SanitizeRatesFn sanitize = (SanitizeRatesFn)(void *)GetProcAddress(m, "fpvhost_sanitize_rates");
    ParseOverlayKeyFn parse_key = (ParseOverlayKeyFn)(void *)GetProcAddress(m, "fpvhost_parse_overlay_key");
    CHECK(sanitize != NULL, "fpvhost.dll has no fpvhost_sanitize_rates\n");
    CHECK(parse_key != NULL, "fpvhost.dll has no fpvhost_parse_overlay_key\n");

    char out[2048];
    const char *full_diff =
        "# Betaflight / STM32F405 (S405) 4.5.1\r\n"
        "board_name MATEKF405\r\n"
        "set motor_pwm_protocol = DSHOT600\r\n"
        "# rateprofile 0\r\n"
        "rateprofile 0 # profile comment\r\n"
        "  set rates_type = actual  \r\n"
        "set roll_rc_rate = 18\r\n"
        "set pitch_rc_rate = 19\r\n"
        "set yaw_rc_rate = 17\r\n"
        "set roll_srate = 72\r\n"
        "set pitch_srate = 73\r\n"
        "set yaw_srate = 65\r\n"
        "set roll_expo = 55\r\n"
        "set pitch_expo = 54\r\n"
        "set yaw_expo = 45\r\n"
        "set roll_rate_limit = 1998\r\n"
        "set pitch_rate_limit = 1998\r\n"
        "set yaw_rate_limit = 1998\r\n"
        "set thr_mid = 50\r\n"
        "set thr_expo = 20\r\n"
        "save\r\n";
    const char *expected_full =
        "rateprofile 0\n"
        "set rates_type = ACTUAL\n"
        "set roll_rc_rate = 18\n"
        "set pitch_rc_rate = 19\n"
        "set yaw_rc_rate = 17\n"
        "set roll_srate = 72\n"
        "set pitch_srate = 73\n"
        "set yaw_srate = 65\n"
        "set roll_expo = 55\n"
        "set pitch_expo = 54\n"
        "set yaw_expo = 45\n"
        "set roll_rate_limit = 1998\n"
        "set pitch_rate_limit = 1998\n"
        "set yaw_rate_limit = 1998\n"
        "set thr_mid = 50\n"
        "set thr_expo = 20";
    int n = sanitize(full_diff, out, sizeof out);
    CHECK(n == 16 && strcmp(out, expected_full) == 0, "sanitize full diff got %d lines:\n%s\n", n, out);

    n = sanitize("\xEF\xBB\xBFset roll_rc_rate=22\n\tset thr_expo=35 # trailing\n", out, sizeof out);
    CHECK(n == 2 && strcmp(out, "set roll_rc_rate = 22\nset thr_expo = 35") == 0,
          "sanitize compact lines got %d: \"%s\"\n", n, out);

    CHECK(sanitize("", out, sizeof out) == 0 && out[0] == 0, "empty rate input should fail\n");
    CHECK(sanitize("   # only a comment\r\n\t\n", out, sizeof out) == 0, "comment-only rate input should fail\n");
    CHECK(sanitize("defaults\nbl\nsave\nset gyro_lpf1_static_hz = 250\n", out, sizeof out) == 0,
          "non-rate CLI lines should be rejected\n");
    CHECK(sanitize("set roll_rc_rate_extra = 18\nrateprofile_bad 0\n", out, sizeof out) == 0,
          "prefix collisions should be rejected\n");
    CHECK(sanitize("set roll_rc_rate = abc\n", out, sizeof out) == 0, "non-numeric rc_rate should fail\n");
    CHECK(sanitize("set roll_rc_rate =\n", out, sizeof out) == 0, "missing rate value should fail\n");
    CHECK(sanitize("set roll_rc_rate = 5000\n", out, sizeof out) == 0, "out-of-range rate value should fail\n");
    CHECK(sanitize("set roll_rc_rate = 0\n", out, sizeof out) == 0, "RC rate starts at 1\n");
    CHECK(sanitize("set yaw_srate = 256\n", out, sizeof out) == 0, "srate ends at 255\n");
    CHECK(sanitize("set thr_mid = 101", out, sizeof out) == 0, "midpoint ends at 100\n");
    CHECK(sanitize("set thr_expo = 101", out, sizeof out) == 0, "throttle expo ends at 100\n");
    CHECK(sanitize("set roll_expo = 17\nset yaw_expo = 500", out, sizeof out) == 0 && !out[0],
          "invalid expo must reject the whole batch\n");
    CHECK(!sanitize("set pitch_rate_limit = 199", out, sizeof out) &&
          !sanitize("set yaw_rate_limit = 1999", out, sizeof out), "rate limit must be 200-1998\n");
    CHECK(sanitize("rateprofile 3\nset yaw_rate_limit = 200\nset yaw_expo = 100\nset pitch_rc_rate = 255",
                   out, sizeof out) == 4, "valid rate boundaries\n");
    CHECK(!sanitize("rateprofile 4", out, sizeof out) && !sanitize("rateprofile 5", out, sizeof out),
          "this firmware supports profiles 0 through 3\n");
    CHECK(sanitize("set rates_type = BOGUS\n", out, sizeof out) == 0, "unknown rates_type should fail\n");
    CHECK(sanitize("rateprofile 9\n", out, sizeof out) == 0, "out-of-range rateprofile should fail\n");
    CHECK(sanitize("rateprofile \n", out, sizeof out) == 0, "empty rateprofile should fail\n");
    CHECK(sanitize("set roll_rc_rate = 18\x80\n", out, sizeof out) == 0, "non-ASCII rate line should fail\n");

    /* Exact FPV_KEY_* values from libfpv.h: PageUp=260, PageDown=261, Insert=264, Delete=265, F1=273..F12=284 */
    CHECK(parse_key("F1") == 273, "F1 key code mismatch\n");
    CHECK(parse_key("F4") == 276, "F4 key code mismatch\n");
    CHECK(parse_key("F11") == 283, "F11 key code mismatch\n");
    CHECK(parse_key("  f12 \r\n") == 284, "f12 key code mismatch\n");
    CHECK(parse_key("Insert") == 264 && parse_key("insert") == 264, "Insert key code mismatch\n");
    CHECK(parse_key("Delete") == 265, "Delete key code mismatch\n");
    CHECK(parse_key("PageUp") == 260, "PageUp key code mismatch\n");
    CHECK(parse_key("PageDown") == 261, "PageDown key code mismatch\n");
    CHECK(parse_key("283") == 283 && parse_key("264") == 264, "integer overlay_key code mismatch\n");
    CHECK(!parse_key("F2") && !parse_key("F3") && !parse_key("274") && !parse_key("275"),
          "reserve flight keys by name and number\n");
    CHECK(!parse_key("F5") && !parse_key("F10") && !parse_key("277") && !parse_key("282"),
          "reserve game function keys\n");
    CHECK(!parse_key("267") && !parse_key("272"), "unsupported modifiers must not hide settings\n");
    CHECK(parse_key("") == 0 && parse_key("   ") == 0, "empty overlay_key should return 0\n");
    CHECK(parse_key("0") == 0 && parse_key("-1") == 0 && parse_key("27") == 0, "disallowed integer keys should return 0\n");
    CHECK(parse_key("F0") == 0 && parse_key("F13") == 0 && parse_key("9999") == 0 &&
          parse_key("BogusKey") == 0 && parse_key("283xyz") == 0,
          "invalid overlay_key names should return 0\n");
    return 0;
}

int main(void) {
    wchar_t cwd[MAX_PATH], dir[MAX_PATH], data_dir[MAX_PATH * 2];
    DWORD n = GetCurrentDirectoryW(MAX_PATH, cwd);
    CHECK(n && n < MAX_PATH - 70, "working directory too long\n");
    _snwprintf(dir, MAX_PATH, L"%ls\\smoke-%lu-%llu", cwd, GetCurrentProcessId(), GetTickCount64());
    _snwprintf(data_dir, MAX_PATH * 2, L"%ls\\data", dir);
    CHECK(CreateDirectoryW(dir, NULL) && CreateDirectoryW(data_dir, NULL), "create test profile\n");
    /* A second private folder catches an unintended fallback to the shared path. */
    SetEnvironmentVariableW(L"LIBFPV_DATA_DIR", dir);

    /* Seed leonidafpv.ini (overlay_key=F11, rates=4) and custom_rates.txt before starting fpvhost. */
    wchar_t ini_path[MAX_PATH * 2], rates_path[MAX_PATH * 2], settings_json[MAX_PATH * 2], log_path[MAX_PATH * 2];
    _snwprintf(ini_path, MAX_PATH * 2, L"%ls\\leonidafpv.ini", dir);
    _snwprintf(rates_path, MAX_PATH * 2, L"%ls\\custom_rates.txt", dir);
    _snwprintf(settings_json, MAX_PATH * 2, L"%ls\\settings.json", data_dir);
    _snwprintf(log_path, MAX_PATH * 2, L"%ls\\fpvhost.log", dir);

    CHECK(WritePrivateProfileStringW(L"settings", L"local_profile", L"1", ini_path), "local profile\n");
    /* Regression: the old override truncated a valid profile at 65,535 bytes. */
    FILE *json = _wfopen(settings_json, L"wb");
    CHECK(json, "create large profile\n");
    fputs("{\"overlayToggleKey\":276,\"hintsSeen\":[\"", json);
    for (int k = 0; k < 70000; k++) fputc('x', json);
    fputs("end-of-large-hint\"],\"cameraFov\":113}", json);
    CHECK(!fclose(json), "write large profile\n");
    WritePrivateProfileStringW(L"settings", L"overlay_key", L"F11", ini_path);
    WritePrivateProfileStringW(L"settings", L"rates", L"4", ini_path);
    FILE *rf = _wfopen(rates_path, L"wb");
    if (!rf) { printf("FAIL: could not write custom_rates.txt\n"); return 1; }
    fputs("set rates_type = ACTUAL\nset roll_rc_rate = 18\nset pitch_rc_rate = 18\nset yaw_rc_rate = 18\n", rf);
    fclose(rf);

    HMODULE m = LoadLibraryExW(L"fpvhost.dll", NULL, LOAD_WITH_ALTERED_SEARCH_PATH);
    if (!m) { printf("FAIL: fpvhost.dll did not load (%lu)\n", GetLastError()); return 1; }
    if (test_helpers(m) != 0) return 1;

    Bridge *(*start)(const wchar_t *) = (Bridge * (*)(const wchar_t *))(void *)GetProcAddress(m, "fpvhost_start");
    if (!start) { printf("FAIL: fpvhost.dll has no fpvhost_start\n"); return 1; }
    b = start(dir);
    CHECK(b && b->magic == MAGIC && b->version == VERSION, "bridge magic %#x version %u, want %#x version %u\n",
          b ? b->magic : 0, b ? b->version : 0, MAGIC, VERSION);
    /* Whoop models and guard probes must read the private preset even when the
     * shared profile points at a five-inch quad. This path is available immediately. */
    char profile[MAX_PATH * 3];
    CHECK(WideCharToMultiByte(CP_UTF8, 0, data_dir, -1, profile, sizeof profile, NULL, NULL) &&
          strncmp(b->data_dir, profile, sizeof profile) == 0, "wrong bridge profile for local_profile=1\n");
    for (int i = 0; i < 1500 && b->state == 0; i++) Sleep(20);
    CHECK(b->state == STATE_READY, "state %ld after start, want %d (ready)\n", b->state, STATE_READY);
    printf("ready: %s\n", b->message);
    CHECK(b->opt_count > O_NPC_REACTIONS_INDEX &&
          strcmp(b->opt_texts[O_OSD_INDEX], "DJI Avata 2") == 0 &&
          strcmp(b->opt_labels[O_NPC_REACTIONS_INDEX], "NPC reactions") == 0 &&
          b->opt_values[O_NPC_REACTIONS_INDEX] == 1 &&
          strcmp(b->opt_texts[O_NPC_REACTIONS_INDEX], "On") == 0,
          "NPC reactions did not start On in a fresh profile\n");

    /* The host applies overlay_key=F11 through libfpv after initialization. */
    static char json_buf[131072];
    CHECK(read_file_text(settings_json, json_buf, sizeof json_buf), "could not read %ls\n", settings_json);
    CHECK(strstr(json_buf, "end-of-large-hint") && strstr(json_buf, "\"cameraFov\": 113"),
          "large profile lost unrelated settings\n");
    const char *otk = strstr(json_buf, "\"overlayToggleKey\"");
    const char *colon = otk ? strchr(otk, ':') : NULL;
    CHECK(colon && atoi(colon + 1) == 283, "settings.json overlayToggleKey was not set to 283 (F11): %s\n", json_buf);

    /* Step O_OSD to Antigravity A1 (index 2), verify, then return to DJI Avata 2 (index 0). */
    CHECK(opt_step(O_OSD_INDEX, 1, 1000) && opt_step(O_OSD_INDEX, 1, 1000),
          "O_OSD step to Antigravity A1 was not handled\n");
    CHECK(b->opt_values[O_OSD_INDEX] == 2 && strcmp(b->opt_texts[O_OSD_INDEX], "Antigravity A1") == 0,
          "O_OSD value %d text \"%s\", want 2 \"Antigravity A1\"\n",
          b->opt_values[O_OSD_INDEX], b->opt_texts[O_OSD_INDEX]);
    CHECK(opt_step(O_OSD_INDEX, -1, 1000) && opt_step(O_OSD_INDEX, -1, 1000),
          "O_OSD step back to DJI Avata 2 was not handled\n");

    /* Step O_RATES from 4 (Racing) -> 5 (Custom (CLI)); after 1.2 s debounce it applies custom_rates.txt. */
    CHECK(opt_step(O_RATES_INDEX, 1, 1000), "O_RATES step was not handled within 1 s\n");
    CHECK(b->opt_values[O_RATES_INDEX] == 5 && strcmp(b->opt_texts[O_RATES_INDEX], "Custom (CLI)") == 0,
          "O_RATES value %d text \"%s\", want 5 \"Custom (CLI)\"\n",
          b->opt_values[O_RATES_INDEX], b->opt_texts[O_RATES_INDEX]);

    HANDLE beat = CreateThread(NULL, 0, heartbeat, NULL, 0, NULL);
    CHECK(beat != NULL, "could not start the heartbeat thread\n");

    /* A fake camera object: its first 8 bytes stand for the vtable fpvhost checks. */
    static _Alignas(16) float cam[64];
    const uintptr_t vtable = 0x1234;
    memcpy(cam, &vtable, sizeof vtable);
    b->spawn[0] = 100.0f; b->spawn[1] = 200.0f; b->spawn[2] = 30.0f;
    b->heading = 0.5f; b->ground = 30.0f;
    CHECK(request(CMD_SPAWN, 5000), "the take-off was not handled within 5 s\n");
    CHECK(b->state == STATE_FLYING, "state %ld after take-off, want %d (flying)\n", b->state, STATE_FLYING);
    for (int on = 0; on <= 1; ++on) {
        CHECK(opt_step(O_NPC_REACTIONS_INDEX, 1, 1000), "NPC reactions did not switch\n");
        CHECK(b->state == STATE_FLYING && b->opt_values[O_NPC_REACTIONS_INDEX] == on &&
              !strcmp(b->opt_texts[O_NPC_REACTIONS_INDEX], on ? "On" : "Off"),
              "NPC reactions did not update in flight (want %d)\n", on);
        CHECK(GetPrivateProfileIntW(L"settings", L"npc_reactions", 9, ini_path) == (UINT)on,
              "NPC reactions did not save %d\n", on);
    }
    b->camera = (int64_t)(uintptr_t)cam;

    Sleep(1000);
    LONG w1 = b->writes;
    Sleep(2000);
    LONG w2 = b->writes;
    printf("writes: %ld after 1 s, %ld after 3 s\n", w1, w2);
    CHECK(w1 > 0, "no camera writes in the first second\n");
    CHECK(w2 - w1 >= 1000, "%ld camera writes in 2 s, want at least 1000 (camera_hz 1000 writes 2000)\n", w2 - w1);

    float *pos = cam + POS;
    int16_t sector[2];
    memcpy(sector, &cam[POS + 3], 4);
    float x = pos[0] + sector[0] * 32.0f, y = pos[1] + sector[1] * 32.0f, z = pos[2];
    printf("pose: (%.2f %.2f %.2f) fov %.1f, host at (%.2f %.2f %.2f)\n", x, y, z, cam[FOV], b->position[0],
           b->position[1], b->position[2]);
    CHECK(finite_n(cam + RIGHT, 3) && finite_n(cam + FORWARD, 3) && finite_n(cam + UP, 3) && finite_n(pos, 3),
          "the camera rows or position are not finite\n");
    CHECK(fabsf(x - 100.0f) < 10.0f && fabsf(y - 200.0f) < 10.0f && fabsf(z - 30.0f) < 10.0f,
          "the camera is at (%.2f %.2f %.2f), not near the take-off point (100 200 30)\n", x, y, z);
    CHECK(cam[FOV] >= 20.0f && cam[FOV] <= 150.0f, "field of view %.1f, want 20 to 150\n", cam[FOV]);
    float fwd = sqrtf(cam[FORWARD] * cam[FORWARD] + cam[FORWARD + 1] * cam[FORWARD + 1] + cam[FORWARD + 2] * cam[FORWARD + 2]);
    CHECK(fabsf(fwd - 1.0f) < 0.01f, "the forward row has length %.3f, want 1\n", fwd);

    /* Camera mode: the picture is level whatever the drone does, and the tilt is from the horizon. */
    CHECK(tail(CAMERA_MODE) == 0 && tail(CAMERA_SPEED) == 1, "camera mode did not start off, at Normal\n");
    char own[64], own_text[64];
    snprintf(own, sizeof own, "%s", b->active_preset[0] ? b->active_preset : "freestyler-5"); /* a fresh profile names none yet */
    snprintf(own_text, sizeof own_text, "%s", b->opt_texts[O_PRESET_INDEX]);
    CHECK(strcmp(own, "dji-mavic3"), "the test should not start on the Mavic\n");
    CHECK(host_command(24, 2, 0, 0) && tail(CAMERA_MODE) == 1, "camera mode did not switch on\n");
    Sleep(1500);
    CHECK(!strcmp(b->active_preset, "dji-mavic3") && !strcmp(b->opt_texts[O_PRESET_INDEX], "DJI Mavic 3"),
          "camera mode flies \"%s\" (menu \"%s\"), want the Mavic 3\n", b->active_preset, b->opt_texts[O_PRESET_INDEX]);
    CHECK(host_command(25, 2, 0, 0) && tail(CAMERA_SPEED) == 2, "camera speed did not change\n");
    CHECK(host_command(26, -30, 0, 0), "the tilt step was not handled\n");
    Sleep(1000);
    CHECK(fabsf(cam[RIGHT + 2]) < 0.001f, "the picture is not level (%.4f)\n", cam[RIGHT + 2]);
    CHECK(fabsf(cam[FORWARD + 2] + 0.5f) < 0.02f, "the lens looks %.3f, want -0.5 (30 degrees down)\n", cam[FORWARD + 2]);
    CHECK(GetPrivateProfileIntW(L"settings", L"camera_mode", 0, ini_path) == 1 &&
          GetPrivateProfileIntW(L"settings", L"camera_speed", 9, ini_path) == 2 &&
          (int)GetPrivateProfileIntW(L"settings", L"camera_tilt", 9, ini_path) == -30, "camera mode was not saved\n");
    /* The menu's number, zoom from the keyboard, the one field of view, the grid and the switches for it. */
    CHECK(fabsf(b->gimbal_live_deg + 30.0f) < 0.6f, "the menu says %.1f degrees in camera mode, want -30\n", b->gimbal_live_deg);
    float wide = cam[FOV], zoom;
    *(volatile int32_t *)((char *)b + ZOOM_INPUT) = 1;
    Sleep(1000);
    *(volatile int32_t *)((char *)b + ZOOM_INPUT) = 0;
    Sleep(800);
    zoom = *(volatile float *)((char *)b + CAMERA_ZOOM);
    float seen = tanf(wide * 0.5f * 0.01745329f) / tanf(cam[FOV] * 0.5f * 0.01745329f);
    CHECK(zoom > 1.8f && zoom < 3.5f && fabsf(seen - zoom) < 0.03f, "zoom says %.2f, the picture is %.2f times closer\n", zoom, seen);
    CHECK(host_command(35, 3, 0, 0) && tail(CAMERA_GRID) == 3 && host_command(35, 4, 0, 0) && tail(CAMERA_GRID) == 3 &&
          GetPrivateProfileIntW(L"settings", L"camera_grid", 9, ini_path) == 3, "the grid is %u\n", tail(CAMERA_GRID));
    CHECK(host_command(36, 1, 2, 7) && tail(ZOOM_KIND + 4) == 2 && tail(ZOOM_INDEX + 4) == 7 && host_command(36, 1, 0, -1) &&
          tail(ZOOM_KIND + 4) == 0, "the zoom switch was not bound or cleared\n");
    CHECK(host_command(36, 3, 1, 4) && tail(TILT_KIND + 4) == 1 && tail(TILT_INDEX + 4) == 4 && tail(ZOOM_KIND + 4) == 0 &&
          (GetPrivateProfileIntW(L"settings", L"tilt_down_index", 9, ini_path) == 4 || /* a gamepad on this PC has its own */
           GetPrivateProfileIntW(L"settings", L"pad_tilt_down_index", 9, ini_path) == 4) && host_command(36, 3, 0, -1) && tail(TILT_KIND + 4) == 0 &&
          host_command(36, 4, 2, 1), "the tilt control was not bound or cleared\n");
    int32_t fov = b->opt_values[5];
    CHECK(fov >= 1 && opt_step(5, 2, 1000) && b->opt_values[5] == fov + 2 &&
          (int32_t)GetPrivateProfileIntW(L"settings", L"fov", 0, ini_path) == fov + 2, "the field of view did not change in camera mode\n");
    CHECK(host_command(24, 0, 0, 0) && tail(CAMERA_MODE) == 0, "camera mode did not switch off\n");
    CHECK(b->opt_values[5] == fov + 2 && *(volatile float *)((char *)b + CAMERA_ZOOM) == 0.0f, "out of camera mode the field of view is %d, zoom %.1f\n",
          b->opt_values[5], *(volatile float *)((char *)b + CAMERA_ZOOM));
    CHECK(opt_step(5, 50, 1000) && b->opt_values[5] == 9 && opt_step(5, -50, 1000) && b->opt_values[5] == 1 && opt_step(5, fov - 1, 1000) &&
          b->opt_values[5] == fov, "the field of view does not stop at its ends\n");
    Sleep(1500);
    CHECK(!strcmp(b->active_preset, own) && !strcmp(b->opt_texts[O_PRESET_INDEX], own_text),
          "after camera mode the drone is \"%s\" (menu \"%s\"), want \"%s\" (\"%s\")\n", b->active_preset,
          b->opt_texts[O_PRESET_INDEX], own, own_text);
    /* Off again with no drone out: the next take-off brings the pilot's own back. */
    CHECK(host_command(24, 2, 0, 0), "camera mode did not switch on again\n");
    Sleep(1500);
    b->camera = 0;
    MemoryBarrier();
    CHECK(request(CMD_DESPAWN, 5000) && host_command(24, 0, 0, 0) && request(CMD_SPAWN, 5000), "respawn after camera mode\n");
    b->camera = (int64_t)(uintptr_t)cam;
    Sleep(1500);
    CHECK(!strcmp(b->active_preset, own) && !strcmp(b->opt_texts[O_PRESET_INDEX], own_text),
          "the take-off after camera mode brought \"%s\" (menu \"%s\")\n", b->active_preset, b->opt_texts[O_PRESET_INDEX]);
    /* Picking another quad ends camera mode and stays picked. */
    CHECK(host_command(24, 2, 0, 0), "camera mode did not switch on a third time\n");
    Sleep(1500);
    CHECK(opt_step(O_PRESET_INDEX, 1, 1000), "no quad step in camera mode\n");
    snprintf(own_text, sizeof own_text, "%s", b->opt_texts[O_PRESET_INDEX]);
    Sleep(3000);
    CHECK(tail(CAMERA_MODE) == 0 && strcmp(b->active_preset, "dji-mavic3") && !strcmp(b->opt_texts[O_PRESET_INDEX], own_text),
          "after picking \"%s\" camera mode is %u and the drone \"%s\"\n", own_text, tail(CAMERA_MODE), b->active_preset);
    /* Picking the Mavic turns camera mode on, and leaving the mode brings the last FPV quad back. */
    snprintf(own, sizeof own, "%s", b->active_preset);
    int mavic = 0;
    for (int step = 0; step < 30 && !(mavic = !strcmp(b->opt_texts[O_PRESET_INDEX], "DJI Mavic 3")); step++)
        CHECK(opt_step(O_PRESET_INDEX, 1, 1000), "O_PRESET step did not complete\n");
    CHECK(mavic, "the Mavic is not listed\n");
    Sleep(3000);
    CHECK(tail(CAMERA_MODE) == 1 && !strcmp(b->active_preset, "dji-mavic3"), "picking the Mavic gave camera mode %u and \"%s\"\n",
          tail(CAMERA_MODE), b->active_preset);
    CHECK(b->prop_count == 4 && !b->prop_ducted && b->prop_blades == 2 && fabsf(b->prop_radius - 0.11938f) < 0.0005f,
          "Mavic props count=%u ducted=%u blades=%u radius=%.5f\n", b->prop_count, b->prop_ducted, b->prop_blades, b->prop_radius);
    CHECK(host_command(24, 1, 0, 0), "camera mode did not switch off after the Mavic\n");
    Sleep(1500);
    CHECK(tail(CAMERA_MODE) == 0 && !strcmp(b->active_preset, own) && !strcmp(b->opt_texts[O_PRESET_INDEX], own_text),
          "after the Mavic the drone is \"%s\" (menu \"%s\"), want \"%s\"\n", b->active_preset, b->opt_texts[O_PRESET_INDEX], own);
    CHECK(host_command(28, 0, 2, 5) && tail(REC_KIND) == 2 && tail(REC_INDEX) == 5, "the record switch was not bound\n");
    CHECK(host_command(28, 0, 0, -1) && tail(REC_KIND) == 0, "the record switch was not cleared\n");
    /* The recording settings: kept, and only sensible values. */
    CHECK(tail(REC_OSD) == 1 && tail(REC_HEIGHT) == 1080 && tail(REC_FPS) == 60, "the recording defaults are %u %u %u\n",
          tail(REC_OSD), tail(REC_HEIGHT), tail(REC_FPS));
    CHECK(strstr((char *)b + REC_FOLDER, "\\LeonidaFPV"), "the recording folder is \"%s\"\n", (char *)b + REC_FOLDER);
    CHECK(host_command(32, 0, 0, 0) && tail(REC_OSD) == 0 && host_command(32, 1, 1440, 0) && tail(REC_HEIGHT) == 1440 &&
          host_command(32, 2, 5000, 0) && tail(REC_FPS) == 60 && host_command(32, 9, 1, 0), "a recording setting was not taken\n");
    CHECK(GetPrivateProfileIntW(L"settings", L"record_osd", 9, ini_path) == 0 &&
          GetPrivateProfileIntW(L"settings", L"record_height", 9, ini_path) == 1440, "a recording setting was not saved\n");
    /* No game picture here: it must say so, and leave no file. */
    CHECK(host_command(27, 0, 0, 0), "the record command was not handled\n");
    Sleep(300);
    CHECK(tail(REC_STATE) == 3 && *((char *)b + REC_MESSAGE), "recording without a picture gave state %u\n", tail(REC_STATE));

    /* Let go of the camera the way the mod does (bridge.rs detach_camera): no write after. */
    b->camera = 0;
    MemoryBarrier();
    for (int i = 0; i < 1000 && b->writing; i++) Sleep(1);
    CHECK(!b->writing, "the host stayed inside a camera write for 1 s\n");
    LONG w3 = b->writes;
    float before[64];
    memcpy(before, cam, sizeof before);
    Sleep(200);
    CHECK(b->writes == w3 && memcmp(before, cam, sizeof before) == 0, "the camera was written after it was let go\n");

    /* The aircraft from LarpFPV: each is listed, selectable from the menu, and named to the mod in
     * the props' high bits (31 wing, 30 GT, 27 ERA, 26 with the Nano). Wings run INAV, need wing\
     * beside fpvhost.dll, and must never get the quad's return home. */
    static const struct { const char *name, *id; uint32_t bits, count; } NEW[] = {
        {"itsFPV ERA 5-inch", "itsfpv-era-5", 0x08000000u, 4},
        {"itsFPV ERA 5-inch with Osmo Nano", "itsfpv-era-5-osmo", 0x0C000000u, 4},
        {"TBS Chupito (INAV)", "tbs-chupito", 0x80000000u, 1},
        {"TBS Mojito GT (INAV)", "tbs-mojito-gt", 0xC0000000u, 1}};
    for (int i = 0; i < 4; i++) {
        int listed = 0;
        for (int step = 0; step < 24 && !(listed = !strcmp(b->opt_texts[O_PRESET_INDEX], NEW[i].name)); step++)
            CHECK(opt_step(O_PRESET_INDEX, 1, 1000), "O_PRESET step did not complete\n");
        CHECK(listed, "%s is not listed\n", NEW[i].name);
        Sleep(2500);
        CHECK(!strcmp(b->active_preset, NEW[i].id), "picked %s, flying \"%s\"\n", NEW[i].name, b->active_preset);
        CHECK((b->prop_broken & 0xDC000000u) == NEW[i].bits && b->prop_count == NEW[i].count,
              "%s: props %u, bits %08x\n", NEW[i].name, b->prop_count, b->prop_broken);
        int wing = i >= 2;
        CHECK(tail(WING_MODE) == (uint32_t)wing, "%s: wing mode %u\n", NEW[i].name, tail(WING_MODE));
        if (!wing) continue;
        CHECK(host_command(24, 1, 0, 0), "%s: the mode was not handled\n", NEW[i].name);
        Sleep(300);
        CHECK(tail(WING_MODE) == 2 && tail(CAMERA_MODE) == 0, "%s: Manual gave wing mode %u\n", NEW[i].name, tail(WING_MODE));
        CHECK(host_command(19, 0, 0, 0), "%s: return home was not handled\n", NEW[i].name);
        Sleep(300);
        CHECK(tail(RTH_STATE) == 0 && tail(WING_MODE) == 2, "%s on the ground: return home %u, wing mode %u\n", NEW[i].name,
              tail(RTH_STATE), tail(WING_MODE));
        CHECK(host_command(24, 0, 0, 0), "%s: the mode was not handled\n", NEW[i].name);
    }
    printf("ERA, ERA with Nano, Chupito and Mojito GT: selected, identified, wing modes ok\n");

    /* Switch O_PRESET to DJI Avata 2 while flying so apply_option applies it to the live drone,
     * then verify its native props/duct telemetry and persistence across respawn. */
    int found_avata2 = 0;
    for (int step = 0; step < 30; step++) {
        if (strcmp(b->opt_texts[O_PRESET_INDEX], "DJI Avata 2") == 0) {
            found_avata2 = 1;
            break;
        }
        CHECK(opt_step(O_PRESET_INDEX, 1, 1000), "O_PRESET step did not complete\n");
    }
    CHECK(found_avata2, "DJI Avata 2 preset not listed in O_PRESET\n");
    Sleep(1500);
    CHECK(b->prop_count == 4 && b->prop_ducted == 1 && b->prop_blades == 3 &&
          fabsf(b->prop_radius - 0.0381f) < 0.0005f,
          "Avata 2 props count=%u ducted=%u blades=%u radius=%.5f\n",
          b->prop_count, b->prop_ducted, b->prop_blades, b->prop_radius);
    printf("Avata 2 props: radius=%.4f m, blades=%u, ducted=%u\n", b->prop_radius, b->prop_blades, b->prop_ducted);

    /* Bridge v16 host_cmd toggles wind_enabled (cmd=1) and battery_drain (cmd=2) and returns to prior state. */
    uint32_t wind0 = b->wind_enabled, drain0 = b->battery_drain;
    for (int step = 0; step < 2; step++) {
        b->host_cmd = 1;
        MemoryBarrier();
        LONG w = InterlockedIncrement(&b->host_cmd_seq);
        for (int t = 0; t < 1000 && b->host_cmd_done != w; t += 5) Sleep(5);
        CHECK(b->host_cmd_done == w, "host_cmd 1 (wind toggle) timed out\n");
        if (step == 0) CHECK(b->wind_enabled == !wind0, "wind_enabled did not toggle (%u -> %u)\n", wind0, b->wind_enabled);
    }
    CHECK(b->wind_enabled == wind0, "wind_enabled did not toggle back (%u vs %u)\n", b->wind_enabled, wind0);
    for (int step = 0; step < 2; step++) {
        b->host_cmd = 2;
        MemoryBarrier();
        LONG w = InterlockedIncrement(&b->host_cmd_seq);
        for (int t = 0; t < 1000 && b->host_cmd_done != w; t += 5) Sleep(5);
        CHECK(b->host_cmd_done == w, "host_cmd 2 (battery drain toggle) timed out\n");
        if (step == 0) CHECK(b->battery_drain == !drain0, "battery_drain did not toggle (%u -> %u)\n", drain0, b->battery_drain);
    }
    CHECK(b->battery_drain == drain0, "battery_drain did not toggle back (%u vs %u)\n", b->battery_drain, drain0);

    /* Bridge v18 live Betaflight rates & host_cmd 11 round-trip. */
    for (int t = 0; t < 1500 && !b->rates_valid; t += 20) Sleep(20);
    CHECK(b->rates_valid == 1 && b->bf_max_dps[0] > 50.0f,
          "rates_valid=%d bf_max_dps[0]=%.1f\n", b->rates_valid, b->bf_max_dps[0]);
    int32_t old_rc = b->bf_rc_rate[0];
    int32_t target_rc = old_rc < 240 ? old_rc + 5 : old_rc - 5;
    b->host_cmd_a = 1;
    b->host_cmd_b = 0;
    b->host_cmd_c = target_rc;
    b->host_cmd = 11;
    MemoryBarrier();
    {
        LONG w = InterlockedIncrement(&b->host_cmd_seq);
        for (int t = 0; t < 1500 && b->host_cmd_done != w; t += 5) Sleep(5);
        CHECK(b->host_cmd_done == w, "host_cmd 11 (rates_set) timed out\n");
    }
    CHECK(b->rates_valid == 1 && b->bf_rc_rate[0] == target_rc,
          "bf_rc_rate[0] did not update (%d -> %d, got %d)\n", old_rc, target_rc, b->bf_rc_rate[0]);
    b->host_cmd_a = 1;
    b->host_cmd_b = 0;
    b->host_cmd_c = old_rc;
    b->host_cmd = 11;
    MemoryBarrier();
    {
        LONG w = InterlockedIncrement(&b->host_cmd_seq);
        for (int t = 0; t < 1500 && b->host_cmd_done != w; t += 5) Sleep(5);
        CHECK(b->host_cmd_done == w, "host_cmd 11 (restore rates_set) timed out\n");
    }
    CHECK(b->bf_rc_rate[0] == old_rc, "bf_rc_rate[0] did not restore (%d vs %d)\n", b->bf_rc_rate[0], old_rc);

    /* LED lights: a colour of the pilot's choice, then off. */
    CHECK(host_command(29, 3, 0, 0) && tail(LED_COLOR) == 3, "the LED colour is %u\n", tail(LED_COLOR));
    Sleep(300);
    CHECK(tail(LED_COUNT) >= 1 && tail(LED_COUNT) <= 4, "%u LED lights\n", tail(LED_COUNT));
    CHECK((tail(LED_RGB) & 0xFF0000) == 0 && (tail(LED_RGB) & 0xFFFF) != 0, "cyan gave %06x\n", tail(LED_RGB));
    CHECK(host_command(29, 0, 0, 0), "LEDs off was not handled\n");
    Sleep(300);
    CHECK(tail(LED_COUNT) == 0, "off: still %u lights\n", tail(LED_COUNT));
    CHECK(host_command(29, 1, 0, 0), "Betaflight colours were not handled\n");

    /* A race starts high up with nothing below: the pad holds the drone, also after a restart. */
    *(volatile uint32_t *)((char *)b + RACE_IN) = 3;
    b->spawn[2] = 500.0f;
    b->ground = 499.98f;
    CHECK(request(CMD_SPAWN, 10000) && b->state == STATE_FLYING, "the race's drone did not spawn: %s\n", b->message);
    Sleep(1500);
    CHECK(tail(RACE_PAD) == 1 && fabsf(b->position[2] - 500.0f) < 0.3f, "on the race's pad: %u, height %.2f\n", tail(RACE_PAD), b->position[2]);
    b->host_cmd_f[0] = b->spawn[0] + 40.0f;
    b->host_cmd_f[1] = b->spawn[1];
    b->host_cmd_f[2] = 520.0f;
    b->host_cmd_f[3] = 1.0f;
    CHECK(host_command(30, 0, 0, 0), "the race's restart was not handled\n");
    Sleep(1500);
    CHECK(tail(RACE_PAD) == 1 && fabsf(b->position[2] - 520.0f) < 0.3f && fabsf(b->position[0] - b->spawn[0] - 40.0f) < 0.3f,
          "after the restart: pad %u, at %.2f, %.2f\n", tail(RACE_PAD), b->position[0], b->position[2]);
    CHECK((int32_t)tail(RACE_STATE) == -1, "a race state with no race: %d\n", (int32_t)tail(RACE_STATE));
    *(volatile uint32_t *)((char *)b + RACE_IN) = 0;
    Sleep(300);
    CHECK(tail(RACE_PAD) == 0, "the pad stayed after the race\n");
    printf("LED lights and the race's pad ok\n");

    CHECK(request(CMD_DESPAWN, 5000), "the removal was not handled within 5 s\n");
    CHECK(b->state == STATE_READY, "state %ld after removal, want %d (ready)\n", b->state, STATE_READY);

    beating = 0;
    WaitForSingleObject(beat, 1000);

    static char log_buf[65536];
    CHECK(read_file_text(log_path, log_buf, sizeof log_buf), "could not read fpvhost.log\n");
    CHECK(strstr(log_buf, "preset: DJI Avata 2") != NULL,
          "fpvhost.log did not list preset: DJI Avata 2\n");
    CHECK(strstr(log_buf, "settings window: libfpv's own (F11)") != NULL,
          "fpvhost.log did not log active settings key (F11)\n");
    CHECK(strstr(log_buf, "custom rates: applied 4 line(s) from custom_rates.txt") != NULL,
          "fpvhost.log did not log custom_rates.txt application\n");

    printf("PASS (%d checks)\n", g_checks_passed);
    return 0;
}
