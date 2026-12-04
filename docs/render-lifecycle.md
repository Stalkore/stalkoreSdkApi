# Render lifecycle

Service 6 is an optional UI-thread contract for a provider that can suppress a
client's native visual submission without stopping its logical/network work.
Consumers request only a desired mode; the adapter owns object identity,
dispatch shadows and native reconstruction.

```rust,no_run
use stalkore_sdk_api::{render_lifecycle::*, SdkApi};

let lifecycle = SdkApi::connect()?.render_lifecycle()?;
lifecycle.set_mode(MODE_SUSPENDED, 0)?;
let hidden = lifecycle.snapshot()?;
assert_eq!(hidden.phase, PHASE_SUSPENDED);
// Keep the window hidden until a later callback reports PHASE_RENDERING and
// FLAG_REBUILD_READY after MODE_RENDERING is requested.
# Ok::<(), stalkore_sdk_api::Error>(())
```

`MODE_SUSPENDED` suppresses visual submission while retaining the logical
session. `MODE_RENDERING` starts a non-blocking restore gate. A provider must
report `PHASE_RESTORING` until the current object-local bindings have been
rebuilt, then report `PHASE_RENDERING | FLAG_REBUILD_READY` before a consumer
shows its window. `PHASE_FAILED` is terminal for that transition; consumers
must keep the window hidden and surface the failure.

`OPTION_RELEASE_ATLAS_SPARES` is an explicit provider-specific option. It does
not mean that the Direct3D device, textures or private allocations were freed.
`released_spares` is a counter of provider-owned spare entries, not a byte
count. `OPTION_RELEASE_ATLAS_PAGES` is a separate, stronger opt-in: it clears
the provider's active atlas pages after a hidden frame cleanup. It is not a
device teardown and is unsafe for providers that have not proved external
sprite/UI borrower retirement and show-time reconstruction. The
`released_atlas_clears` field counts completed provider clear operations;
`scene_generation` is zero when a provider cannot expose a stable generation
token.

`OPTION_RELEASE_RENDERER_QUEUES` is the narrowest transient-memory option. A
provider may advertise `CAP_RENDERER_QUEUE_RELEASE` and select this option only
after its hidden frame cleanup has proved that every supported transient queue
is empty. The option releases queue backing arrays only; it does not release
renderer pools, atlas pages, textures or the Direct3D device. A provider sets
`FLAG_RENDERER_QUEUES_RELEASED` after a guarded release for the current
renderer lifetime. Consumers must treat that flag as an operation result, not
as a promise about private or GPU memory.

When either resource option was requested for the current suspended or restoring
interval, the provider sets `FLAG_RESOURCE_RELEASE_REQUESTED`. Providers should
clear it once the interval returns to rendering, including after a failed or
superseded request. This is a request/selection indicator, not proof that bytes
or GPU allocations were released.

The first live LATAM opt-in trial reported 47 released spare entries and
survived four hide/show rebuild cycles. It validated the bounded provider
operation, not a general resource teardown or a measurable private/GPU-memory
reduction; consumers must keep the option disabled unless they have the same
carrier/profile and their own matched measurements.

All calls require the SDK's READY/TICK callback on its owning UI thread. The
service is optional, and a missing service must leave existing visibility,
pacing and process-memory consumers usable.
