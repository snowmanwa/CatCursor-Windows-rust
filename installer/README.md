# ChasePaw Setup

The app is built natively for Windows x64 or ARM64. The Inno Setup 6.7.4 bootstrapper itself is x86; on Windows ARM64 it uses Windows' app emulation. Setup uses per-user privileges, an architecture gate, and the same exact tested standalone binary. It does not delete preferences or cache, and only removes startup entries whose target and arguments match its own installed executable. Third-party license notices are bundled.

Build tooling: Inno Setup 6.7.4, pinned official installer SHA-256 and [source license](https://github.com/jrsoftware/issrc/blob/c2913c993858a781fcb455bac8b8949c1c366cb8/license.txt). The pinned Simplified Chinese translation was contributed by Zhenghan Yang (kira-96); MIT license retained. This project distributes the free ChasePaw installer (formerly CatCursor Rust); commercial uses should review the [compiler's licensing guidance](https://jrsoftware.org/isinfo.php). The compiler and translation are build-time inputs, not installed runtime dependencies.

The stable internal AppId, installed executable and legacy installation directory are intentionally unchanged to support upgrades from v0.9.5.
