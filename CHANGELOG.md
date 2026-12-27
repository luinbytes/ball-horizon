# Changelog

What's new. The first part of each section is for everyone; "Technical notes" is for developers.

## Unreleased

- A damaged or unreadable vehicle save is no longer replaced with an empty one. The overlay now refuses to start and logs which file it could not load, so it can be repaired or moved aside.
- The main menu no longer shows two extra rows that could not be selected, and pressing Enter no longer opens the menu when it is closed.
- ForzaLife is now called Ball Horizon. Files, folders and settings use the new name, so anything saved under the old name has to be moved across.

### Technical notes
- `Simulation::load` returns an error for anything but a missing file, and the overlay exits on it before anything can save.
- Linux overlay: Confirm only acts inside an open menu; Primary still opens it.
- Synced the shared workflow files from luinbytes/workflow.
- Removed unused telemetry fields, test-only wrappers and repeated test fixtures.
