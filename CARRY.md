# Features to carry from earlier Darner

This lists the earlier Darner (`main`) features that the new base lacks. Each one comes over in its own PR, behind its switch, with its earlier name and default unless staff decide otherwise.

Every port PR does three things:
- puts Darner's code in its own files, joined to the base by one-line hooks;
- lists its switches in the switch registry;
- includes an A/B from the bench kit on more than one card when it changes a default for every player.

| Order | Feature | Earlier switches (kept as they are) | Status |
|---|---|---|---|
| 1 | Per-phase frame-time stats panel (F3) | panel switches | done: Darner's own panel, `overlay/dstats.rs` |
| 2 | Small-card memory guard, #899 adaptive headroom, Series S profile for 8 GB cards | guard and headroom switches | to do |
| 3 | **ReBAR, full port** (owner, 2026-12-09: "with its current switches and everything") | `DARNER_GPU_UPLOAD`, `DARNER_GPU_UPLOAD_MB`, `DARNER_REBAR_BACK_SKIP`, `DARNER_REBAR_COPY_WAIT`, `DARNER_REBAR_FILLS_ALONE`, `DARNER_REBAR_POOLS`, `DARNER_REBAR_READ_HIGH`, `DARNER_WC_BAR`, `DARNER_WINDOWS_BAR_MB`, `DARNER_WINDOWS_BAR_PERCENT`, `DARNER_PORTED_USE_POOL`, `DARNER_HW_RT_INPLACE_BARRIERS`, the F1 ReBAR row, and "ReBAR forces the upload relay and owned path off". All keep their `main` defaults. | stage 1 done (see below) |
| 4 | Non-RT mode for weaker cards | | to do |
| 5 | CAS sharpening, DOF off | | to do |
| 6 | Shader preloader (`darner preload`, `darner clear-shaders`, the start's first-run preload) | `DARNER_PRELOAD`, `DARNER_CLEAR_SHADERS`, `DARNER_FIRST_START_PRELOAD`, `DARNER_PRELOAD_JOBS`, `DARNER_PRELOAD_EARLY_FIRST`, `DARNER_PRELOAD_RESUME`, `DARNER_PRELOAD_CONTROLS`, `DARNER_PRELOAD_LOAD`, `DARNER_PRELOAD_SCHEDULE`, `DARNER_PRELOAD_USED_MIN`, `DARNER_PRELOAD_FLUSH_S`, `DARNER_WARM_BAD`, `DARNER_PORTED_HOLD`, the Tools rows Precompile workers, Preload shaders and Clear shader cache. All keep their `main` defaults. | done: Darner's preloader replaces the base's (its menu hold and panel only with `DARNER_PORTED_HOLD=1`); it fills the base's pipeline blobs, so the base's cache format stays. Left out: the launcher window, Darner's pipeline library and its switches. The three Tools rows wait for the menu's port |
| later | One-click tester and bench board | tools | to do |
| later | Frame-generation pacing (A/B first: smoothness is disputed) | | to check |

Already in the new base, so not ported (it carries its own versions):
- DualSense HID, adaptive triggers and button prompts
- `nv-profile`
- HDR10 and exposure
- the direct mouse camera
- phone-call audio
- settings export and import

A switch that clashes: where a base switch and an earlier Darner switch now have the same `DARNER_*` name but mean different things, the port renames Darner's switch and says so in its PR.

Known issue on the base, to fix early: textures that arrive late cause short freezes, and objects are culled late (cars vanish just before a crash).

## ReBAR port: where each switch stands

Stage 1 is in `base-next`. The base already puts its own buffers in card memory the CPU maps (`GPU_UPLOAD` heaps, or NVAPI CPU-visible memory), all through `Host::card_mapped_buffer_as`, so Darner's switches sit there:

| Switch | State | Default |
|---|---|---|
| `DARNER_GPU_UPLOAD` (F1 > Memory > ReBAR) | ported (`barcap.rs`): `0` makes no card memory the CPU maps | off, as Darner ships it (the play defaults' `0`); ON in F1 turns it on |
| `DARNER_GPU_UPLOAD_MB` | ported: holds that memory to a budget, for testing | unset |
| `DARNER_WINDOWS_BAR_MB` | ported, with Darner's default table (4096 with a small shared budget or a 16 GB card, 3072 under 24 GB of RAM, else 0) | as Darner |
| `DARNER_WINDOWS_BAR_PERCENT` | ported (50 to 97, in place of the layer's four fifths) | unset |
| "ReBAR forces the upload relay and owned path off" | nothing to force: the base has neither path | - |
| `DARNER_WC_BAR` | ported (stage 2): a buffer in the title's write-combined heap gets one copy in card memory the CPU maps, shaders' writes stay there; modes 1, 2 and 3/smart as in Darner, the cutoff Darner's `DARNER_WC_NO_BACK` one as its launcher sets it (1 MiB) | off, as in Darner |
| `DARNER_REBAR_POOLS`, `DARNER_REBAR_READ_HIGH` | stage 3: the title's write-combined pool as a `GPU_UPLOAD` heap at the title's own address (`xmem` hook, address steering, reads through the card) | off in Darner |
| `DARNER_REBAR_COPY_WAIT`, `DARNER_REBAR_FILLS_ALONE` | stage 3: need the pools and Darner's card steps (`host/card_steps.rs`), which the base does not have | wait on, fills alone off |
| `DARNER_REBAR_BACK_SKIP` | stage 3: needs the pools and Darner's texture read-back (`texback.rs`) | on |
| `DARNER_PORTED_USE_POOL` | with Darner's ported-core path, not in the base | on in Darner's test profile |
| `DARNER_HW_RT_INPLACE_BARRIERS` | with Darner's in-place hardware RT, not in the base | unset |

Stages 2 and 3 change no default: every switch they bring is off by default in Darner, or only acts with the pools on.

