readcon-core no longer installs a global allocator when it is used as a Rust dependency.
Since 0.23.0 the library set `mimalloc` as the process allocator unconditionally, so a program that also linked another archive carrying an allocator, or set its own, failed to link with a duplicate `__rust_alloc`.
`mimalloc` is now an optional dependency behind the `global-allocator` feature, off by default.
The artefacts readcon-core ships itself still use it: the `python` feature implies it, the CMake and meson builds of the C library turn it on (`READCON_CORE_GLOBAL_ALLOCATOR`, `global_allocator`), and the release tarballs, the `build` and the `bench` tasks pass it.
`cargo install readcon-core` needs `--features global-allocator` to keep it in the command-line binary.
