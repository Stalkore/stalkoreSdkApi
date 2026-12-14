# Client service

[Documentation](README.md) · [ABI](abi.md)

`probe` reports capabilities and the account-name capacity including its NUL
terminator. No supported capability means the caller must stop automation.
Snapshot/action access becomes ready only after the SDK validates its adapter
and installs the owning-thread dispatcher. No client memory addresses or native
message IDs are exposed by this API.

`ClientSnapshotV1` describes mode, normalized phase, progress revision, flags,
server count and a classified dialog. Tokens identify the observed mode/dialog
and expire when the SDK observes their replacement. Revisions change on native
phase progress even when several native stages normalize to the same logical
authentication phase. Revisions are wrapping change markers, not timestamps.
Consumers compare them for equality rather than ordering.

| Field/flag | Meaning |
| --- | --- |
| `mode` | None, login, map or another mode |
| `phase` | Logical account prompt, account selection, credentials, authentication, servers, characters or map |
| `LOGIN_STAGE_VALID` | A login stage was readable; unknown logical phase can still be valid progress |
| `LOGIN_READY` | Current login object and native method guards match |
| `SERVER_COUNT` | `server_count` was read; consumers must still validate index bounds |
| `SSO_IDLE` | No outstanding native SSO request; required before retry/reset |
| `MODAL` | A native modal window is present |
| `MAP_DISCONNECTED` | Connection state confirms a closed map connection |
| `PIN_PRESENT` / `PIN_READY` | Existing PIN UI present / eligible for empty four-digit entry |
| `dialog_kind` | Known disconnect, connection-failure, or generic message box |

Actions open/select the account, request native login, select a server/character,
enter a logical PIN key, acknowledge a classified dialog or return a stalled
login to its native start. They request the client's existing flow rather than
constructing a second authentication connection. Server and character indices
are zero-based. Character selection checks an occupied, non-deleting record.

An optional prelogin service confirms a previously accepted license and selects
an explicitly configured zero-based region using a fresh mode token. It uses the
same UI-thread and lifetime rules as the client service. Providers may reject
unsupported regions or clients. Callers retain responsibility for the user's
prior acceptance; the service does not indicate that terms were reviewed.

`pin_ready(mode, count)` and `pin_key(mode, key, count)` validate the existing PIN
dialog, expected input count and enabled controls. Digits are 0–9; key 10 means
confirm and requires count 4. The adapter handles randomized keypad layout.
Plugins own attempt limits: a partially entered PIN must not be submitted again
automatically. PIN creation, change and edit flows are outside this contract.

`acknowledge_dialog(token, connection_failed)` requires a fresh classified token.
The context boolean is encoded as 0/1 on the C boundary. A generic connection
failure notice is recoverable only in a failed login/connection context; normal
map notices must remain open. A generic message-box classification identifies
a verified native window without interpreting its text; consumers decide
whether to close it. Providers must revalidate its identity before acting.
Acknowledgment and return-to-login can retire
windows and modes. Login policy, retry budgets and delays remain in consumers.
## Native movement

The separate versioned movement service accepts a current map-mode token and
cell coordinates on the SDK UI thread. A successful result reports dispatch,
not server acceptance or arrival. Unsupported clients and stale tokens fail
explicitly; callers must observe the game state to confirm the result.

## Native item pickup

The item service requests pickup of a ground-item identity through the client
on the owning UI thread using the current map-mode token. Acceptance means only
that dispatch occurred: the item may have disappeared, be out of range, or be
rejected by the server. Clients without the operation report it as unsupported.

## Native equip, take off and use

The item service also wears an inventory item at a position mask, takes off the
item in an equipment slot (0 to 9, 15 for ammunition) and uses an inventory item
on the character itself. Each call is dispatch only. The client drops, without
an error, a request made less than two seconds after the previous equip or take
off, while a menu or trade window is open and while the character is dead; an
item that is damaged, on barter or bound on equip is also refused or opens a
confirmation window. Callers space requests and observe the game state. These
three operations have not been validated in a live session.

## Packet service

Service 13 holds `send_experimental(mode, packet, length, report)`, which asks
the client's own send layer to send one packet. The function keeps its name so
the table layout does not change; the SDK offers it as the `packet.send`
capability. `packet` is the id (u16 little endian) and the payload **without**
the client's trailing byte, `length` is the client's length-table size for that
id, and the layer appends the trailer itself. The adapter keeps a list of the
ids it accepts and refuses any other. Validated live on 2026-12-14 for 0x0C3F:
the table gives seven bytes, the layer adds the eighth, the server answered.

It reports the eight bytes of send-layer state before and after the call. The
report also carries what the call saw of the layer, and is filled when the call
refuses too: the connection object's first dword, the first eight bytes of the
length, XOR and send functions (zero when unreadable), what the length table
gave for the packet and the first check that failed (`guard`, 0 when none did).
`marker_ignored` is always 0 now; it stays for the layout.

## Native attacks and skills

The versioned attack and skill services accept an opaque current map-mode token
on the owning UI thread. Attack requests specify a target and single or repeat
mode. Skill requests specify either a target or a ground cell. A successful
return confirms dispatch only; the client or server may decline the action.
Providers must reject stale sessions, invalid arguments and unsupported forms.
Ground skills requiring text or path metadata require separate support. A ROza
attack was observed in a live session; skills still require live validation.

## Native NPC interactions

The NPC service has a typed contact operation and optional dialogue-reply
callbacks. A consumer must check whether a reply callback is supported before
requesting it. Contact takes a current map token, an NPC ID and its observed
sprite. Successful dispatch does not confirm that a dialogue opened.
The ROza provider also supports advancing or closing the matching native text
window and selecting an existing entry in the observed choice-window class.
It rejects stale tokens, other NPCs, unexpected windows and unsupported
responses. Menu cancellation, numbers and text input are not yet supported.
ROza contact, text advancement and one menu choice were observed in a live
session. Other dialogue forms and edge cases still require live validation. A
queued or dispatched request does not guarantee that the client or server
accepted it.
