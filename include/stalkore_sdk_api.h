#ifndef STALKORE_SDK_API_H
#define STALKORE_SDK_API_H
#include <stdint.h>
#if defined(_MSC_VER)
#define STALKORE_CALL __cdecl
#else
#define STALKORE_CALL
#endif
#ifdef __cplusplus
extern "C" {
#endif

/* All pointers are process-local. Never serialize tables, callbacks or handles. */
typedef int32_t StalkoreStatus;
enum {
    STALKORE_ABI_V1 = 1, STALKORE_CLIENT_SERVICE = 1, STALKORE_SCHEDULER_SERVICE = 2,
    STALKORE_PRESENTATION_SERVICE = 3,
    STALKORE_FRAME_PACING_SERVICE = 4,
    STALKORE_PROCESS_MEMORY_SERVICE = 5,
    STALKORE_RENDER_LIFECYCLE_SERVICE = 6, STALKORE_PRELOGIN_SERVICE = 7,
    STALKORE_MOVEMENT_SERVICE = 8, STALKORE_ATTACK_SERVICE = 9, STALKORE_SKILL_SERVICE = 10,
    STALKORE_NPC_SERVICE = 11, STALKORE_ITEM_SERVICE = 12, STALKORE_PACKET_SERVICE = 13,
    STALKORE_OK = 0, STALKORE_NOT_READY = 1, STALKORE_UNSUPPORTED_CLIENT = 2,
    STALKORE_INVALID_ARGUMENT = 3, STALKORE_WRONG_THREAD = 4, STALKORE_STALE_HANDLE = 5,
    STALKORE_INCOMPATIBLE_CLIENT = 6, STALKORE_INTERNAL_ERROR = 7,
    STALKORE_SDK_UNAVAILABLE = 8, STALKORE_UNSUPPORTED_VERSION = 9,
    STALKORE_UNKNOWN_SERVICE = 10, STALKORE_BUSY = 11,
    STALKORE_CHARACTER_EMPTY = 20, STALKORE_CHARACTER_DELETING = 21,
    STALKORE_CHARACTER_METHOD = 22, STALKORE_CHARACTER_DISPATCH = 23
};
#define STALKORE_CAP_LOGIN UINT64_C(1)
#define STALKORE_CAP_CHARACTER UINT64_C(2)
#define STALKORE_CAP_PIN UINT64_C(4)
enum {
    STALKORE_MODE_NONE = 0, STALKORE_MODE_LOGIN = 1, STALKORE_MODE_MAP = 2, STALKORE_MODE_OTHER = 3,
    STALKORE_PHASE_UNKNOWN = 0, STALKORE_PHASE_ACCOUNT_PROMPT = 1,
    STALKORE_PHASE_ACCOUNT_SELECTION = 2, STALKORE_PHASE_CREDENTIALS = 3,
    STALKORE_PHASE_AUTHENTICATING = 4, STALKORE_PHASE_SERVERS = 5,
    STALKORE_PHASE_CHARACTERS = 6, STALKORE_PHASE_MAP = 7,
    STALKORE_PHASE_LICENSE = 8, STALKORE_PHASE_REGION = 9,
    STALKORE_FLAG_LOGIN_READY = 1, STALKORE_FLAG_SERVER_COUNT = 2,
    STALKORE_FLAG_SSO_IDLE = 4, STALKORE_FLAG_MODAL = 8,
    STALKORE_FLAG_MAP_DISCONNECTED = 16, STALKORE_FLAG_PIN_PRESENT = 32,
    STALKORE_FLAG_PIN_READY = 64, STALKORE_FLAG_LOGIN_STAGE_VALID = 128,
    STALKORE_DIALOG_NONE = 0, STALKORE_DIALOG_DISCONNECTED = 1,
    STALKORE_DIALOG_CONNECTION_FAILURE = 2, STALKORE_DIALOG_MESSAGE_BOX = 3,
    STALKORE_PIN_CONFIRM = 10,
    STALKORE_EVENT_READY = 1, STALKORE_EVENT_TICK = 2,
    STALKORE_EVENT_STOPPED = 3, STALKORE_EVENT_FAILED = 4
};
typedef struct { uint32_t size, version; } StalkoreApiHeader;
typedef struct {
    StalkoreApiHeader header;
    uint64_t capabilities;
    uint32_t account_name_capacity, reserved;
} StalkoreClientInfoV1;
typedef struct {
    StalkoreApiHeader header;
    uint32_t mode, mode_token, phase, progress_revision, flags;
    int32_t server_count;
    uint32_t dialog_token, dialog_kind;
} StalkoreClientSnapshotV1;
/* Bytes are borrowed only until request_login returns; no trailing NUL. */
typedef struct { const uint8_t *data; uint32_t len; } StalkoreBytesV1;
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *probe)(StalkoreClientInfoV1 *);
    StalkoreStatus (STALKORE_CALL *snapshot)(StalkoreClientSnapshotV1 *);
    StalkoreStatus (STALKORE_CALL *open_account_selection)(uint32_t mode);
    StalkoreStatus (STALKORE_CALL *select_account)(uint32_t mode);
    StalkoreStatus (STALKORE_CALL *request_login)(uint32_t mode, StalkoreBytesV1 user, StalkoreBytesV1 password);
    StalkoreStatus (STALKORE_CALL *select_server)(uint32_t mode, uint32_t index);
    StalkoreStatus (STALKORE_CALL *select_character)(uint32_t mode, uint32_t slot);
    StalkoreStatus (STALKORE_CALL *pin_ready)(uint32_t mode, uint32_t input_count);
    StalkoreStatus (STALKORE_CALL *pin_key)(uint32_t mode, uint32_t digit_or_confirm, uint32_t input_count);
    StalkoreStatus (STALKORE_CALL *acknowledge_dialog)(uint32_t dialog, uint32_t connection_failed);
    StalkoreStatus (STALKORE_CALL *return_to_login)(uint32_t mode);
} StalkoreClientApiV1;
/* UI-thread only; success means dispatch, not confirmed arrival. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *request)(uint32_t mode, uint32_t x, uint32_t y);
} StalkoreMovementApiV1;
/* Dispatch only; repeat is 0 for one attack or 1 for continuous attack.
   Requires the SDK UI thread and a current map-mode token. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *request)(uint32_t mode, uint32_t target, uint32_t repeat);
} StalkoreAttackApiV1;
/* UI-thread dispatch only; requests do not guarantee a performed skill. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *target)(uint32_t mode, uint32_t skill, uint32_t level, uint32_t target);
    StalkoreStatus (STALKORE_CALL *ground)(uint32_t mode, uint32_t skill, uint32_t level, uint32_t x, uint32_t y);
} StalkoreSkillApiV1;
/* Callbacks are optional and require the UI thread and current map token. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *contact)(uint32_t mode, uint32_t id, uint32_t sprite);
    StalkoreStatus (STALKORE_CALL *advance)(uint32_t mode, uint32_t id);
    StalkoreStatus (STALKORE_CALL *choose)(uint32_t mode, uint32_t id, uint32_t selection);
    StalkoreStatus (STALKORE_CALL *close)(uint32_t mode, uint32_t id);
    StalkoreStatus (STALKORE_CALL *number)(uint32_t mode, uint32_t id, uint32_t number);
} StalkoreNpcApiV1;
/* UI-thread dispatch only; no call guarantees the game state changed. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *pickup)(uint32_t mode, uint32_t item);
    StalkoreStatus (STALKORE_CALL *equip)(uint32_t mode, uint32_t index, uint32_t location);
    StalkoreStatus (STALKORE_CALL *unequip)(uint32_t mode, uint32_t slot);
    StalkoreStatus (STALKORE_CALL *use_item)(uint32_t mode, uint32_t index);
} StalkoreItemApiV1;
/* Experimental: what the call saw of the send layer, filled also when it refused.
 * state_before/state_after: the eight bytes of connection state read around the
 * send. vtable: first dword of the connection object. prologues: first eight
 * bytes of the length, XOR and send functions (zero when unreadable).
 * table_length: what the length table gave for 0x0C3F (0 when not asked).
 * guard: first check that failed, 0 when none did. marker_ignored: 1 when the
 * table gave seven bytes and the caller's last byte was not sent. */
typedef struct {
    uint8_t state_before[8];
    uint8_t state_after[8];
    uint32_t vtable;
    uint32_t table_length;
    uint8_t prologues[3][8];
    uint32_t guard;
    uint32_t marker_ignored;
} StalkorePacketReportV1;
#define STALKORE_PACKET_GUARD_NONE 0
#define STALKORE_PACKET_GUARD_VTABLE 1
#define STALKORE_PACKET_GUARD_LENGTH_PROLOGUE 2
#define STALKORE_PACKET_GUARD_XOR_PROLOGUE 3
#define STALKORE_PACKET_GUARD_SEND_PROLOGUE 4
#define STALKORE_PACKET_GUARD_TABLE_LENGTH 5
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *send_experimental)(uint32_t mode, const uint8_t *packet,
                                                      uint32_t length, StalkorePacketReportV1 *report);
} StalkorePacketApiV1;
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *confirm_license)(uint32_t mode);
    StalkoreStatus (STALKORE_CALL *select_region)(uint32_t mode, uint32_t region);
} StalkorePreloginApiV1;
typedef struct {
    StalkoreApiHeader header;
    uint32_t kind;
    StalkoreStatus status;
    uint32_t subscription, thread_id;
} StalkoreTickEventV1;
typedef StalkoreStatus (STALKORE_CALL *StalkoreTickCallbackV1)(void *context, const StalkoreTickEventV1 *event);
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *subscribe)(StalkoreTickCallbackV1 callback, void *context, uint32_t interval_ms, uint32_t *subscription);
    StalkoreStatus (STALKORE_CALL *unsubscribe)(uint32_t subscription);
} StalkoreSchedulerApiV1;

enum { STALKORE_CAP_WINDOW_VISIBILITY = 1 };
typedef struct {
    StalkoreApiHeader header;
    uint32_t capabilities, visible;
} StalkorePresentationSnapshotV1;

/* Run on the SDK UI thread. Hiding alone implies no resource reduction. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *snapshot)(StalkorePresentationSnapshotV1 *);
    StalkoreStatus (STALKORE_CALL *set_visible)(uint32_t visible);
} StalkorePresentationApiV1;

enum { STALKORE_CAP_FRAME_RATE_LIMIT = 1, STALKORE_FLAG_FRAME_OBSERVER_ATTACHED = 1 };
typedef struct {
    StalkoreApiHeader header;
    uint32_t capabilities, minimum_fps, maximum_fps, target_fps;
    uint32_t observed_millifps, observed_window_milliseconds, frame_count, flags;
} StalkoreFramePacingSnapshotV1;

/* UI-thread requests. Native frame-end waits can delay logic on that thread. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *snapshot)(StalkoreFramePacingSnapshotV1 *);
    StalkoreStatus (STALKORE_CALL *set_limit)(uint32_t fps);
} StalkoreFramePacingApiV1;

enum {
    STALKORE_CAP_RESIDENCY_RECLAIM = 1,
    STALKORE_FLAG_CONTEXT_READY = 1,
    STALKORE_FLAG_WINDOW_HIDDEN = 2
};
typedef struct {
    uint64_t private_bytes, working_set_bytes, page_fault_count;
} StalkoreMemoryCountersV1;
typedef struct {
    StalkoreApiHeader header;
    uint32_t capabilities, flags, context_token, reserved;
    StalkoreMemoryCountersV1 counters;
} StalkoreProcessMemorySnapshotV1;
typedef struct {
    StalkoreApiHeader header;
    uint64_t elapsed_microseconds;
    StalkoreMemoryCountersV1 before, after;
} StalkoreResidencyReclaimResultV1;

/* Both calls require SDK READY/TICK on the owning UI thread. Tokens are opaque.
   Reclaim requires a matching nonzero token and a ready, hidden context. Each
   call makes one paging request; it does not release assets or private commit. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *snapshot)(StalkoreProcessMemorySnapshotV1 *);
    StalkoreStatus (STALKORE_CALL *reclaim_residency)(uint32_t context_token, StalkoreResidencyReclaimResultV1 *);
} StalkoreProcessMemoryApiV1;

enum {
    STALKORE_CAP_RENDER_SUSPENSION = 1,
    STALKORE_OPTION_RELEASE_ATLAS_SPARES = 1,
    STALKORE_MODE_RENDERING = 0,
    STALKORE_MODE_SUSPENDED = 1,
    STALKORE_RENDER_PHASE_RENDERING = 0,
    STALKORE_RENDER_PHASE_SUSPENDED = 1,
    STALKORE_RENDER_PHASE_RESTORING = 2,
    STALKORE_RENDER_PHASE_FAILED = 3,
    STALKORE_RENDER_FLAG_MAP_READY = 1,
    STALKORE_RENDER_FLAG_SUPPRESSED = 2,
    STALKORE_RENDER_FLAG_REBUILD_READY = 4,
    STALKORE_RENDER_FLAG_RESOURCE_RELEASE_REQUESTED = 8
};
typedef struct {
    StalkoreApiHeader header;
    uint32_t capabilities, phase, flags, reserved;
    uint64_t scene_generation, suppressed_frames, forwarded_frames;
    uint32_t released_spares, reserved_tail;
} StalkoreRenderLifecycleSnapshotV1;

/* UI-thread requests. The provider keeps logic alive, suppresses visual
   submission while suspended and reports rebuild readiness before a show. */
typedef struct {
    StalkoreApiHeader header;
    StalkoreStatus (STALKORE_CALL *snapshot)(StalkoreRenderLifecycleSnapshotV1 *);
    StalkoreStatus (STALKORE_CALL *set_mode)(uint32_t mode, uint32_t options);
} StalkoreRenderLifecycleApiV1;
typedef StalkoreStatus (STALKORE_CALL *StalkoreQueryInterfaceV1)(uint32_t service, uint32_t version, const StalkoreApiHeader **output);
StalkoreStatus STALKORE_CALL StalkoreSdkQueryInterfaceV1(uint32_t service, uint32_t version, const StalkoreApiHeader **output);
#ifdef __cplusplus
}
#endif
#endif
