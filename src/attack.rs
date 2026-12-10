//! Requests an explicit client-native attack on the owning UI thread.
use crate::{status, ApiHeader, Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AttackApiV1 {
    pub header: ApiHeader,
    pub request: Option<unsafe extern "C" fn(u32, u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Attack(pub(crate) &'static AttackApiV1);

impl Attack {
    /// Dispatches one attack or requests continuous attack. This does not
    /// confirm that the target exists, the attack landed, or the server accepted it.
    /// Call on the SDK UI thread with the current map-mode token.
    pub fn request(self, mode: u32, target: u32, repeat: bool) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.request.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, target, u32::from(repeat))
        })
    }
}
