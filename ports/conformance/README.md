# Portable conformance

The MIT C89/C11 test-only life_reference.h compares supported binary B/S rules cell-by-cell at every generation with an independent synchronous reference. Adapters run the same fixtures at the native dimensions, with fixed and wrap boundaries. Tests include a seam-crossing glider, still life, blinker, explicit HighLife neighborhood, deterministic stencil, Seeds and an empty B0 fixture where supported. No firmware or deterministic RNG compatibility is assumed. See ../../docs/implementation-standard.md.
