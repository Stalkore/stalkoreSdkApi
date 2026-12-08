//! Optional guarded operations for client startup before credentials.
use crate::{status, ApiHeader, Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreloginApiV1 {
    pub header: ApiHeader,
    pub confirm_license: Option<unsafe extern "C" fn(u32) -> Status>,
    pub select_region: Option<unsafe extern "C" fn(u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Prelogin(pub(crate) &'static PreloginApiV1);

impl Prelogin {
    pub fn confirm_license(self, mode: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0
                .confirm_license
                .ok_or(Error(status::UNKNOWN_SERVICE))?(mode)
        })
    }
    pub fn select_region(self, mode: u32, region: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.select_region.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, region)
        })
    }
}
