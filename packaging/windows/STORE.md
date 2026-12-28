# Microsoft Store qualification

The MSIX workflow is additive; existing releases and ZIP packaging remain unchanged.

## Initial candidate

- Windows x64, Rust desktop application, version from Cargo.toml with a zero fourth component.
- Build and test on GitHub's native Windows x64 runner. CI creates an unsigned package with a deliberately non-production identity.
- The app uses the restricted runFullTrust capability for its Win32 desktop executable; explain this in the submission.
- ARM64 is a potential follow-up, not qualified by this workflow.

## Before Store submission

1. Obtain the reserved app identity and publisher DN from Partner Center once account verification completes. Use these exact values with build-msix.ps1. Do not submit the test-identity package.
2. Run Windows App Certification Kit and retain its report; do not bypass failures.
3. On a disposable Windows 11 ARM VM, use a local test signing certificate and check install, launching from Start, uninstall, keyboard access, simulation, pattern import and export, persistence and offline behavior. Repeat on native x64 hardware. Do not install a test root on main hosts.
4. Verify minimum OS compatibility, dependencies and third-party license notices; resolve packaging or runtime problems before approval.
5. Prepare real Windows screenshots, a privacy-policy URL, support contact, age rating, category, Store description and package identity. Confirm precise publisher branding and privacy claims.
6. Review security results, record evidence and get maintainer approval. No publishing or release tagged by the candidate workflow.

The Store package is unsigned; Microsoft re-signs certified Store packages. Local installation requires appropriately trusted test signing.
