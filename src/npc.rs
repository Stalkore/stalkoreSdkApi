//! Explicit NPC interactions on the client UI thread.
use crate::{ApiHeader, Error, Status, status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NpcApiV1 {
    pub header: ApiHeader,
    pub contact: Option<unsafe extern "C" fn(u32, u32, u32) -> Status>,
    pub advance: Option<unsafe extern "C" fn(u32, u32) -> Status>,
    pub choose: Option<unsafe extern "C" fn(u32, u32, u32) -> Status>,
    pub close: Option<unsafe extern "C" fn(u32, u32) -> Status>,
    pub number: Option<unsafe extern "C" fn(u32, u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Npc(pub(crate) &'static NpcApiV1);

impl Npc {
    pub fn contact_supported(self) -> bool {
        self.0.contact.is_some()
    }
    /// Dispatch does not guarantee the NPC accepted or opened the dialogue.
    pub fn contact(self, mode: u32, id: u32, sprite: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.contact.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, id, sprite)
        })
    }
    pub fn advance_supported(self) -> bool {
        self.0.advance.is_some()
    }
    /// Requests the next page of a matching dialogue; it does not confirm a reply.
    pub fn advance(self, mode: u32, id: u32) -> Result<bool, Error> {
        status::outcome(unsafe { self.0.advance.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, id) })
    }
    pub fn close_supported(self) -> bool {
        self.0.close.is_some()
    }
    /// Requests closing a matching dialogue when the client permits it.
    pub fn close(self, mode: u32, id: u32) -> Result<bool, Error> {
        status::outcome(unsafe { self.0.close.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, id) })
    }
    pub fn choose_supported(self) -> bool {
        self.0.choose.is_some()
    }
    /// Requests an existing dialogue option; it does not confirm server acceptance.
    pub fn choose(self, mode: u32, id: u32, response: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.choose.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, id, response)
        })
    }
    /// A missing callback means the provider does not support dialogue replies.
    pub fn replies_supported(self) -> bool {
        self.0.advance.is_some()
            && self.0.choose.is_some()
            && self.0.close.is_some()
            && self.0.number.is_some()
    }
}
