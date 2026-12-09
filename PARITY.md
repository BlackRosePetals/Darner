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
