# Public Release Policy

The release workflow is manual-only and builds private workflow artifacts by default. A public GitHub release requires the release owner's explicit approval variable and a release tag.

## Before public publishing

1. Complete the release owner's name, repository, and distribution review, then establish the real repository and homepage metadata.
2. Set the repository variable `WILDFIRE_WELLNESS_PUBLIC_RELEASE_APPROVED` to `true`.
3. Run the `Native release` workflow manually with `publish` enabled and a non-empty release tag.
4. Confirm all verification, native package, SBOM, checksum, and provenance-attestation jobs pass before distributing an archive.

The approval variable is a release control, not a regulatory, security, legal, or trademark determination.
