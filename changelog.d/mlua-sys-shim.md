---
section: added
---
- **crates.io `mlua` can run on zgx's Luau** (zgx-mlua-sys, the new `mlua-sys` in `vendor/mlua-sys-shim`): an app linking crates.io `mlua` beside zgx did not resolve, as `mlua-sys` and `zgx-mlua-sys` both link `lua` and a binary links one. The shim carries the crates.io name `mlua-sys` and passes its features to `zgx-mlua-sys`; the app puts it over the crates.io crate with `[patch.crates-io] mlua-sys = { git = "https://github.com/blankPen/zgx", rev = … }`, and its `mlua` then runs on the one Luau zgx builds. Not published (the crates.io name is upstream's), and nothing in this workspace uses it.
