---
name: add-minecraft-version
description: Scaffold support for a new Minecraft version.
---

Use this skill when the user asks to add support for a new Minecraft version.
This skill will help you scaffold support for a new version only, any protocol changes or new packets won't be covered and the user will have to do this themselves.

All commands on this document are provided to run on Linux. If you are running on another system and encountering issues with any commands, adapt the commands as necessary.

# Step 1: Define which version
Ask the user the version they want to add support to. If they say "latest version", define if they want stable or latest development version. When they ask support for latest snapshot, warn them that this is generally not a good idea because the protocol changes fast. The protocol is most stable in Release Candidate versions, so those are fine to add support to.

Development versions include snapshots, pre-releases and release candidates.

# Step 2: Find exact version numbers
Find the exact version numbers and protocol version number using available tooling.

Find the exact version number: `cargo run -p data_generator -- list-versions --snapshot | grep [version number] | head -n5`. Replace `[version number]` with an part of the version number you are looking for down to the minor version (e.g. `1.21` or `26.1`). `--snapshot` argument is optional, only if you are looking either for development versions number. 

The output of `list-versions` is ordered by most recent to oldest, use grep and head to not fill up your context window.

Find the protocol version number: `cargo run -p data_generator -- lookup-version [version number]`. Replace `[version number]` with the version number you got with the previous command (e.g. `26.1`).

# Step 3: Map the new version
Locate the `protocol_version.rs` file. For stable releases, add it at the top and move `#[default]` to it. For pre-releases, replace the previous pre-release variant and never add `#[default]`.

Stable releases have a standard number, while development release protocol versions have the 30th bit set to 1 and otherwise increment normally, starting from 0x40000001 (1073741825 in decimal). Regardless, simply map the version number in the enum as returned by the `lookup-version` command.

# Step 4: Generate registry data
Download and extract the data from the official server.jar file. It'll get extracted into a gitignored `cache` directory: `cargo run -p data_generator -- extract [enum variant]`. Replace `[enum variant]` with the variant from the `ProtocolVersion` enum (e.g. `V26_1`). 

In some cases, we may need to edit the extracted data for compatibility reasons. This is unlikely and the user is the one that should weight this.

Then convert the extracted data into a format PicoLimbo can read: `cargo run -p data_generator -- convert [enum variant]`.

# Step 5: Update docs and metadata
Add the new version in the "Added" section of the "Unreleased" section in the `CHANGELOG.md` file. If the "Unreleased" section does not exist, create it.
Update `build.gradle.kts` to add the new version.
Update `pico_limbo/Cargo.toml`, increase the alpha, beta or rc version number if it exists. If it does not exist (we are on a stable version), use alpha. Update the metadata to include the new supported version.
Update `installation.md` with the new version number.
If we support a stable version, also update the `README.md` and `supported-versions.md`.

# Step 6: Check
Verify with a full build and test run. Ask the user to start the game, the server and try connecting. It will likely not work on the first try, and the user will have to debug and fix any issue.

**Out of scope of this skill:** add new packets, update packet structure, handle protocol changes, create a new branch, commit and pull request... This is up to the user.
