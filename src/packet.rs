//! Experimental: asks the client's own send layer to send one packet.
use crate::{status, ApiHeader, Error, Status};

/// What the experiment saw of the client's send layer, filled whenever the call
/// got as far as looking at it, also when it refused.
///
/// `state_before` and `state_after` are the eight bytes of connection state the
/// send layer rewrites on every send. `vtable` is the first dword of the
/// connection object and `prologues` the first eight bytes of the length, XOR
/// and send functions, in that order; all zero when unreadable. `table_length`
/// is what the length table gave for 0x0C3F, 0 when it was not asked.
/// `guard` is the first check that failed (`GUARD_*`), 0 when none did.
/// `marker_ignored` is 1 when the table gave seven bytes, so the client adds the
/// last byte itself and the caller's marker was not sent.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PacketReportV1 {
    pub state_before: [u8; 8],
    pub state_after: [u8; 8],
    pub vtable: u32,
    pub table_length: u32,
    pub prologues: [[u8; 8]; 3],
    pub guard: u32,
    pub marker_ignored: u32,
}

pub const GUARD_NONE: u32 = 0;
pub const GUARD_VTABLE: u32 = 1;
pub const GUARD_LENGTH_PROLOGUE: u32 = 2;
pub const GUARD_XOR_PROLOGUE: u32 = 3;
pub const GUARD_SEND_PROLOGUE: u32 = 4;
pub const GUARD_TABLE_LENGTH: u32 = 5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PacketApiV1 {
    pub header: ApiHeader,
    pub send_experimental:
        Option<unsafe extern "C" fn(u32, *const u8, u32, *mut PacketReportV1) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Packet(pub(crate) &'static PacketApiV1);

impl Packet {
    pub fn send_experimental_supported(self) -> bool {
        self.0.send_experimental.is_some()
    }

    /// Experiment, not a stable contract. Sends the eight wire bytes of packet
    /// 0x0C3F, id first and the byte the client normally adds last, through the
    /// client's own send layer. Call on the SDK UI thread with a current
    /// map-mode token. `Ok(false)` means the client was not ready. The report is
    /// returned with every outcome and holds whatever the call had read when it
    /// stopped.
    pub fn send_experimental(
        self,
        mode: u32,
        packet: &[u8],
    ) -> (Result<bool, Error>, PacketReportV1) {
        let mut report = PacketReportV1::default();
        let Some(call) = self.0.send_experimental else {
            return (Err(Error(status::UNKNOWN_SERVICE)), report);
        };
        let Ok(length) = u32::try_from(packet.len()) else {
            return (Err(Error(status::INVALID_ARGUMENT)), report);
        };
        let sent = status::outcome(unsafe { call(mode, packet.as_ptr(), length, &mut report) });
        (sent, report)
    }
}
