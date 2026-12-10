//! Requests a client-native movement on the owning UI thread.
use crate::{status, ApiHeader, Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MovementApiV1 {
    pub header: ApiHeader,
    pub request: Option<unsafe extern "C" fn(u32, u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Movement(pub(crate) &'static MovementApiV1);

impl Movement {
    /// A successful request means dispatch, not confirmed arrival at the cell.
    /// Call on the SDK's UI thread with a current map-mode token.
    pub fn request(self, mode: u32, x: u32, y: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.request.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, x, y)
        })
    }
}
