# Changelog

## [0.11.1](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.11.0...v0.11.1) (2026-11-30)


### Bug Fixes

* **kde:** do not take the end of the bus for a change of the sensor ([e871c03](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/e871c0382e419be40684011c5ce469713130bc6c))
* **kde:** end restore also when the program of the session hangs ([39d9b78](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/39d9b78723362cb5d283e44461eb6be4f4cf9ee6))
* **kde:** try a claim again after the pause that the journal tells ([774f8d4](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/774f8d4838a3a2aaa96884893f3408ab0a7e9c76))

## [0.11.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.10.0...v0.11.0) (2026-11-30)


### Features

* operate the second screen and KDE keys on the UX8407 ([a153578](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/a15357834bf444df0b72e30815291378506f4f1d))


### Bug Fixes

* **kde:** correct the brightness of the lower panel at start and after a change of it alone ([68d404a](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/68d404ac051158e404a4bb3c962d48eede2469f8))
* **kde:** keep the brightness of the lower panel through KWin ([a3acbe1](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/a3acbe1f68db570932ffcb9518f8f7b6bb1bd0fb))
* **keys:** keep the brightness of the lower panel through GNOME Shell ([9e46063](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/9e46063c0eb3bfbd107dede62147e5a0f51260a5))

## [0.10.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.9.1...v0.10.0) (2026-11-20)


### Features

* **keyboard:** step the backlight through its three levels ([c049d01](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/c049d0180637e923e4aaed8ac8a02b5c4329d851))

## [0.9.1](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.9.0...v0.9.1) (2026-11-15)


### Bug Fixes

* **deps:** update aya and ignore after the move to Rust 1.89 ([c9e221a](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/c9e221aeaa85d40eff9d36af4b9d3dca50e173ad))
* **deps:** update zbus to 5.19 ([d6df559](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/d6df559ca8c92ef309582272b5515ec078e6fa4b))
* **rpm:** own the directory of the sleep hooks on openSUSE ([4a5ef3e](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/4a5ef3edee3e6ecd93db8a582a9c1df8807df960))

## [0.9.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.8.1...v0.9.0) (2026-11-13)


### Features

* **keyboard:** operate the function row of the UX8406MA keyboard over Bluetooth ([5f2480a](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/5f2480a418dd19bdfe4d53c0fd593ccdd75cb9bd))
* **keyboard:** switch the backlight off while the laptop sleeps ([26aa1a3](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/26aa1a3536441ff52a0fc316b89d77c2fab6ad1f))

## [0.8.1](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.8.0...v0.8.1) (2026-11-11)


### Bug Fixes

* **debian:** compress the packages with xz on each release ([b615c1d](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b615c1de7dff12a827e685c46b2316f3113eefec))
* **debian:** find the Plasma QML modules on Ubuntu ([80465f9](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/80465f9f9131ace55aeafcee919175913f34910b))
* **debian:** install the keyboard program where udev-hid-bpf finds it ([da83552](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/da835527ff6c32b2671ae76c17cfb8cb9cf413fa))
* **renovate:** keep new distribution releases out of the branch of the digests ([c02a501](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/c02a5013ee8ebb2692764e25c0807a5c65509603))

## [0.8.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.7.0...v0.8.0) (2026-11-06)


### ⚠ BREAKING CHANGES

* make the key packages require the keyboard package

### Bug Fixes

* declare every run-time dependency of the packages ([d9b1bf9](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/d9b1bf9249c2ba1e06aee9e59a45468311545a87))
* **keyboard-bpf:** build the host tests with gcc 13 ([45280b7](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/45280b7a4b6cf7a75e8a5252586986d7d94a0208))
* make the key packages require the keyboard package ([b37d7c6](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b37d7c6a4f58d0610c48299599146a10cb0478b9))
* **rpm:** leave the keyboard packages out of the Leap 16.0 build ([7ef0474](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/7ef0474d7cce9204f09f9aaa55a29311d549f7a8))

## [0.7.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.6.0...v0.7.0) (2026-11-06)


### Features

* **kde-keys:** add the KDE Plasma program for the display keys ([a8ca25d](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/a8ca25d7a4f8f14987a1241e5e458283c421981a))
* **kde-rotation:** add the KDE Plasma program that turns the screens ([42d816f](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/42d816f23d3351482008a4ef70816259f570a765))
* **kde-shortcuts:** add the default shortcuts for KDE Plasma ([64031a3](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/64031a328231780d350e624c6c6b81994cd75977))
* **keyboard-bpf:** keep the light and the row mode between connections ([3afaebb](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3afaebb760f71730aed7471381d487fefe681238))
* **release:** publish Alpine and Nix packages with attested SBOMs ([4ea5082](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/4ea5082e444d369b9a2a1dc5212ceae8be6653ac)), closes [#35](https://github.com/cceelen/asus-zenbook-duo-ux8406/issues/35)
* **release:** put the provenance bundle of the source archive on the release ([5985663](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/59856638aeadb05264ddf2683a5683ba86ab7893))
* **rotation:** add an extension that turns the built-in screens ([757975f](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/757975f89b13b3d7f2208e9fd4cae8888b926848))
* **rotation:** turn each built-in screen by hand ([a0c43a7](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/a0c43a74480cb0348bb47c80c982c82b844a8da8))
* **tcc-guard,second-screen,keyboard,gnome-keys:** initial package commits ([e1503b8](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/e1503b8ce04f161cba6cd5a195b28c123c22c8f5))


### Bug Fixes

* **arch:** require the rust package for the build ([4e4b2b6](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/4e4b2b689cb10eaa1495f714221d837738d52c1d))
* **ci:** correct pipeline integration and obs setup ([#2](https://github.com/cceelen/asus-zenbook-duo-ux8406/issues/2)) ([7f56e82](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/7f56e8231be9b59469811f052f48b36a1c601087))
* **ci:** take the release pull request from this repository only ([b702224](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b7022240a9b4ad9a4b7bbdcbeb16e4f00078a324))
* **debian13:** crate ignore 0.4.30 has issues on debian 13 ([2fe788c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/2fe788c896e7561912137b6e93171823eb001456))
* **gnome-keys:** give each touchscreen its panel ([c81baa3](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/c81baa3521c66c5b45c854195c371131e5bf6768))
* **gnome-keys:** keep the layout sound when the lower panel is switched ([89437ad](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/89437ad3af0b7c9c133a1cdd411466cefb999b3e))
* **gnome:** keep underscanning and the monitors for lease in a new layout ([8504cb2](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8504cb21f492effdab7d4b59b673ec31782d4894))
* **kde-rotation:** accept the namcap warnings for the QML modules of the applet ([6b3ce10](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/6b3ce10ff2a8a4804949dc3a239fe4e0eb099f44))
* **keyboard:** register the sanitizer, coverage and mutation tests only on request ([3fc759e](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3fc759e65d4e7bdad7799a662973c9992ece4f01))
* **keys:** do not put back a layout of another orientation ([b005c18](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b005c18478f27e9eee2cb8bc4589597e98b4e9ee))
* **nix:** keep the build tools out of the keyboard package's closure ([8ddefb6](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8ddefb662d0d251634bee58abe8e60b8bd53eb1d))
* **packaging:** start the guard service on installation ([0f48040](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/0f480406755a31fc5cf103e041f93ce3e4329a26))
* **packit:** build for RHEL 10 with EPEL 10 ([56b6118](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/56b61188e8f2a8de070d6c83008d98cba36744cd))
* **pipeline:** updated runner setup ([3ceef9b](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3ceef9b4eea6c841e5dbffc3fd2b1b4340310d87))
* **release:** clone aports from upstream and push to the fork ([8817951](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8817951c11243328dc49fc333255d910a32e1f1e))
* **release:** find the release pull request without a search ([af8601c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/af8601c61f498fd15d44c72b01277589d06e6665))
* **release:** make releases with Release Please ([8dac6ee](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8dac6ee391a75d6f9b8f1e591c0b73690f5e2ca9))
* **release:** pass the aports secrets to the called workflow ([b0987e2](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b0987e25c415762db348a8411b7399d7de7f4e2b))
* **release:** pass the aports token to the service checks ([3363129](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3363129a5de13e25cc101e756baed36dccad0bf9))
* **release:** retry the aports pushes with back-off and print the merge request link when glab fails ([3a69b0b](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3a69b0b39329659a54c3f9d50ebb6b0822000e91))
* **release:** run the aports job in an Alpine container ([3bc10db](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3bc10db11fe9d2c20714acf5f9d70786b8ff3924))
* **release:** set the version in fuzz/Cargo.lock too ([096d45c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/096d45cfdd56d3ae28979785d18074ea9c1aad4b))
* **release:** set the version of each crate of the tree in Cargo.lock ([e2796e8](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/e2796e8f1e2eda657eb90ae5b3402b72ecd5dfdd))
* **release:** use SSH for aports and open the merge request with glab ([3a4618c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3a4618cc707df33cbcdcaeab5df16e5747f92d27))
* **renovate:** updated dependencies and code changes ([f2db2e9](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/f2db2e9b1d2d68c98a70aebb41f5d5c5b0d8aa1b))
* **rotation:** correct the sensor claim and the behaviour at a screen lock ([fc44470](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/fc4447050e1535763fe64acf21a25a008b3cd3d8))
* **rotation:** show Auto-rotate only where the extension can turn a panel ([f981325](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/f981325cb1bbce04665d2b2bb43d4d2f2c80b6b7)), closes [#25](https://github.com/cceelen/asus-zenbook-duo-ux8406/issues/25)
* **rotation:** turn the screens by hand where no sensor is found ([9fb3d5e](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/9fb3d5e6f1ba78db5dc0ffca8d92f6a30bf94518))
* **rpm:** build without a debugsource package on RHEL ([14f6687](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/14f6687416974cdfbd1323c970306b7ecd2fcb74))

## [0.6.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.5.0...v0.6.0) (2026-11-05)


### Features

* **kde-keys:** add the KDE Plasma program for the display keys ([a8ca25d](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/a8ca25d7a4f8f14987a1241e5e458283c421981a))
* **kde-rotation:** add the KDE Plasma program that turns the screens ([42d816f](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/42d816f23d3351482008a4ef70816259f570a765))
* **kde-shortcuts:** add the default shortcuts for KDE Plasma ([64031a3](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/64031a328231780d350e624c6c6b81994cd75977))
* **rotation:** turn each built-in screen by hand ([a0c43a7](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/a0c43a74480cb0348bb47c80c982c82b844a8da8))


### Bug Fixes

* **ci:** take the release pull request from this repository only ([b702224](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b7022240a9b4ad9a4b7bbdcbeb16e4f00078a324))
* **keys:** do not put back a layout of another orientation ([b005c18](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b005c18478f27e9eee2cb8bc4589597e98b4e9ee))
* **release:** pass the aports secrets to the called workflow ([b0987e2](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/b0987e25c415762db348a8411b7399d7de7f4e2b))

## [0.5.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.4.0...v0.5.0) (2026-10-07)


### Features

* **release:** put the provenance bundle of the source archive on the release ([5985663](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/59856638aeadb05264ddf2683a5683ba86ab7893))


### Bug Fixes

* **release:** clone aports from upstream and push to the fork ([8817951](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8817951c11243328dc49fc333255d910a32e1f1e))
* **release:** retry the aports pushes with back-off and print the merge request link when glab fails ([3a69b0b](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3a69b0b39329659a54c3f9d50ebb6b0822000e91))
* **release:** run the aports job in an Alpine container ([3bc10db](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3bc10db11fe9d2c20714acf5f9d70786b8ff3924))
* **release:** set the version in fuzz/Cargo.lock too ([096d45c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/096d45cfdd56d3ae28979785d18074ea9c1aad4b))
* **release:** use SSH for aports and open the merge request with glab ([3a4618c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3a4618cc707df33cbcdcaeab5df16e5747f92d27))
* **rotation:** show Auto-rotate only where the extension can turn a panel ([f981325](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/f981325cb1bbce04665d2b2bb43d4d2f2c80b6b7)), closes [#25](https://github.com/cceelen/asus-zenbook-duo-ux8406/issues/25)
* **rotation:** turn the screens by hand where no sensor is found ([9fb3d5e](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/9fb3d5e6f1ba78db5dc0ffca8d92f6a30bf94518))

## [0.4.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.3.0...v0.4.0) (2026-10-07)


### Features

* **release:** publish Alpine and Nix packages with attested SBOMs ([4ea5082](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/4ea5082e444d369b9a2a1dc5212ceae8be6653ac)), closes [#35](https://github.com/cceelen/asus-zenbook-duo-ux8406/issues/35)


### Bug Fixes

* **nix:** keep the build tools out of the keyboard package's closure ([8ddefb6](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8ddefb662d0d251634bee58abe8e60b8bd53eb1d))

## [0.3.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.2.1...v0.3.0) (2026-10-07)


### Features

* **keyboard-bpf:** keep the light and the row mode between connections ([3afaebb](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/3afaebb760f71730aed7471381d487fefe681238))


### Bug Fixes

* **release:** set the version of each crate of the tree in Cargo.lock ([e2796e8](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/e2796e8f1e2eda657eb90ae5b3402b72ecd5dfdd))

## [0.2.1](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.2.0...v0.2.1) (2026-10-07)


### Bug Fixes

* **gnome-keys:** give each touchscreen its panel ([c81baa3](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/c81baa3521c66c5b45c854195c371131e5bf6768))

## [0.2.0](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.1.3...v0.2.0) (2026-10-07)


### Features

* **rotation:** add an extension that turns the built-in screens ([757975f](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/757975f89b13b3d7f2208e9fd4cae8888b926848))


### Bug Fixes

* **gnome-keys:** keep the layout sound when the lower panel is switched ([89437ad](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/89437ad3af0b7c9c133a1cdd411466cefb999b3e))
* **gnome:** keep underscanning and the monitors for lease in a new layout ([8504cb2](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8504cb21f492effdab7d4b59b673ec31782d4894))
* **rotation:** correct the sensor claim and the behaviour at a screen lock ([fc44470](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/fc4447050e1535763fe64acf21a25a008b3cd3d8))

## [0.1.3](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.1.2...v0.1.3) (2026-10-06)


### Bug Fixes

* **debian13:** crate ignore 0.4.30 has issues on debian 13 ([2fe788c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/2fe788c896e7561912137b6e93171823eb001456))
* **packaging:** start the guard service on installation ([0f48040](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/0f480406755a31fc5cf103e041f93ce3e4329a26))
* **packit:** build for RHEL 10 with EPEL 10 ([56b6118](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/56b61188e8f2a8de070d6c83008d98cba36744cd))

## [0.1.2](https://github.com/cceelen/asus-zenbook-duo-ux8406/compare/v0.1.1...v0.1.2) (2026-10-06)


### Bug Fixes

* **release:** find the release pull request without a search ([af8601c](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/af8601c61f498fd15d44c72b01277589d06e6665))
* **release:** make releases with Release Please ([8dac6ee](https://github.com/cceelen/asus-zenbook-duo-ux8406/commit/8dac6ee391a75d6f9b8f1e591c0b73690f5e2ca9))
