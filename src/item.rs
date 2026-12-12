//! Requests explicit item actions on the client UI thread.
use crate::{status, ApiHeader, Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItemApiV1 {
    pub header: ApiHeader,
    pub pickup: Option<unsafe extern "C" fn(u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Item(pub(crate) &'static ItemApiV1);

impl Item {
    pub fn pickup_supported(self) -> bool {
        self.0.pickup.is_some()
    }

    /// Requests pickup of a ground item through the client. Dispatch does not
    /// guarantee that the item existed, was reachable, or entered inventory.
    /// Call on the SDK UI thread with a current map-mode token.
    pub fn pickup(self, mode: u32, item: u32) -> Result<bool, Error> {
        status::outcome(unsafe { self.0.pickup.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, item) })
    }
}
