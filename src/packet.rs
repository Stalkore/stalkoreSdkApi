//! Experimental: asks the client's own send layer to send one packet.
use crate::{status, ApiHeader, Error, Status};

/// The eight bytes of connection state the client's send layer rewrites on every
/// send, read just before and just after the call.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PacketReportV1 {
    pub state_before: [u8; 8],
    pub state_after: [u8; 8],
}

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
    /// map-mode token. `Ok((false, _))` means the client was not ready; the
    /// report is filled whenever the call reached the layer.
    pub fn send_experimental(
        self,
        mode: u32,
        packet: &[u8],
    ) -> Result<(bool, PacketReportV1), Error> {
        let call = self
            .0
            .send_experimental
            .ok_or(Error(status::UNKNOWN_SERVICE))?;
        let length = u32::try_from(packet.len()).map_err(|_| Error(status::INVALID_ARGUMENT))?;
        let mut report = PacketReportV1::default();
        let sent = status::outcome(unsafe { call(mode, packet.as_ptr(), length, &mut report) })?;
        Ok((sent, report))
    }
}
