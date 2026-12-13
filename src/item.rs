//! Requests explicit item actions on the client UI thread.
use crate::{status, ApiHeader, Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ItemApiV1 {
    pub header: ApiHeader,
    pub pickup: Option<unsafe extern "C" fn(u32, u32) -> Status>,
    pub equip: Option<unsafe extern "C" fn(u32, u32, u32) -> Status>,
    pub unequip: Option<unsafe extern "C" fn(u32, u32) -> Status>,
    pub use_item: Option<unsafe extern "C" fn(u32, u32) -> Status>,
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

    pub fn equip_supported(self) -> bool {
        self.0.equip.is_some()
    }

    /// Requests wearing the inventory item `index` at the position mask
    /// `location`. The client drops a request made less than two seconds after
    /// the previous equip or take-off, while a menu or trade window is open or
    /// while dead; dispatch does not confirm that the item was worn.
    pub fn equip(self, mode: u32, index: u32, location: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.equip.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, index, location)
        })
    }

    pub fn unequip_supported(self) -> bool {
        self.0.unequip.is_some()
    }

    /// Requests taking off the item worn in equipment slot `slot` (0 to 9, or
    /// 15 for ammunition). The same client-side drops as `equip` apply.
    pub fn unequip(self, mode: u32, slot: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.unequip.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, slot)
        })
    }

    pub fn use_item_supported(self) -> bool {
        self.0.use_item.is_some()
    }

    /// Requests using the inventory item `index` on the character itself.
    /// Dispatch does not confirm that the item was consumed.
    pub fn use_item(self, mode: u32, index: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.use_item.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, index)
        })
    }
}
