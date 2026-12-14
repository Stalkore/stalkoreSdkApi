//! Public, versioned C contracts and Rust bindings for SDK-owned client services.
//! This crate contains no client addresses, profiles, hooks or login policy.
mod api;
pub mod attack;
pub mod autohunt;
pub mod client;
pub mod frame_pacing;
pub mod item;
pub mod movement;
pub mod npc;
pub mod packet;
pub mod prelogin;
pub mod presentation;
pub mod process_memory;
pub mod render_lifecycle;
pub mod scheduler;
pub mod skill;
pub mod status;
pub use api::SdkApi;
pub use status::{Error, Status};

pub const ABI_VERSION: u32 = 1;
pub const CLIENT_SERVICE: u32 = 1;
pub const SCHEDULER_SERVICE: u32 = 2;
pub const PRESENTATION_SERVICE: u32 = 3;
pub const FRAME_PACING_SERVICE: u32 = 4;
pub const PROCESS_MEMORY_SERVICE: u32 = 5;
pub const RENDER_LIFECYCLE_SERVICE: u32 = 6;
pub const PRELOGIN_SERVICE: u32 = 7;
pub const MOVEMENT_SERVICE: u32 = 8;
pub const ATTACK_SERVICE: u32 = 9;
pub const SKILL_SERVICE: u32 = 10;
pub const NPC_SERVICE: u32 = 11;
pub const ITEM_SERVICE: u32 = 12;
pub const PACKET_SERVICE: u32 = 13;
pub const AUTOHUNT_SERVICE: u32 = 14;
pub const QUERY_EXPORT: &std::ffi::CStr = c"StalkoreSdkQueryInterfaceV1";

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ApiHeader {
    pub size: u32,
    pub version: u32,
}

impl ApiHeader {
    pub const fn of<T>() -> Self {
        Self {
            size: std::mem::size_of::<T>() as u32,
            version: ABI_VERSION,
        }
    }

    pub fn supports<T>(&self) -> bool {
        self.version == ABI_VERSION && self.size as usize >= std::mem::size_of::<T>()
    }
}

/// # Safety
/// `output` must be writable for one aligned pointer. A successful table and
/// its functions remain valid while the SDK is retained by the caller.
pub type QueryInterfaceV1 =
    unsafe extern "C" fn(service: u32, version: u32, output: *mut *const ApiHeader) -> Status;
