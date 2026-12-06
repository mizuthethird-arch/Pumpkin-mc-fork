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

Source: CI run 47687347069 (job build-timings, head 77dedc9). The timing report is uploaded as the `cargo-timing` artifact, and the job prints this table to its log. Times are the sum of unit durations per crate name, in seconds.

| Rank | Crate | Seconds |
|---|---|---|
| 1 | pumpkin-core | 130.24 |
| 2 | pumpkin-wasm-host-v0_1 | 86.39 |
| 3 | pumpkin-wasm-host-v0_2 | 81.32 |
| 4 | pumpkin-data | 71.75 |
| 5 | cranelift-codegen | 34.63 |
| 6 | pumpkin-codegen | 26.15 |
| 7 | wasmparser | 25.03 |
| 8 | pumpkin-plugin-api | 22.15 |
| 9 | pumpkin-world | 22.06 |
| 10 | pumpkin-plugin-api-v0_2 | 20.32 |

Build wall time in the same run: `Finished dev profile [unoptimized] target(s) in 5m 52s`.
