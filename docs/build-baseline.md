# Build baseline

Status: CI baseline. CI numbers are the baseline for P00. Local clean and incremental numbers are not recorded.

## Machine

| Environment | CPU | RAM | Rust |
|---|---|---|---|
| GitHub Actions `ubuntu-latest` (build-timings job) | 4 vCPU (runner default) | runner default | stable 1.100.1 |
| Build sandbox (local attempt) | 4 vCPU, Intel Xeon 2.30 GHz | 15.7 GiB | rustc 1.100.1 |

## Clean build (CI, cold cache)

- Command: `cargo build --timings` (dev profile, default features)
- Result: `Finished dev profile [unoptimized] target(s) in 5m 40s`
- Source run: workflow run 47669524269, job build-timings, 15:52:07Z to 15:57:59Z (about 5m 52s wall, including checkout and toolchain)

## Clean and incremental build (local)

Local numbers are not recorded. The build script of `pumpkin-data` downloads the vanilla datapack from `piston-meta.mojang.com`. The build sandbox proxy returns HTTP 403 for that host, so the local build stops before compiling. Local clean and incremental times need either network access to that host or `PUMPKIN_MINECRAFT_SERVER_JAR` pointing to a local server jar.

## Top 10 crates by build time

Not available yet. The timing HTML is produced on the CI runner and is not uploaded as an artifact. Adding an artifact upload step would unblock this table.
