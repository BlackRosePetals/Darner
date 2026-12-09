# Parity checks before `base-next` replaces `main`

Each check is ticked only with a run that shows it: the build, the save, the card and the log or recording.

## Checklist of 2026-12-05
- [ ] Phone dialogue plays (the voice in phone calls).
- [ ] Frame generation works with DLSS and with FSR, and is paced (F1 on and off).
- [ ] No device-removed crash (`0x887A0005`) on the bench route, on 12 GB and on 8 GB cards.
- [ ] F1 parity: every F1 setting the earlier `main` has is there with the same effect, or is listed in CARRY.md.

## Also before the switch
- [ ] Saves from earlier Darner load (`%LOCALAPPDATA%\darner\data`), and saving keeps them readable by the earlier build.
- [ ] The bench kit's in-game route runs on both, at native 1440p with no DLSS and no frame generation, and `base-next` is not slower.
- [ ] RAM and video memory on the route are no higher than on `main`, or the difference is agreed by staff.
- [ ] Series S profile on an 8 GB card: reaches the world and plays for 30 minutes.
- [ ] Mouse and keyboard, the controller and DualSense all work.
- [ ] Release package: `darner.exe`, `shader-replace\`, `D3D12\`, `dlss\` and `fsr\`, with no local user or folder names in the exe.

## F1 menu: Darner rows not in `base-next` yet

The F1 menu now opens with F1 (F10 still works) and is drawn as Darner draws it (`overlay/dmenu.rs`, from Darner's `host/menu.rs`): its box, tabs with Q and E, rows with switches and `< value >` with their place, the description with the values, the note and the build at the foot. The keys stay the base's (Space resets the row, F resets all). Left out: the mouse on the menu and the action buttons. Its tabs are in Darner's order:
- Picture
- Screen effects
- Lighting
- Memory
- Frame generation
- Display and info
- Stats panel
- Controls
- Tools

The base's own extra rows sit in the matching tab: DualSense trigger strength, light bar, haptics, haptics gain, settings export and import, and the base's title settings. F3 shows or hides the stats panel.

Rows added from Darner because their code is in the base:
- DLSS model
- HDR
- Skip intro videos
- Dark title bar
- Invert map drag
- PlayStation pads
- Controls, all of Darner's page: Input mode (Darner's CONTROLS, with its DualSense (native) value), Mouse and keyboard (`DARNER_MNK`; the base's `enabled`, live), Mouse capture, English keyboard, Direct mouse aim (the base's direct camera), Map key speed (live), Other controllers and Stadia controller (Darner's HID readers where XInput reads the pads; SDL's list filtered with `SDL3.dll`), and Key bindings: a row per control (Enter, then a key or mouse button, the base's rebind capture), the key layout and Reset keys and mouse (an action). With the base's own rows (sensitivity, inverts, auto-center, keyboard driving, DualSense rows) the classic F10 Controls tab is all in F1 too. Kept as the base ships them: auto-center on, mouse capture on (see `docs/environment-variables.md`).
- ReBAR (Memory; off by default, as Darner ships it)

The rows below drive code the base does not have yet. Each one comes with its feature's port (see CARRY.md) and is not shown until then, so the menu has no rows that do nothing.

| Darner tab | Rows waiting for their feature |
|---|---|
| Picture | Resolution per console and picture size, aspect ratio, GPU choice, sharpener (NIS/CAS), texture LOD bias, ray tracing mode, RT build / hit triangles / compaction |
| Screen effects | Vignette, aim and speed vignette, dark screen edges, screen overlay, lens flare, depth of field, weather |
| Lighting | Light estimate, gray shadow lift, neutral probe light, reflection estimate, fog cap, water light, heap defrag and heat haze, distant RT shadows, repainted textures, foliage speck fix, mirror light |
| Memory | Card reads game memory, soft views, texture no wait, skip big copy-backs, ReBAR's test switches beyond the row (see CARRY.md; the ReBAR row itself is in, under Memory), RAM trim, free idle pipelines, texture pass budget, keep audio in RAM |
| Frame generation | FSR 4 INT8 model, frame gen paused in movies, force 3x on RTX 40 |
| Display and info | What limits FPS (F2 advisor), FPS at the top, FPS and stats position, tearing, frame pacing, keep screen on, idle power saver, skip start screen, world speaker volume |
| Stats panel | none: Darner's own panel (its look, `overlay/dfont.rs` + `overlay/dstats.rs`, from Darner's `host/font.rs` and `host/panel.rs`) with every part (FPS, console and build, picture, GPU, memory, CPU, PC specs, history graphs, cost), the frame bar with a line for each of its parts, and the card's memory bar by the base's pools. Left out: the mouse on a bar part (every part has its own line instead), the start notice and the advisor (F2). |
| Controls | none: every Darner Controls row is in (see the list above) |
| Tools | Darner and shader cache folders, reset, export and import game saves, auto-detect again, zip logs (preload shaders, preload workers and clear shader cache are in, under Tools > Shaders) |
| Advanced (for tests) | Early depth test, relay, card steps, constants after placed copies, narrow GPU barriers, indirect batch, card compares from, constants heap in place, thin lists, join parts, async submit, recording threads, narrow bake waits, rain fog fix, record set guard, step over game checks |
| Presets | Darner's PRESETS row (sets the preset rows at once) |
