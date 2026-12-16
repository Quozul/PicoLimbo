---
name: release
description: Release new version of PicoLimbo.
---

Use this skill when the user asks to release a new version of PicoLimbo.

# Step 1: Bump Version
Ensure the version number has been bumped and no previous git tag with this version number has been pushed already. We bump the version number only in `pico_limbo/Cargo.toml`.

# Step 2: Update Changelog
At this point, the `CHANGELOG.md` file should contain an `## [Unreleased]` section, update it with the version number and the date. Match the format from previous releases. Here the version number doens't start with a letter "v".

# Step 3: Create a version commit
Create a version commit, something simple such as "release: [version number]". The version number in the commit should start with a letter "v".

# Step 4: Create a git tag
Create a git tag using the same version number. The git tag must start with a "v" to trigger a new release once pushed.

# Step 5: Report to the user
The user is now left to push the tag. Give them the command `git push` to push the commit you've just created and `git push --tags` to push the tag.
DO NOT EVER PUSH YOURSELF UNLESS EXPLICITLY ASKED BY THE USER TO DO SO AFTER STEP 5.
