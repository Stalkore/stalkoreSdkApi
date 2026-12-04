//! Optional render suspension and show-time rebuild coordination.
//!
//! The service is intentionally small: the provider owns native dispatch and
//! resource lifetime, while a consumer requests only the desired mode and
//! waits for the reported rebuild-ready state before showing its window.
use crate::{status, ApiHeader, Error, Status};

pub const CAP_RENDER_SUSPENSION: u32 = 1;
/// The provider can discard empty renderer queue backing arrays and let the
/// native client allocate them again when visible submission resumes.
pub const CAP_RENDERER_QUEUE_RELEASE: u32 = 1 << 1;
pub const OPTION_RELEASE_ATLAS_SPARES: u32 = 1;
/// Clear the active atlas pages after a hidden frame cleanup. Providers must
/// keep this opt-in until they have proved borrower retirement and rebuild.
pub const OPTION_RELEASE_ATLAS_PAGES: u32 = 1 << 1;
/// Release only empty transient renderer queues after a hidden cleanup pass.
/// Providers must not apply this to pools or device resources.
pub const OPTION_RELEASE_RENDERER_QUEUES: u32 = 1 << 2;
pub const RENDER_RESOURCE_OPTIONS: u32 =
    OPTION_RELEASE_ATLAS_SPARES | OPTION_RELEASE_ATLAS_PAGES | OPTION_RELEASE_RENDERER_QUEUES;

pub const MODE_RENDERING: u32 = 0;
pub const MODE_SUSPENDED: u32 = 1;

pub const PHASE_RENDERING: u32 = 0;
pub const PHASE_SUSPENDED: u32 = 1;
pub const PHASE_RESTORING: u32 = 2;
pub const PHASE_FAILED: u32 = 3;

pub const FLAG_MAP_READY: u32 = 1;
pub const FLAG_RENDER_SUPPRESSED: u32 = 1 << 1;
pub const FLAG_REBUILD_READY: u32 = 1 << 2;
/// A resource-release option was selected for the current suspended interval.
/// This does not prove that bytes or GPU allocations were released.
pub const FLAG_RESOURCE_RELEASE_REQUESTED: u32 = 1 << 3;
/// The provider completed at least one guarded transient-queue release for
/// the current renderer lifetime.
pub const FLAG_RENDERER_QUEUES_RELEASED: u32 = 1 << 4;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RenderLifecycleSnapshotV1 {
    pub header: ApiHeader,
    pub capabilities: u32,
    pub phase: u32,
    pub flags: u32,
    pub reserved: u32,
    /// Provider-owned scene identity. Zero means that the provider has no
    /// stable generation for the current client build.
    pub scene_generation: u64,
    pub suppressed_frames: u64,
    pub forwarded_frames: u64,
    pub released_spares: u32,
    /// Number of active-atlas clear operations completed by the provider.
    /// This occupies the v1 reserved tail without changing the ABI size.
    pub released_atlas_clears: u32,
}

impl Default for RenderLifecycleSnapshotV1 {
    fn default() -> Self {
        Self {
            header: ApiHeader::of::<Self>(),
            capabilities: 0,
            phase: PHASE_FAILED,
            flags: 0,
            reserved: 0,
            scene_generation: 0,
            suppressed_frames: 0,
            forwarded_frames: 0,
            released_spares: 0,
            released_atlas_clears: 0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenderLifecycleApiV1 {
    pub header: ApiHeader,
    pub snapshot: Option<unsafe extern "C" fn(*mut RenderLifecycleSnapshotV1) -> Status>,
    /// `MODE_RENDERING` restores native rendering and starts the provider's
    /// hidden rebuild gate. `MODE_SUSPENDED` suppresses visual submission.
    pub set_mode: Option<unsafe extern "C" fn(u32, u32) -> Status>,
}

#[derive(Clone, Copy)]
pub struct RenderLifecycle(pub(crate) &'static RenderLifecycleApiV1);

impl RenderLifecycle {
    pub fn snapshot(self) -> Result<RenderLifecycleSnapshotV1, Error> {
        let mut value = RenderLifecycleSnapshotV1::default();
        status::check(unsafe {
            self.0.snapshot.ok_or(Error(status::UNKNOWN_SERVICE))?(&mut value)
        })?;
        if !value.header.supports::<RenderLifecycleSnapshotV1>() || value.phase > PHASE_FAILED {
            return Err(Error(status::INCOMPATIBLE_CLIENT));
        }
        Ok(value)
    }

    pub fn set_mode(self, mode: u32, options: u32) -> Result<(), Error> {
        if mode > MODE_SUSPENDED || options & !RENDER_RESOURCE_OPTIONS != 0 {
            return Err(Error(status::INVALID_ARGUMENT));
        }
        status::check(unsafe {
            self.0.set_mode.ok_or(Error(status::UNKNOWN_SERVICE))?(mode, options)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_report_a_failed_provider_without_capabilities() {
        let snapshot = RenderLifecycleSnapshotV1::default();
        assert_eq!(snapshot.phase, PHASE_FAILED);
        assert_eq!(snapshot.capabilities, 0);
        assert!(snapshot.header.supports::<RenderLifecycleSnapshotV1>());
    }

    #[test]
    fn resource_options_and_queue_completion_flag_are_disjoint() {
        assert_eq!(
            RENDER_RESOURCE_OPTIONS,
            OPTION_RELEASE_ATLAS_SPARES
                | OPTION_RELEASE_ATLAS_PAGES
                | OPTION_RELEASE_RENDERER_QUEUES
        );
        assert_eq!(CAP_RENDERER_QUEUE_RELEASE & CAP_RENDER_SUSPENSION, 0);
        assert_eq!(
            FLAG_RENDERER_QUEUES_RELEASED & FLAG_RESOURCE_RELEASE_REQUESTED,
            0
        );
    }
}
