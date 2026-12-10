//! Explicit targeted and ground skill requests on the client UI thread.
use crate::{status, ApiHeader, Error, Status};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SkillApiV1 {
    pub header: ApiHeader,
    pub target: Option<unsafe extern "C" fn(u32, u32, u32, u32) -> Status>,
    pub ground: Option<unsafe extern "C" fn(u32, u32, u32, u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct Skill(pub(crate) &'static SkillApiV1);

impl Skill {
    /// Dispatch does not imply that the skill was accepted or performed.
    pub fn target(self, mode: u32, skill: u32, level: u32, target: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.target.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, skill, level, target)
        })
    }

    /// Special ground skills may require separate text or route metadata.
    pub fn ground(self, mode: u32, skill: u32, level: u32, x: u32, y: u32) -> Result<bool, Error> {
        status::outcome(unsafe {
            self.0.ground.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, skill, level, x, y)
        })
    }
}
