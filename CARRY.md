# Features to carry from earlier Darner

This lists the earlier Darner (`main`) features that the new base lacks. Each one comes over in its own PR, behind its switch, with its earlier name and default unless staff decide otherwise.

Every port PR does three things:
- puts Darner's code in its own files, joined to the base by one-line hooks;
- lists its switches in the switch registry;
- includes an A/B from the bench kit on more than one card when it changes a default for every player.

| Order | Feature | Earlier switches (kept as they are) | Status |
|---|---|---|---|
| 1 | Per-phase frame-time stats panel (F3) | panel switches | to do |
| 2 | Small-card memory guard, #899 adaptive headroom, Series S profile for 8 GB cards | guard and headroom switches | to do |
| 3 | **ReBAR, full port** (owner, 2026-12-09: "with its current switches and everything") | `DARNER_GPU_UPLOAD`, `DARNER_GPU_UPLOAD_MB`, `DARNER_REBAR_BACK_SKIP`, `DARNER_REBAR_COPY_WAIT`, `DARNER_REBAR_FILLS_ALONE`, `DARNER_REBAR_POOLS`, `DARNER_REBAR_READ_HIGH`, `DARNER_WC_BAR`, `DARNER_WINDOWS_BAR_MB`, `DARNER_WINDOWS_BAR_PERCENT`, `DARNER_PORTED_USE_POOL`, `DARNER_HW_RT_INPLACE_BARRIERS`, the F1 ReBAR row, and "ReBAR forces the upload relay and owned path off". All keep their `main` defaults. | to do |
| 4 | Non-RT mode for weaker cards | | to do |
| 5 | CAS sharpening, DOF off | | to do |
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
