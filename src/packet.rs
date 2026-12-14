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
        Option<unsafe extern "C" fn(u32, u32, u32, u32, *mut PacketReportV1) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Packet(pub(crate) &'static PacketApiV1);

impl Packet {
    pub fn send_experimental_supported(self) -> bool {
        self.0.send_experimental.is_some()
    }

    /// Experiment, not a stable contract. Sends packet `id` (0x0C3F only) whose
    /// four bytes after the id are `data` (little endian) and whose last wire
    /// byte is `marker`, through the client's own send layer. Call on the SDK UI
    /// thread with a current map-mode token. `Ok((false, _))` means the client
    /// was not ready; the report is filled whenever the call reached the layer.
    pub fn send_experimental(
        self,
        mode: u32,
        id: u16,
        data: [u8; 4],
        marker: u8,
    ) -> Result<(bool, PacketReportV1), Error> {
        let call = self
            .0
            .send_experimental
            .ok_or(Error(status::UNKNOWN_SERVICE))?;
        let mut report = PacketReportV1::default();
        let sent = status::outcome(unsafe {
            call(
                mode,
                id.into(),
                u32::from_le_bytes(data),
                marker.into(),
                &mut report,
            )
        })?;
        Ok((sent, report))
    }
}
