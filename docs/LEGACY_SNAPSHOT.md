# Legacy Snapshot and Cleanup Record

This record preserves the pre-rebuild inventory before removal of the legacy runtime.

| Item | Recorded value |
| --- | --- |
| Source root | Pre-rebuild unpacked archive |
| Baseline file count | 138 |
| Baseline bytes | 3,155,369 |
| Tree-hash method | SHA-256 of sorted `file-sha256  relative-path` lines |
| Baseline tree SHA-256 | `5e21705037bdfa1f8fab310a1a38829cdd1e52ff0c1c4f236bfd302ec3956f00` |
| Git history present | No |

## Critical legacy file hashes

| File | SHA-256 |
| --- | --- |
| `AUTOMATED_STARTUP.bat` | `6918b0864d4992489a64273fcf0d3b58e06856cfa085ec4e123d459883afb3a6` |
| `AUTOMATED_STARTUP.sh` | `47fc2a0fece509f5c9bd56cc9b505b2d44bb5ee5af487ee023d2ed7b26b04e82` |
| `Dockerfile` | `75e1dee67e071eedd00d629715e6332a2d28873c2ea1255db351dcdb9fc3cd2a` |
| `docker-compose.yml` | `97e0501f5e753e7dc13076ec9a06cc22e92d3c361da20e5f2c1f3751ec1fca57` |
| `frontend/Dockerfile` | `8998355245cca90748ef9cc4949dea6a8e5d54fe07a8a79dfac2918b91fe36c8` |
| `README.md` | `66b3669424d1a9f41e88dfd6a665f3d48295d82c69064d29b8a4b497246611c5` |

## Audit result

The static review found no confirmed downloader, encoded-payload, or hidden-binary indicator in the baseline. That is not a malware certification. The legacy startup scripts installed dependencies, started services, mutated data stores, removed old backups, stopped processes broadly, and looped indefinitely; they were removed instead of being repaired or executed.

The baseline did not contain a Git history, a license, live credentials, or production data artifacts.

## Residual non-source artifacts

The controlled cleanup environment did not permit deletion of binary files. Two legacy artifacts remain outside the Rust workspace and are not referenced by the package:

- Cached bytecode artifact beneath the ignored legacy application directory
- Ignored root image artifact

Remove these two files manually before publishing. They are ignored by the local Git baseline and explicitly excluded from the rebuilt runtime; the Python cache is not an independently runnable application.

## Defender observation

Microsoft Defender recorded an inactive `Trojan:Script/Wacatac.B!ml` detection in the original outer ZIP archive and reported successful remediation. The archive is no longer present. A targeted workspace scan exceeded the environment's 60-second command limit, but the immediate Defender query reported zero active threats and zero detections associated with the rebuilt workspace. This is evidence from the local scan tooling, not a malware certification.
