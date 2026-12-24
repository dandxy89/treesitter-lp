# Changelog

## [0.3.0](https://github.com/dandxy89/treesitter-lp/compare/v0.2.0...v0.3.0) (2026-12-24)


### Features

* **grammar:** parse more documented solver syntax ([18bba1a](https://github.com/dandxy89/treesitter-lp/commit/18bba1ac770d904cc67bdfb28b85d6747a410a2d))


### Bug Fixes

* **bindings:** complete the query exports and harden the tests ([d2f0e1c](https://github.com/dandxy89/treesitter-lp/commit/d2f0e1cc3dc2f75019337bce906ea512a3f99e55))
* **scanner:** see a colon after a lone carriage return ([79cfceb](https://github.com/dandxy89/treesitter-lp/commit/79cfceb9ca895ebee9610413645f1bdf9dfc22fb))


### Performance Improvements

* **scanner:** keep later nodes reusable after an edit by a block comment ([1445a1b](https://github.com/dandxy89/treesitter-lp/commit/1445a1b77f9dea9b2bac0cb957d21716ecf112e5))


### Continuous Integration

* fix downstream lp-lsp fixtures path and drop nightly schedule ([9edfa15](https://github.com/dandxy89/treesitter-lp/commit/9edfa1541b62d27d5d788bed6bbcde457c4cc7ae))
* repair the fuzz job and remove dead checks ([1af7f90](https://github.com/dandxy89/treesitter-lp/commit/1af7f90e81cd3abc6c98c10f43f9a0834b761fe5))

## [0.2.0](https://github.com/dandxy89/treesitter-lp/compare/v0.1.1...v0.2.0) (2026-11-21)


### Features

* add tags query, hardening tests, per-binding CI and release-please ([#16](https://github.com/dandxy89/treesitter-lp/issues/16)) ([aa4248b](https://github.com/dandxy89/treesitter-lp/commit/aa4248b034b0e11f947566f7663f9cd7b14477a5))


### Bug Fixes

* bump Cargo.lock via the rust release type and tolerate parser.c version drift ([#18](https://github.com/dandxy89/treesitter-lp/issues/18)) ([651d2d9](https://github.com/dandxy89/treesitter-lp/commit/651d2d9cd35b6e43f53a3ea3753bb263a97de4bc))


### Continuous Integration

* publish the crate to crates.io on a version tag ([#12](https://github.com/dandxy89/treesitter-lp/issues/12)) ([6123ece](https://github.com/dandxy89/treesitter-lp/commit/6123ece43d5ee51aa60eb7bedc88a613cb50a9a2))
