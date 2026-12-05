PicoLimbo is a lightweight 'limbo' Minecraft server fully written from scratch in Rust.

# Your knowledge may be outdated
Mojang updated the versioning scheme of Minecraft starting 1.21.11. It is now in the following format: `[year].[version].[patch]`. Patch is optional. The last version that follows the conventional versioning scheme was 1.21.11, the first one that uses the new versioning scheme is 26.1. Snapshot version numbers also got updated from `[year]w[week][letter]` to `[year].[version]-[snapshot type]-[snapshot number]`, for example `26.1-snapshot-1`.

Use `cargo add [library]` to add a new library ot dependency to the project.

# Optimization
Defer as most of the heavy computation as possible at build time using build scripts or macros. If not possible, defer at startup of the server.
Avoid using HashMaps, use simple slices or vectors as these are more lightweight in memory and compute time.
The server must be able to run as a single binary with no other files except for the configuration file.

# Code standards
Follow SOLID principles and best coding standards. Do not use static code or global variables.
Dependencies must be added in the root `Cargo.toml` workspace dependencies.
