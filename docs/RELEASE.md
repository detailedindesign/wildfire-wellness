# Release Staging Policy

Wildfire Wellness is a working name pending independent trademark and confusion review. The release workflow is manual-only and builds private workflow artifacts by default; it does not publish a GitHub release.

## Before public publishing

1. Complete the independent name review and establish the real repository and homepage metadata.
2. Set the repository variable `WILDFIRE_WELLNESS_PUBLIC_RELEASE_APPROVED` to `true`.
3. Run the `Native release` workflow manually with `publish` enabled and a non-empty release tag.
4. Confirm all verification, native package, SBOM, checksum, and provenance-attestation jobs pass before distributing an archive.

The approval variable is a release control, not a regulatory, security, legal, or trademark determination.
