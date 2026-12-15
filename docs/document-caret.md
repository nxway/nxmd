# Committed caret restoration

## Scope and gates · r159

Owner authorization lifts the implementation pause only for this milestone. Start from `d51b2bb42e6d5e7c142ecb58083ae95bffaf204d` on `feature/document-caret-restoration`. [Research](https://github.com/nxway/nxmd/blob/25d9e58b1da7d27f6a48b94bb511deedddf58b1f/docs/workspace-state-and-session-reliability.md) is reference material. [Window v3](https://github.com/nxway/nxmd/blob/f1d660cecc7c179d2eb7c1466e293e903a865ac4/docs/window-restoration.md) stays parked.

- Write v4 for new profiles. Preserve legacy, protected Explorer v2 and window v3 modes until explicit upgrade. Retain the protected vault object, all six core values, Explorer records and a required nullable v3 window field. Never apply placement here. Require typed strict decoding, bounded optional data and byte-exact no-clobber preimages for each source version. Keep one B08 publisher, its retry episodes, external-write conflict checks, final flush and all note/recovery vetoes.
- One collapsed committed Markdown byte position per remembered document. Require a verified root, exact relative location, file identity, byte fingerprint, live revision and a Stage 3 boundary. Bind only the active editor at startup and later activations. Reject substitutions, stale requests, provisional jumps and preedit. Input supersedes pending work. No history, draft, source or Undo side effects from restoration.
- Verify migration and downgrade refusal on real binaries, unseeded restart, multiple vaults, Unicode and formatted notes, altered paths, editor lifetime, denial and close controls. Characterize startup, activation, metadata and write counts against main. Keep all existing regression, F4 and large-EOF observations. Report unavailable reveals honestly. Use measurements to specify a later viewport slice only.
- Require locked suites, exact Windows desktop controls, default footprint with verified recipient and private custody, native dialogs, independent engineering and native PASS. A different reviewer may integrate the exact passing change only after all gates. Validate integrated main and authenticate its own build. Preserve failures and stop for material risk or policy exceptions.
- No selection, Undo or viewport persistence, window or Settings integration, picker work, PERF-03 or release. B08, Explorer and B13 remain closed.

