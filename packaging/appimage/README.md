# Linux AppImage build

The `Build Linux AppImage` workflow builds an x86_64 AppImage when a GitHub
release is published. It can also be started manually: leave `tag_name` empty
to create a downloadable workflow artifact, or supply an existing release tag
to upload the AppImage to that release.

The Linux host is built from the pinned SimpleGraphic source commit in
`build-appimage.sh`. The patch next to the script selects POSIX LuaSocket and
installs Linux shared libraries; update the pin and patch together when
upgrading SimpleGraphic. The workflow caches vcpkg packages to keep subsequent
release builds faster and verifies the AppImage by launching it under Xvfb.

For a local build on Ubuntu 22.04 with the workflow's build dependencies
installed, run:

```sh
packaging/appimage/build-appimage.sh dist/appimage v0.24.0
```

AppImage installations store user data under the Linux user data directory.
The in-app Windows updater is disabled for AppImages because their mounted
filesystem is read-only; install updates by downloading the newer AppImage from
the [Releases page](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2/releases).
The AppImage includes SimpleGraphic and the copyright/license notices exported
by vcpkg.
