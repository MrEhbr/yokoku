# Changelog

All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

---
## [0.13.0](https://github.com/MrEhbr/yokoku/compare/v0.11.0..v0.13.0) - 2026-12-04

### Bug Fixes

- **(downloads)** track a torrent added again after it left the client - ([edad4cc](https://github.com/MrEhbr/yokoku/commit/edad4cc740885f83e5a292d28354014115c46ad5)) `+206 / -95 across 14 file(s)` - Aleksei Burmistrov

### Features

- **(notifications)** send rich notifications to Telegram and ntfy - ([ced4259](https://github.com/MrEhbr/yokoku/commit/ced425955bc848a73837f13c6f65e3dfdbf83cf9)) `+1198 / -179 across 24 file(s)` - Aleksei Burmistrov
- **(rich-notifications/01-01)** build notifications from library data - ([8d03940](https://github.com/MrEhbr/yokoku/commit/8d03940d98ed5d5a87a18d5fcbff0c813395a11f)) `+700 / -231 across 23 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 14 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +2104 / -505 across 61 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 41 day(s) since the previous release.

## [0.11.0](https://github.com/MrEhbr/yokoku/compare/v0.10.0..v0.11.0) - 2026-10-24

### Features

- **(notifications)** add ntfy and a test notification in Settings - ([6bf8108](https://github.com/MrEhbr/yokoku/commit/6bf810883056f55b64e4293175fb7b04e9d6872d)) `+354 / -9 across 19 file(s)` - Aleksei Burmistrov
- **(notifications)** notify about imports, reviews, failures and torrents - ([66bc5db](https://github.com/MrEhbr/yokoku/commit/66bc5db5928964154e353be294eaab079202ff02)) `+741 / -27 across 19 file(s)` - Aleksei Burmistrov

### Refactoring

- replace Handler&lt;E> and Subscription with a Subscriber trait - ([bca60b8](https://github.com/MrEhbr/yokoku/commit/bca60b83b3dc81b4f239880e71edd6bd172b9c15)) `+459 / -626 across 35 file(s)` - Aleksei Burmistrov
- add a Job trait and run each job's logic in its own run - ([abb8ec8](https://github.com/MrEhbr/yokoku/commit/abb8ec87b7d08a4d4a7776b58e047df413fd5570)) `+674 / -519 across 29 file(s)` - Aleksei Burmistrov
- share the use cases between App and the web AppState as Services - ([ad99495](https://github.com/MrEhbr/yokoku/commit/ad99495ffea0b4f8668c223779103f8e89417a3e)) `+83 / -81 across 6 file(s)` - Aleksei Burmistrov

### Statistics

- 5 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 5 commit(s) parsed as conventional.
- Diff totals: +2311 / -1262 across 108 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 13 day(s) since the previous release.

## [0.10.0](https://github.com/MrEhbr/yokoku/compare/v0.9.0..v0.10.0) - 2026-10-11

### Features

- **(web)** show the series folder as a labelled row with whether it exists - ([e60fccf](https://github.com/MrEhbr/yokoku/commit/e60fccf2dc84f6d8ccef2b0c0320bd0da41579a1)) `+44 / -11 across 5 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +44 / -11 across 5 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.9.0](https://github.com/MrEhbr/yokoku/compare/v0.8.0..v0.9.0) - 2026-10-11

### Bug Fixes

- **(imports)** never mark a download imported by an import that placed nothing - ([3c536cb](https://github.com/MrEhbr/yokoku/commit/3c536cba497f001cf94d90020cd8644c8df3ca1e)) `+45 / -6 across 6 file(s)` - Aleksei Burmistrov
- **(imports)** wait for the download client to finish moving files before planning - ([a485f9b](https://github.com/MrEhbr/yokoku/commit/a485f9b80b5b93a5d81cde2c8a45b3132a4c3654)) `+42 / -7 across 4 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +87 / -13 across 10 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 4 day(s) since the previous release.

## [0.8.0](https://github.com/MrEhbr/yokoku/compare/v0.7.0..v0.8.0) - 2026-10-07

### Features

- show IMDb ratings on series and movie pages - ([6c8d881](https://github.com/MrEhbr/yokoku/commit/6c8d88126a7b80540739513bed590e47aa3d3c1d)) `+1257 / -86 across 67 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +1257 / -86 across 67 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 2 day(s) since the previous release.

## [0.7.0](https://github.com/MrEhbr/yokoku/compare/v0.6.0..v0.7.0) - 2026-10-05

### Features

- search releases through Jackett - ([aac4ffc](https://github.com/MrEhbr/yokoku/commit/aac4ffc48e902beffbf56d9efa2fbc51eba202c3)) `+1731 / -41 across 41 file(s)` - Aleksei Burmistrov
- choose trackers to search - ([e51c7f4](https://github.com/MrEhbr/yokoku/commit/e51c7f4eb961abf847ddd761e51b005ad45c3581)) `+746 / -172 across 24 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +2477 / -213 across 65 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.6.0](https://github.com/MrEhbr/yokoku/compare/v0.5.0..v0.6.0) - 2026-10-04

### Features

- **(import)** merge external audio and subtitles into the video - ([bc17d07](https://github.com/MrEhbr/yokoku/commit/bc17d07b38e1c0cfe3e2be61f17c34e6ae3dcb6e)) `+642 / -74 across 23 file(s)` - Aleksei Burmistrov
- show free disk space - ([9991666](https://github.com/MrEhbr/yokoku/commit/99916663586f6b87ab38efc90e24cacd34f1018e)) `+281 / -21 across 26 file(s)` - Aleksei Burmistrov

### Statistics

- 2 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 2 commit(s) parsed as conventional.
- Diff totals: +923 / -95 across 49 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.5.0](https://github.com/MrEhbr/yokoku/compare/v0.4.0..v0.5.0) - 2026-10-04

### Features

- **(history)** show where each imported file came from - ([4ac0fab](https://github.com/MrEhbr/yokoku/commit/4ac0fab83b5e0a71ce46bd8b9ff7f1bfbac80726)) `+123 / -26 across 10 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +123 / -26 across 10 file change(s) (sum across commits, may double-count files touched in multiple commits).

## [0.4.0](https://github.com/MrEhbr/yokoku/compare/v0.3.0..v0.4.0) - 2026-10-04

### Features

- **(import)** import external audio and name sidecars after their folders - ([787d9f5](https://github.com/MrEhbr/yokoku/commit/787d9f5ea5601d0351a349e71dc98877f0b49573)) `+330 / -175 across 24 file(s)` - Aleksei Burmistrov

### Statistics

- 1 commit(s) contributed to the release.
- 0 day(s) between first and last commit.
- 1 commit(s) parsed as conventional.
- Diff totals: +330 / -175 across 24 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.3.0](https://github.com/MrEhbr/yokoku/compare/v0.1.0..v0.3.0) - 2026-10-03

### Features

- **(library)** read root folders from the config file and name them - ([2160e59](https://github.com/MrEhbr/yokoku/commit/2160e598c49cd96b869a615f97f24a54828738eb)) `+542 / -136 across 35 file(s)` - Aleksei Burmistrov

### Miscellaneous Chores

- drop requirement ids from comments - ([70edda4](https://github.com/MrEhbr/yokoku/commit/70edda45108a1de65f40bcd23d33bcc64ac67d72)) `+69 / -72 across 48 file(s)` - Aleksei Burmistrov
- cut rationale and fix stale comments - ([d28ece7](https://github.com/MrEhbr/yokoku/commit/d28ece784d5e4156e04d259a06ca549dd6984a92)) `+73 / -101 across 52 file(s)` - Aleksei Burmistrov

### Statistics

- 3 commit(s) contributed to the release.
- 1 day(s) between first and last commit.
- 3 commit(s) parsed as conventional.
- Diff totals: +684 / -309 across 135 file change(s) (sum across commits, may double-count files touched in multiple commits).
- 1 day(s) since the previous release.

## [0.1.0] - 2026-10-02

### Bug Fixes

- **(detect)** read episodes after a Jellyfin title, not inside it - ([d1c27d2](https://github.com/MrEhbr/yokoku/commit/d1c27d28a5150ba3aefdb352dfe8a0bc7552a0dd)) `+23 / -8 across 3 file(s)` - Aleksei Burmistrov

### Features

- **(integrations)** sync watched files from the Jellyfin user's played items - ([92e7573](https://github.com/MrEhbr/yokoku/commit/92e75734adcc561019e8cada7c63ebf6e57e9e72)) `+760 / -16 across 20 file(s)` - Aleksei Burmistrov
- **(library)** count a series' episode files and name a movie's file status - ([f8bec7f](https://github.com/MrEhbr/yokoku/commit/f8bec7fbb64938e65c505d0b9bd17121ad6425ef)) `+104 / -21 across 7 file(s)` - Aleksei Burmistrov
- **(library)** carry a season's monitoring to its episodes - ([f415e36](https://github.com/MrEhbr/yokoku/commit/f415e367ee55ef710d988661dbf806f3a53f9dd6)) `+36 / -2 across 3 file(s)` - Aleksei Burmistrov
- **(library)** show and filter by watched state - ([854bf73](https://github.com/MrEhbr/yokoku/commit/854bf73a852d96cab8d01580cd41ca331821983d)) `+351 / -60 across 17 file(s)` - Aleksei Burmistrov
- **(library)** group the library by root folder - ([3f683bf](https://github.com/MrEhbr/yokoku/commit/3f683bf1efbaa84c59a237af643412b0d5fb48a6)) `+126 / -11 across 4 file(s)` - Aleksei Burmistrov
- **(review)** match imports in a table that keeps partial matches - ([cc29a06](https://github.com/MrEhbr/yokoku/commit/cc29a068f167dbfe4ec9c8b7114c0ce36881291c)) `+1397 / -663 across 25 file(s)` - Aleksei Burmistrov
- **(web)** choose which files to delete when removing or freeing space - ([6b22e61](https://github.com/MrEhbr/yokoku/commit/6b22e615224d36654c0b2163a5ca8890ccc6a9b2)) `+492 / -132 across 13 file(s)` - Aleksei Burmistrov

### Performance

- **(media)** read an item's files, details and folders once - ([31d8cc6](https://github.com/MrEhbr/yokoku/commit/31d8cc68431cc0a655ecb42a9e5995734c66017b)) `+161 / -39 across 7 file(s)` - Aleksei Burmistrov
- **(media)** look up subtitle language names in a cached map - ([65e1f2d](https://github.com/MrEhbr/yokoku/commit/65e1f2dff503c088bbc06eb201549cfde571de47)) `+33 / -3 across 3 file(s)` - Aleksei Burmistrov
- **(media)** read only the item's files when deleting - ([705b53f](https://github.com/MrEhbr/yokoku/commit/705b53f0ba285bb3f1615d2e71808e5df84bc15e)) `+3 / -2 across 1 file(s)` - Aleksei Burmistrov
- **(media)** read only the affected items' files for renames and reviews - ([c0346a8](https://github.com/MrEhbr/yokoku/commit/c0346a8650d02de01be87288fe0f586031a95d86)) `+20 / -12 across 2 file(s)` - Aleksei Burmistrov

### Refactoring

- **(core)** delete library files only by their ids - ([19326f5](https://github.com/MrEhbr/yokoku/commit/19326f57a3aa5b6d8ed934b2e8419f804a896034)) `+22 / -49 across 3 file(s)` - Aleksei Burmistrov
- **(domain)** name items through ItemName - ([200d1cb](https://github.com/MrEhbr/yokoku/commit/200d1cbe03c735df3c70ef87d9f211d227329feb)) `+48 / -31 across 10 file(s)` - Aleksei Burmistrov
- **(domain)** construct series and movies with new - ([08c4d21](https://github.com/MrEhbr/yokoku/commit/08c4d2116b6f9630a2a0135b1c8c18790fb08c0d)) `+69 / -69 across 18 file(s)` - Aleksei Burmistrov
- **(downloads)** remove the unused Downloads::test_connection - ([d73e7a5](https://github.com/MrEhbr/yokoku/commit/d73e7a52d9d2e18089b7f42cb12a9755731ea8c0)) `+0 / -7 across 2 file(s)` - Aleksei Burmistrov
- **(events)** import the event contract from yokoku-domain only - ([f0bfcbc](https://github.com/MrEhbr/yokoku/commit/f0bfcbcee182c836f334783c83ee2f8ecde8322a)) `+174 / -133 across 51 file(s)` - Aleksei Burmistrov
- **(fs)** build every FsError with FsError::new - ([46d83e8](https://github.com/MrEhbr/yokoku/commit/46d83e89a6c3fcf39be1dae1335f020b48212f73)) `+39 / -32 across 3 file(s)` - Aleksei Burmistrov
- **(library)** name new item folders with Naming directly - ([cadd1f0](https://github.com/MrEhbr/yokoku/commit/cadd1f0a71c8f37b3e829f7c89eb6974d4ac3f48)) `+29 / -52 across 5 file(s)` - Aleksei Burmistrov
- **(library)** drop LibrarySort's serde derives - ([a0f0957](https://github.com/MrEhbr/yokoku/commit/a0f0957aee541b6cd18ea251c669e0ff145c5791)) `+1 / -3 across 1 file(s)` - Aleksei Burmistrov
- **(media)** group the import pipeline under media::import - ([cc6461d](https://github.com/MrEhbr/yokoku/commit/cc6461dfafad6b4fadc1b42ea130b3fafb904d99)) `+868 / -863 across 8 file(s)` - Aleksei Burmistrov
- **(media)** move files across devices through FileSystem::move_file - ([277c607](https://github.com/MrEhbr/yokoku/commit/277c6076ef1b9e23841cff7860c88437938d9222)) `+13 / -14 across 3 file(s)` - Aleksei Burmistrov
- **(media)** split the sidecar subtitle lookup from the folder listing - ([dda78f1](https://github.com/MrEhbr/yokoku/commit/dda78f135b71db4badc85c2718654343c71bf209)) `+18 / -7 across 1 file(s)` - Aleksei Burmistrov
- merge the feature crates into yokoku-core - ([e91cb85](https://github.com/MrEhbr/yokoku/commit/e91cb85b0e074602ca182b8f769e690522b656bb)) `+11538 / -11700 across 262 file(s)` - Aleksei Burmistrov

### Tests

- keep proptest regressions where multi-file test binaries look - ([8981395](https://github.com/MrEhbr/yokoku/commit/8981395eb5a52a3c61182794964e8a7932c14f02)) `+22 / -22 across 6 file(s)` - Aleksei Burmistrov

### Statistics

- 25 commit(s) contributed to the release.
- 2 day(s) between first and last commit.
- 25 commit(s) parsed as conventional.
- Diff totals: +16347 / -13951 across 478 file change(s) (sum across commits, may double-count files touched in multiple commits).


