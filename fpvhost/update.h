/* Is there a newer LeonidaFPV? Asks GitHub for the latest release, once a session when the menu
 * first opens, and again from ABOUT. It only looks: the DLLs are in use while the game runs, so the
 * player gets the new Setup from the release page. Included by fpvhost.c. */
#include <winhttp.h>

enum { UPDATE_UNASKED, UPDATE_ASKING, UPDATE_LATEST, UPDATE_FAILED }; /* above these: the newer version, packed */

/* "v1.2.3" or "1.2.3" as 0x010203, or 0. */
static uint32_t version_pack(const char *s) {
    unsigned a = 0, b = 0, c = 0;
    if (*s == 'v' || *s == 'V') s++;
    if (sscanf(s, "%3u.%3u.%3u", &a, &b, &c) != 3 || a > 255 || b > 255 || c > 255) return 0;
    return a << 16 | b << 8 | c;
}

/* What the menu is told, from GitHub's answer. */
static uint32_t update_verdict(const char *json, const char *own) {
    const char *tag = strstr(json, "\"tag_name\"");
    if (tag) tag = strchr(tag + 10, ':');
    if (tag) tag = strchr(tag, '"');
    uint32_t latest = tag ? version_pack(tag + 1) : 0;
    if (latest < 0x100) return UPDATE_FAILED; /* no version, or one that looks like a state */
    return latest > version_pack(own) ? latest : UPDATE_LATEST;
}

static uint32_t update_ask(void) {
    static char body[65536];
    DWORD size = 0, got = 0, status = 0, len = sizeof status;
    uint32_t verdict = UPDATE_FAILED;
    HINTERNET net = WinHttpOpen(L"LeonidaFPV", WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, NULL, NULL, 0);
    HINTERNET to = net ? WinHttpConnect(net, L"api.github.com", INTERNET_DEFAULT_HTTPS_PORT, 0) : NULL;
    HINTERNET ask = to ? WinHttpOpenRequest(to, L"GET", L"/repos/0x-denzel/LeonidaFPV/releases/latest", NULL, NULL, NULL,
                                            WINHTTP_FLAG_SECURE) : NULL;
    if (net) WinHttpSetTimeouts(net, 5000, 5000, 5000, 5000);
    if (ask) WinHttpSetTimeouts(ask, 5000, 5000, 5000, 5000);
    if (ask && WinHttpSendRequest(ask, L"Accept: application/vnd.github+json", (DWORD)-1, NULL, 0, 0, 0) &&
        WinHttpReceiveResponse(ask, NULL) &&
        WinHttpQueryHeaders(ask, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, NULL, &status, &len, NULL) && status == 200) {
        while (size < sizeof body - 1 && WinHttpReadData(ask, body + size, (DWORD)sizeof body - 1 - size, &got) && got) size += got;
        body[size] = 0;
        verdict = update_verdict(body, FPVHOST_VERSION);
    }
    if (ask) WinHttpCloseHandle(ask);
    if (to) WinHttpCloseHandle(to);
    if (net) WinHttpCloseHandle(net);
    logf_("update check: http %lu, %s 0x%06x", status, verdict > UPDATE_FAILED ? "newer" : "state", verdict);
    return verdict;
}

static DWORD WINAPI update_thread(void *unused) {
    (void)unused;
    uint32_t verdict = update_ask();
    InterlockedExchange((volatile LONG *)&g_bridge.update_state, (LONG)verdict);
    return 0;
}

static void update_check(void) {
    if (g_bridge.update_state == UPDATE_ASKING) return;
    InterlockedExchange((volatile LONG *)&g_bridge.update_state, UPDATE_ASKING);
    HANDLE t = CreateThread(NULL, 0, update_thread, NULL, 0, NULL);
    if (t) CloseHandle(t);
    else g_bridge.update_state = UPDATE_FAILED;
}

/* The menu is open: the first time, look. */
static void update_menu_seen(void) {
    static int seen;
    if (!seen) update_check();
    seen = 1;
}
